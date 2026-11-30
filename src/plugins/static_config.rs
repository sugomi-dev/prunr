//! A configuration file read without running it: the object it exports, as JSON.

use std::collections::BTreeMap;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    ArrayExpressionElement, AssignmentTarget, BinaryOperator, BindingPattern, Declaration,
    Expression, ObjectPropertyKind, Statement, VariableDeclaration,
};
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use serde_json::Value;

/// What the values of a file can refer to: its top-level constants and its folder, relative to
/// the root (`__dirname`).
struct Scope<'s, 'a> {
    constants: BTreeMap<&'s str, &'s Expression<'a>>,
    folder: String,
}

/// Parses a file and hands its statements and scope to `read`. `None` when it does not parse.
fn parse<T>(source: &str, path: &Path, read: impl FnOnce(&[Statement], &Scope) -> T) -> Option<T> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or(SourceType::cjs());
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if !parsed.diagnostics.is_empty() {
        return None;
    }
    let body = &parsed.program.body;
    let mut constants = BTreeMap::new();
    for declaration in body.iter().filter_map(variables) {
        for declarator in &declaration.declarations {
            if let (BindingPattern::BindingIdentifier(id), Some(init)) =
                (&declarator.id, &declarator.init)
            {
                constants.insert(id.name.as_str(), init);
            }
        }
    }
    let folder = super::normalize(path.parent().unwrap_or(Path::new("")));
    Some(read(body, &Scope { constants, folder }))
}

/// The variables a statement declares, exported or not.
fn variables<'s, 'a>(statement: &'s Statement<'a>) -> Option<&'s VariableDeclaration<'a>> {
    match statement {
        Statement::VariableDeclaration(declaration) => Some(declaration),
        Statement::ExportDeclaration(export) => match &export.declaration {
            Declaration::VariableDeclaration(declaration) => Some(declaration),
            _ => None,
        },
        _ => None,
    }
}

/// What `module.exports = ...` assigns, in a statement.
fn module_exports<'s, 'a>(statement: &'s Statement<'a>) -> Option<&'s Expression<'a>> {
    if let Statement::ExpressionStatement(statement) = statement
        && let Expression::AssignmentExpression(assignment) = &statement.expression
        && let AssignmentTarget::StaticMemberExpression(target) = &assignment.left
        && target.property.name == "exports"
        && matches!(&target.object, Expression::Identifier(id) if id.name == "module")
    {
        return Some(&assignment.right);
    }
    None
}

/// The object a configuration file exports, as JSON: literals are kept, anything only known at
/// runtime is `null`. `None` when the file does not export an object.
pub fn static_config(source: &str, path: &Path) -> Option<Value> {
    parse(source, path, |body, scope| {
        let mut exported = None;
        for statement in body {
            match statement {
                Statement::ExportDefaultDeclaration(export) => {
                    exported = export.declaration.as_expression();
                }
                statement => exported = module_exports(statement).or(exported),
            }
        }
        match value(exported?, scope) {
            object @ Value::Object(_) => Some(object),
            _ => None,
        }
    })
    .flatten()
}

/// The objects `new <class>(...)` gets as its first argument, in the declarations and exports of
/// a file (`export const source = new DataSource({ ... })`).
pub fn constructed(source: &str, path: &Path, class: &str) -> Vec<Value> {
    parse(source, path, |body, scope| {
        let mut found = Vec::new();
        for statement in body {
            let expressions: Vec<&Expression> = match statement {
                Statement::ExportDefaultDeclaration(export) => {
                    export.declaration.as_expression().into_iter().collect()
                }
                statement => match variables(statement) {
                    Some(declaration) => declaration
                        .declarations
                        .iter()
                        .filter_map(|declarator| declarator.init.as_ref())
                        .collect(),
                    None => module_exports(statement).into_iter().collect(),
                },
            };
            for expression in expressions {
                if let Expression::NewExpression(new) = expression.get_inner_expression()
                    && matches!(&new.callee, Expression::Identifier(id) if id.name == class)
                    && let Some(options) = new.arguments.first().and_then(|a| a.as_expression())
                    && let object @ Value::Object(_) = value(options, scope)
                {
                    found.push(object);
                }
            }
        }
        found
    })
    .unwrap_or_default()
}

/// The strings the properties named `key` hold in any object of a file, wherever it is
/// (esbuild's `await build({ entryPoints: ["src/app.ts"] })`): a string, or those in an array or
/// in the values of an object.
pub fn property_values(source: &str, path: &Path, key: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or(SourceType::cjs());
    let program = Parser::new(&allocator, source, source_type).parse().program;
    let semantic = SemanticBuilder::new()
        .with_build_nodes(true)
        .build(&program)
        .semantic;
    let scope = Scope {
        constants: BTreeMap::new(),
        folder: String::new(),
    };
    semantic
        .nodes()
        .iter()
        .filter_map(|node| match node.kind() {
            AstKind::ObjectProperty(property)
                if property.key.static_name().is_some_and(|name| name == key) =>
            {
                Some(value(&property.value, &scope))
            }
            _ => None,
        })
        .flat_map(|found| match found {
            Value::Array(items) => items,
            Value::Object(object) => object.into_values().collect(),
            found => vec![found],
        })
        .filter_map(|found| found.as_str().map(str::to_string))
        .collect()
}

/// The options of each call, or `new`, of what a file takes from `module` (`createMDX({ ... })`
/// after `import createMDX from "@next/mdx"`, `new VitePlugin({ ... })` after
/// `const { VitePlugin } = require(...)`, or `require(module)({ ... })`): the first argument,
/// as JSON, wherever its top-level statements hold the call, also inside objects, arrays and
/// other calls (`plugins: [routing({ dir: "src/views" })]`).
pub fn imported_calls(source: &str, path: &Path, module: &str) -> Vec<Value> {
    parse(source, path, |body, scope| {
        let names = imported(body, module);
        let mut found = Vec::new();
        for statement in body {
            let expressions: Vec<&Expression> = match statement {
                Statement::ExportDefaultDeclaration(export) => {
                    export.declaration.as_expression().into_iter().collect()
                }
                Statement::ExpressionStatement(statement) => vec![&statement.expression],
                statement => variables(statement)
                    .into_iter()
                    .flat_map(|declaration| &declaration.declarations)
                    .filter_map(|declarator| declarator.init.as_ref())
                    .collect(),
            };
            for expression in expressions {
                calls_in(expression, &names, module, scope, &mut found);
            }
        }
        found
    })
    .unwrap_or_default()
}

/// The names a file binds to what it imports or requires from `module`.
fn imported<'s>(body: &'s [Statement], module: &str) -> Vec<&'s str> {
    let mut names = Vec::new();
    for statement in body {
        if let Statement::ImportDeclaration(import) = statement
            && import.source.value == module
        {
            let specifiers = import.specifiers.iter().flatten();
            names.extend(specifiers.map(|specifier| specifier.local().name.as_str()));
        }
        for declarator in variables(statement)
            .into_iter()
            .flat_map(|d| &d.declarations)
        {
            if !declarator
                .init
                .as_ref()
                .is_some_and(|init| requires(init, module))
            {
                continue;
            }
            match &declarator.id {
                BindingPattern::BindingIdentifier(id) => names.push(id.name.as_str()),
                BindingPattern::ObjectPattern(object) => {
                    names.extend(object.properties.iter().filter_map(|property| {
                        match &property.value {
                            BindingPattern::BindingIdentifier(id) => Some(id.name.as_str()),
                            _ => None,
                        }
                    }))
                }
                _ => {}
            }
        }
    }
    names
}

/// Whether an expression is `require(module)`.
fn requires(expression: &Expression, module: &str) -> bool {
    matches!(expression.get_inner_expression(), Expression::CallExpression(call)
    if matches!(&call.callee, Expression::Identifier(id) if id.name == "require")
        && matches!(
            call.arguments.first().and_then(|a| a.as_expression()),
            Some(Expression::StringLiteral(literal)) if literal.value == module
        ))
}

/// The options of the calls of `names` (or of `require(module)`) in an expression.
fn calls_in(
    expression: &Expression,
    names: &[&str],
    module: &str,
    scope: &Scope,
    found: &mut Vec<Value>,
) {
    let mut call = |callee: &Expression, arguments: &[oxc_ast::ast::Argument]| {
        let called = match callee.get_inner_expression() {
            Expression::Identifier(id) => names.contains(&id.name.as_str()),
            callee => requires(callee, module),
        };
        if called {
            let options = arguments
                .first()
                .and_then(|argument| argument.as_expression());
            found.push(options.map_or(Value::Null, |options| value(options, scope)));
        }
        calls_in(callee, names, module, scope, found);
        for argument in arguments
            .iter()
            .filter_map(|argument| argument.as_expression())
        {
            calls_in(argument, names, module, scope, found);
        }
    };
    match expression.get_inner_expression() {
        Expression::CallExpression(c) => call(&c.callee, &c.arguments),
        Expression::NewExpression(new) => call(&new.callee, &new.arguments),
        Expression::AssignmentExpression(assignment) => {
            calls_in(&assignment.right, names, module, scope, found)
        }
        Expression::ArrayExpression(array) => {
            for element in array.elements.iter().filter_map(|e| e.as_expression()) {
                calls_in(element, names, module, scope, found);
            }
        }
        Expression::ObjectExpression(object) => {
            for property in &object.properties {
                if let ObjectPropertyKind::ObjectProperty(property) = property {
                    calls_in(&property.value, names, module, scope, found);
                }
            }
        }
        _ => {}
    }
}

/// The text of a piece of a path: a string, or the file's folder (`__dirname`) as `./folder`.
fn piece(expression: &Expression, scope: &Scope) -> Option<String> {
    match expression.get_inner_expression() {
        Expression::Identifier(id) if id.name == "__dirname" => Some(format!("./{}", scope.folder)),
        expression => value(expression, scope).as_str().map(str::to_string),
    }
}

/// A path built from pieces: one that starts in the file's folder (`./`) is tidied up, relative
/// to the root.
fn tidy(path: String) -> Value {
    Value::String(match path.strip_prefix("./") {
        Some(rest) => format!("./{}", super::normalize(Path::new(rest))),
        None => path,
    })
}

/// The JSON value of a literal expression; `null` for anything else.
fn value(expression: &Expression, scope: &Scope) -> Value {
    match expression.get_inner_expression() {
        Expression::StringLiteral(literal) => Value::String(literal.value.display().to_string()),
        Expression::TemplateLiteral(template) => {
            let mut text = String::new();
            for (index, quasi) in template.quasis.iter().enumerate() {
                // Only a tagged template can hold an invalid escape, which has no cooked text.
                let cooked = quasi.value.cooked.map(|text| text.display().to_string());
                text.push_str(&cooked.unwrap_or_default());
                if let Some(expression) = template.expressions.get(index) {
                    match piece(expression, scope) {
                        Some(piece) => text.push_str(&piece),
                        None => return Value::Null,
                    }
                }
            }
            match template.expressions.is_empty() {
                true => Value::String(text),
                false => tidy(text),
            }
        }
        Expression::BinaryExpression(binary) if binary.operator == BinaryOperator::Addition => {
            match (piece(&binary.left, scope), piece(&binary.right, scope)) {
                (Some(left), Some(right)) => tidy(left + &right),
                _ => Value::Null,
            }
        }
        Expression::NumericLiteral(number) => serde_json::json!(number.value),
        Expression::BooleanLiteral(boolean) => Value::Bool(boolean.value),
        Expression::ArrayExpression(array) => Value::Array(
            array
                .elements
                .iter()
                .map(|element| match element {
                    ArrayExpressionElement::SpreadElement(_)
                    | ArrayExpressionElement::Elision(_) => Value::Null,
                    element => value(element.to_expression(), scope),
                })
                .collect(),
        ),
        Expression::ObjectExpression(object) => Value::Object(
            object
                .properties
                .iter()
                .filter_map(|property| match property {
                    ObjectPropertyKind::ObjectProperty(property) => {
                        let key = property.key.static_name()?.display().to_string();
                        Some((key, value(&property.value, scope)))
                    }
                    ObjectPropertyKind::SpreadProperty(_) => None,
                })
                .collect(),
        ),
        Expression::CallExpression(call) if call.arguments.len() > 1 && joins(&call.callee) => {
            let pieces: Option<Vec<String>> = call
                .arguments
                .iter()
                .map(|argument| piece(argument.as_expression()?, scope))
                .collect();
            pieces.map_or(Value::Null, |pieces| tidy(pieces.join("/")))
        }
        Expression::CallExpression(call) => match call.arguments.first() {
            Some(argument) if call.arguments.len() == 1 => match argument.as_expression() {
                Some(argument) => value(argument, scope),
                None => Value::Null,
            },
            _ => Value::Null,
        },
        Expression::Identifier(id) => scope
            .constants
            .get(id.name.as_str())
            .map_or(Value::Null, |init| value(init, scope)),
        _ => Value::Null,
    }
}

/// Whether a call joins paths: `path.join`, `path.resolve`, or `join`/`resolve` taken from it.
fn joins(callee: &Expression) -> bool {
    let name = match callee {
        Expression::Identifier(id) => id.name.as_str(),
        Expression::StaticMemberExpression(member) => member.property.name.as_str(),
        _ => return false,
    };
    ["join", "resolve"].contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn config(path: &str, source: &str) -> Option<Value> {
        static_config(source, std::path::Path::new(path))
    }

    #[test]
    fn module_exports_of_an_object_is_the_config() {
        assert_eq!(
            config(
                "jest.config.js",
                r#"module.exports = {
                    a: "x", b: ['y', `z`], c: { d: true, e: false }, f: 1.5, g: null,
                    h: someVariable, [computed]: 1, ...spread, i: [...rest, "j"]
                };"#
            ),
            Some(json!({
                "a": "x", "b": ["y", "z"], "c": { "d": true, "e": false }, "f": 1.5,
                "g": null, "h": null, "i": [null, "j"]
            }))
        );
    }

    #[test]
    fn export_default_through_define_config_and_type_assertions_is_the_config() {
        assert_eq!(
            config(
                "vitest.config.ts",
                r#"import { defineConfig } from "vitest/config";
                   export default defineConfig({ test: { include: ["a"] } }) satisfies object;"#
            ),
            Some(json!({ "test": { "include": ["a"] } }))
        );
    }

    #[test]
    fn a_config_held_in_a_constant_is_followed() {
        assert_eq!(
            config(
                "jest.config.ts",
                r#"const config = { preset: "ts-jest" } as const;
                   let other = 1, unused;
                   export default config;"#
            ),
            Some(json!({ "preset": "ts-jest" }))
        );
    }

    #[test]
    fn a_config_built_at_runtime_is_unknown() {
        for source in [
            "module.exports = async () => ({});",
            "export default defineConfig(() => ({}));",
            "export default missing;",
            "exports.preset = 'ts-jest';",
            "module.exports = { a: 1 };;; 1 + 1;",
            "export default merge(...configs);",
            "export default merge(a, b);",
            "export default merge();",
        ] {
            let expected = if source.contains("a: 1") {
                Some(json!({ "a": 1.0 }))
            } else {
                None
            };
            assert_eq!(config("jest.config.js", source), expected, "{source}");
        }
    }

    #[test]
    fn a_config_that_does_not_parse_is_unknown() {
        assert_eq!(config("jest.config.js", "module.exports = {"), None);
    }

    #[test]
    fn paths_built_from_the_config_folder_are_relative_to_the_root() {
        assert_eq!(
            config(
                "src/db/data-source.ts",
                r#"import path from "path";
                   export default {
                       a: path.join(__dirname, "migrations", "*.ts"),
                       b: __dirname + "/../entity/*.ts",
                       c: `${__dirname}/subscriber/*.ts`,
                       d: path.resolve("db", "seeds"),
                       e: join(__dirname, ".."),
                       f: "x" + `y`,
                       g: path.join(__dirname, other),
                       h: `${other}/x`,
                       i: __dirname,
                       j: __dirname - 1,
                       k: path.normalize(__dirname, "x"),
                       l: other.join("a", "b"),
                       m: __dirname + other,
                       n: x["join"]("a", "b"),
                   };"#
            ),
            Some(json!({
                "a": "./src/db/migrations/*.ts", "b": "./src/entity/*.ts",
                "c": "./src/db/subscriber/*.ts", "d": "db/seeds", "e": "./src", "f": "xy",
                "g": null, "h": null, "i": null, "j": null, "k": null, "l": "a/b", "m": null,
                "n": null
            }))
        );
        assert_eq!(
            config(
                ".sequelizerc",
                "module.exports = { m: path.resolve(__dirname, 'db') };"
            ),
            Some(json!({ "m": "./db" }))
        );
    }

    #[test]
    fn the_options_a_class_is_constructed_with_are_read() {
        let source = r#"
            import { DataSource } from "typeorm";
            export const AppDataSource = new DataSource({ migrations: ["src/migration/*.ts"] });
            const other = new DataSource({ entities: ["a"] });
            export default new DataSource({ subscribers: ["b"] });
            module.exports = new DataSource({ type: "c" });
            const skipped = new Other({ x: 1 }), none = new DataSource(), runtime = new DataSource(options);
            export function f() {}
            new DataSource({ ignored: true });
        "#;
        assert_eq!(
            constructed(source, std::path::Path::new("data-source.ts"), "DataSource"),
            vec![
                json!({ "migrations": ["src/migration/*.ts"] }),
                json!({ "entities": ["a"] }),
                json!({ "subscribers": ["b"] }),
                json!({ "type": "c" }),
            ]
        );
        let broken = constructed("new (", std::path::Path::new("x.ts"), "DataSource");
        assert!(broken.is_empty());
    }

    #[test]
    fn the_values_of_a_property_are_read_in_any_object_of_a_file() {
        let source = r#"
            import { build } from "esbuild";
            await build({ entryPoints: ["src/a.ts", other], bundle: true });
            build({ entryPoints: { b: "src/b.ts" } });
            export default { nested: { entryPoints: "src/c.ts" }, [entryPoints]: "no" };
        "#;
        let path = std::path::Path::new("esbuild.config.mjs");
        assert_eq!(
            property_values(source, path, "entryPoints"),
            ["src/a.ts", "src/b.ts", "src/c.ts"]
        );
    }

    #[test]
    fn the_options_of_the_calls_of_what_a_module_exports_are_read() {
        let calls = |source: &str| imported_calls(source, Path::new("x.mjs"), "m");
        let source = r#"
            import make, { Named as Other } from "m";
            import * as all from "m";
            import { unrelated } from "n";
            const { A, B: C, G: { H }, ...rest } = require("m"), plain = require("m"), no = require("n");
            const [D] = require("m");
            const other = require(), dynamic = require(name);
            let unset;
            const configured = make({ a: 1 });
            export default unrelated({ plugins: [Other({ b: 2 }), [all()], { ...spread, c: new A({ d: 3 }) }] });
            H({ ignored: true });
            module.exports = new C({ e: 4 }, extra);
            plain(...spread);
            require("m")({ f: 5 })(nested({ g: 6 }));
            D({ ignored: true });
            export function f() { make({ ignored: true }); }
        "#;
        assert_eq!(
            calls(source),
            vec![
                json!({ "a": 1.0 }),
                json!({ "b": 2.0 }),
                Value::Null,
                json!({ "d": 3.0 }),
                json!({ "e": 4.0 }),
                Value::Null,
                json!({ "f": 5.0 }),
            ]
        );
        assert!(calls("import x from 'm'; x(").is_empty());
    }
}
