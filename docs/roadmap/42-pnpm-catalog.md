# 42. Catálogos do pnpm

## Objetivo

O pnpm declara versões uma vez, no `catalog:` (e em catálogos nomeados sob `catalogs:`) do
`pnpm-workspace.yaml`, e cada `package.json` as pega com `"catalog:"`. Uma entrada que nenhum
pacote pega é sobra, como uma dependência sem uso, e o Knip a reporta (`catalog`).

## Escopo

- Um achado `unused-catalog-entry` para cada entrada que nenhum `package.json` do repositório
  pega com `"catalog:"`, `"catalog:default"` ou `"catalog:<nome>"`, em qualquer campo de
  dependências.
- A posição é a linha da entrada no `pnpm-workspace.yaml`.

## Feito

O prunr lê os catálogos no estilo em bloco que o pnpm escreve, com a linha de cada entrada, e os
compara com o que os `package.json` dos pacotes pegam. O achado sai como `lodash`, ou
`react (catalog legacy)` num catálogo nomeado. O `prunr fix` não o toca, e o `--production` o
deixa de fora: produção não lê catálogos.

## Critérios de aceite

- [x] Uma fixture com uma entrada sem uso no catálogo padrão e outra num catálogo nomeado.
