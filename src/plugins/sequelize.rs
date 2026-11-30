//! Sequelize CLI: it runs every file in the migrations and seeders folders, and the `index.js`
//! it generates in the models folder loads every model by reading the folder: none of them is
//! imported, so all are production entries. `.sequelizerc` (tool code) can move the folders
//! (`migrations-path`, `seeders-path`, `models-path`) and the `config`.

use super::{Context, Contribution, Plugin};

pub struct SequelizeCli;

impl Plugin for SequelizeCli {
    fn name(&self) -> &'static str {
        "sequelize-cli"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn sequelizerc_moves_the_folders_and_names_the_config() {
        let dir = project(&[
            (
                ".sequelizerc",
                r#"const path = require("path");
                   module.exports = {
                       "migrations-path": path.resolve("db", "migrations"),
                       "seeders-path": path.resolve(__dirname, "db", "seeders"),
                       "models-path": "./src/models",
                       config: path.resolve("config", "database.js")
                   };"#,
            ),
            ("db/migrations/001-init.js", ""),
        ]);
        let found = setup(dir.path(), &declared(&["sequelize-cli"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&["db/migrations/**", "db/seeders/**", "src/models/**"])
        );
        assert_eq!(
            found.files,
            strings(&["./.sequelizerc", "./config/database.js"])
        );
        assert_eq!(found.packages, declared(&["sequelize-cli"]));
    }

    #[test]
    fn without_sequelizerc_the_default_folders_and_a_json_config() {
        let dir = project(&[("migrations/001-init.js", "")]);
        let found = setup(dir.path(), &declared(&["sequelize-cli"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&["migrations/**", "seeders/**", "models/**"])
        );
        assert!(found.files.is_empty());
        assert_eq!(found.packages, declared(&["sequelize-cli"]));
        let dir = project(&[]);
        let found = setup(dir.path(), &declared(&["sequelize-cli"]), &json!({}));
        assert!(found.packages.is_empty());
    }
}
