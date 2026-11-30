//! Electron: the `main` of `package.json` (or `index.js`) is the main process, a production entry
//! even in an app that is not published, looked up in the sources when it is a build
//! (`dist/main.js`). With electron-vite, its config is tool code and the main and preload
//! processes (`src/main/index.*`, `src/preload/index.*`) are entries.
//!
//! electron-builder: its configuration (`electron-builder.*` or the `build` key of
//! `package.json`) names hook scripts it runs while packaging (`afterSign`, `afterPack`...): tool
//! code, or packages when they are not project files.

use serde_json::Value;

use super::tools::yaml_values;
use super::{Context, Contribution, Plugin, source_file};

pub struct Electron;

impl Plugin for Electron {
    fn name(&self) -> &'static str {
        "electron"
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        let main = context.manifest["main"].as_str().unwrap_or("index.js");
        contribution
            .production
            .extend(source_file(context.root, main));
        if context.declared.contains("electron-vite") {
            contribution.config_file(context.root, &["electron.vite.config"]);
            contribution
                .production
                .extend(["src/main/index.*", "src/preload/index.*"].map(String::from));
        }
    }
}

pub struct ElectronBuilder;

/// Where electron-builder's configuration can be.
const CONFIGS: &[&str] = &[
    "electron-builder.yml",
    "electron-builder.yaml",
    "electron-builder.json",
    "electron-builder.json5",
    "electron-builder.js",
    "electron-builder.cjs",
    "electron-builder.mjs",
    "electron-builder.ts",
];

/// The options whose values are scripts it runs, as files or packages.
const HOOKS: &[&str] = &[
    "afterSign",
    "afterPack",
    "afterExtract",
    "afterAllArtifactBuild",
    "artifactBuildStarted",
    "artifactBuildCompleted",
    "beforePack",
    "beforeBuild",
    "onNodeModuleFile",
    "msiProjectCreated",
    "appxManifestCreated",
];

impl Plugin for ElectronBuilder {
    fn name(&self) -> &'static str {
        "electron-builder"
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        let hooks: Vec<String> = match &context.manifest["build"] {
            Value::Null => {
                let Some(name) = CONFIGS.iter().find(|n| context.root.join(n).is_file()) else {
                    return;
                };
                match name.ends_with(".yml") || name.ends_with(".yaml") {
                    true => {
                        let source = std::fs::read_to_string(context.root.join(name));
                        yaml_values(&source.unwrap_or_default(), HOOKS)
                    }
                    false => {
                        top_level_hooks(&contribution.read(context.root, name).unwrap_or_default())
                    }
                }
            }
            config => top_level_hooks(config),
        };
        contribution.packages.insert(self.name().into());
        for hook in hooks {
            match source_file(context.root, &hook) {
                Some(file) => contribution.files.push(format!("./{file}")),
                None => contribution.reference(&hook),
            }
        }
    }
}

/// The hooks of a configuration read as JSON.
fn top_level_hooks(config: &Value) -> Vec<String> {
    HOOKS
        .iter()
        .filter_map(|hook| config[*hook].as_str().map(String::from))
        .collect()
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
        let dir = project(&[(
            "electron-builder.json",
            r#"{ "afterSign": "notarize-hook" }"#,
        )]);
        let found = setup(dir.path(), &declared(&["electron-builder"]), &json!({}));
        assert!(found.packages.contains("notarize-hook"));
    }
}
