# Frameworks

Cada framework é ligado sozinho quando o pacote dele está declarado no `package.json`. O prunr lê
as configurações sem executá-las.

## Jest e Vitest

Quando `jest` ou `vitest` está declarado, o prunr lê a configuração do runner (`jest.config.*`, a
chave `jest` do `package.json`, `vitest.config.*` ou `vite.config.*`):

- **Arquivos de teste:** os de `testMatch` (Jest) ou `test.include` (Vitest), ou os padrões de
  cada runner quando a opção não existe, mais as pastas `__mocks__` do Jest. Eles se somam a
  `entries.test`.
- **Configurações passadas por script:** `jest --config jest.e2e.config.js` (ou `-c`, também
  com `node node_modules/jest/bin/jest.js`) é lida como as outras.
- **Arquivos carregados:** a própria configuração e os arquivos de `setupFiles`,
  `setupFilesAfterEnv`, `globalSetup` e `globalTeardown` (Jest) ou `test.setupFiles` e
  `test.globalSetup` (Vitest) são código de teste.
- **Pacotes citados como texto** (`preset`, `testEnvironment`, `transform`, `reporters`,
  `snapshotSerializers`, `watchPlugins`; no Vitest, `test.environment`, `test.reporters` e
  `test.coverage.provider`) contam como uso de teste: não são `unused-dependency` e, se estiverem
  em `dependencies`, são `misplaced-dependency`.

- **Nomes que o Jest resolve sozinho:** o `moduleNameMapper` (`"^@/(.*)$": "<rootDir>/src/$1"`,
  `"\\.css$": "identity-obj-proxy"`) e os arquivos das pastas `__mocks__`, cujo nome vira o do
  módulo (`require("createRuntime")` chega em `__mocks__/createRuntime.js`; o mock de um pacote
  declarado continua sendo do pacote).

Só valores literais são lidos. Uma configuração montada em tempo de execução (uma função, uma
variável importada) cai nos padrões do runner; cubra o resto com `entries.test`. `testRegex`
não é lido.

### Configs montadas por função

O prunr lê as configurações sem executá-las. Uma config montada em tempo de execução (uma função
que devolve os projetos do Vitest, um `defineConfig(() => ...)`) não pode ser lida, mas os
arquivos que ela carrega continuam escritos nela como texto: cada caminho relativo
(`"./packages/kit/setup.ts"`) numa config que um plugin reconhece, ou num arquivo que ela importa
diretamente, que aponta para um arquivo do projeto conta como código de teste que a ferramenta
carrega. Só lá: no resto do código, uma string que parece caminho não prova uso.

## Mocha

Com `mocha` declarado, o prunr lê a configuração do Mocha (`.mocharc.js`, `.cjs`, `.yaml`,
`.yml`, `.jsonc` ou `.json`, a chave `mocha` do `package.json`, ou a que um script passa com
`--config`) e a linha de comando de cada script que roda `mocha`:

- **Arquivos de teste:** o `spec` da configuração e os caminhos (pastas, arquivos, globs) que o
  script passa; sem nenhum, o padrão do Mocha (`test/*`, ou `test/**` com `recursive`).
- **Carregados antes:** `require` e `file` (também `-r`/`--require` e `--file` no script) são
  código de teste quando são arquivos do projeto, e uso de teste quando são pacotes
  (`ts-node/register`, `should`).
- **Reporters** que não vêm com o Mocha contam como uso de teste.

Os argumentos que um script repassa a outro (`npm run unit -- --config x`) contam como do script
que roda o Mocha, e no repositório do próprio Mocha o arquivo do `bin` (`node bin/mocha.js`) é o
`mocha`. O mesmo vale para os runners abaixo.

## `node --test`, tap, AVA, lab e borp

Um script que roda `node --test`, `tap`, `ava`, `lab` ou `borp` (os quatro últimos quando o
pacote está declarado) roda como teste os caminhos que passa: pastas, arquivos e globs. Sem
nenhum, valem os padrões de cada runner (no `node --test`, `*.test.*`, `*-test.*`, `test.*` e
`test/**`, entre outros). Um argumento só conta como caminho se existe ou tem glob, então o
valor de uma flag (`--import tsx`) não esconde os padrões. O `-a` do lab (a biblioteca de
asserções) conta como uso.

### Vitest com `projects`

Os itens de `test.projects` são lidos também: um arquivo de configuração, uma pasta (ou um glob
de pastas, `packages/*`) com o seu `vitest.config.*` ou `vite.config.*`, ou um projeto escrito
na própria lista (`{ test: { include: [...] } }`). Os globs e os arquivos de setup de cada
projeto são relativos à pasta da configuração dele, e o `include` parte do `test.dir` quando ele
existe.

## Playwright

Com `@playwright/test` declarado, o prunr lê o `playwright.config.*` (ou o que um script passa
com `-c`/`--config`):

- **Arquivos de teste:** tudo o que está no `testDir` (helpers, fixtures, servidores de mock),
  mais os arquivos de `testMatch` (por padrão, `*.spec.*` e `*.test.*`), também os de cada item
  de `projects`.
- **Arquivos carregados:** `globalSetup` e `globalTeardown`.
- **Reporters** que não vêm com o Playwright contam como uso de teste.
- **`webServer.command`** é lido como um script de teste: o arquivo que ele roda é código de
  teste e o binário conta como uso (veja [Configuração](configuration.md#os-scripts-do-packagejson)).

## Drizzle Kit

Com `drizzle-kit` declarado, o `drizzle.config.*` (ou o que um script passa com `--config`) é
código de ferramenta, e os arquivos do `schema` (um arquivo, uma pasta ou um glob) são entradas
de produção: é deles que as migrations são geradas.

## PostCSS

Com `postcss` declarado, ou com um `postcss.config.*` ou `.postcssrc*` no projeto (o Next.js e o
Vite carregam a configuração sem o projeto declarar o `postcss`), os plugins que a configuração
cita pelo nome (`"@tailwindcss/postcss": {}`, `["autoprefixer"]`) e o `parser`, `syntax` e
`stringifier` contam como uso de produção: a configuração roda no build, e é comum essas
dependências ficarem em `dependencies`.

## Vite

Com `vite` declarado, as entradas de produção são os `<script type="module" src="...">` das
páginas `.html` do projeto (o `index.html`, e as outras de um app com várias páginas), sem
listá-las no `prunr.json`. Um `src` que começa com `/` parte do `root` do `vite.config.*`; um
relativo, da pasta da página. Scripts de outro host e scripts sem `src` ficam de fora.

O `vite.config.*` é código de ferramenta: os plugins que ele importa (`@vitejs/plugin-react`...)
contam como dependências de desenvolvimento usadas.

Um import que começa com `/` (`import logo from "/vite.svg"`) é procurado como o Vite faz: no
`publicDir` (`public/` por padrão) e depois no `root`. Os nomes do `resolve.alias` (um objeto,
ou uma lista de `{ find, replacement }` com `find` em texto) também: um destino que começa com
`/` parte do `root`, e um relativo, da configuração.

## React

Com `react` declarado, o `react` conta como usado em produção: o JSX vira imports de
`react/jsx-runtime` que o código não escreve, então um projeto pode não ter nenhum
`import React`.

## Next.js

Com `next` declarado, as rotas são entradas de produção por convenção, sem listá-las no
`prunr.json`: `pages/**`, os arquivos do app router (`page`, `layout`, `route`, `loading`,
`error`, `not-found`, `template`, `default`, `sitemap`, `robots`...), `middleware`,
`instrumentation` e `next.config`, também dentro de `src/`.

Os exports de uma entrada são a interface dela, então o que o Next.js lê (`default`,
`getServerSideProps`, `metadata`, `generateStaticParams`, `GET`...) nunca é reportado. `react` e
`react-dom` contam como usados, mesmo sem `import React`.

## NestJS

Com `@nestjs/core` declarado, a entrada é o `main` que o CLI do Nest inicia (`src/main.ts`, ou o
`sourceRoot`/`entryFile` de cada projeto do `nest-cli.json`). As classes que um `@Module`
registra já estão no grafo pelos `import` do módulo.

Os testes e2e (`test/**`, `*.e2e-spec.*`) são código de teste. `@nestjs/cli` e a coleção de
schematics contam como usados, e `reflect-metadata` e `rxjs` também, porque o Nest os exige sem
que o código os importe.

Num projeto Vite, Next.js ou NestJS, `entries.production` pode ficar vazio (`[]`).

## TypeScript

Com `typescript` declarado, ou um `tsconfig.json` na raiz, os `tsconfig*.json` da raiz e os que
os scripts passam a `tsc -p` são lidos, seguindo `extends` e `references`. Contam como usados:

- o próprio `typescript`, num pacote com `tsconfig.json` (o `tsc` e o editor o leem);
- os pacotes do `extends` (`@tsconfig/node20`, `@sindresorhus/tsconfig`...);
- os de `compilerOptions.types` (`node` é `@types/node`; `vitest/globals` é `vitest`);
- o de `compilerOptions.jsxImportSource`;
- os plugins de `compilerOptions.plugins`.

Os testes de tipo (`test-d/**` e `*.test-d.*`, do tsd ou do próprio `tsc`) são código de teste.

## Vue, Svelte, Astro e MDX

Com `vue`, `svelte`, `astro` ou um compilador de MDX (`@mdx-js/*`, `@next/mdx`, `@astrojs/mdx`)
declarado, os arquivos `.vue`, `.svelte`, `.astro` e `.mdx` fazem parte do projeto: os scripts
de cada um (os `<script>`, o frontmatter do Astro, os blocos de `import`/`export` do MDX) entram
no grafo, e um componente que nada importa é reportado como arquivo sem uso.

Os imports de um desses arquivos nunca são reportados, porque o template pode usar o nome. As
páginas do Astro (`src/pages/**`) são entradas de produção. Num projeto Nuxt ou SvelteKit, os
componentes e as rotas são achados pelas convenções do framework (abaixo). Num monorepo, cada
pacote compila só os próprios arquivos. No script de instância de um componente Svelte,
`export let` declara uma prop e não é reportado.

## ESLint, Prettier, Babel e commitlint

Os pacotes que a configuração dessas ferramentas nomeia contam como usados, também no atalho
de cada uma: os `extends`, `plugins` e `parser` do ESLint (`airbnb` é `eslint-config-airbnb`,
`plugin:react/recommended` é `eslint-plugin-react`), os `plugins` do Prettier, os `presets` e
`plugins` do Babel (`@babel/env` é `@babel/preset-env`) e os `extends` e `plugins` do
commitlint. A configuração pode estar no arquivo da ferramenta (JavaScript, JSON ou YAML) ou no
`package.json` (`eslintConfig`, `prettier`, `babel`, `commitlint`).

Uma configuração em JavaScript é um arquivo da ferramenta: o que ela importa conta como usado.
Com uma configuração, o pacote da ferramenta (`eslint`, `prettier`, `@babel/core`,
`@commitlint/cli`) também conta, mesmo sem script que o rode.

## SvelteKit

Com `@sveltejs/kit` declarado, as rotas (`src/routes/**/+page.svelte`, `+layout`, `+server`,
`+page.server.js`...), os hooks (`src/hooks.*`), o service worker, os param matchers e o que
está em `static/` são entradas de produção. `$lib` e os nomes do `kit.alias` do
`svelte.config.js` são resolvidos; `$app/*`, `$env/*` e `./$types` são módulos do framework e
não viram achados.

## Nuxt

Com `nuxt` declarado, o que o Nuxt carrega por convenção é entrada de produção: `app.vue`,
`error.vue`, `pages/`, `layouts/`, `components/`, `composables/`, `utils/`, `plugins/` e
`middleware/` (sob `app/` no Nuxt 4, ou sob o `srcDir`), e `server/`, `modules/` e `shared/` na
raiz. Os `modules` do `nuxt.config` contam como usados. `~`, `@`, `~~` e `@@` são resolvidos, e
`#imports`, `#app`, `#components`... são módulos que o Nuxt gera.

## Tailwind, Storybook, Cypress, husky, lefthook, lint-staged, Prisma e bundlers

- **Tailwind:** o `tailwind.config.*` é um arquivo da ferramenta; os plugins que ele importa
  contam como usados.
- **Storybook:** o `.storybook/main.*` e o `preview.*` são arquivos da ferramenta; os `addons` e
  o `framework` contam como usados; as stories (`*.stories.*`) são código de teste.
- **Cypress:** o `cypress.config.*` é um arquivo da ferramenta; `cypress/**` e `*.cy.*` são
  código de teste.
- **husky e lint-staged:** os comandos dos hooks de `.husky/` e da configuração do lint-staged
  são lidos como os `scripts` do `package.json`: os binários que rodam contam como usados.
- **lefthook:** o `lefthook.yml` (ou `.yaml`, `.lefthook.yml`, `.lefthook.yaml`) também: cada
  `run:` dele, em qualquer nível, é lido como um script.
- **Prisma:** o comando `seed` da chave `prisma` do `package.json`, também.
- **tsup, Rollup, webpack e Rspack:** as entradas do bundle (`entry`, `input`) são entradas de
  produção, e os loaders do webpack e do Rspack (`loader`, `use`, no `rspack.config.*` com
  `@rspack/cli`) contam como usados.
- **Rsbuild** (`@rsbuild/core`): os valores de `entry` do `rsbuild.config.*` são entradas de
  produção.
- **Wrangler:** o `main` do `wrangler.json`, `wrangler.jsonc` ou `wrangler.toml` (o do topo do
  arquivo, não o de um `[env.x]`) é entrada de produção.

## Astro

Com `astro` declarado, são entradas de produção as páginas (`src/pages/**`), as coleções de
conteúdo (`src/content/**` e `src/content.config.*`), o middleware, as actions e o
`astro.config.*`, cujas integrações contam como usadas em produção. `astro:content` e os outros
módulos `astro:` não viram achados.

## React Router e Remix

Com `@react-router/dev` ou `@remix-run/dev` declarado, sob `app/` (ou o `appDirectory` da
configuração) a rota raiz (`root.tsx`), as rotas (`routes/**`), o `routes.ts` e as entradas
`entry.client` e `entry.server` são entradas de produção; os exports delas (`loader`, `action`,
`meta`, o componente) são a interface que o framework lê. Os tipos gerados (`./+types/...`) não
viram achados, e `react-dom`, `isbot` e o adaptador de servidor contam como usados.

## VitePress

Com `vitepress` declarado, em cada pasta com `.vitepress/` (a raiz, a que um script passa a
`vitepress dev`, ou `docs/`), o `theme/index` e a config são entradas de produção, e o
`<script setup>` das páginas `.md` entra no grafo: os componentes que uma página importa estão
em uso. Um `<script>` dentro de um bloco de código ou de código inline é texto. Os `.md` nunca
são reportados como arquivos sem uso.

## Angular

Com `@angular/core` declarado, o prunr lê o `angular.json` (é JSON: lido, nunca executado). Em
cada target de cada projeto (sob `architect` ou `targets`):

- **Builder:** o pacote do `builder` (`@angular-devkit/build-angular:application` é
  `@angular-devkit/build-angular`) conta como usado.
- **Entradas:** os arquivos-fonte de `main`, `browser`, `server` e `scripts` (um texto, uma lista
  ou objetos `{ "input": ... }`) são entradas de produção; no target `test`, código de teste. Um
  arquivo dentro de `node_modules/` ou um pacote ficam de fora.
- **Polyfills:** um pacote (`zone.js`) é uso de produção, ou de teste no target `test`
  (`zone.js/testing`); um arquivo do projeto (`src/polyfills.ts`) é entrada, como acima.
- **Karma:** o `karmaConfig` é um arquivo de teste que a ferramenta carrega, e o `karma` conta
  como usado.

Com um `angular.json`, `@angular/cli` e `@angular/compiler-cli` contam como usados. Mesmo sem
ele, os `**/*.spec.ts` são código de teste e `@angular/compiler` e `rxjs` contam como usados em
produção. Os componentes que um módulo ou uma rota usa já estão no grafo: o `main.ts` os importa,
direto ou com `import()`.

## Biome, oxlint, Stryker, c8 e TypeDoc

Como no ESLint, com a configuração da ferramenta no projeto o pacote dela conta como usado, mesmo
sem script que o rode, e os pacotes que a configuração nomeia também:

- **Biome** (`@biomejs/biome`): `biome.json` ou `biome.jsonc`; os `extends` nomeiam pacotes.
- **oxlint:** `.oxlintrc.json` ou `oxlint.config.ts`; o pacote conta como usado.
- **Stryker** (`@stryker-mutator/core`): `stryker.config.*`, `stryker.conf.*` ou
  `.stryker.conf.*`; os `plugins` nomeiam pacotes.
- **c8:** `.c8rc`, `.c8rc.json` ou a chave `c8` do `package.json`.
- **TypeDoc:** `typedoc.json`, `typedoc.jsonc`, `typedoc.config.*` ou a chave `typedocOptions`
  do `package.json`; o `plugin` nomeia pacotes, e os `entryPoints` são entradas de produção.

## changesets, semantic-release e release-it

- **changesets** (`@changesets/cli`): o `.changeset/config.json`; o `changelog` nomeia um
  pacote.
- **semantic-release:** `.releaserc` (e `.json`, `.yaml`, `.yml`, `.js`, `.cjs`, `.mjs`),
  `release.config.*` ou a chave `release` do `package.json`; os `plugins` e o `extends` nomeiam
  pacotes.
- **release-it:** `.release-it.json` (e `.js`, `.cjs`, `.mjs`, `.ts`, `.yaml`, `.yml`) ou a
  chave `release-it` do `package.json`; as chaves de `plugins` são pacotes, e os comandos de
  `hooks` são lidos como scripts.

## Turborepo, Lerna e Nx

- **Turborepo** (`turbo`) e **Lerna:** com `turbo.json` (ou `.jsonc`) ou `lerna.json`, o pacote
  da ferramenta conta como usado.
- **Nx:** com `nx` declarado, os `project.json` do repositório inteiro (fora de `node_modules`) e
  o `nx.json` são lidos. O pacote do `executor` de cada target (`@nx/vite:build` é `@nx/vite`) e
  o de cada item de `plugins` contam como usados, também em `targetDefaults`; o `main` de um
  target (também com `{projectRoot}`) é entrada de produção; e o `command`/`commands` de
  `nx:run-commands` são lidos como scripts.

## Knex, Sequelize CLI e TypeORM

Migrations, seeds e models são carregados lendo uma pasta, sem `import`. São entradas de
produção, porque rodam contra o banco de produção.

- **Knex:** com um `knexfile.*` (código de ferramenta), todo arquivo do `migrations.directory` e
  do `seeds.directory` de cada ambiente (`./migrations` e `./seeds` por padrão). O `client` de
  cada ambiente (`pg`, `postgresql`, `mysql2`, `mssql`...) é o pacote do driver que o Knex
  carrega pelo nome, um uso de produção.
- **Sequelize CLI** (`sequelize-cli`): todo arquivo de `migrations/`, `seeders/` e `models/`, ou
  das pastas que o `.sequelizerc` (código de ferramenta) dá em `migrations-path`, `seeders-path`
  e `models-path`. Um `config` em JavaScript é código de ferramenta.
- **TypeORM:** os globs de `entities`, `migrations` e `subscribers` do `ormconfig.*` (código de
  ferramenta) e do `new DataSource({ ... })` do arquivo que a CLI recebe com `-d`/`--dataSource`
  (código de ferramenta) ou de um `data-source.*` na raiz ou em `src/`. Um glob numa pasta de
  build (`dist/migration/*.js`) é procurado nas fontes (`src/migration/*.{js,ts}`).

Caminhos montados com `path.join(__dirname, ...)`, `path.resolve(...)`, `__dirname + "/x"` ou
`` `${__dirname}/x` `` também são lidos, relativos à pasta do arquivo.

## PM2, nodemon e Serverless

- **PM2:** o `script` de cada app do `ecosystem.config.*` (código de ferramenta), ou da config que
  um script inicia com `pm2 start`/`pm2-runtime start`, é entrada de produção (relativo ao seu
  `cwd`; um caminho numa pasta de build, como `dist/server.js`, é procurado nas fontes). Um
  arquivo que um script inicia direto (`pm2 start server.js`) também.
- **nodemon:** o arquivo que o `exec` (`ts-node src/dev.ts`) ou o `script` do `nodemon.json` ou da
  chave `nodemonConfig` do `package.json` roda é entrada de produção; o `exec` e os comandos de
  `events` são lidos como scripts.
- **Serverless** (`serverless`): o `handler` de cada função do `serverless.yml` (ou `.yaml`,
  `.json`, ou um `serverless.ts`/`.js` lido estaticamente) é entrada de produção:
  `src/handler.hello` é o arquivo `src/handler`, cujo `hello` é a interface. Os `plugins` contam
  como usados.

## GraphQL Code Generator

Com `@graphql-codegen/cli` declarado, o prunr lê a config dele (`codegen.ts`, `.js`, `.json`,
`.yml` ou `.yaml`, `.codegenrc.*`, a chave `codegen` do `package.json`, ou a que um script passa
com `--config`). Os `plugins` e os `preset`s contam como usados, também na forma curta da CLI
(`typescript` é `@graphql-codegen/typescript`, o preset `client` é
`@graphql-codegen/client-preset`), e os módulos de `require` também. Os comandos de `hooks`
(`afterAllFileWrite: prettier --write`) são lidos como scripts. Uma config em JavaScript ou
TypeScript é código de ferramenta.

## Docusaurus, Gatsby e Eleventy

Esses sites são montados por código que nenhum arquivo importa, então a config e as páginas são
entradas de produção e o que a config nomeia conta como uso de produção:

- **Docusaurus** (`@docusaurus/core`): `docusaurus.config.*`, `sidebars.*`, `src/pages/**` e os
  componentes "swizzled" de `src/theme/**`. Os `presets`, `plugins` e `themes` nomeiam pacotes,
  também na forma curta (`classic` é `@docusaurus/preset-classic`, `sass` é
  `docusaurus-plugin-sass`), e um plugin local (`./src/plugins/x`) é entrada. `@site/...` começa
  na raiz; `@theme/...`, `@generated/...` e a API de cliente (`@docusaurus/Link`,
  `@docusaurus/useBaseUrl`...) são módulos que o Docusaurus fornece. `react-dom` e
  `@mdx-js/react` contam como usados.
- **Gatsby:** `gatsby-config`, `gatsby-node`, `gatsby-browser` e `gatsby-ssr`, `src/pages/**`,
  `src/templates/**`, `src/api/**` e `src/html.*`. Os `plugins` do `gatsby-config` (um nome ou
  `{ resolve: ... }`) contam como usados; um plugin local em `plugins/<nome>/` tem os arquivos de
  API como entradas.
- **Eleventy** (`@11ty/eleventy`): `.eleventy.*`, `eleventy.config.*`, os templates em
  JavaScript (`*.11ty.*`) e os arquivos de dados globais (`_data/**`).

## Electron e Expo

- **Electron:** o `main` do `package.json` (ou `index.js`) é o processo principal, entrada de
  produção mesmo num app privado; um numa pasta de build (`dist/main.js`) é procurado nas fontes.
  Com `electron-vite` declarado, o `electron.vite.config.*` é código de ferramenta e
  `src/main/index.*` e `src/preload/index.*` são entradas.
- **electron-builder:** com a config dele (`electron-builder.*` ou a chave `build` do
  `package.json`), o pacote conta como usado, e os hooks (`afterSign`, `afterPack`,
  `beforeBuild`...) são código de ferramenta quando são arquivos do projeto, ou pacotes.
- **Expo:** `app.config.*` e `metro.config.*` são entradas; os config `plugins` do `app.json` ou
  de um `app.config.*` lido estaticamente contam como uso de produção, e um plugin local é
  entrada. A entrada é o `main` do `package.json`, ou, sem ele, `App.*`. Com Expo Router, as
  rotas em `app/` (ou `src/app/`) são entradas.

## Sentry

Com `@sentry/nextjs` declarado, `sentry.client.config.*`, `sentry.server.config.*`,
`sentry.edge.config.*`, `instrumentation.*` e `instrumentation-client.*` (também em `src/`) são
entradas de produção.

## tsx e ts-node

Um script que roda um arquivo com `tsx`, `ts-node` (e `ts-node-esm`, `ts-node-dev`), ou com
`node --import tsx`/`node -r ts-node/register`, faz do arquivo uma entrada e do pacote um uso,
como o `node` (veja [Configuração](configuration.md#os-scripts-do-packagejson)).

## chartjs-node-canvas

O `chartjs-node-canvas` faz o `require` dos plugins do Chart.js pelos nomes que recebe nas
opções: `new ChartJSNodeCanvas({ plugins: { modern: ["chartjs-plugin-annotation"] } })`. Com ele
declarado, os pacotes nomeados em `modern`, `requireLegacy`, `globalVariableLegacy` e
`requireChartJSLegacy`, numa chamada do que ele exporta, contam como usados pelo arquivo da
chamada, sem `dependencies.ignore`.

## Plugins do Vite e o ecossistema Vue

Alguns plugins do Vite nomeiam arquivos nas opções do `vite.config.*`; o prunr lê as opções de
cada chamada da função que a config importa do plugin, sem executá-la:

- **vite-plugin-pages:** cada arquivo `.vue`, `.jsx`, `.tsx`, `.md` e `.mdx` dos `dirs` (uma
  pasta, uma lista, ou objetos `{ dir }`; `src/pages` por padrão) é entrada de produção.
  `~pages`, `~react-pages` e `~solid-pages` são módulos que o plugin gera.
- **vite-plugin-vue-layouts-next** (e `vite-plugin-vue-layouts`, `vite-plugin-vue-meta-layouts`):
  cada arquivo `.vue` dos `layoutsDirs` (`src/layouts`) é entrada de produção.
- **vite-plugin-pwa** (e `@vite-pwa/nuxt`, na chave `pwa` do `nuxt.config.*`): com
  `strategies: "injectManifest"`, o service worker (`srcDir`/`filename`, `public/sw.js` por
  padrão) é entrada de produção.
- **laravel-vite-plugin:** os caminhos do `input` (ou os que o plugin recebe direto) e do `ssr`
  são entradas de produção.
- **@solidjs/vite-plugin:** com `start` ligado, as entradas do SolidStart (`src/entry-server.*`,
  `src/entry-client.*`, `src/app.*`, `src/Document.*`, `env.*`, ou os caminhos que o `start` dá)
  são entradas de produção, conforme o `ssr`, e o `serverFunctions.configure` também. Sem config
  do Vite, toda entrada convencional é uma.
- **unplugin-icons:** `~icons/<set>/<ícone>` são módulos que ele gera, e os conjuntos de ícones
  que ele carrega pelo nome (`@iconify-json/*`, `@iconify/json`) contam como usados.
- **@vite-pwa/assets-generator:** o `pwa-assets.config.*` é código de ferramenta e o pacote conta
  como usado.
- **@intlify/unplugin-vue-i18n** não precisa de nada próprio: a config o importa como qualquer
  outro plugin.

O `unplugin-vue-components` e o `unplugin-auto-import` importam o que o código usa sem `import`,
e escrevem isso num arquivo de declaração (`components.d.ts`, `auto-imports.d.ts`, na raiz ou em
`src/`). Um componente que ele lista é usado quando um template (`.vue` ou `.md`) tem a tag dele
(`<TheHeader>`, `<the-header>`, `<LazyTheHeader>`), e uma função (`useCounter`) quando outro
arquivo tem o nome dela: aí o arquivo dela é entrada de produção, ou o pacote (`vue`) conta como
uso de produção. Um componente listado que nenhum template usa continua um arquivo sem uso.

Com **unplugin-vue-router** (ou `vue-router`, quando um arquivo de declaração diz `Generated by
vue-router`), os `.vue` e `.md` de `src/pages/` são rotas. Com **unplugin-vue-markdown**, os
`<script>` dos `.md` entram no grafo, como no VitePress.

## Quasar, Qwik, Vike, Nitro, WXT e @nuxtjs/i18n

- **Quasar** (`@quasar/app-vite`, `@quasar/app-webpack`): o componente raiz (`src/App.vue`), o
  router, a store e as entradas de PWA, Electron, SSR e BEX são entradas de produção, ou os
  arquivos que o `sourceFiles` nomeia no lugar deles. Os arquivos de `boot` (`src/boot/<nome>`) e
  de `css` (`src/css/<nome>`) do `quasar.config.*` também; com `~`, o nome é um pacote
  (`~@quasar/extras/...`). A config costuma ser uma função (`defineConfig((ctx) => ({ ... }))`):
  o objeto que ela retorna é lido. `#q-app/...` é módulo da CLI, e o `vue` conta como usado.
- **Qwik** (`@builder.io/qwik`): o `root.tsx` e os `entry.*.tsx` da pasta de fontes (o `srcDir`
  do `qwikVite()`, `src/`) são entradas de produção, o `entry.dev.tsx` a de desenvolvimento, e as
  rotas do Qwik City (o `routesDir` do `qwikCity()`, `src/routes/`) também; com
  `@builder.io/qwik-city`, os `.mdx` entram no grafo. `@qwik-city-plan` e `@qwik-client-manifest`
  são módulos que o build gera.
- **Vike:** os arquivos `+` (`+Page.tsx`, `+config.ts`, `+data.ts`...) de `pages/` e `renderer/`
  são entradas de produção.
- **Nitro** (`nitropack`, `nitro`): a entrada do servidor (`server.{js,mjs,ts}` ou
  `serverEntry`), os handlers de `api/` e `routes/` (ou `apiDir` e `routesDir`), `middleware/` e
  `plugins/`, sob o `srcDir` do `nitro.config.*`, são entradas de produção. A config é código de
  ferramenta, o que faz do pacote um uso de produção; os `modules` dela contam como usados.
  `#nitro-internal-*` são módulos que o Nitro gera.
- **WXT:** todo arquivo de `entrypoints/` (ou do `entrypointsDir` sob o `srcDir` do
  `wxt.config.*`) é entrada de produção, e os `modules` da config contam como usados.
- **@nuxtjs/i18n:** a config do Vue I18n (`i18n.config.*`, na raiz ou em `i18n/`) é entrada de
  produção.

## Lit, FAST, Catalyst e Stencil

Uma biblioteca de web components registra uma classe como custom element por um decorator: o
navegador a cria pela tag, então o export da classe é usado sem `import`. Estes decorators a
tornam usada: `@customElement` do `lit` (também `lit-element` e `@lit/reactive-element`) e do
`@microsoft/fast-element`, `@controller` do `@github/catalyst` (também como `@catalyst.controller`
por um import de namespace) e `@Component` do `@stencil/core`. Uma classe que o FAST registra com
`X.define(...)` já é usada no próprio arquivo. Outro export do mesmo arquivo continua reportado.

Com **Stencil** (`@stencil/core`), todo `.tsx` da pasta de fontes (`srcDir` do
`stencil.config.*`, `src/` por padrão) e o `globalScript` são entradas de produção; os specs e
testes e2e (`*.spec.*`, `*.e2e.*`) e os `setupFiles` de `testing` são código de teste. Os pacotes
que os estilos dos componentes (`styleUrl`, `styleUrls`) e o `globalStyle` (ou um output target
`global-style`) carregam contam como uso de produção. Com a config, o pacote conta como usado.

Num arquivo com JSX, um import com o nome de uma factory clássica de JSX (`React`, `h`,
`Fragment`) é usado pelo JSX: o Stencil e o Preact compilam `<p />` para `h("p")`.

## Ember, Marko e @sveltejs/package

- **Ember** (`ember-cli`, `ember-source`): o resolver acha os arquivos do app pela pasta, então
  `app/app`, `app/router`, os components, routes, services, models, helpers, modifiers... de
  `app/` e tudo em `addon/` são entradas de produção; `ember-cli-build.js`, `config/*.js`, os
  blueprints, os mocks de `server/` e os testes (`tests/test-helper.*`, `*-test.*`, o app dummy)
  são as de desenvolvimento. Os módulos do app têm o nome do pacote (`my-app/utils/x` é
  `app/utils/x`, `my-app/tests/...` é `tests/...`; `dummy/...` num addon), e os addons in-repo do
  `ember-addon.paths`, o deles; o `main` do `ember-addon` é entrada. Um `.gjs` ou `.gts` entra no
  grafo pelos `import` (as tags `<template>` ficam de fora), e é achado por esses nomes sem a
  extensão. Os módulos do `ember-source` (`@ember/*`, `@glimmer/tracking`...) e os virtuais do
  Embroider não são pacotes a declarar; o `ember-source` e os addons clássicos instalados contam
  como usados.
- **Marko:** os `import` de cada `.marko` entram no grafo. As tags de uma pasta `components/` ou
  `tags/` (os templates, os scripts `component.*` e os estilos) são entradas de produção, e os
  arquivos que um `marko-tag.json` nomeia (`template`, `renderer`, `transform`...) também. Um
  pacote instalado com `marko.json` é uma biblioteca de tags: conta como usado quando um template
  tem uma das tags dele, ou sempre que o `marko.json` não nomeia pasta de tags. O `marko` conta
  como usado.
- **@sveltejs/package:** o que um pacote publicado expõe do build (`exports`, `svelte`, `main`,
  `module`, em `dist/` ou no `-o` do script que roda o `svelte-package`) está nas fontes
  (`src/lib/` ou `-i`): `dist/index.js` faz do `src/lib/index.ts` uma entrada.
