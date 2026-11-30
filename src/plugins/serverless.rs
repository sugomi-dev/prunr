//! Serverless Framework: the `handler` of each function (`src/handler.hello`: the file
//! `src/handler`, export `hello`) is a production entry the platform calls, and the `plugins`
//! name packages the CLI loads. The configuration is `serverless.yml` (or `.yaml`, `.json`, or a
//! `serverless.ts`/`.js` read statically).

use super::{Context, Contribution, Plugin};

pub struct Serverless;

impl Plugin for Serverless {
    fn name(&self) -> &'static str {
        "serverless"
    }

    fn contribute(&self, _context: &Context, _contribution: &mut Contribution) {}
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use serde_json::json;

    #[test]
    fn each_function_handler_is_an_entry_and_the_plugins_are_used() {
        let dir = project(&[
            (
                "serverless.yml",
                "service: api\nplugins:\n  - serverless-offline\n  - ./local-plugin\n\
                 functions:\n  hello:\n    handler: functions/hello.handler # greets\n  \
                 bye:\n    handler: 'functions/bye.main'\n  gone:\n    handler: functions/gone.main\n  \
                 custom:\n    handler: ${self:custom.handler}\n",
            ),
            ("functions/hello.js", ""),
            ("functions/bye.ts", ""),
            ("local-plugin.js", ""),
        ]);
        let found = setup(dir.path(), &declared(&["serverless"]), &json!({}));
        assert_eq!(
            found.production,
            strings(&["functions/hello.js", "functions/bye.ts"])
        );
        assert_eq!(
            found.packages,
            declared(&["serverless", "serverless-offline"])
        );
        assert_eq!(found.files, strings(&["./local-plugin"]));
    }

    #[test]
    fn a_serverless_ts_is_read_statically_and_without_a_config_nothing() {
        let dir = project(&[
            (
                "serverless.ts",
                r#"const config = {
                    plugins: ["serverless-esbuild"],
                    functions: { a: { handler: "src/a.main" }, b: {} }
                };
                module.exports = config;"#,
            ),
            ("src/a.ts", ""),
        ]);
        let found = setup(dir.path(), &declared(&["serverless"]), &json!({}));
        assert_eq!(found.production, strings(&["src/a.ts"]));
        assert_eq!(
            found.packages,
            declared(&["serverless", "serverless-esbuild"])
        );
        assert_eq!(found.files, strings(&["./serverless.ts"]));
        let dir = project(&[]);
        let found = setup(dir.path(), &declared(&["serverless"]), &json!({}));
        assert_eq!(found, Default::default());
    }
}
