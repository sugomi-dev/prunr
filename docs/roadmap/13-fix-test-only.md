# 13. `prunr fix --test-only`

## Objetivo

O que só os testes usam é código morto em produção, mas o fix não toca nele: apagar a função
quebraria os testes que a importam, e apagar testes sozinho é arriscado. Este modo faz a parte
segura e deixa a decisão com quem revisa.

## Escopo

- `prunr fix --test-only` apaga o código de produção que só os testes usam (com as regras do
  [item 12](12-fix-removes-declarations.md)) e lista, por arquivo de teste, os imports que
  ficaram quebrados.
- Não apaga nem edita testes.
- No projeto de referência, um desses achados era um bug (um desligamento gracioso que nunca foi
  ligado), e apagar teria escondido: por isso a lista de testes a revisar, e o guia pede para
  conferir cada item antes de apagar o teste.

## Feito

`prunr fix --test-only` trata os achados `(only tests use it)` como os outros e, a cada rodada,
antes de mudar os arquivos, anota cada import que perde o alvo: o de um arquivo apagado e o de um
export removido que o arquivo usa. No fim, imprime a lista (`tests to review, the imports they
lost:`) com `arquivo:linha`; com `--dry-run`, a dos imports que os testes perderiam.

## Critérios de aceite

- [x] A lista de testes a revisar aponta arquivo e linha de cada import quebrado.
- [x] Sem `--test-only`, o fix continua sem tocar no que só os testes usam.
