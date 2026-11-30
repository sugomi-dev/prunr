//! A configuration file read without running it: the object it exports, as JSON.

use std::collections::BTreeMap;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    ArrayExpressionElement, ArrowFunctionBody, AssignmentTarget, BinaryOperator, BindingPattern,
    Declaration, Expression, ImportDeclarationSpecifier, ObjectPropertyKind, Program, Statement,
    VariableDeclaration,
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

/// Parses a file and hands its program and scope to `read`. `None` when it does not parse.
fn parse<T>(source: &str, path: &Path, read: impl FnOnce(&Program, &Scope) -> T) -> Option<T> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or(SourceType::cjs());
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if !parsed.diagnostics.is_empty() {
        return None;
    }
    let program = allocator.alloc(parsed.program);
    let body = &program.body;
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
    Some(read(program, &Scope { constants, folder }))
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
    parse(source, path, |program, scope| {
        object(exported(program)?, scope)
    })
    .flatten()
}

/// What a file exports: its `export default` or `module.exports`, the last one it has.
fn exported<'s, 'a>(program: &'s Program<'a>) -> Option<&'s Expression<'a>> {
    let mut exported = None;
    for statement in &program.body {
        match statement {
            Statement::ExportDefaultDeclaration(export) => {
                exported = export.declaration.as_expression();
            }
            statement => exported = module_exports(statement).or(exported),
        }
    }
    exported
}

/// The JSON of an expression that is an object.
fn object(expression: &Expression, scope: &Scope) -> Option<Value> {
    match value(expression, scope) {
        object @ Value::Object(_) => Some(object),
        _ => None,
    }
}

/// The object a configuration file exports through a function that returns it, maybe passed to
/// a helper, read like [`static_config`]: `export default configure((ctx) => ({ ... }))`,
/// `module.exports = function () { return { ... }; }`. Only the function's last `return` at its
/// top level is read. `None` when there is no such object.
pub fn returned_config(source: &str, path: &Path) -> Option<Value> {
    parse(source, path, |program, scope| {
        let mut function = exported(program)?.get_inner_expression();
        if let Expression::CallExpression(call) = function
            && let [argument] = call.arguments.as_slice()
        {
            function = argument.as_expression()?.get_inner_expression();
        }
        let body = match function {
            Expression::ArrowFunctionExpression(arrow) => match &arrow.body {
                ArrowFunctionBody::FunctionBody(body) => body,
                body => return object(body.as_expression()?, scope),
            },
            Expression::FunctionExpression(function) => function.body.as_ref()?,
            _ => return None,
        };
        let returned = body
            .statements
            .iter()
            .rev()
            .find_map(|statement| match statement {
                Statement::ReturnStatement(statement) => statement.argument.as_ref(),
                _ => None,
            });
        object(returned?, scope)
    })
    .flatten()
}

/// The objects `new <class>(...)` gets as its first argument, in the declarations and exports of
/// a file (`export const source = new DataSource({ ... })`).
pub fn constructed(source: &str, path: &Path, class: &str) -> Vec<Value> {
    parse(source, path, |program, scope| {
        let mut found = Vec::new();
        for statement in &program.body {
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

/// The value of a top-level constant of a file, exported or not, as JSON: Stencil's
/// `export const config: Config = { ... }`. `None` without such a constant or file.
pub fn constant(source: &str, path: &Path, name: &str) -> Option<Value> {
    parse(source, path, |_, scope| {
        let init = scope.constants.get(name)?;
        Some(value(init, scope))
    })
    .flatten()
}

/// The first argument of each call, anywhere in a file, of a function it imports that `wanted`
/// accepts by its specifier and imported name (`default` for a default import), as JSON: the
/// options of `Pages({ dirs: "src/views" })` in a `vite.config.ts` that imports `Pages` from
/// `vite-plugin-pages`. A call without arguments gives `null`.
pub fn calls(source: &str, path: &Path, wanted: impl Fn(&str, &str) -> bool) -> Vec<Value> {
    parse(source, path, |program, scope| {
        let mut imported = Vec::new();
        for statement in &program.body {
            let Statement::ImportDeclaration(import) = statement else {
                continue;
            };
            for specifier in import.specifiers.iter().flatten() {
                let (local, name) = match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(specifier) => {
                        (&specifier.local.name, specifier.imported.name())
                    }
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => {
                        (&specifier.local.name, "default".into())
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => continue,
                };
                if wanted(&import.source.value.display().to_string(), &name) {
                    imported.push(local.as_str());
                }
            }
        }
        let semantic = SemanticBuilder::new()
            .with_build_nodes(true)
            .build(program)
            .semantic;
        semantic
            .nodes()
            .iter()
            .filter_map(|node| match node.kind() {
                AstKind::CallExpression(call) => Some(call),
                _ => None,
            })
            .filter(|call| {
                matches!(&call.callee, Expression::Identifier(id) if imported.contains(&id.name.as_str()))
            })
            .map(|call| match call.arguments.first().and_then(|a| a.as_expression()) {
                Some(options) => value(options, scope),
                None => Value::Null,
            })
            .collect()
    })
    .unwrap_or_default()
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
    fn a_constant_is_read_by_its_name() {
        let source = "export const config = { a: [1] }; const other = 'b';";
        let read = |name: &str| constant(source, Path::new("stencil.config.ts"), name);
        assert_eq!(read("config"), Some(json!({ "a": [1.0] })));
        assert_eq!(read("other"), Some(json!("b")));
        assert_eq!(read("missing"), None);
        assert_eq!(constant("const (", Path::new("x.ts"), "x"), None);
    }

    #[test]
    fn the_object_an_exported_function_returns_is_the_config() {
        let read = |source: &str| returned_config(source, Path::new("quasar.config.ts"));
        assert_eq!(
            read("export default configure((ctx) => ({ a: 1 }));"),
            Some(json!({ "a": 1.0 }))
        );
        assert_eq!(
            read(
                "module.exports = configure(function (ctx) { const b = 2; if (ctx) { return {}; } return { b }; });"
            ),
            Some(json!({ "b": null }))
        );
        assert_eq!(
            read("export default (ctx) => { log(ctx); return { c: true } as Config; };"),
            Some(json!({ "c": true }))
        );
        assert_eq!(
            read("export default () => { return { d: 1 }; function f() {} };"),
            Some(json!({ "d": 1.0 }))
        );
        for source in [
            "export default configure(() => 1);",
            "export default configure(() => { return; });",
            "export default configure(() => {});",
            "export default configure(...functions);",
            "export default configure(a, b);",
            "export default { d: 1 };",
            "export default configure(function () { return []; });",
            "export function f() {}",
            "export default (",
        ] {
            assert_eq!(read(source), None, "{source}");
        }
    }

    #[test]
    fn the_options_of_the_calls_of_an_imported_function_are_read() {
        let source = r#"
            import "side-effect";
            import * as all from "pages";
            import Pages, { named as alias, other } from "pages";
            const dir = "src/views";
            export default { plugins: [Pages({ dirs: dir }), alias("x"), other(1), all.x(2), Pages()] };
        "#;
        let wanted = |source: &str, name: &str| source == "pages" && name != "other";
        assert_eq!(
            calls(source, Path::new("vite.config.ts"), wanted),
            vec![json!({ "dirs": "src/views" }), json!("x"), Value::Null]
        );
        assert!(calls("import (", Path::new("x.ts"), wanted).is_empty());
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
}
