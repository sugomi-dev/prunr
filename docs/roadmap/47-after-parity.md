# 47. Depois da paridade: corpus, editor e adoção

## Objetivo

Os itens 40 a 46 trouxeram achados e plugins novos que nunca tinham rodado num projeto real. Este
item confere o que entrou no corpus, fecha as pontas soltas que eles deixaram (o baseline, o
editor, a extensão) e mede o prunr contra o Knip com números que alguém possa reproduzir.

## Feito

### O corpus com os achados novos

Rodando de novo os 100 projetos do [corpus](23-validation-corpus.md), comparado à 0.6.1:

| Achado | Antes da triagem | Depois |
|---|---|---|
| `optional-peer-import` | 89 | 7 |
| `unused-type` | 118 | 90 |
| `misplaced-dependency` | 145 | 127 |

- **Peers opcionais:** os 82 que sumiram eram o jeito normal de usar um peer opcional: um import
  só de tipos (mongodb, bullmq, vite), um `require` dentro de um `try` (ws) ou um que só carrega o
  pacote quando o recurso é usado (o `require` num `switch` dos drivers do TypeORM, o
  `() => import("class-transformer")` do Nest). Agora só conta o import que carrega o pacote junto
  com o arquivo. Os 7 que sobraram são reais: código de produção que importa o peer sem proteção
  (o adaptador de Express do agendash, o `@trpc/react-query` do `@trpc/next`).
- **Declarações escritas à mão:** o Sequelize publica os tipos por `lib/index.d.ts`, copiado de um
  `src/index.d.ts` que reexporta as associações. O prunr ignorava os `.d.ts`, então os tipos que
  só ele reexporta saíam sem uso. Agora o `.d.ts` que o `types` (ou a condição `types` do
  `exports`) aponta é entrada; os imports dele são só de tipos, e um que não resolve (uma pasta de
  build) não é reportado.
- **Angular:** o código compilado importa o `tslib` (o CLI compila com `importHelpers`), e o
  plugin passou a contá-lo como pacote de produção: no TanStack Query, os exemplos de Angular
  davam o `tslib` como `misplaced-dependency`.

Os tipos que antes saíam como `unused-export` e agora saem como `unused-type` foram conferidos por
amostra: são os mesmos achados de antes, com o tipo certo.

### Plugins

Para o que é carregado sem `require` nenhum, e por isso saía como arquivo ou dependência sem uso:

- migrações, seeds e modelos do Knex, do Sequelize CLI e do TypeORM (as entidades e os
  subscribers do `DataSource`, lido de `new DataSource({...})`);
- os apps do PM2 (`ecosystem.config.*`), o arquivo que o nodemon roda e os handlers do Serverless;
- Turborepo, Nx (executores, plugins, `nx:run-commands`), Lerna, GraphQL Codegen e release-it;
- Docusaurus, Gatsby e Eleventy (configurações, páginas, templates, plugins);
- Electron e electron-builder, Expo (plugins de configuração) e as configurações do Sentry no
  Next.js.

O `static_config` passou a ler `path.join`/`path.resolve`, concatenações, `__dirname` e template
literals, relativos à pasta da configuração. No corpus, só caíram achados (as dependências sem uso
do TypeORM foram de 20 para 8, as do Jest de 102 para 89), e os que apareceram são de arquivos que
os plugins passaram a alcançar. Um deles mostrou um erro antigo: um import por alias que não
resolve saía com o caminho absoluto do alias, e agora sai como o código o escreve.

### Baseline

O `prunr baseline` gravava todos os achados, ignorando as `rules`, o `ignore` e a severidade que
as `rules` dão: um tipo `off` ou um arquivo ignorado entrava no baseline. Agora ele grava o que o
check reportaria como erro.

### Editor

O `prunr lsp` oferece correções rápidas na linha de um achado: "Fix with prunr", que aplica o
plano do `prunr fix` só para aquele achado (edita o arquivo, apaga o arquivo ou edita o
`package.json`), e ignorar com `prunr-ignore-next-line` (export ou tipo) ou `prunr-ignore-file`
(arquivo). Ao passar o mouse sobre um achado de arquivo, export ou dependência, mostra o que o
`prunr why` diz. Um `prunr.json` que quebra limpa o que o servidor sabia do último check, para não
oferecer correções de achados que talvez já não existam.

A extensão do VS Code é empacotada a cada release (`prunr.vsix` anexado à release) e publicada no
Marketplace como `sugomi-dev.prunr`, pela política de trusted publishing do publisher `sugomi-dev`
(o `release.yml` troca o token OIDC do GitHub Actions por uma credencial, sem token nos secrets).
No Open VSX, que não tem trusted publishing, ela sai quando o `OVSX_PAT` está nos secrets.

### `prunr init` a partir do Knip em projetos reais

Nos quatro projetos do corpus com configuração do Knip (ESLint, Prettier, TanStack Query e
Sinon), o `prunr.json` traduzido roda e dá achados da mesma ordem que a configuração do corpus.
No ESLint, ele não rodava: o Knip tinha uma entrada de folhas de estilo
(`src/assets/scss/{styles,print}.scss`), que no prunr não casa com nenhum fonte e parava o check.
Agora uma entrada com uma extensão que o prunr não lê fica de fora da tradução e aparece em "not
translated".

### `fix --format` com os formatadores de verdade

Conferido à mão com o Biome 1.9 e o Prettier 3.3 instalados num projeto: o fix formata os
arquivos que mudou com o que estiver instalado, o Biome primeiro.

## Critérios de aceite

- [x] Cada achado novo foi conferido no corpus, e cada falso positivo virou fixture e correção.
- [x] O baseline grava o mesmo que o check reporta como erro.
- [x] O editor oferece correção e explicação na linha de um achado.
- [x] A extensão sai em cada release.
- [x] O `prunr.json` que o `init` traduz do Knip roda nos projetos do corpus que têm um.
