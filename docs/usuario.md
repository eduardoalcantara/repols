# Usuário — o que o repols faz na tela

O binário é `repols`. Sem comando, mostra a ajuda e sai 0. Toda tela abre com `MANAGED REPOSITORIES by Eduardo Alcântara`.

`--no-color` vale antes ou depois do comando. Sem cor, as barras mostram a largura com `|`. O espaço imediatamente antes do texto e o imediatamente depois continuam espaços.

No terminal fica uma linha em branco antes do prompt. Fora do terminal, o fim do programa imprime essa linha.

## list

`repols list` mostra os repositórios registrados, do mais recente para o mais antigo. Não consulta a rede. `repols list --fetch` consulta.

A linha tem, nesta ordem: data e hora, letra do disco no Windows, nome, status, git, barras de tasks. Há um espaço a mais entre data+nome e status, e entre status e git. Entre o git e as barras fica um espaço.

A última linha da lista explica as siglas: `GH`, `GL`, `G2`, `GX`, `G!`, `R:!`, `R:`, `L:`, `-`, `*`. Quando o template está instalado, entra uma sigla depois do git: `T` em dia, `T^` atrasado ou entregue, `T?` sem versão, `T!` não usa. `T^` e `T?` ficam amarelos. A legenda diz `T template up to date, T^ outdated, T? no version, T! not used`.

Um caminho que não é mais pasta continua na lista, em vermelho, com status `NOT FOUND`, sem data, sem git e sem barras. A pergunta de tirá-lo do registro vem depois da lista. O destaque começa em `Exit`.

Um `.managed-repo` de versão antiga aparece com o nome amarelo na lista e na lista `Managed` do `scan`. A pergunta, também amarela, diz de qual versão para qual: `needs a management update from 0.2.0 to 0.3.0`. O menu é `Exit`, `Skip`, `Update`. O destaque começa em `Exit`. `Update` troca o arquivo inteiro quando `implemented_version` está vazio. Nos outros, troca as regras e mantém o que já estava preenchido. `Skip` deixa o arquivo.

## init

`repols init <pasta>` cria o `.managed-repo` se ele não existe, grava a regra nos arquivos de agente encontrados e registra o caminho. Se o arquivo já existe, não apaga a seção 2.

## scan

`repols scan <pasta>` procura repositórios git. Pula `.git`, `node_modules`, `target` e atalho. Mostra `Managed` e `Not Managed`. O menu é `Exit`, `Select repos from list above`, `Manage all repos above`. Sem pasta, o scan percorre os discos do Windows.

`--quiet` sem `--force` para sem gerenciar. `--quiet --force` gerencia todos os de fora.

## update

`repols update <pasta>` ou `repols update --all` mostra o plano e pergunta `1` = sim, `0` ou Enter = não. `--quiet` sem `--force` para com erro. O mesmo efeito de gravar, um repo por vez, também aparece no fim do `list` e do `scan`.

## view

`repols view <alvo>` mostra a ficha de um repositório registrado. `repols show` e `repols repo` fazem o mesmo. O alvo é o nome, o caminho ou um pedaço final do caminho. Se mais de um servir, o repols lista os caminhos e para.

A ficha é uma tabela de duas colunas. Abaixo, `ROOT` lista as pastas e os arquivos da raiz, com data e hora. `.git` não aparece. O grupo com mais itens fica na primeira coluna. Empate deixa as pastas primeiro. Em terminal estreito, os dois blocos saem um depois do outro.

`--fetch` consulta o remoto antes. `--wrap` quebra o valor na largura do terminal. `--max-col-width <n>` limita essa coluna e também quebra. `--quiet` mostra a ficha e o texto das perguntas, sem menu.

As perguntas do fim do `list` também aparecem aqui, para esse repo: caminho ausente, e versão antiga do `.managed-repo`. Depois, se couber, a pergunta de template. `Don't ask again` guarda a recusa para a versão atual do template. A linha `template` continua aparecendo. Quando o template sobe de versão, a pergunta volta. `Exit` só sai.

## open

`repols open --default cursor` grava a ferramenta. As ferramentas são `cursor`, `grok`, `code`, `codex` e `claude`. `repols open mayte` abre o repo com a ferramenta gravada. `repols open code mayte` usa `code` só nessa vez.

O alvo é o mesmo do `view`: nome, caminho ou pedaço final. Se mais de um servir, o repols lista os caminhos e para. Sem ferramenta gravada, pede `repols open --default cursor`.

`cursor` e `code` abrem a pasta e devolvem o prompt. `grok`, `codex` e `claude` ficam no terminal até sair. Se o comando não estiver no PATH, grave o arquivo com `repols open cursor --path <executável>`. Nas próximas aberturas o repols usa esse arquivo.

## template

`repols template` mostra o template em uso. Se o remoto tiver commit novo, pergunta `Exit`, `Skip`, `Pull`. `repols template --pull` traz sem perguntar. `--quiet` só informa, e com `--pull` traz.

`repols template install <repo>` entrega o template a um repo que ainda não tem versão. `repols template update <repo>` entrega a um repo atrasado. `repols template update --all` passa pelos atrasados. `--quiet` nesse lote exige `--force`. Um repo que recusou a versão atual aparece como `SKIP`.

`repols template path <dir>` passa a usar essa pasta como template. Se ela não existir, o repols copia o template atual, com o git. Se ela já tiver a estrutura do template, só muda a referência. Se tiver outra estrutura, pergunta `Exit` ou `Replace`. `Replace` troca o conteúdo. `--copy` troca sem perguntar. `--reference` só aponta para uma pasta que já é o template. `repols template path --default` volta à pasta da instalação e procura atualização nela. `--quiet` não pergunta.

## remove

`repols remove` lista os registrados. Depois da seleção, as opções são `cancel`, `remove from this list only` e `remove from this list and the config from the repo folder`. A segunda troca o `.managed-repo` por uma regra de saída. Não apaga a pasta do repo.
