//! `prunr lsp`: a language server over stdio, for editors. It runs the check when the editor
//! opens or saves a file and publishes each finding as a diagnostic at its file and line, under
//! the same `prunr.json` as `prunr check` (rules, ignored files and baseline included).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use lsp_server::{Connection, ErrorCode, Message, Notification, Response};
use serde_json::{Value, json};

/// Serves the editor on stdin and stdout until it exits.
pub fn run(root: &Path) -> Result<u8, String> {
    let (connection, threads) = Connection::stdio();
    serve(&connection, root)?;
    drop(connection);
    threads.join().map_err(error)?;
    Ok(0)
}

/// Serves the editor on `connection`, with `cwd` as the project when it names no folder.
pub fn serve(connection: &Connection, cwd: &Path) -> Result<(), String> {
    let capabilities =
        json!({ "textDocumentSync": { "openClose": true, "save": true, "change": 0 } });
    let params = connection.initialize(capabilities).map_err(error)?;
    let root = root_of(&params).unwrap_or_else(|| cwd.to_path_buf());
    let mut published = BTreeSet::new();
    let mut server = Server {
        connection,
        root: &root,
        published: &mut published,
    };
    server.publish();
    for message in &connection.receiver {
        match message {
            Message::Request(request) => {
                if connection.handle_shutdown(&request).map_err(error)? {
                    return Ok(());
                }
                let message = format!("prunr does not handle {}", request.method);
                let code = ErrorCode::MethodNotFound as i32;
                server.send(Response::new_err(request.id, code, message).into());
            }
            Message::Notification(notification)
                if ["textDocument/didOpen", "textDocument/didSave"]
                    .contains(&notification.method.as_str()) =>
            {
                server.publish();
            }
            _ => {}
        }
    }
    Ok(())
}

fn error(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}

struct Server<'a> {
    connection: &'a Connection,
    root: &'a Path,
    /// The files that have diagnostics in the editor, to clear once they have none.
    published: &'a mut BTreeSet<String>,
}

impl Server<'_> {
    fn send(&self, message: Message) {
        let _ = self.connection.sender.send(message);
    }

    fn notify(&self, method: &str, params: Value) {
        self.send(Notification::new(method.into(), params).into());
    }

    /// Runs the check and publishes the diagnostics of every file, an empty list for those
    /// that no longer have any. A check that cannot run is a message in the editor.
    fn publish(&mut self) {
        let analysis = match crate::cli::analysis(self.root, &Default::default()) {
            Ok(analysis) => analysis,
            Err(message) => {
                let message = format!("prunr: {message}");
                return self.notify(
                    "window/showMessage",
                    json!({ "type": 1, "message": message }),
                );
            }
        };
        let fresh = crate::baseline::diff(analysis.findings, &analysis.known).fresh;
        let rules = &analysis.config.rules;
        let mut files: std::collections::BTreeMap<String, Vec<Value>> = self
            .published
            .iter()
            .map(|file| (file.clone(), Vec::new()))
            .collect();
        for (kind, text, file, line, warning) in
            crate::report::located(&fresh, &[], &analysis.project, rules)
        {
            let line = line.map_or(0, |line| line - 1);
            let at = json!({ "line": line, "character": 0 });
            files.entry(file).or_default().push(json!({
                "range": { "start": at, "end": at },
                "severity": if warning { 2 } else { 1 },
                "code": kind,
                "source": "prunr",
                "message": text,
            }));
        }
        *self.published = files
            .iter()
            .filter(|(_, diagnostics)| !diagnostics.is_empty())
            .map(|(file, _)| file.clone())
            .collect();
        for (file, diagnostics) in files {
            let uri = uri(&self.root.join(file));
            let params = json!({ "uri": uri, "diagnostics": diagnostics });
            self.notify("textDocument/publishDiagnostics", params);
        }
    }
}

/// The folder the editor opened: its `rootUri`, else its first workspace folder.
fn root_of(params: &Value) -> Option<PathBuf> {
    let uri = params["rootUri"]
        .as_str()
        .or_else(|| params["workspaceFolders"][0]["uri"].as_str())?;
    path(uri)
}

/// The characters a path keeps as they are in a URI.
fn plain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte)
}

/// The `file://` URI of an absolute path.
fn uri(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let encoded: String = text
        .bytes()
        .map(|byte| match plain(byte) {
            true => (byte as char).to_string(),
            false => format!("%{byte:02X}"),
        })
        .collect();
    match encoded.starts_with('/') {
        true => format!("file://{encoded}"),
        false => format!("file:///{encoded}"),
    }
}

/// The path of a `file://` URI.
fn path(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file://")?.as_bytes();
    let mut bytes = Vec::new();
    let mut at = 0;
    while at < encoded.len() {
        let hex = encoded
            .get(at + 1..at + 3)
            .and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok());
        match (encoded[at], hex) {
            (b'%', Some(byte)) => {
                bytes.push(byte);
                at += 3;
            }
            (byte, _) => {
                bytes.push(byte);
                at += 1;
            }
        }
    }
    let text = String::from_utf8_lossy(&bytes);
    // `file:///C:/x` is `C:/x`: the slash before a drive letter is the URI's, not the path's.
    let drive =
        text.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) && text.get(2..3) == Some(":");
    Some(PathBuf::from(match drive {
        true => &text[1..],
        false => &text[..],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lsp_server::{Notification, Request, RequestId};
    use serde_json::{Value, json};

    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    /// A server on `cwd`, initialized by a client with `params`.
    fn start(
        cwd: &Path,
        params: Value,
    ) -> (Connection, std::thread::JoinHandle<Result<(), String>>) {
        let (server, client) = Connection::memory();
        let cwd = cwd.to_path_buf();
        let handle = std::thread::spawn(move || serve(&server, &cwd));
        let request = Request::new(RequestId::from(1), "initialize".into(), params);
        client.sender.send(request.into()).unwrap();
        let response = next(&client);
        assert_eq!(response["id"], 1, "the server answers initialize first");
        let sync = &response["result"]["capabilities"]["textDocumentSync"];
        assert_eq!(
            sync,
            &json!({ "openClose": true, "save": true, "change": 0 })
        );
        notify(&client, "initialized", json!({}));
        (client, handle)
    }

    /// The next message the server sends, as JSON.
    fn next(client: &Connection) -> Value {
        let message = client
            .receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        serde_json::to_value(message).unwrap()
    }

    fn notify(client: &Connection, method: &str, params: Value) {
        let notification = Notification::new(method.into(), params);
        client.sender.send(notification.into()).unwrap();
    }

    /// The next `count` diagnostics notifications, as (file name, diagnostics).
    fn published(client: &Connection, root: &Path, count: usize) -> Vec<(String, Value)> {
        (0..count)
            .map(|_| {
                let notification = next(client);
                assert_eq!(notification["method"], "textDocument/publishDiagnostics");
                let file = path(notification["params"]["uri"].as_str().unwrap()).unwrap();
                let name = file
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                (name, notification["params"]["diagnostics"].clone())
            })
            .collect()
    }

    fn stop(client: Connection, handle: std::thread::JoinHandle<Result<(), String>>) {
        let shutdown = Request::new(RequestId::from(9), "shutdown".into(), json!(null));
        client.sender.send(shutdown.into()).unwrap();
        assert_eq!(next(&client)["id"], 9, "the server answers shutdown");
        notify(&client, "exit", json!(null));
        assert_eq!(handle.join().unwrap(), Ok(()));
    }

    #[test]
    fn findings_are_diagnostics_published_again_on_save_and_cleared_once_fixed() {
        let dir = project(&[
            (
                "package.json",
                "{\n  \"dependencies\": {\n    \"left-pad\": \"1\"\n  }\n}\n",
            ),
            (
                "prunr.json",
                r#"{ "entries": { "production": ["index.js"] }, "rules": { "unused-dependency": "warn" } }"#,
            ),
            ("index.js", "console.log(require(\"./a\").used);\n"),
            ("a.js", "exports.used = 1;\n\nexports.unused = 2;\n"),
        ]);
        let root = crate::resolve::canonical(dir.path());
        let (client, handle) = start(Path::new("/"), json!({ "rootUri": uri(&root) }));
        assert_eq!(
            published(&client, &root, 2),
            [
                (
                    "a.js".into(),
                    json!([{
                        "range": { "start": { "line": 2, "character": 0 }, "end": { "line": 2, "character": 0 } },
                        "severity": 1,
                        "code": "unused-export",
                        "source": "prunr",
                        "message": "a.js: unused"
                    }])
                ),
                (
                    "package.json".into(),
                    json!([{
                        "range": { "start": { "line": 2, "character": 0 }, "end": { "line": 2, "character": 0 } },
                        "severity": 2,
                        "code": "unused-dependency",
                        "source": "prunr",
                        "message": "left-pad"
                    }])
                ),
            ]
        );
        std::fs::write(root.join("a.js"), "exports.used = 1;\n").unwrap();
        std::fs::write(root.join("package.json"), "{}\n").unwrap();
        notify(&client, "textDocument/didChange", json!({}));
        notify(
            &client,
            "textDocument/didSave",
            json!({ "textDocument": { "uri": uri(&root.join("a.js")) } }),
        );
        assert_eq!(
            published(&client, &root, 2),
            [
                ("a.js".into(), json!([])),
                ("package.json".into(), json!([]))
            ]
        );
        notify(&client, "textDocument/didOpen", json!({}));
        stop(client, handle);
    }

    #[test]
    fn a_file_finding_is_on_its_first_line_and_a_config_error_is_a_message() {
        let dir = project(&[
            ("package.json", "{}"),
            (
                "prunr.json",
                r#"{ "entries": { "production": ["index.js"] } }"#,
            ),
            ("index.js", ""),
            ("dead.js", ""),
        ]);
        let root = crate::resolve::canonical(dir.path());
        let (client, handle) = start(&root, json!({}));
        let diagnostics = published(&client, &root, 1);
        assert_eq!(diagnostics[0].0, "dead.js");
        assert_eq!(diagnostics[0].1[0]["range"]["start"]["line"], 0);
        std::fs::write(root.join("prunr.json"), "{").unwrap();
        notify(&client, "textDocument/didSave", json!({}));
        let message = next(&client);
        assert_eq!(message["method"], "window/showMessage");
        assert_eq!(message["params"]["type"], 1);
        assert!(
            message["params"]["message"]
                .as_str()
                .unwrap()
                .starts_with("prunr: invalid prunr.json"),
            "{message:?}"
        );
        let request = Request::new(RequestId::from(2), "textDocument/hover".into(), json!({}));
        client.sender.send(request.into()).unwrap();
        let response = next(&client);
        assert_eq!(response["id"], 2);
        assert_eq!(response["error"]["code"], ErrorCode::MethodNotFound as i32);
        stop(client, handle);
    }

    #[test]
    fn the_project_is_the_root_uri_else_the_first_workspace_folder_else_the_cwd() {
        let dir = project(&[
            ("package.json", "{}"),
            ("prunr.json", r#"{ "entries": { "production": [] } }"#),
            ("a b.js", ""),
        ]);
        let root = crate::resolve::canonical(dir.path());
        let folders =
            json!({ "rootUri": null, "workspaceFolders": [{ "uri": uri(&root), "name": "x" }] });
        let (client, handle) = start(Path::new("/"), folders);
        assert_eq!(published(&client, &root, 1)[0].0, "a b.js");
        stop(client, handle);
    }

    #[test]
    fn a_client_that_does_not_initialize_is_an_error_and_one_that_goes_away_ends_it() {
        let (server, client) = Connection::memory();
        drop(client);
        assert!(serve(&server, Path::new("/")).is_err());
        let dir = project(&[
            ("package.json", "{}"),
            ("prunr.json", r#"{ "entries": { "production": [] } }"#),
        ]);
        let (client, handle) = start(dir.path(), json!({}));
        drop(client);
        assert_eq!(handle.join().unwrap(), Ok(()));
    }

    #[test]
    fn paths_and_uris_round_trip_with_percent_encoding() {
        let path = Path::new("/home/a b/é%.js");
        assert_eq!(uri(path), "file:///home/a%20b/%C3%A9%25.js");
        assert_eq!(super::path(&uri(path)).unwrap(), path);
        assert_eq!(super::path("https://x/y"), None);
        assert_eq!(uri(Path::new("C:/a b")), "file:///C%3A/a%20b");
        assert_eq!(super::path("file:///a%zz"), Some(PathBuf::from("/a%zz")));
    }

    #[test]
    fn a_windows_uri_is_a_path_on_its_drive() {
        let windows = Path::new("C:/a b/c.js");
        assert_eq!(super::path(&uri(windows)).unwrap(), windows);
        assert_eq!(
            super::path("file:///c%3A/x.js"),
            Some(PathBuf::from("c:/x.js"))
        );
    }
}
