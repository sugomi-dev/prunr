# 10. Performance

## Objetivo

Manter o check rápido em projetos grandes.

## Feito

Num monorepo de referência com 13 mil arquivos, o check levava 1,35 s numa thread só. Medindo
por fase, o parse custava pouco; o tempo estava em resolver os imports de cada arquivo. Os dois
passos por arquivo agora rodam em paralelo (`rayon`), e o check caiu para 0,61 s:

- A leitura e a análise de cada arquivo são independentes.
- A resolução dos imports de cada arquivo também: o resolver é compartilhado entre as threads, e
  o cache dele vale para todas.
- Os resultados voltam na ordem dos arquivos, então a saída e o erro de sintaxe reportado não
  dependem do número de threads.

Na segunda rodada, medindo por fase no webpack (27 mil arquivos fonte, 55 mil no repositório), o
parse custava 57 ms de 1,2 s. O tempo estava em percorrer o repositório: quatro vezes, uma para
achar os pacotes, uma para os `__mocks__` do Jest, uma para os fontes e uma para os `package.json`
aninhados, cada uma com `git ls-files` ou um `stat` por arquivo.

- O repositório é percorrido uma vez, e os pacotes, os plugins e os fontes saem dessa lista; o
  `git ls-files` roda uma vez.
- A lista já vem só com arquivos: o `stat` fica para o que o git rastreia e a busca não achou.
- O mapa de fontes é montado de uma vez a partir da lista ordenada, em vez de inserção por inserção
  (cada comparação de `PathBuf` percorre os componentes do caminho).
- Os `package.json` instalados em `node_modules`, lidos quando um script chama um binário que
  nenhum pacote declarado fornece, são lidos em paralelo.

| Projeto | Antes | Depois |
|---|---|---|
| webpack, 32 threads | 1,18 s | 0,58 s |
| webpack, 1 thread | 2,17 s | 1,55 s |
| projeto gerado (10 mil módulos), 32 threads | 0,17 s | 0,16 s |

O projeto gerado vem de [`bench/generate.mjs`](../../bench/generate.mjs) (`node bench/generate.mjs
<pasta> 10000`): o mesmo projeto para os mesmos argumentos, para comparar versões. Nele quase não
houve ganho: o tempo está na ligação dos imports e nos checks, não em percorrer o disco. A saída
do corpus inteiro (100 projetos) foi conferida idêntica antes e depois.

## Decidido não fazer

- **Cache dos fatos por hash do conteúdo.** Com o parse em cerca de 10% do tempo (57 ms de 580 ms
  no webpack), um cache pouparia no máximo isso, e a segunda execução não ficaria nem perto de
  instantânea; em troca, o prunr passaria a gravar arquivos e a ter de invalidá-los. Volta à mesa
  se uma medição mostrar o parse dominando.

## Critérios de aceite

- [x] A saída é idêntica com qualquer número de threads (`RAYON_NUM_THREADS=1`).
- [x] O erro de sintaxe reportado é sempre o do primeiro arquivo.
- [x] O benchmark mostra o ganho de cada otimização.
- [x] A saída do corpus é idêntica antes e depois de cada otimização.
