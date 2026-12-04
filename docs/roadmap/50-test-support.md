# 50. Código de apoio a teste

## Objetivo

Num monorepo TypeScript privado, com repositórios em memória (`*.in-memory.ts`) e mocks guardados
junto do código de produção, o prunr apontava mais de 1.600 arquivos como `only tests use it`. O
fato estava certo, mas a convenção do projeto é essa: os gêmeos em memória existem para os
testes. A saída só servia com um `ignore`, que também esconde o mock que nem os testes usam mais.
Rodar o prunr nesse projeto também mostrou três lacunas de plugins e scripts.

## Feito

### `testSupport`

Globs de código de teste que não é entrada. O que os testes usam desses arquivos não é
reportado; o que nem os testes usam continua `unused-file` ou `unused-export`, sem o
`only tests use it`. Um arquivo que, fora dos testes, só esse código usa (um cálculo que só o
repositório em memória chama) também é código de apoio; um que o código de produção ou um
arquivo comum também usa, não. Vale na raiz e dentro de `workspaces`.

### Lacunas

- **`vitest --coverage`:** num script, usa o `@vitest/coverage-v8`, o provider padrão, quando
  nenhuma configuração lida nomeia outro. A configuração do projeto montava o `coverage` numa
  função, que o prunr não executa.
- **`proxy.ts`:** o nome do `middleware` desde o Next.js 16 é entrada de produção.
- **Caminho dentro de um pacote numa config:** o que o [item 21](21-paths-in-runtime-configs.md)
  lê numa config montada por função passa a incluir o caminho escrito pelo nome de um pacote do
  repositório (`"@app/kit/setup.ts"`), que também conta como uso do pacote.
- **`concurrently` e `nodemon --exec`:** os argumentos com espaços são comandos, lidos como o
  resto do script (`nodemon --exec "redocly bundle && serve docs"` usa o `serve`).

## Critério de aceite

- [x] A fixture `test-support` separa o mock que os testes usam (não reportado), o que ninguém
  usa (`unused-file`), o export do mock que nenhum teste usa (`unused-export`), o código de
  produção que só os testes usam e o arquivo que o mock divide com outro código
  (`only tests use it`).
- [x] Cobertura de 100% de linhas e funções.
