# Usuário — o que o repols faz na tela

O binário é `repols`. Sem comando, mostra a ajuda geral e sai 0. `repols --help` faz o mesmo. `repols <comando> --help` e `repols <comando> -h` mostram a ajuda daquele comando, com os parâmetros dele e `--no-color`. Não listam `--install-path` nem `--install-git`. Essas duas flags continuam em `repols --help`. O mesmo vale para um subcomando, como `repols backup schedule --help` e `repols template update --help`. `show` e `repo` abrem a ajuda de `view`. Toda tela abre com `REPOSITORY MANAGER` em inglês, ou `GERENCIADOR DE REPOSITÓRIOS` em português, inclusive erro de parse, `--help` e `--version`. Depois do título vem uma linha em branco. Cada pergunta começa com uma linha em branco. O menu vem na linha seguinte à pergunta. A ajuda usa o idioma da config, inclusive `Usage` / `Uso`. Erro de parse sai como `FAIL` / `FALHA` no mesmo idioma.

`repols lang en` e `repols lang pt-br` gravam o idioma. Se a config ainda não tem essa escolha, o repols pergunta antes de continuar, com os botões `en` e `pt-br`. As frases deste guia são as do inglês. No `pt-br`, a mesma tela usa o texto de `core/src/text/pt_br.rs`.

Um `repols` sem `repols.json` ao lado, e sem config anterior em `%APPDATA%\repols\` ou `~/.config/repols/`, pergunta onde instalar: `Exit`, `User folder`, `Other folder`. Pasta cujo nome contém `download` ou `document`, em qualquer caixa, é recusada. No Windows a pasta do usuário é `%APPDATA%\repols\`, com o executável e a config juntos. No Linux a pasta do usuário copia o executável para `~/.local/bin` e grava a config em `~/.config/repols/`. Outra pasta instala os dois juntos. `repols --install-path <pasta>` faz isso sem pergunta. No Linux, `--install-path ~/.local/bin` separa executável e config. `--quiet` sem `--install-path` para se o `repols` ainda não estiver instalado, ou se a pasta do executável não estiver no PATH do processo. A pasta entra no PATH do usuário. Se a gravação falhar, o programa pede para colocar a pasta no PATH e segue. A pasta do template fica ao lado do `repols.json` escolhido. Se o git estiver no PATH, baixa o template para essa pasta. Se a pasta do template já existe ao lado da config, não pergunta pelo git. Sem git no PATH, no terminal, pergunta `Git is required to download the template. Install git?`. O menu é `Exit`, `No`, `Yes`. `Yes` instala o git e baixa o template. `No`, `Exit` e Esc não instalam o git e não baixam o template. O repols permanece instalado. No Windows, o sim usa `winget`, ou `choco` quando ele já está no PATH, ou a edição portátil em `%LOCALAPPDATA%\repols\git`. No Linux, usa `apt-get`, `dnf` ou `pacman`. `--install-git` instala o git sem perguntar. `--quiet` sem `--install-git`, e a falta de terminal, não instalam o git e avisam que os templates ainda não podem ser instalados e que `repols template` tenta de novo mais tarde. Falha de rede ou do instalador mantém esse aviso. `repols template` não reabre a pergunta de instalar o git. O binário compilado dentro deste repositório também se copia. Se a config anterior da plataforma já existir, o programa usa essa config e não pergunta.

`--no-color` vale antes ou depois do comando. Sem cor, as barras mostram a largura com `|`. O espaço imediatamente antes do texto e o imediatamente depois continuam espaços.

Dentro da raiz de um repositório registrado, ou de uma subpasta, o comando que aceita o repositório pode omiti-lo: vale esse repo. Vale a raiz registrada mais próxima. `.` é a pasta atual e `..` é a pasta acima; os dois seguem a resolução de caminho. Um alvo explícito continua mandando. `repols init` sem pasta usa a pasta atual, mesmo ainda sem registro. Fora de um repo registrado, cada comando sem alvo continua como antes.

O fim do programa imprime uma linha em branco antes do prompt. Mensagem INFO sai em azul. WARN sai em amarelo. Erro e `FAIL` saem em vermelho. Se o comando já imprimiu alguma linha, o `FAIL` começa com uma linha em branco. O menu usa ciano.

## list

`repols list` mostra os repositórios registrados, do mais recente para o mais antigo. Não consulta a rede. `repols list --fetch` consulta. `repols list --sort category` agrupa por categoria, em ordem alfabética do nome, com o cabeçalho da categoria e, por último, `no category`. Dentro do grupo vale a ordem `updated`. `repols list --category <cat>` mostra só os repositórios dessa categoria registrada. Categoria não registrada para.

A linha tem, nesta ordem: data e hora, sigla `BK`, letra do disco no Windows, nome, status, git, barras de tasks. Há um espaço a mais entre data+nome e status, e entre status e git. Entre o git e as barras fica um espaço. `BK` cinza é sem backup, verde em dia, vermelho atrasado, amarelo pausado. A legenda inclui `BK backup`.

A lista fecha com a legenda das siglas. A primeira linha explica `GH`, `GL`, `G2`, `GX`, `G!`, `R:!`, `R:`, `L:`, `-` e `*`. A segunda linha começa em `T template up to date, T^ outdated, T* not applied, T? no version, T! not used` quando o template está instalado, e segue com `BK backup`. Sem template, a segunda linha começa em `BK backup`. Quando o template está instalado, entra uma sigla depois do git: `T` em dia, `T^` atrasado, `T*` entregue e ainda não aplicado pelo agente do repo, `T?` sem versão, `T!` não usa. `T^`, `T*` e `T?` ficam amarelos. A coluna de git usa a largura do git mais largo da lista, e a coluna da sigla usa a largura da sigla mais larga, para as barras de tasks começarem juntas.

Um caminho que não é mais pasta, ou que não contém mais `.managed-repo`, continua na lista, em vermelho, com status `NOT FOUND`, sem data, sem git e sem barras. A pergunta de tirá-lo do registro vem depois da lista. O destaque começa em `Exit`.

Um `.managed-repo` de versão antiga aparece com o nome amarelo na lista e na lista `Managed` do `scan`. A pergunta, em branco claro, diz de qual versão para qual: `needs a management update from 0.5.0 to 0.6.0`. O menu é `Exit`, `Skip`, `Update`, `All (x)`, com o botão selecionado em fundo ciano com texto branco claro, e as opções não selecionadas em texto ciano. O destaque começa em `Exit`. `x` é quantos ainda faltam, contando o atual. `Update` grava só esse arquivo: troca o arquivo inteiro quando `implemented_version` está vazio; nos outros, troca as regras e mantém o que já estava preenchido. `All (x)` faz o mesmo com o atual e com os que ainda faltam, e não pergunta de novo. `Skip` deixa o arquivo. Se algum arquivo foi gravado, o fim da execução imprime uma vez o prompt para a IA.

## init

`repols init` sem pasta usa a pasta atual. `repols init <pasta>` cria o `.managed-repo` se ele não existe, grava a regra nos arquivos de agente encontrados e registra o caminho. Se a pasta não existe, o terminal pergunta `This folder does not exist. Create the folder?`. O menu é `Exit`, `No`, `Yes`. `Yes` cria a pasta. `No`, `Exit` e Esc param antes de registrar. Fora do terminal, a pergunta aparece, a pasta não é criada e o comando para. Na entrega do template, o `AGENTS.md` do usuário não é substituído: a regra manda mesclar com o do template, conservando o texto que já estava e acrescentando a regra do repols e as do template. Se o arquivo já existe, não apaga a seção 2. Sem `.git`, o terminal pergunta se inicializa o git. O menu é `Exit`, `No`, `Yes`. `Exit` e Esc param antes de registrar. `--git` cria sem perguntar. `--no-git` deixa sem `.git`. Fora do terminal, sem essas flags, a pergunta aparece e o git não é criado. Depois da pergunta do git e antes do registro, se houver categoria registrada, o terminal pergunta `Which category does this repository belong to?`. O menu traz as categorias registradas, `Skip` e `Exit`. `Skip` deixa o campo vazio. `Exit` e Esc param antes de registrar. `--category <cat>` grava essa categoria registrada sem perguntar. Sem categoria registrada, o `init` não pergunta. Fora do terminal, sem `--category`, a pergunta aparece, o campo nasce vazio e o registro segue. Depois do registro, o terminal pergunta se instala o template. Se o repositório já tem uma versão atrasada, a pergunta passa a ser `This repository has template {from}. Update to {to}?`. Se o template já está em dia, ou se a versão em uso já está em `.repols/template/`, o `init` não pergunta. `--template` entrega: instala quando ainda não há versão e atualiza quando está atrasado. `--no-template` não entrega. `Exit` nessa segunda pergunta deixa o registro feito. Depois do menu do git, o `OK` começa com uma linha em branco. A frase de entrega do template começa com uma linha em branco. Se a pasta contém outro repositório git, o `init` lista `Managed` e `Not Managed` e pergunta como o `scan`: `Exit`, `Select repos from list above`, `Manage all repos above`. `Manage all` e `Select` iniciam só quem está em `Not Managed`. Cada iniciado imprime `{path} is now managed by me.`. Se essa escolha não inicia ninguém, a tela diz `No repository was started.`. Fora do terminal, a lista aparece e os filhos não são iniciados.

## category

`repols category add <cat> <path>` registra a categoria e a pasta no `repols.json`. A pasta precisa existir. Nome repetido para e aponta `repols category <cat> --path`. `repols category <cat> --path <novo>` troca só o caminho gravado. `repols category` lista as categorias registradas e os caminhos.

## scan

`repols scan <pasta>` procura repositórios git. Pula `.git`, `node_modules`, `target` e atalho. Mostra `Managed` e `Not Managed`. O menu é `Exit`, `Select repos from list above`, `Manage all repos above`. `Manage all` e `Select` iniciam só quem está em `Not Managed`. Cada iniciado imprime `{path} is now managed by me.`. Se essa escolha não inicia ninguém, a tela diz `No repository was started.`. Sem pasta, o scan percorre os discos do Windows.

`--quiet` sem `--force` para sem gerenciar. `--quiet --force` gerencia todos os de fora.

## update

`repols update` sem pasta, dentro de um repo registrado, usa esse repo. `repols update <pasta>` ou `repols update --all` mostra o plano e pergunta `1` = sim, `0` ou Enter = não. `--quiet` sem `--force` para com erro. O mesmo efeito de gravar, um repo por vez, também aparece no fim do `list` e do `scan`.

## remove

`repols remove` abre a lista interativa de repositórios para escolher quais remover usando Espaço e Enter. Dentro da pasta de um repo registrado, `repols remove` remove esse repo. `repols remove <alvo>` remove o repositório diretamente do registro (`ListOnly`), sem menus.

## view

`repols view <alvo>` mostra a ficha de um repositório registrado. `repols show` e `repols repo` fazem o mesmo. Sem alvo, dentro da pasta registrada, mostra esse repo. O alvo é o nome, o caminho, um pedaço final do caminho, `.` ou `..`. Se mais de um servir, o repols lista os caminhos e para.

A ficha é uma tabela de duas colunas. Abaixo, `ROOT` lista as pastas e os arquivos da raiz, com data e hora. `.git` não aparece. O grupo com mais itens fica na primeira coluna. Empate deixa as pastas primeiro. Em terminal estreito, os dois blocos saem um depois do outro. A linha `llm` mostra o modelo que respondeu o prompt. O valor vem do campo `llm` do arquivo. Quem escreve é a IA do repo. A linha `agent-note` mostra o campo `observacao` do `.managed-repo`. A linha `user-notes` mostra a nota gravada com `repols note`. Em português os rótulos são `nota do agente` e `nota do usuário`.

`--fetch` consulta o remoto antes. `--wrap` quebra o valor na largura do terminal. `--max-col-width <n>` limita essa coluna e também quebra. `--quiet` mostra a ficha e o texto das perguntas, sem menu. O campo `prompt` cabe na linha e o resto vira `...`. `repols view <repo> --last-prompt` imprime o prompt inteiro, sem a ficha.

As perguntas do fim do `list` também aparecem aqui, para esse repo: caminho ausente, e versão antiga do `.managed-repo`. Depois, se couber, a pergunta de template. Nessa pergunta de atualização o menu é `Exit`, `Don't ask again`, `Update`, `All (1)`. `Don't ask again` guarda a recusa para a versão atual do template. A linha `template` continua aparecendo. Quando o template sobe de versão, a pergunta volta. `Exit` só sai.

## open

`repols open --default cursor` grava a ferramenta. As ferramentas são `cursor`, `grok`, `code`, `codex` e `claude`. `repols open mayte` abre o repo com a ferramenta gravada. `repols open code mayte` usa `code` só nessa vez. Dentro da pasta registrada, `repols open` abre esse repo com a ferramenta gravada, e `repols open code` abre esse repo no `code`.

O alvo é o mesmo do `view`: nome, caminho ou pedaço final. Se mais de um servir, o repols lista os caminhos e para. Sem ferramenta gravada, pede `repols open --default cursor`.

`cursor` e `code` abrem a pasta e devolvem o prompt. `grok`, `codex` e `claude` ficam no terminal até sair. Se o comando não estiver no PATH, grave o arquivo com `repols open cursor --path <executável>`. Nas próximas aberturas o repols usa esse arquivo.

Um editor que o repols não conhece entra do mesmo jeito: `repols open atom --path <executável>` grava o nome. `repols open atom <repo>` abre esse arquivo e passa a pasta. Sem o caminho gravado, o nome para. Depois de gravado, `repols open --default atom` pode usá-lo como padrão.

Para abrir o editor no modo elevado (como Administrador no Windows, ou com `sudo` no Linux), passe o parâmetro `--admin` (ou `-a`): `repols open mayte --admin`, `repols open code mayte --admin` ou dentro da pasta do repo: `repols open --admin`.

## browse

`repols browse <repo>` abre a pasta numa janela nova do Explorer. Sem alvo, dentro da pasta registrada, abre esse repo. O alvo é o mesmo do `view`: nome, caminho, pedaço final, `.` ou `..`. Fora do Windows, o comando para.

## note

`repols note <repo> <texto>` grava a nota do usuário daquele repositório. Sem alvo, dentro da pasta registrada, usa esse repo. O texto novo substitui o anterior. A nota fica no `repols.json`, fora do `.managed-repo`. O alvo é o mesmo do `view`.

Sem texto, o terminal pede a nota. Enter sem nada, se já existir nota, pergunta se apaga a anterior. O menu é `Exit`, `No`, `Yes`. `repols note <repo> --clear` apaga sem perguntar. `--quiet`, ou a falta de terminal, não pergunta: sem texto, imprime a nota atual.

## archive

`repols archive` lista os repositórios arquivados, com as mesmas colunas do `list`. Dentro da pasta de um repo registrado, `repols archive` arquiva esse repo. `repols archive <repo>` move o repo para a pasta de arquivados e o tira do `list`. Sem pasta gravada, o terminal pede o caminho. A confirmação é `Do you confirm to send {repo} to the archive folder?`. `--force` arquiva sem perguntar. `--quiet` sem `--force` não move.

`repols archive --path <pasta>` grava a pasta. `repols archive <repo> --unarchive` devolve o repo ao caminho de origem. Se esse caminho estiver ocupado, o comando para.

Se houver arquivado, o `list` termina com `there are more {n} repo{s} archived not shown in this list.`

## backup

`repols backup <repo>` copia o repositório gerenciado para a pasta gravada. Sem alvo, dentro da pasta registrada, usa esse repo. Sem configuração, o terminal pede o caminho, cria `.bkpignore` com `.venv/`, `target/`, `dist/` e `build/`, pergunta se apaga no destino o que saiu da fonte, e se configura os filhos. A linha de `.bkpignore` criado sai em azul. Cada pergunta começa com uma linha em branco. O menu vem na linha seguinte à pergunta. `.git` e `node_modules` não entram. O pai não copia a pasta de um filho. Arquivo gravado no destino sai em verde. Arquivo que sumiu da origem sai em amarelo, dizendo se ficou ou foi excluído. Falha de cópia sai em vermelho. O fim mostra os totais em azul claro. No terminal, a espera longa imprime pontos.

`repols backup <repo> --path <pasta>` grava o destino. `--unregister` tira a configuração e deixa a pasta. `--pause` e `--continue` pausam e retomam. `--all` atualiza os backups configurados que não estão pausados. `--quiet` não pergunta. Filho novo sem `--force` gera `WARN` e fica de fora.

No Windows, `repols backup schedule on` agenda `repols backup --all` no bloqueio da estação. `schedule off` remove essa tarefa. A configuração do backup é gravada antes dessa pergunta. Se o Agendador recusar com acesso negado, a mensagem pede para abrir o terminal como administrador e executar `repols backup schedule on`.

## template

`repols template` mostra o template em uso. Se o remoto tiver commit novo, pergunta `Exit`, `Skip`, `Pull`. `repols template --pull` traz sem perguntar. `--quiet` só informa, e com `--pull` traz.

`repols template install <repo>` entrega o template a um repo que ainda não tem versão. `repols template update <repo>` entrega a um repo atrasado. Sem repo e sem `--all`, dentro da pasta registrada, os dois usam esse repo. `repols template update --all` passa pelos atrasados. O menu é `Exit`, `Skip`, `Update`, `All (x)`. `All (x)` entrega aos que ainda faltam e não pergunta de novo. `--quiet` nesse lote exige `--force`. Um repo que recusou a versão atual aparece como `SKIP` e fica fora dessa conta. Se algum repo recebeu o template, o fim imprime uma vez o prompt para a IA. O prompt instrui a mesclagem dos arquivos do template, o tratamento do produto fim e dos sub-repositórios, pergunta ao usuário se a regra local vence em conflito, orienta o commit com `template_version`, pergunta se o usuário quer ativar ou desativar o CCIA, a validação de estrutura e conclui informando os benefícios do gerenciamento pelo repols. Ao entregar o template, o repols grava no `.managed-repo` a regra que pede à IA do repo dizer se o repo é novo ou se já tem conteúdo fim, o que disso vai para `core/`, e atualizar as referências nos objetos movidos e nos que ficam.

`repols template path <dir>` passa a usar essa pasta como template. Se ela não existir, o repols copia o template atual, com o git. Se ela já tiver a estrutura do template, só muda a referência. Se tiver outra estrutura, pergunta `Exit` ou `Replace`. `Replace` troca o conteúdo. `--copy` troca sem perguntar. `--reference` só aponta para uma pasta que já é o template. `repols template path --default` volta à pasta ao lado do `repols.json` e procura atualização nela. Instalação antiga sem essa pasta continua usando `%LOCALAPPDATA%\repols\template` ou `~/.local/share/repols/template`. `--quiet` não pergunta.

## release

`repols release --path <pasta>` grava a pasta comum do release local, cria a pasta se faltar e tenta colocá-la no PATH do usuário. Não executa script.

`repols release <repo>` vale para repo gerenciado cujo script de release exista em `core/scripts/` (`release.ps1` no Windows ou `release.sh` no Linux). Sem pasta gravada, o terminal pede o caminho pela mesma função de `--path`. `--quiet` sem pasta para e pede `--path`. O comando confere se a pasta ainda existe e se ainda está no PATH, chama `core/scripts/release.ps1` no Windows ou `core/scripts/release.sh` no Linux com `--local-dest`, e considera sucesso o código `0`. Sem o script, ou quando o esqueleto original falha, imprime a falha e o prompt para a IA do repo programar o script. O script deste repo copia o executável para essa pasta e copia `core/template` para `template` dentro dela.

`repols release` sem repositório, dentro da pasta de um repo registrado ou de uma subpasta, usa esse repo. Fora dessa pasta, mostra o `list` só com os repos cujo script de release já rodou. Se nenhum script ainda rodou, configura o caminho. Se o caminho já está gravado, mostra a ajuda de `repols release`.

## remove

`repols remove` lista os registrados. Depois da seleção, as opções são `cancel`, `remove from this list only` e `remove from this list and the config from the repo folder`. A segunda troca o `.managed-repo` por uma regra de saída. Não apaga a pasta do repo.
