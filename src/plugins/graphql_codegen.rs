//! GraphQL Code Generator: its configuration (`codegen.*`, `.codegenrc.*`, the `codegen` key of
//! `package.json`, or the one a script passes with `--config`) names the plugins and presets it
//! loads by a short name (`typescript` is `@graphql-codegen/typescript`, the `client` preset is
//! `@graphql-codegen/client-preset`), the modules it `require`s first, and the commands of its
//! `hooks`, read like scripts. A configuration in JavaScript or TypeScript is tool code.

use super::{Context, Contribution, Plugin};

pub struct GraphqlCodegen;

impl Plugin for GraphqlCodegen {
    fn name(&self) -> &'static str {
        "@graphql-codegen/cli"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn plugins_presets_requires_and_hooks_of_a_yaml_config_are_read() {
        let dir = project(&[(
            "codegen.yml",
            "schema: schema.graphql\nrequire:\n  - ts-node/register\ngenerates:\n  src/gql/:\n    \
             preset: client\n    plugins: []\n  src/types.ts:\n    plugins:\n      - typescript\n      \
             - add:\n          content: '// generated'\n      - ./local-plugin.js\n  src/ops.ts:\n    \
             preset: near-operation-file\n    plugins: [typescript-operations]\nhooks:\n  \
             afterAllFileWrite: prettier --write\n",
        )]);
        let packages = declared(&[
            "@graphql-codegen/cli",
            "@graphql-codegen/near-operation-file-preset",
        ]);
        let found = setup(dir.path(), &packages, &json!({}));
        assert_eq!(
            found.packages,
            declared(&[
                "@graphql-codegen/add",
                "@graphql-codegen/cli",
                "@graphql-codegen/client-preset",
                "@graphql-codegen/near-operation-file-preset",
                "@graphql-codegen/typescript",
                "@graphql-codegen/typescript-operations",
                "ts-node",
            ])
        );
        assert_eq!(found.files, strings(&["./local-plugin.js"]));
        assert_eq!(found.scripts, strings(&["prettier --write"]));
    }

    #[test]
    fn a_typescript_config_and_one_a_script_passes_are_read() {
        let dir = project(&[
            (
                "codegen.ts",
                r#"import type { CodegenConfig } from "@graphql-codegen/cli";
                   const config: CodegenConfig = {
                       generates: { "src/": { preset: "client", plugins: ["@custom/plugin"] } },
                       hooks: { afterOneFileWrite: ["eslint --fix"] }
                   };
                   export default config;"#,
            ),
            (
                "other.json",
                r#"{ "generates": { "a.ts": { "plugins": ["typescript"] } } }"#,
            ),
        ]);
        let manifest = json!({ "scripts": { "gen": "graphql-codegen --config other.json" } });
        let found = setup(dir.path(), &declared(&["@graphql-codegen/cli"]), &manifest);
        assert_eq!(
            found.packages,
            declared(&[
                "@custom/plugin",
                "@graphql-codegen/cli",
                "@graphql-codegen/client-preset",
                "@graphql-codegen/typescript",
            ])
        );
        assert_eq!(found.files, strings(&["./codegen.ts", "./other.json"]));
        assert_eq!(found.scripts, strings(&["eslint --fix"]));
        let dir = project(&[]);
        let found = setup(dir.path(), &declared(&["@graphql-codegen/cli"]), &json!({}));
        assert_eq!(found, Default::default());
    }
}
