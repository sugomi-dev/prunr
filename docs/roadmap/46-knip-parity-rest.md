# 46. O resto da paridade com o Knip

## Objetivo

Os itens 40 a 45 deixaram de fora o que a comparação com o Knip também pedia: as dependências
peer opcionais, os exports usados só no próprio arquivo, opções por pacote num monorepo, o
`--format` do fix e uma extensão para o VS Code.

## Escopo

- `optional-peer-import`: código de produção importa um pacote que o `package.json` declara só
  como peer opcional. Um aviso, porque um import protegido por `try` é legítimo.
- `exports.reportUsedInFile`: reporta o export que só o próprio arquivo usa, como o Knip faz por
  padrão. O `prunr fix` não mexe nesses.
- `workspaces.<pasta>` no `prunr.json`: `entries`, `ignore` e `dependencies.ignore` de um pacote,
  relativos à pasta dele.
- `prunr fix --format`: roda o Biome ou o Prettier instalado nos arquivos que o fix mudou.
- Uma extensão em `editors/vscode` que só inicia o `prunr lsp`.

## Feito

Cada um com fixture ou teste unitário. O `--format` executa o formatador pelo Node.js, a partir do
script do `bin` do pacote instalado, o que funciona igual em Linux, macOS e Windows e deixa o
teste usar um formatador falso em JavaScript. A lógica da extensão (o comando a partir das
configurações) é testada com `node --test` num job próprio do CI; o resto é a ligação com o VS
Code. Ela ainda não está publicada no Marketplace.

## Critérios de aceite

- [x] O `prunr init` traduz o `optionalPeerDependencies` das `rules` do Knip.
- [x] Um export usado no próprio arquivo só é reportado com a opção, e o fix não o remove.
- [x] As dependências ignoradas de um pacote valem só nele.
- [x] Sem Biome nem Prettier instalados, o `fix --format` para antes de mudar qualquer coisa.
