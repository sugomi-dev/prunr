# prunr for VS Code

Shows what [prunr](https://github.com/sugomi-dev/prunr) finds (unused files, exports, types and
dependencies, undeclared dependencies, circular imports) as diagnostics in the editor.

The extension only starts `prunr lsp`: the analysis, the `prunr.json` (rules, ignored files,
baseline) and the findings are the same as `prunr check`. It turns on in a workspace with a
`prunr.json`, and runs the check when a file is opened or saved.

## Requirements

prunr installed in the project (`npm i -D @prunr/prunr`), or the `prunr.path` setting pointing to
a binary.

## Settings

| Setting | Default | What it is |
|---|---|---|
| `prunr.path` | `""` | The prunr binary. Empty runs the project's prunr with `npx`. |

## Development

```sh
npm install
npm test          # the server command, with node --test
npx vsce package  # builds prunr-<version>.vsix
```
