# Usuário — o que o repols faz na tela

O binário é `repols`. Sem comando, mostra a ajuda e sai 0. Toda tela abre com `MANAGED REPOSITORIES by Eduardo Alcântara`.

`--no-color` vale antes ou depois do comando. Sem cor, as barras mostram a largura com `|`. O espaço imediatamente antes do texto e o imediatamente depois continuam espaços.

No terminal fica uma linha em branco antes do prompt. Fora do terminal, o fim do programa imprime essa linha.

## list

`repols list` mostra os repositórios registrados, do mais recente para o mais antigo. Não consulta a rede. `repols list --fetch` consulta.

A linha tem, nesta ordem: data e hora, letra do disco no Windows, nome, status, git, barras de tasks. Há um espaço a mais entre data+nome e status, e entre status e git. Entre o git e as barras fica um espaço.

A última linha da lista explica as siglas: `GH`, `GL`, `G2`, `GX`, `G!`, `R:!`, `R:`, `L:`, `-`, `*`.

Um caminho que não é mais pasta continua na lista, em vermelho, com status `NOT FOUND`, sem data, sem git e sem barras. A pergunta de tirá-lo do registro vem depois da lista. O destaque começa em `Exit`.

Um `.managed-repo` de versão antiga aparece com o nome amarelo na lista e na lista `Managed` do `scan`. A pergunta, também amarela, diz de qual versão para qual: `needs an update from 0.1.0 to 0.2.0`. O menu é `Exit`, `Skip`, `Update`. O destaque começa em `Exit`. `Update` troca as regras e mantém o que já estava preenchido. `Skip` deixa o arquivo.

## init

`repols init <pasta>` cria o `.managed-repo` se ele não existe, grava a regra nos arquivos de agente encontrados e registra o caminho. Se o arquivo já existe, não apaga a seção 2.

## scan

`repols scan <pasta>` procura repositórios git. Pula `.git`, `node_modules`, `target` e atalho. Mostra `Managed` e `Not Managed`. O menu é `Exit`, `Select repos from list above`, `Manage all repos above`. Sem pasta, o scan percorre os discos do Windows.

`--quiet` sem `--force` para sem gerenciar. `--quiet --force` gerencia todos os de fora.

## update

`repols update <pasta>` ou `repols update --all` mostra o plano e pergunta `1` = sim, `0` ou Enter = não. `--quiet` sem `--force` para com erro. O mesmo efeito de gravar, um repo por vez, também aparece no fim do `list` e do `scan`.

## remove

`repols remove` lista os registrados. Depois da seleção, as opções são `cancel`, `remove from this list only` e `remove from this list and the config from the repo folder`. A segunda troca o `.managed-repo` por uma regra de saída. Não apaga a pasta do repo.
