const test = require("node:test");
const assert = require("node:assert");
const { serverCommand } = require("./server");

test("without a path, the server is the project's prunr through npx", () => {
  assert.deepStrictEqual(serverCommand({}, "linux"), {
    command: "npx",
    args: ["prunr", "lsp"],
    options: { shell: false },
  });
  assert.deepStrictEqual(serverCommand({ path: "  " }, "win32"), {
    command: "npx",
    args: ["prunr", "lsp"],
    options: { shell: true },
  });
});

test("a path runs that binary", () => {
  assert.deepStrictEqual(serverCommand({ path: "/opt/prunr" }, "win32"), {
    command: "/opt/prunr",
    args: ["lsp"],
    options: { shell: false },
  });
});
