//! Nx: the executors of each project's targets (`project.json`, anywhere in the repository, and
//! the `targetDefaults` of `nx.json`) name the packages that run them (`@nx/vite:build` is
//! `@nx/vite`), like Angular's builders, and so do the `plugins` of `nx.json`. The `main` of a
//! target is a production entry, and the commands of `nx:run-commands` are read like scripts.

use super::{Context, Contribution, Plugin};

pub struct Nx;

impl Plugin for Nx {
    fn name(&self) -> &'static str {
        "nx"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn executors_plugins_entries_and_commands_of_every_project_are_read() {
        let dir = project(&[
            (
                "nx.json",
                r#"{
                    // the workspace
                    "plugins": ["@nx/eslint/plugin", { "plugin": "@nx/vite/plugin", "options": {} }, 1],
                    "targetDefaults": {
                        "@nx/jest:jest": { "cache": true },
                        "build": { "executor": "@nx/js:tsc" },
                        "lint": {}
                    }
                }"#,
            ),
            (
                "apps/api/project.json",
                r#"{ "targets": {
                    "build": { "executor": "@nx/esbuild:esbuild", "options": { "main": "apps/api/src/main.ts" } },
                    "serve": { "executor": "@nx/js:node", "options": { "main": "{projectRoot}/src/main.ts" } },
                    "seed": { "executor": "nx:run-commands", "options": { "command": "node tools/seed.js" } },
                    "both": { "executor": "nx:run-commands", "options": { "commands": ["tsc -p x", { "command": "eslint ." }, 1] } },
                    "gone": { "options": { "main": "apps/api/src/gone.ts" } },
                    "plain": {}
                } }"#,
            ),
            ("apps/api/src/main.ts", ""),
            ("libs/ui/project.json", "not json"),
            (
                "node_modules/x/project.json",
                r#"{ "targets": { "a": { "executor": "@hidden/x:y" } } }"#,
            ),
        ]);
        let found = setup(dir.path(), &declared(&["nx"]), &json!({}));
        assert_eq!(
            found.packages,
            declared(&[
                "@nx/esbuild",
                "@nx/eslint",
                "@nx/jest",
                "@nx/js",
                "@nx/vite",
                "nx"
            ])
        );
        assert_eq!(found.production, strings(&["apps/api/src/main.ts"]));
        assert_eq!(
            found.scripts,
            strings(&["tsc -p x", "eslint .", "node tools/seed.js"])
        );
    }

    #[test]
    fn a_standalone_project_without_nx_json_and_nothing_without_either() {
        let dir = project(&[(
            "project.json",
            r#"{ "targets": { "build": { "executor": "@nx/vite:build" } } }"#,
        )]);
        let found = setup(dir.path(), &declared(&["nx"]), &json!({}));
        assert_eq!(found.packages, declared(&["@nx/vite", "nx"]));
        let dir = project(&[]);
        let found = setup(dir.path(), &declared(&["nx"]), &json!({}));
        assert_eq!(found, Default::default());
    }
}
