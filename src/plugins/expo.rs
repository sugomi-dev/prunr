//! Expo: the app config (`app.json`, or an `app.config.*` read statically) names config plugins,
//! packages Expo runs while building the native projects (`expo-build-properties`), or local
//! files, which are entries. `app.config.*` and `metro.config.*` are loaded by the CLI. The entry
//! is the `main` of `package.json`, or, without one, the `App` component Expo's own entry loads.
//! With Expo Router (`main: "expo-router/entry"`, or the package declared), the routes in `app/`
//! are entries.

use super::{Context, Contribution, Plugin};

pub struct Expo;

impl Plugin for Expo {
    fn name(&self) -> &'static str {
        "expo"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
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
