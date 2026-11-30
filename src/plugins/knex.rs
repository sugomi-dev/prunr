//! Knex: its CLI reads `knexfile.*` (tool code) and runs every file in the migrations and seeds
//! directories it names (`./migrations` and `./seeds` by default), which no file imports: they
//! are production entries, since they run against the production database. The `client` of each
//! environment is the driver Knex requires by name.

use super::{Context, Contribution, Plugin};

pub struct Knex;

impl Plugin for Knex {
    fn name(&self) -> &'static str {
        "knex"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn the_migrations_and_seeds_of_every_environment_are_entries() {
        let dir = project(&[(
            "knexfile.js",
            r#"require("dotenv").config();
               module.exports = {
                   development: { client: "sqlite3", migrations: { directory: "./db/migrations" } },
                   staging: { client: "postgresql", migrations: { directory: ["./db/migrations", "./db/extra"] } },
                   production: { client: "mssql", connection: process.env.URL, seeds: { directory: "./db/seeds" } },
                   test: { client: "unknown" },
                   other: 1
               };"#,
        )]);
        let found = setup(dir.path(), &declared(&["knex", "sqlite3"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&["db/migrations/**", "db/extra/**", "db/seeds/**"])
        );
        assert_eq!(found.files, strings(&["./knexfile.js"]));
        assert_eq!(
            found.production_packages,
            declared(&["pg", "sqlite3", "tedious"])
        );
    }

    #[test]
    fn without_directories_the_defaults_and_without_a_knexfile_nothing() {
        let dir = project(&[(
            "knexfile.ts",
            r#"export default { client: "better-sqlite3", migrations: { tableName: "m" } };"#,
        )]);
        let found = setup(dir.path(), &declared(&["knex"]), &json!({}));
        assert_eq!(found.production, strings(&["migrations/**", "seeds/**"]));
        assert_eq!(found.production_packages, declared(&["better-sqlite3"]));
        let dir = project(&[]);
        let found = setup(dir.path(), &declared(&["knex"]), &json!({}));
        assert!(found.production.is_empty() && found.files.is_empty());
    }
}
