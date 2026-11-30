# 43. `rules`, `ignore`, `--include` e `--exclude`

## Objetivo

Para adotar o prunr aos poucos, ou num projeto com código gerado, era preciso o baseline ou um
comentário em cada arquivo. O Knip tem `rules` (a severidade de cada tipo de problema), `ignore`
e `--include`/`--exclude`; sem equivalente, o `prunr init` deixava essas chaves de fora.

## Escopo

- `rules` no `prunr.json`: cada tipo de achado como `error`, `warn` ou `off`.
- `ignore` no `prunr.json`: caminhos e globs cujos achados não são reportados, sem tirar os
  arquivos do grafo.
- `--include <tipos>` e `--exclude <tipos>` no `check` e no `fix`.
- O `prunr init` traduz o `ignore` e as `rules` do Knip.

## Feito

- `rules`: `warn` reporta sem falhar, `error` falha (e transforma `unresolved-require` e
  `unparsed-file` em erro), `off` esconde. Um tipo desconhecido é erro de configuração. Os
  formatos (humano, GitHub, SARIF, Code Climate, Markdown) seguem a severidade.
- `ignore`: um achado só sobre arquivos ignorados some; um achado de dependência nunca é
  ignorado, e um ciclo só quando todos os arquivos dele estão no `ignore`.
- `--include` e `--exclude`: listas separadas por vírgulas, que podem se repetir; um tipo
  desconhecido sai como `error: unknown kind of finding` com código `2`.
- As entradas do baseline passam pelo mesmo filtro, para não virarem `stale-baseline`.
- O `prunr init` traduz o `ignore` (com a pasta do pacote na frente dentro de `workspaces`) e as
  `rules` da raiz, com cada tipo de problema do Knip trocado pelo achado equivalente. O que não
  tem equivalente sai listado como `rules.<nome>`.

## Critérios de aceite

- [x] Uma fixture com `rules` e `ignore`, e testes de `--include` e `--exclude` no `check` e no
  `fix`.
- [x] O `prunr init` traduz o `ignore` e as `rules` de um `knip.jsonc`.
