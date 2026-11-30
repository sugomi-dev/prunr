//! nodemon: its configuration (`nodemon.json` or the `nodemonConfig` key of `package.json`) can
//! name the file it restarts (`script`) or the command that runs it (`exec`): that file is the
//! application, a production entry. The commands (`exec`, `events`) are read like scripts.

use super::{Context, Contribution, Plugin};

pub struct Nodemon;

impl Plugin for Nodemon {
    fn name(&self) -> &'static str {
        "nodemon"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn the_file_nodemon_runs_is_an_entry_and_its_commands_are_scripts() {
        let dir = project(&[
            (
                "nodemon.json",
                r#"{
                    "watch": ["src"],
                    "exec": "ts-node ./src/dev.ts",
                    "events": { "restart": "echo restarted" },
                    "script": "src/other.js"
                }"#,
            ),
            ("src/dev.ts", ""),
            ("src/other.js", ""),
        ]);
        let found = setup(dir.path(), &declared(&["nodemon"]), &json!({}));
        assert_eq!(found.production, strings(&["src/dev.ts", "src/other.js"]));
        assert_eq!(
            found.scripts,
            strings(&["ts-node ./src/dev.ts", "echo restarted"])
        );
        assert!(found.packages.contains("nodemon"));
    }

    #[test]
    fn the_config_in_package_json_and_nothing_without_one() {
        let dir = project(&[]);
        let manifest = json!({ "nodemonConfig": { "exec": "node gone.js" } });
        let found = setup(dir.path(), &declared(&["nodemon"]), &manifest);
        assert!(found.production.is_empty());
        assert_eq!(found.scripts, strings(&["node gone.js"]));
        let found = setup(dir.path(), &declared(&["nodemon"]), &json!({}));
        assert!(found.scripts.is_empty() && found.packages.is_empty());
    }
}
