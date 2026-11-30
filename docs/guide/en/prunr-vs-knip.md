# prunr and Knip in numbers

Both ran on the same 100 open source projects of the [validation corpus](../../../corpus/README.md)
(Express, webpack, Mocha, Nest, TanStack Query, ESLint...), each pinned to a commit, with their
dependencies installed, one project at a time, on a 32-core Linux machine. To reproduce:

```sh
cargo build --release && node corpus/run.mjs --install --knip --jobs 1
```

## Time

| | prunr | Knip |
|---|---|---|
| The 85 projects both ran on, added up | 2.6 s | 158 s |
| Median per project | 0.014 s | 1.61 s |
| webpack (27 thousand source files) | 0.64 s | 6.96 s |
| date-fns | 0.10 s | 4.74 s |
| Express | 0.01 s | 1.57 s |

Knip's time includes starting Node. The table with every project is in the
[benchmark](../../benchmark.md) (in Portuguese).

## Where it runs

prunr ran on all 100 projects. Knip runs the tools' configs to read them, and on 7 it stopped on
an error loading one of them (ESLint, Vite, tRPC, TanStack Query, Excalidraw, browserify,
markdown-it); on 8 more it did not run because installing the dependencies failed. prunr reads
configs without running them and does not need `node_modules` to run.

## Findings

Adding up the 85 projects both ran on:

| | Both | Only prunr | Only Knip |
|---|---|---|---|
| Unused files | 20,951 | 838 | 26,039 |
| Unused exports | 175 | 92 | 6,001 |
| Unused dependencies | 492 | 112 | 474 |

The differences were checked one by one ([benchmark](../../benchmark.md#o-que-só-o-knip-aponta)):

- **What only Knip reports** is mostly a design decision or a use it does not see: files in test
  fixture folders (about 20 thousand), files that a test runner it does not know runs (over 5
  thousand), exports used in their own file, the interface of a published entry, and modules used
  as a whole (passed along, read by a computed key).
- **What only prunr reports** includes what Knip does not follow: CommonJS `const X = require(...)`
  followed by `X.name`, `module.exports = { a, b }` with unused keys, and the packages of a
  monorepo whose workspaces it does not read.

Every false positive this check found in prunr became a fixture and a fix.

## What prunr has that Knip does not

- `prunr why`: the chain of imports from an entry, who uses an export, why a package is used.
- `--since <ref>`, a baseline and `--workspace <folder>` to adopt it on existing code.
- `prunr fix --test-only`, which deletes what only tests use and lists the test imports it breaks.
- `misplaced-dependency` (in `dependencies`, but only tests use it) and `circular-import`.

## What Knip has that prunr does not

- More plugins (prunr has about 65), and JavaScript configs that it runs: a config built by a
  function, which prunr cannot read without running it, Knip can.
- The `--strict` mode and reporting exports inside namespaces.

See also [Migrating from Knip](migrating-from-knip.md).
