//! Expo: the app config (`app.json`, or an `app.config.*` read statically) names config plugins,
//! packages Expo runs while building the native projects (`expo-build-properties`), or local
//! files, which are entries. `app.config.*` and `metro.config.*` are loaded by the CLI. The entry
//! is the `main` of `package.json`, or, without one, the `App` component Expo's own entry loads.
//! With Expo Router (`main: "expo-router/entry"`, or the package declared), the routes in `app/`
//! are entries.

use std::path::Path;

use serde_json::Value;

use super::{CONFIG_EXTENSIONS, Context, Contribution, Plugin, names, source_file};

pub struct Expo;

impl Plugin for Expo {
    fn name(&self) -> &'static str {
        "expo"
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        contribution
            .production
            .extend(["app.config.*", "metro.config.*"].map(String::from));
        let main = context.manifest["main"].as_str();
        match main {
            // Expo's own entry renders `App`.
            None => {
                contribution.production.push("App.*".into());
                contribution.production_packages.insert(self.name().into());
            }
            Some(main) if main.starts_with("expo-router") => {
                contribution.production_packages.insert(self.name().into());
                contribution
                    .production_packages
                    .insert("expo-router".into());
            }
            Some(main) => contribution
                .production
                .extend(source_file(context.root, main)),
        }
        if context.declared.contains("expo-router") {
            contribution
                .production
                .extend(["app/**", "src/app/**"].map(String::from));
        }
        let config = app_config(context.root);
        let expo = match &config["expo"] {
            Value::Null => &config,
            expo => expo,
        };
        for plugin in names(&expo["plugins"]) {
            if plugin.starts_with(['.', '/']) {
                contribution
                    .production
                    .extend(source_file(context.root, plugin));
            } else {
                let package = crate::resolve::package_name(plugin).to_string();
                contribution.production_packages.insert(package);
            }
        }
    }
}

/// The app config: `app.json`, or an `app.config.*` read statically.
fn app_config(root: &Path) -> Value {
    let json = std::fs::read_to_string(root.join("app.json")).ok();
    let json = json.and_then(|text| serde_json::from_str(&text).ok());
    json.or_else(|| {
        CONFIG_EXTENSIONS.iter().find_map(|extension| {
            let name = format!("app.config.{extension}");
            let source = std::fs::read_to_string(root.join(&name)).ok()?;
            super::static_config(&source, Path::new(&name))
        })
    })
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn config_plugins_router_routes_and_the_cli_configs_are_used() {
        let dir = project(&[
            (
                "app.json",
                r#"{ "expo": { "plugins": [
                    "expo-router",
                    ["expo-build-properties", { "ios": {} }],
                    "./plugins/withThing",
                    "@config-plugins/detox/plugin",
                    "./plugins/gone"
                ] } }"#,
            ),
            ("plugins/withThing.js", ""),
        ]);
        let found = setup(
            dir.path(),
            &declared(&["expo", "expo-router"]),
            &json!({ "main": "expo-router/entry" }),
        );
        assert_eq!(
            found.production,
            strings(&[
                "app.config.*",
                "metro.config.*",
                "app/**",
                "src/app/**",
                "plugins/withThing.js",
            ])
        );
        assert_eq!(
            found.production_packages,
            declared(&[
                "@config-plugins/detox",
                "expo",
                "expo-build-properties",
                "expo-router",
            ])
        );
    }

    #[test]
    fn without_a_main_the_app_component_and_a_main_file_otherwise() {
        let dir = project(&[
            (
                "app.config.js",
                r#"module.exports = { plugins: ["expo-camera"] };"#,
            ),
            ("index.js", ""),
        ]);
        let found = setup(dir.path(), &declared(&["expo"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&["app.config.*", "metro.config.*", "App.*"])
        );
        assert_eq!(
            found.production_packages,
            declared(&["expo", "expo-camera"])
        );
        let found = setup(
            dir.path(),
            &declared(&["expo"]),
            &json!({ "main": "index.js" }),
        );
        assert_eq!(
            found.production,
            strings(&["app.config.*", "metro.config.*", "index.js"])
        );
    }
}
