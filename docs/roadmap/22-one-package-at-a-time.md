# 22. Um pacote de cada vez num monorepo grande

## Objetivo

Adotar o prunr num monorepo com dezenas de pacotes e milhares de achados sem ter que ler tudo de
uma vez: olhar um pacote, resolver, passar ao próximo.

## Escopo

- `prunr check --workspace <pasta>`: o grafo continua sendo o do repositório inteiro (um export
  só é morto se nenhum pacote o usa), mas só os achados daquele pacote são mostrados e contam
  para o código de saída.
- Um resumo com a contagem por tipo de achado e por pacote, para escolher por onde começar.
- Complementa o baseline, que já permite adotar sem resolver tudo.

## Feito

- `prunr check --workspace <pasta>` (`.` para a raiz) filtra os achados e o baseline pelo pacote de
  cada achado: o do arquivo, o do `package.json` de uma dependência, o do primeiro arquivo de um
  ciclo; as entradas de catálogo são da raiz. Uma pasta que não é pacote do repositório é erro.
- `prunr check --summary` é um formato de saída: a contagem por tipo, na ordem dos tipos, e por
  pacote, e o mesmo total de erros e avisos da saída completa.

## Critérios de aceite

- [x] Numa fixture de monorepo, `--workspace` mostra só os achados do pacote, e um export usado
  por outro pacote continua vivo.
- [x] O resumo soma o mesmo que a saída completa.
