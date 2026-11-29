# 40. Bundlers, linters, documentação, release, hooks e Angular

## Objetivo

Comparado ao Knip, faltavam ferramentas comuns cujos pacotes só a configuração cita: bundlers
novos (Rspack, Rsbuild), o Wrangler, linters e cobertura (Biome, oxlint, Stryker, c8), o TypeDoc,
ferramentas de release (changesets, semantic-release) e o lefthook. Sem elas, os pacotes viram
`unused-dependency` e as entradas que elas declaram viram `unused-file`. O Angular, deixado para
depois na triagem do corpus (item 23), declara as entradas no `angular.json`.

## Escopo

- Um `Tool` em `src/plugins/tools.rs` para cada ferramenta, sem executar a configuração.
- Um plugin de Angular que lê o `angular.json` como JSON.

## Feito

- Rspack (`@rspack/cli`, `rspack.config.*`): `entry` e loaders, como o webpack.
- Rsbuild (`@rsbuild/core`, `rsbuild.config.*`): os valores de `entry` são entradas de produção.
- Wrangler (`wrangler.json`, `wrangler.jsonc`, `wrangler.toml`): o `main` é entrada de produção
  (no TOML, o do topo do arquivo).
- Biome (`biome.json`, `biome.jsonc`): os `extends` nomeiam pacotes.
- oxlint (`.oxlintrc.json`, `oxlint.config.ts`): o pacote conta como usado.
- Stryker (`stryker.config.*`, `stryker.conf.*`, `.stryker.conf.*`): os `plugins`.
- c8 (`.c8rc`, `.c8rc.json`, a chave `c8`).
- TypeDoc (`typedoc.json`, `typedoc.jsonc`, `typedoc.config.*`, a chave `typedocOptions`): o
  `plugin` nomeia pacotes e os `entryPoints` são entradas de produção.
- changesets (`.changeset/config.json`): o `changelog` nomeia um pacote.
- semantic-release (`.releaserc*`, `release.config.*`, a chave `release`): `plugins` e `extends`.
- lefthook (`lefthook.yml`, `.yaml` e as versões com ponto): cada `run:`, em qualquer nível, é
  lido como um script. Para isso o `Tool` ganhou as `line_keys`.

O plugin de Angular (`@angular/core`) lê cada target de cada projeto (`architect` ou `targets`):
o pacote do `builder` é usado; os arquivos-fonte de `main`, `browser`, `server` e `scripts` são
entradas de produção (no target `test`, código de teste); os polyfills que são pacotes são uso de
produção (de teste no target `test`) e os que são arquivos, entradas; o `karmaConfig` é um
arquivo de teste e o `karma` é usado. Os `**/*.spec.ts` são testes, `@angular/cli` e
`@angular/compiler-cli` são usados quando há `angular.json`, e `@angular/compiler` e `rxjs` são
pacotes de produção.

## Critérios de aceite

- [x] Uma fixture com as configurações de Biome, oxlint, Stryker, c8, TypeDoc, changesets,
  semantic-release, Rspack, Rsbuild, Wrangler e lefthook reporta só o arquivo e a dependência
  que estão de fato sem uso.
- [x] Uma fixture de workspace Angular com entradas, polyfills, builders e Karma.
