#!/usr/bin/env node
// Generates a CommonJS project with thousands of files for a benchmark anyone can reproduce:
// `node bench/generate.mjs <dir> [files]` (default 10000 files), then `prunr check` in <dir>.
//
// Each module requires the two before it and exports three functions, one of them unused; one
// module in ten is required by nothing, and one in fifty has a test. The output is the same for
// the same arguments, so timings compare across versions of prunr.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [dir, count = "10000"] = process.argv.slice(2);
if (!dir) {
  console.error("usage: node bench/generate.mjs <dir> [files]");
  process.exit(2);
}
const files = Number(count);
const folder = (i) => `src/group${Math.floor(i / 100)}`;
const name = (i) => `${folder(i)}/module${i}.js`;
const dead = (i) => i % 10 === 9;

const write = (path, text) => {
  mkdirSync(join(dir, path, ".."), { recursive: true });
  writeFileSync(join(dir, path), text);
};

write(
  "package.json",
  JSON.stringify(
    {
      name: "generated",
      private: true,
      main: "src/index.js",
      scripts: { test: "node --test" },
      dependencies: { "left-pad": "^1.3.0" },
    },
    null,
    2,
  ) + "\n",
);
write("prunr.json", '{ "entries": { "production": ["src/index.js"], "test": ["test/**"] } }\n');

const live = [];
for (let i = 0; i < files; i++) {
  const requires = [i - 1, i - 2]
    .filter((j) => j >= 0 && !dead(j))
    .map((j) => `const m${j} = require("../group${Math.floor(j / 100)}/module${j}");`);
  const uses = requires.length
    ? [i - 1, i - 2].filter((j) => j >= 0 && !dead(j)).map((j) => `m${j}.used${j}()`).join(" + ")
    : "0";
  write(
    name(i),
    `${requires.join("\n")}\n\nexports.used${i} = () => ${uses};\n` +
      `exports.unused${i} = () => ${i};\nexports.tested${i} = () => "${i}";\n`,
  );
  if (!dead(i)) live.push(i);
  if (i % 50 === 0) {
    write(
      `test/module${i}.test.js`,
      `const { tested${i} } = require("../${name(i)}");\nrequire("node:test")("m", () => tested${i}());\n`,
    );
  }
}
const last = live.slice(-2);
write(
  "src/index.js",
  last.map((i) => `const m${i} = require("./group${Math.floor(i / 100)}/module${i}");`).join("\n") +
    `\n\nconsole.log(${last.map((i) => `m${i}.used${i}()`).join(", ")});\n`,
);
console.log(`generated ${files} modules in ${dir}`);
