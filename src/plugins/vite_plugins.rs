//! Vite plugins whose options in `vite.config.*` name the app's files: the pages
//! (`vite-plugin-pages`) and layouts (`vite-plugin-vue-layouts-next`) folders, the service worker
//! `vite-plugin-pwa` builds, and the inputs of `laravel-vite-plugin`. Their virtual modules
//! (`~pages`, `~icons/...`) are not files, and the icon sets `unplugin-icons` loads by name are
//! used.

use std::path::Path;

use serde_json::Value;

use super::{Context, Contribution, Plugin, vite};

/// The folders a plugin option names: a folder, a list of them, or of `{ dir }` objects.
fn dirs(option: &Value) -> Vec<String> {
    let items = match option {
        Value::Array(items) => items.iter().collect(),
        option => vec![option],
    };
    items
        .into_iter()
        .filter_map(|item| item.as_str().or_else(|| item["dir"].as_str()))
        .map(|dir| super::normalize(Path::new(dir)))
        .collect()
}

/// The folders the last call of a plugin that names some under `key` gives, else `default`.
fn plugin_dirs(options: &[Value], key: &str, default: &str) -> Vec<String> {
    options
        .iter()
        .map(|options| dirs(&options[key]))
        .rfind(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| vec![default.to_string()])
}

/// `vite-plugin-pages`: each file of its pages folders is a route.
pub struct Pages;

impl Plugin for Pages {
    fn name(&self) -> &'static str {
        "vite-plugin-pages"
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        let options = vite::plugin_options(context.root, |source, _| source == self.name());
        for dir in plugin_dirs(&options, "dirs", "src/pages") {
            contribution
                .production
                .push(format!("{dir}/**/*.{{vue,jsx,tsx,md,mdx}}"));
        }
        for name in ["~pages", "~react-pages", "~solid-pages"] {
            contribution.alias(name, "virtual:pages");
        }
    }
}

/// The packages of the plugin that turns a folder of Vue layouts into routes.
const LAYOUTS: &[&str] = &[
    "vite-plugin-vue-layouts-next",
    "vite-plugin-vue-layouts",
    "vite-plugin-vue-meta-layouts",
];

/// `vite-plugin-vue-layouts-next` (and the packages it continues): each Vue file of its layouts
/// folders is a layout.
pub struct Layouts;

impl Plugin for Layouts {
    fn name(&self) -> &'static str {
        LAYOUTS[0]
    }

    fn enabled(&self, context: &Context) -> bool {
        LAYOUTS.iter().any(|name| context.declared.contains(*name))
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        let options = vite::plugin_options(context.root, |source, _| LAYOUTS.contains(&source));
        for dir in plugin_dirs(&options, "layoutsDirs", "src/layouts") {
            contribution.production.push(format!("{dir}/**/*.vue"));
        }
    }
}

/// `vite-plugin-pwa` (and `@vite-pwa/nuxt`): with the `injectManifest` strategy, the service
/// worker in `srcDir` (`public`) named `filename` (`sw.js`) is an entry.
pub struct Pwa;

impl Plugin for Pwa {
    fn name(&self) -> &'static str {
        "vite-plugin-pwa"
    }

    fn enabled(&self, context: &Context) -> bool {
        context.declared.contains(self.name()) || context.declared.contains("@vite-pwa/nuxt")
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        let mut options = vite::plugin_options(context.root, |source, _| source == self.name());
        let nuxt = super::CONFIG_EXTENSIONS.iter().find_map(|extension| {
            let name = format!("nuxt.config.{extension}");
            let source = std::fs::read_to_string(context.root.join(&name)).ok()?;
            super::static_config(&source, Path::new(&name))
        });
        options.extend(nuxt.map(|config| config["pwa"].clone()));
        for options in options
            .iter()
            .filter(|options| options["strategies"] == "injectManifest")
        {
            let dir = options["srcDir"].as_str().unwrap_or("public");
            let file = options["filename"].as_str().unwrap_or("sw.js");
            let path = super::normalize(&Path::new(dir).join(file));
            contribution.production.push(globset::escape(&path));
        }
    }
}

/// `laravel-vite-plugin`: its `input` (or the paths it is called with) and its `ssr` entry are
/// the app's entries.
pub struct Laravel;

impl Plugin for Laravel {
    fn name(&self) -> &'static str {
        "laravel-vite-plugin"
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        let options = vite::plugin_options(context.root, |source, _| source == self.name());
        for options in &options {
            let inputs = [options, &options["input"], &options["ssr"]];
            for input in inputs.into_iter().flat_map(super::names) {
                let path = super::normalize(Path::new(input));
                contribution.production.push(globset::escape(&path));
            }
        }
    }
}

/// `unplugin-icons`: `~icons/<set>/<icon>` are components it builds from the icon sets it loads
/// by name (`@iconify-json/<set>`, `@iconify/json`).
pub struct Icons;

impl Plugin for Icons {
    fn name(&self) -> &'static str {
        "unplugin-icons"
    }

    fn contribute(&self, context: &Context, contribution: &mut Contribution) {
        contribution.alias("~icons", "virtual:icons");
        let sets = context
            .declared
            .iter()
            .filter(|name| name.starts_with("@iconify-json/") || *name == "@iconify/json");
        contribution.packages.extend(sets.cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn pages_and_layouts_are_the_folders_the_plugins_name_or_their_defaults() {
        let dir = project(&[(
            "vite.config.ts",
            r#"import Pages from "vite-plugin-pages";
               import { default as Layouts } from "vite-plugin-vue-layouts";
               import other from "other";
               export default {
                 plugins: [
                   Pages({ dirs: ["./src/views", { dir: "src/admin/" }, 1] }),
                   Pages({ dirs: 1 }),
                   Layouts({ layoutsDirs: "app/layouts" }),
                   other({ dirs: "no" }),
                 ],
               };"#,
        )]);
        let packages = declared(&["vite-plugin-pages", "vite-plugin-vue-layouts"]);
        let found = setup(dir.path(), &packages, &json!({}));
        assert_eq!(
            found.production,
            strings(&[
                "src/views/**/*.{vue,jsx,tsx,md,mdx}",
                "src/admin/**/*.{vue,jsx,tsx,md,mdx}",
                "app/layouts/**/*.vue",
            ])
        );
        let resolve = |name: &str| found.aliases.iter().find_map(|alias| alias.apply(name));
        assert_eq!(resolve("~react-pages").as_deref(), Some("virtual:pages"));
        let dir = project(&[]);
        let packages = declared(&["vite-plugin-pages", "vite-plugin-vue-meta-layouts"]);
        let found = setup(dir.path(), &packages, &json!({}));
        assert_eq!(
            found.production,
            strings(&[
                "src/pages/**/*.{vue,jsx,tsx,md,mdx}",
                "src/layouts/**/*.vue"
            ])
        );
    }

    #[test]
    fn the_injected_service_worker_is_an_entry_in_vite_or_nuxt() {
        let dir = project(&[
            (
                "vite.config.js",
                r#"import { VitePWA } from "vite-plugin-pwa";
                   export default { plugins: [VitePWA({ strategies: "injectManifest" }), VitePWA(), VitePWA({ strategies: "generateSW" })] };"#,
            ),
            (
                "nuxt.config.ts",
                r#"export default defineNuxtConfig({ pwa: { strategies: "injectManifest", srcDir: "./service-worker/", filename: "sw.ts" } });"#,
            ),
        ]);
        let found = setup(dir.path(), &declared(&["@vite-pwa/nuxt"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&["public/sw.js", "service-worker/sw.ts"])
        );
        let dir = project(&[("nuxt.config.ts", "export default 1;")]);
        let found = setup(dir.path(), &declared(&["vite-plugin-pwa"]), &json!({}));
        assert!(found.production.is_empty());
    }

    #[test]
    fn laravel_inputs_are_a_path_a_list_or_options() {
        let dir = project(&[(
            "vite.config.mjs",
            r#"import laravel from "laravel-vite-plugin";
               laravel("resources/js/[app].js");
               laravel(["./resources/css/app.css"]);
               laravel({ input: "resources/js/admin.js", ssr: ["resources/js/ssr.js"] });
               laravel();"#,
        )]);
        let found = setup(dir.path(), &declared(&["laravel-vite-plugin"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&[
                "resources/js/[[]app[]].js",
                "resources/css/app.css",
                "resources/js/admin.js",
                "resources/js/ssr.js",
            ])
        );
    }

    #[test]
    fn icon_sets_are_used_and_icons_are_virtual() {
        let dir = project(&[]);
        let packages = declared(&["unplugin-icons", "@iconify-json/mdi", "@iconify/json", "x"]);
        let found = setup(dir.path(), &packages, &json!({}));
        assert_eq!(
            found.packages,
            declared(&["@iconify-json/mdi", "@iconify/json"])
        );
        assert_eq!(
            found.aliases[0].apply("~icons/mdi/home").as_deref(),
            Some("virtual:icons/mdi/home")
        );
    }
}
