# Benchmark

O prunr e o Knip nos 100 projetos do [corpus de validação](../corpus/README.md), no mesmo commit
de cada projeto, com as dependências instaladas. Os números são de uma máquina Linux (x86-64,
32 núcleos), com o prunr de release e o Knip 5 rodado por `npx`, um
projeto por vez (`--jobs 1`). O tempo do Knip inclui a partida do Node.

Para reproduzir: `cargo build --release && node corpus/run.mjs --install --knip --jobs 1`.

## Tempo

Os 85 projetos em que os dois rodaram, do mais lento para o Knip:

| Projeto | prunr | Knip |
|---|---|---|
| webpack | 0,64 s | 6,96 s |
| date-fns | 0,10 s | 4,74 s |
| mongoose | 0,03 s | 3,89 s |
| multer | 0,01 s | 3,24 s |
| cli | 0,08 s | 2,99 s |
| fastify | 0,03 s | 2,88 s |
| rollup | 0,25 s | 2,56 s |
| core | 0,02 s | 2,55 s |
| bullmq | 0,04 s | 2,49 s |
| agenda | 0,02 s | 2,43 s |
| pino | 0,02 s | 2,39 s |
| mocha | 0,02 s | 2,31 s |
| undici | 0,03 s | 2,31 s |
| node-postgres | 0,05 s | 2,30 s |
| node-redis | 0,05 s | 2,27 s |
| handlebars | 0,01 s | 2,14 s |
| got | 0,02 s | 2,14 s |
| less | 0,02 s | 2,12 s |
| sinon | 0,02 s | 2,07 s |
| dayjs | 0,02 s | 2,02 s |
| socket.io | 0,06 s | 2,01 s |
| axios | 0,03 s | 2,00 s |
| cheerio | 0,01 s | 1,97 s |
| nodemailer | 0,02 s | 1,94 s |
| execa | 0,02 s | 1,94 s |
| jsdom | 0,03 s | 1,94 s |
| node-mongodb-native | 0,19 s | 1,91 s |
| knex | 0,03 s | 1,91 s |
| node-cron | 0,01 s | 1,89 s |
| http-proxy-middleware | 0,01 s | 1,88 s |
| commander | 0,02 s | 1,84 s |
| bull | 0,02 s | 1,81 s |
| postcss | 0,01 s | 1,76 s |
| pm2 | 0,03 s | 1,76 s |
| ramda | 0,03 s | 1,75 s |
| nock | 0,01 s | 1,70 s |
| yargs | 0,01 s | 1,70 s |
| body-parser | 0,01 s | 1,68 s |
| ioredis | 0,03 s | 1,68 s |
| marked | 0,01 s | 1,67 s |
| lodash | 0,02 s | 1,65 s |
| superagent | 0,02 s | 1,62 s |
| chai | 0,01 s | 1,61 s |
| node-mysql2 | 0,02 s | 1,60 s |
| node-fetch | 0,01 s | 1,59 s |
| ws | 0,01 s | 1,59 s |
| luxon | 0,01 s | 1,57 s |
| redux | 0,01 s | 1,57 s |
| express | 0,01 s | 1,57 s |
| node-restify | 0,01 s | 1,56 s |
| winston | 0,01 s | 1,53 s |
| path-to-regexp | 0,01 s | 1,52 s |
| helmet | 0,01 s | 1,51 s |
| moment | 0,03 s | 1,50 s |
| joi | 0,01 s | 1,50 s |
| node-semver | 0,01 s | 1,48 s |
| dotenv | 0,01 s | 1,48 s |
| ajv | 0,02 s | 1,48 s |
| node-jsonwebtoken | 0,01 s | 1,44 s |
| chalk | 0,01 s | 1,44 s |
| nunjucks | 0,02 s | 1,43 s |
| node-red | 0,02 s | 1,43 s |
| nodemon | 0,01 s | 1,42 s |
| validator | 0,01 s | 1,42 s |
| uuid | 0,01 s | 1,41 s |
| koa | 0,02 s | 1,41 s |
| node-http-proxy | 0,01 s | 1,41 s |
| gulp | 0,01 s | 1,41 s |
| hapi | 0,01 s | 1,40 s |
| mysql | 0,01 s | 1,40 s |
| supertest | 0,01 s | 1,38 s |
| json-server | 0,01 s | 1,38 s |
| debug | 0,01 s | 1,38 s |
| node-schedule | 0,01 s | 1,38 s |
| nyc | 0,01 s | 1,36 s |
| session | 0,01 s | 1,36 s |
| morgan | 0,01 s | 1,35 s |
| ejs | 0,01 s | 1,33 s |
| node-glob | 0,01 s | 1,32 s |
| cors | 0,01 s | 1,31 s |
| grunt | 0,01 s | 1,29 s |
| log4js-node | 0,01 s | 1,29 s |
| node-bunyan | 0,01 s | 1,28 s |
| passport | 0,01 s | 1,27 s |
| nanoid | 0,01 s | 1,23 s |

O webpack tem mais de 24 mil arquivos-fonte; percorrer o repositório uma vez só, em vez de quatro,
levou o check dele de 1,14 s para 0,64 s ([item 10](roadmap/10-performance.md)). Somando os 85
projetos, o prunr leva 2,6 s e o Knip, 158 s (medianas de 0,014 s e 1,61 s).

## Onde só um dos dois roda

O prunr rodou nos 100. O Knip carrega as configurações das ferramentas executando-as, e em 7
projetos (ESLint, Vite, tRPC, TanStack Query, Excalidraw, browserify, markdown-it) parou num erro
ao carregar uma delas. Em outros 8 (Prettier, Nest, Jest, Sequelize, TypeORM, Zod, AVA, Yup) a
instalação das dependências falhou (conflito de peers, versões antigas do npm), e o Knip não roda
sem elas.

## Concordância

Nos 85 projetos em que os dois rodaram, somando todos:

| | Os dois | Só o prunr | Só o Knip |
|---|---|---|---|
| Arquivos sem uso | 20.951 | 838 | 26.039 |
| Exports sem uso | 175 | 92 | 6.001 |
| Dependências sem uso | 492 | 112 | 474 |

Desde a 0.7.0, os tipos e interfaces sem uso saem como `unused-type`, e o harness compara só os
`unused-export` com os exports do Knip: por isso a coluna dos dois caiu de 193 para 175 e a do
prunr de 104 para 92. Com os plugins de migrações, ORMs, gerenciadores de processo, ferramentas de
monorepo e geradores de site, as dependências que só o prunr aponta caíram de 135 para 112.

Com a fase 2 (plugin de TypeScript, componentes `.vue`/`.svelte`/`.astro`/`.mdx`, as
configurações das ferramentas e os frameworks), as dependências que só o prunr apontava caíram
de 381 para 143, e os arquivos, de 1.184 para 842. Algumas que os dois apontavam passaram a ser
só do Knip, e são usos que ele não vê: as 18 `@npmcli/eslint-config` do npm CLI, que cada
`.eslintrc.js` carrega pelo atalho `extends: ['@npmcli']`.

O prunr não reporta o que está em pastas de fixtures de teste (os milhares do webpack), que o
Knip reporta como arquivos sem uso. Os 102 exports que só o prunr aponta foram conferidos um a um
(os casos e as duas limitações que eles mostram estão no
[item 23 do roadmap](roadmap/23-validation-corpus.md)); os que só o Knip aponta incluem os
exports usados no próprio arquivo, que o prunr não reporta por desenho (veja abaixo).

Os achados que a fase 3 trouxe ficam fora dessa comparação (o harness compara arquivos, exports e
dependências). No corpus: 10 `unused-enum-member` (os mapas de eventos do MQTT e do Redis no
nest), 13 `duplicate-export`, 9 `missing-binary` e nenhum `unused-class-member`, que só vale
para aplicações e o corpus é de bibliotecas publicadas.

Os da fase 4, também fora da comparação: 91 `unused-type`, 7 `optional-peer-import` (eram 89 antes
da triagem: imports só de tipos, dentro de `try` ou carregados sob demanda não contam mais), nenhum
`unused-catalog-entry` e 8 `unused-class-member`. A triagem está no [item 47 do roadmap](roadmap/47-after-parity.md).

### O que só o Knip aponta

Cada achado que só o Knip aponta foi classificado por
[`corpus/knip-triage.mjs`](../corpus/README.md), com a evidência no disco e no `prunr why`
(nenhum ficou sem categoria):

| | Categoria | Quantos | Quem está certo |
|---|---|---|---|
| Arquivos | numa pasta de fixtures de teste | 19.996 | desenho: o prunr não reporta os dados dos testes |
| Arquivos | um arquivo de teste (o runner o roda) | 5.337 | o prunr: o Knip não conhece o runner (borp, mocha do node-redis, tsd) |
| Arquivos | alcançado a partir de uma entrada que o Knip dá como sem uso | 368 | o prunr: a cadeia de imports até a entrada (`main`, `exports`, `bin`) |
| Arquivos | alcançado só por testes | 198 | os dois: o prunr reporta como `testOnly`, que o benchmark não conta |
| Arquivos | declaração (`.d.ts`) | 83 | desenho: declarações não entram no grafo |
| Arquivos | alcançado por um import que o Knip não segue | 54 | o prunr: `require` com padrão, páginas do VitePress, um import estático |
| Arquivos | atrás de um link simbólico | 2 | desenho |
| Exports | o módulo inteiro é usado (passado adiante, lido por chave computada) | 3.817 | conservador: as tabelas de constantes do mysql e do mysql2 (`ErrorCodeToName[code]`) |
| Exports | usado no próprio arquivo | 997 | desenho |
| Exports | usado pelo nome (`const X = require(...)`, depois `X.nome`) | 713 | o prunr |
| Exports | de uma entrada: a interface dela | 233 | desenho |
| Exports | usado só por testes | 116 | os dois: reportado como `testOnly` |
| Exports | um reexport: o prunr o reporta onde é declarado | 35 | os dois, em lugares diferentes |
| Exports | num `.d.ts`, numa fixture, num arquivo sem uso, num teste, `module.exports` como `default` | 72 | desenho |
| Dependências | importada por um arquivo do pacote | 432 | o prunr (no npm CLI, os workspaces que o Knip não lê) |
| Dependências | tipos, scripts e peers de um pacote usado | 23 | o prunr |

A triagem achou três erros do prunr, corrigidos: o valor do `--watch-files` do Mocha lido como
spec (todo o `lib/` do mongoose virava teste); uma dependência da raiz que só pacotes que a
declaram usam (as do npm CLI); e o `prunr why`, que não seguia reexports nem dizia quando um
export é de uma entrada ou usado no próprio arquivo. Corrigir a segunda mostrou que um
`tsconfig.json` não contava como uso do `typescript` (35 falsos positivos a menos).

Para os arquivos, exports e dependências sem uso, o harness separa o que os dois apontam, o que
só o prunr aponta e o que só o Knip aponta (`results/<projeto>/diff.json`). Cada diferença vira
triagem: um falso positivo do prunr vira uma fixture e uma correção; os casos e as correções
estão no item [23 do roadmap](roadmap/23-validation-corpus.md).

Nem toda diferença é do prunr. No undici, o Knip aponta centenas de arquivos de teste que o
`borp -p "test/*.js"` roda, porque não conhece o borp. No mongoose, aponta como sem uso o
`convertToFalse` de `lib/cast/boolean.js`, que o próprio arquivo lê
(`module.exports.convertToFalse.has(value)`) e `lib/schema/boolean.js` importa. Nos projetos em
CommonJS com `module.exports = { a: fn }`, trata o objeto como um export default único e não
aponta as chaves sem uso.
