# 41. Tipos sem uso

## Objetivo

Um tipo ou interface exportado sem uso saía como `unused-export`, misturado aos valores. O Knip
os separa (`types`), e quem migra espera poder tratá-los à parte: um tipo morto não muda o que o
programa faz, e muitos projetos preferem deixá-lo como aviso.

## Escopo

- Um achado `unused-type` para o export que é só tipo: um `type` ou uma `interface`, também
  reexportado com `export { T }`.
- Um valor que divide o nome com o tipo (`interface C` junto de `class C`) continua
  `unused-export`.

## Feito

O parser marca os exports que são só tipo pelos flags do símbolo, e o check reporta
`unused-type` no lugar de `unused-export` para eles. O resto vale como num export: marca
`(only tests use it)`, a linha do export nas anotações, `prunr fix` o remove com a declaração, e
o `--production` o mantém.

## Critérios de aceite

- [x] Uma fixture com um tipo e uma interface sem uso, um tipo usado e um valor sem uso.
- [x] Um teste do parser: um valor com o mesmo nome de uma interface não é só tipo.
