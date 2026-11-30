//! Docusaurus: the config (`docusaurus.config.*`), the sidebars, the pages (`src/pages/**`) and
//! the swizzled theme components (`src/theme/**`) are production entries. The `presets`,
//! `plugins` and `themes` of the config name packages by a short name (`classic` is
//! `@docusaurus/preset-classic`, `sass` is `docusaurus-plugin-sass`), and a local plugin
//! (`./src/plugins/x`) is an entry too. `@site/...` starts at the root; `@theme/...`,
//! `@generated/...` and the client API (`@docusaurus/Link`, `@docusaurus/useBaseUrl`...) are
//! modules Docusaurus provides.

use super::{Context, Contribution, Plugin};

pub struct Docusaurus;

impl Plugin for Docusaurus {
    fn name(&self) -> &'static str {
        "@docusaurus/core"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn pages_theme_config_and_the_presets_plugins_and_themes_it_names() {
        let dir = project(&[
            (
                "docusaurus.config.ts",
                r#"import type { Config } from "@docusaurus/types";
                   const config: Config = {
                       presets: [["classic", { docs: { sidebarPath: "./sidebars.ts" } }]],
                       plugins: ["sass", "@acme/search", "@acme", "@docusaurus/plugin-ideal-image", "./src/plugins/analytics", "./gone"],
                       themes: ["mermaid", ["@acme/theme-x", {}]]
                   };
                   export default config;"#,
            ),
            ("src/plugins/analytics/index.js", ""),
        ]);
        let packages = declared(&["@docusaurus/core", "@acme/docusaurus-plugin-search"]);
        let found = setup(dir.path(), &packages, &json!({}));
        assert_eq!(
            found.production,
            strings(&[
                "docusaurus.config.*",
                "sidebars.*",
                "src/pages/**",
                "src/theme/**",
                "src/plugins/analytics/index.js",
            ])
        );
        assert_eq!(
            found.production_packages,
            declared(&[
                "@acme/docusaurus-plugin",
                "@acme/docusaurus-plugin-search",
                "@acme/theme-x",
                "@docusaurus/plugin-ideal-image",
                "@docusaurus/plugin-sass",
                "@docusaurus/preset-classic",
                "@docusaurus/theme-mermaid",
                "@mdx-js/react",
                "react-dom",
            ])
        );
        assert_eq!(
            found.packages,
            declared(&["@docusaurus/module-type-aliases"])
        );
    }

    #[test]
    fn the_names_docusaurus_provides_are_resolved_or_virtual() {
        let dir = project(&[]);
        let found = setup(dir.path(), &declared(&["@docusaurus/core"]), &json!({}));
        let resolve = |name: &str| found.aliases.iter().find_map(|alias| alias.apply(name));
        assert_eq!(resolve("@site/src/x").as_deref(), Some("./src/x"));
        assert_eq!(
            resolve("@theme/Layout").as_deref(),
            Some("virtual:docusaurus")
        );
        assert_eq!(
            resolve("@theme-original/Footer").as_deref(),
            Some("virtual:docusaurus")
        );
        assert_eq!(
            resolve("@generated/site").as_deref(),
            Some("virtual:docusaurus")
        );
        assert_eq!(
            resolve("@docusaurus/Link").as_deref(),
            Some("@docusaurus/core")
        );
        assert_eq!(
            resolve("@docusaurus/useBaseUrl").as_deref(),
            Some("@docusaurus/core")
        );
        assert_eq!(
            resolve("@docusaurus/router").as_deref(),
            Some("@docusaurus/core")
        );
        assert_eq!(resolve("@docusaurus/theme-common"), None);
        assert!(found.production_packages.contains("react-dom"));
    }
}
