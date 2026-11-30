//! Gatsby: its API files (`gatsby-config`, `gatsby-node`, `gatsby-browser`, `gatsby-ssr`), the
//! pages, the templates, the functions (`src/api/**`) and `src/html.*` are production entries. The
//! `plugins` of `gatsby-config` name packages (`"gatsby-plugin-image"`, or `{ resolve: ... }`),
//! or a local plugin in `plugins/<name>/`, whose API files are entries too.

use super::{Context, Contribution, Plugin};

pub struct Gatsby;

impl Plugin for Gatsby {
    fn name(&self) -> &'static str {
        "gatsby"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn api_files_pages_templates_and_the_plugins_of_the_config() {
        let dir = project(&[
            (
                "gatsby-config.ts",
                r#"import type { GatsbyConfig } from "gatsby";
                   const config: GatsbyConfig = { plugins: [
                       "gatsby-plugin-image",
                       { resolve: "gatsby-source-filesystem", options: { path: "./content" } },
                       "local-plugin",
                       { options: {} }
                   ] };
                   export default config;"#,
            ),
            ("plugins/local-plugin/gatsby-node.js", ""),
        ]);
        let found = setup(dir.path(), &declared(&["gatsby"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&[
                "gatsby-config.*",
                "gatsby-node.*",
                "gatsby-browser.*",
                "gatsby-ssr.*",
                "src/pages/**",
                "src/templates/**",
                "src/api/**",
                "src/html.*",
                "plugins/local-plugin/gatsby-*",
            ])
        );
        assert_eq!(
            found.production_packages,
            declared(&[
                "gatsby-plugin-image",
                "gatsby-source-filesystem",
                "react-dom"
            ])
        );
    }
}
