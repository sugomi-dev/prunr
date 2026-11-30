//! Electron: the `main` of `package.json` (or `index.js`) is the main process, a production entry
//! even in an app that is not published, looked up in the sources when it is a build
//! (`dist/main.js`). With electron-vite, its config is tool code and the main and preload
//! processes (`src/main/index.*`, `src/preload/index.*`) are entries.
//!
//! electron-builder: its configuration (`electron-builder.*` or the `build` key of
//! `package.json`) names hook scripts it runs while packaging (`afterSign`, `afterPack`...): tool
//! code, or packages when they are not project files.

use super::{Context, Contribution, Plugin};

pub struct Electron;

impl Plugin for Electron {
    fn name(&self) -> &'static str {
        "electron"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

pub struct ElectronBuilder;

impl Plugin for ElectronBuilder {
    fn name(&self) -> &'static str {
        "electron-builder"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn the_main_process_is_an_entry_also_from_a_build() {
        let dir = project(&[("src/main.ts", ""), ("index.js", "")]);
        let electron = declared(&["electron"]);
        let found = setup(dir.path(), &electron, &json!({ "main": "dist/main.js" }));
        assert_eq!(found.production, strings(&["src/main.ts"]));
        let found = setup(dir.path(), &electron, &json!({}));
        assert_eq!(found.production, strings(&["index.js"]));
        let found = setup(dir.path(), &electron, &json!({ "main": "gone.js" }));
        assert!(found.production.is_empty());
    }

    #[test]
    fn electron_vite_reads_its_config_and_its_processes_are_entries() {
        let dir = project(&[("electron.vite.config.ts", "export default {};")]);
        let found = setup(
            dir.path(),
            &declared(&["electron", "electron-vite"]),
            &json!({ "main": "./out/main/index.js" }),
        );
        assert_eq!(found.files, strings(&["./electron.vite.config.ts"]));
        assert_eq!(
            found.production,
            strings(&["src/main/index.*", "src/preload/index.*"])
        );
    }

    #[test]
    fn electron_builder_hooks_are_tool_files_or_packages() {
        let dir = project(&[
            (
                "electron-builder.yml",
                "appId: x\nafterSign: scripts/notarize.js\nafterPack: electron-builder-after-pack\n",
            ),
            ("scripts/notarize.js", ""),
        ]);
        let found = setup(dir.path(), &declared(&["electron-builder"]), &json!({}));
        assert_eq!(found.files, strings(&["./scripts/notarize.js"]));
        assert_eq!(
            found.packages,
            declared(&["electron-builder", "electron-builder-after-pack"])
        );
        let dir = project(&[("scripts/pack.js", "")]);
        let manifest = json!({ "build": { "afterPack": "./scripts/pack.js", "appId": "x" } });
        let found = setup(dir.path(), &declared(&["electron-builder"]), &manifest);
        assert_eq!(found.files, strings(&["./scripts/pack.js"]));
        let found = setup(dir.path(), &declared(&["electron-builder"]), &json!({}));
        assert_eq!(found, Default::default());
    }
}
