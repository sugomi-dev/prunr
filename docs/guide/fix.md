# `prunr fix`

`prunr fix` remove o que o `prunr check` reporta, e roda de novo até não sobrar nada a remover
(apagar um import pode deixar um arquivo sem uso, que sai na rodada seguinte). No fim, imprime o
que ainda resta, como o `check`. `prunr fix --dry-run` mostra o que ele faria, sem mudar nada.

`prunr fix --format` roda o formatador do projeto nos arquivos que o fix mudou (os que restam,
mais os `package.json`), para manterem o estilo do projeto: o Biome, se estiver instalado em
`node_modules`, senão o Prettier, executado pelo Node.js a partir do script do `bin` do pacote.
Sem nenhum dos dois instalado, o comando para antes de mudar qualquer coisa.

Como no `check`, `--include` e `--exclude` escolhem os tipos de achado (listas separadas por
vírgulas): `prunr fix --include unused-import,unused-dependency` só tira imports e dependências.
O fix também respeita as `rules` e o `ignore` do `prunr.json`: um tipo `off` ou um arquivo
ignorado não é tocado.

| Achado | O que o fix faz |
|---|---|
| `unused-file` | Apaga o arquivo. |
| `unused-export` | Tira o export e, quando nada mais no arquivo a usa, a declaração por trás dele (função, classe, constante, tipo), com o comentário colado em cima. Uma declaração com efeito colateral (`const x = criar()`) perde só o export: apagá-la mudaria o que o módulo faz ao carregar, então o Biome a aponta para você decidir. |
| `unused-type` | Igual ao `unused-export`: tira o export e, sem outro uso no arquivo, o `type` ou a `interface`. |
| `unused-enum-member` | Tira o membro da lista do enum. |
| `unused-class-member` | Apaga o método, com o comentário colado em cima. |
| `unused-import` | Tira o binding do `import` ou da desestruturação; sem nenhum binding, tira a linha inteira. |
| `unused-ignore` | Apaga o comentário. |
| `unused-dependency` | Tira o pacote do `package.json`, sem reformatar o resto. |
| `misplaced-dependency` | Move o pacote para `devDependencies`, em ordem alfabética. |

O fix não toca no que exige uma decisão:

- achados do baseline;
- o que só os testes usam (apagar quebraria os testes);
- `missing-dependency`, `circular-import`, `unresolved-require` e `unused-catalog-entry`;
- exports que não dá para tirar sem mexer em outro código (`export const a = 1, b = 2` com só um
  dos nomes sem uso, um `export default` com efeito colateral).

Um import removido inteiro deixa de rodar o módulo: se ele era importado só pelo efeito
colateral, reponha como `import "./x"`. Revise o diff antes de fazer commit.
