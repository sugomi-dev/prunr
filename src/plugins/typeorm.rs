//! TypeORM: the `migrations`, `entities` and `subscribers` of a connection can be globs, and
//! TypeORM loads the files they match without an `import`: they are production entries. They are
//! read from `ormconfig.*` (tool code) and from the `new DataSource({ ... })` of the files the
//! CLI gets with `-d`/`--dataSource` (tool code too) or of a `data-source.*` at the root or in
//! `src/`. A glob in a build folder (`dist/migrations/*.js`) is looked up in the sources.

use super::{Context, Contribution, Plugin};

pub struct TypeOrm;

impl Plugin for TypeOrm {
    fn name(&self) -> &'static str {
        "typeorm"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn the_globs_of_ormconfig_are_entries_and_build_folders_point_to_the_sources() {
        let dir = project(&[
            (
                "ormconfig.json",
                r#"[
                    { "entities": ["./src/entity/**/*.ts", "!x"], "migrations": "dist/migration/*.js" },
                    { "subscribers": ["dist/src/subscriber/*.js"], "entities": ["build/gone/*.js"] }
                ]"#,
            ),
            ("src/migration/1-init.ts", ""),
            ("src/subscriber/a.ts", ""),
        ]);
        let found = setup(dir.path(), &declared(&["typeorm"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&[
                "src/entity/**/*.ts",
                "src/migration/*.{js,ts}",
                "src/subscriber/*.{js,ts}",
            ])
        );
        assert_eq!(found.files, strings(&["./ormconfig.json"]));
        let dir = project(&[(
            "ormconfig.js",
            "module.exports = { entities: ['lib/x/*.js'] };",
        )]);
        let found = setup(dir.path(), &declared(&["typeorm"]), &json!({}));
        assert!(found.production.is_empty());
    }

    #[test]
    fn the_data_source_the_cli_gets_and_the_conventional_ones_are_read() {
        let dir = project(&[
            (
                "src/db/source.ts",
                r#"import { DataSource } from "typeorm";
                   export const source = new DataSource({ migrations: [__dirname + "/migrations/*.ts"] });"#,
            ),
            (
                "src/data-source.ts",
                r#"export default new DataSource({ entities: [User, "src/entities/*.ts"] });"#,
            ),
        ]);
        let manifest = json!({ "scripts": {
            "migrate": "typeorm-ts-node-commonjs migration:run -d src/db/source.ts",
            "revert": "typeorm migration:revert --dataSource=src/db/source.ts",
            "gone": "typeorm-ts-node-esm schema:log -d src/gone.ts",
            "show": "typeorm migration:show -d"
        } });
        let found = setup(dir.path(), &declared(&["typeorm"]), &manifest);
        assert_eq!(
            found.production,
            strings(&["src/db/migrations/*.ts", "src/entities/*.ts"])
        );
        assert_eq!(found.files, strings(&["./src/db/source.ts"]));
    }
}
