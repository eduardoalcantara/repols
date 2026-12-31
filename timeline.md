# timeline.md — histórico evolutivo (cronológico reverso)

Entrada nova no topo.

## 2026-12-31 — repols open --admin (modo elevado)

Implementado o parâmetro `--admin` (ou `-a`) no comando `repols open`:
- `repols open <repo> --admin`: abre o editor padrão do repositório no modo elevado (como Administrador no Windows via PowerShell `Start-Process -Verb RunAs`, ou `sudo` no Linux).
- Funciona com ferramenta explícita (`repols open code <repo> --admin`) ou na pasta atual (`repols open --admin`).
- Coberto por testes unitários no parser da CLI e na preparação do comando.

## 2026-12-31 — implementação da spec 21 (Template 1.8.0)

A governança do Template sobe para a versão `1.8.0`:
- `template::deliver` gera o arquivo flag `.repols/template-update-pending` ao entregar templates atualizados.
- O template incorpora a seção `## Gatilho — Atualização de template` no `AGENTS.md`, orientando a IA a checar a existência do flag ou versão mais recente no início de cada turno e perguntar imediatamente ao usuário se deseja atualizar o template antes de atender o pedido.
- Suporte ao campo opcional `target_os` (`windows`, `linux`, `both`, outro) no modelo `.managed-repo` e em `ManagedData`, permitindo que o repositório descarte scripts e guias da plataforma não utilizada (`.ps1`/`tools-windows.md` ou `.sh`/`tools-linux.md`) e ajuste `min-tree.txt`.
- `template-changes.md` atualizado com o histórico da 1.8.0. Testes unitários atualizados. `cargo test --offline`: 205 testes.

## 2026-12-31 — acréscimos da spec 14: o script basta e prompt de release

`repols release` passa a rodar quando o repositório é gerenciado e o script da plataforma existe em `core/scripts/`, mesmo se `template_version` estiver vazio. Quando o script não existe ou quando falha por ainda ser o esqueleto original não preenchido do template, o comando exibe a falha e imprime um prompt para a IA do repositório programar `core/scripts/release.*` com `--local-dest`, perguntar o que compilar/mover e sair 0 em caso de sucesso. `cargo test --offline`: 203 testes.

## 2026-12-31 — novo texto do prompt para a IA do repo

O prompt exibido ao entregar o template a um repositório passa a abrir diretamente com a instrução `- Leia AGENTS.md e .managed-repo.`, orienta a perguntar ao usuário se a regra local vence em conflito, inclui a pergunta sobre ativar ou desativar o CCIA após o commit com `template_version`, e encerra explicando a necessidade e os benefícios da gestão pelo repols.

## 2026-12-29 — spec 20 e acréscimo da spec 14

A spec `specs/to-do/spec-20-estado-ja-feito.md` lista as mensagens que hoje saem `FALHA` quando o estado já está feito. A spec 14 passa a dizer que `repols release` exige o script em `core/scripts/`, sem exigir `template_version`. As duas implementações esperam o sim.

## 2026-12-26 — spec 19 da ajuda do comando e da escolha de backup

A spec `specs/to-do/spec-19-ajuda-e-backup.md` pede que `repols <comando> --help` baste para usar aquele comando. `repols list --backup` mostra quem já tem backup. `repols backup add <repo>` configura um repo. `repols backup add --decide` pergunta, um a um, pelos repos sem backup. A implementação espera o sim.

## 2026-12-26 — ajuda do comando sem as flags de instalação

`repols <comando> --help` lista as opções daquele comando e `--no-color`. `--install-path` e `--install-git` ficam só em `repols --help`. A spec 10 registra que `--default` e `--path` poderão ser usados juntos. Essa combinação ainda não está no código. A spec volta para `specs/doing/`. `cargo test --offline`: 202 testes.

## 2026-12-26 — tela de erro e ajuda no mesmo idioma

Toda tela, inclusive erro de parse, `--help` e `--version`, abre com o título no idioma da config. O erro de parse sai como `FALHA` / `FAIL`. A ajuda traduz os títulos do clap. Se o comando já imprimiu alguma linha, o `FALHA` começa com uma linha em branco. `cargo test --offline`: 202 testes.

## 2026-12-26 — specs 17 e 18 implementadas

O `.managed-repo` ganha `category`. `repols category add` registra a pasta. `repols list --sort category` agrupa, e `--category` filtra. O CLI e o modelo do arquivo passam a `0.6.0`. Na autoinstalação, sem git no PATH, o terminal pergunta se instala o git para baixar o template. O não deixa os dois de fora. `cargo test --offline`: 201 testes. A spec 17 fica em `specs/doing/` até o ensaio manual. A spec 18 vai para `specs/done/`.

## 2026-12-26 — spec 18 para instalar o git na autoinstalação

A spec `specs/to-do/spec-18-instalar-git.md` descreve a pergunta na autoinstalação do `repols.exe`. O texto avisa que o git é necessário para baixar o template. O sim instala o git e baixa o template. O não deixa os dois de fora. No Windows, o sim usa `winget`, ou `choco` quando ele já existe, ou a edição portátil. No Linux, usa o gerenciador da distribuição. A implementação espera o sim.

## 2026-12-26 — spec 17 de categoria

A spec `specs/to-do/spec-17-categoria.md` descreve o campo `category` no `.managed-repo`, o registro de pastas com `repols category add`, a troca de caminho com `repols category <cat> --path`, o `init --category` com pergunta e `Skip`, e a lista com `--sort category` e `--category`. A implementação espera o sim.

## 2026-12-26 — prompt do template explica o motivo da mudança

O prompt para colar na IA do repo que recebeu o template passa a abrir com o motivo: a mudança é necessária para o repols gerenciar esse repositório e trazer benefícios como centralização, ações em conjunto, backup, status de trabalho e as outras funções do repols.

## 2026-12-25 — barras da lista alinhadas nas colunas de git e de T

A lista reserva a largura do git mais largo e a da sigla de template mais larga. Linha sem `*`, com `R:!` ou com `G!` ganha espaços à direita. `T` ganha espaço à direita, e as barras de tasks começam na mesma coluna. O template entregue e ainda não aplicado pelo agente sai como `T*`, em amarelo. `T^` fica só para o atrasado.

## 2026-12-25 — repo repols no template 1.7.0

O `.managed-repo` passa a `template_version` `1.7.0`. A pasta `.repols/template/` fica na entrega `1.7.0`, sem os scripts de montagem. Os arquivos locais de ferramentas e o `readme` de `scripts/automation/` já não citavam a montagem e permaneceram.

## 2026-12-25 — scan diz quando ninguém foi iniciado

Depois de `Manage all` ou `Select`, se nenhum repositório de `Not Managed` foi iniciado e ninguém falhou, o `init` e o `scan` imprimem `No repository was started.`. `Exit` continua sem essa frase.

## 2026-12-25 — init pergunta se atualiza o template

Depois do registro, se o repositório já tem uma versão atrasada, o `init` pergunta se atualiza. Não pergunta para instalar e não falha pedindo `repols template update`. Em dia, ou com a versão em uso já entregue, não pergunta.

## 2026-12-25 — mini-repo sem os scripts de montagem

O mini-repo deixa de levar `assemble-mini-repo.ps1` e `assemble-mini-repo.sh`. O `readme` de `scripts/automation/` e os arquivos de ferramentas deixam de citar a montagem. O template passa a `1.7.0`.

## 2026-12-25 — release copia o template junto com o executável

`core/scripts/release.ps1` e `release.sh` compilam o `repols`, copiam o executável para `--local-dest` e copiam `core/template` para `--local-dest/template`, com o `.git`.

## 2026-12-25 — template ao lado da config na primeira execução

Na primeira execução, a pasta do template segue o `repols.json` escolhido. A chave `template` grava esse caminho e o mini-repo é baixado para lá. Instalação antiga sem a chave continua achando a pasta antiga em `%LOCALAPPDATA%\repols\template` ou `~/.local/share/repols/template` quando ela já existe.

## 2026-12-25 — init pergunta pelos repositórios filhos

Depois de registrar a pasta alvo, o `init` procura repositórios git dentro dela. Se há filho, lista `Managed` e `Not Managed` e, no terminal, pergunta como o `scan`. Fora do terminal, a lista aparece e os filhos não são iniciados.

## 2026-12-25 — entrega do template imprime o branco antes da frase

`report_delivery` passa a imprimir a linha em branco antes de `{repo} recebeu o template {versão} em .repols/template.` e antes da frase de falha. Os chamadores deixam de repetir essa linha.

## 2026-12-25 — init pergunta pasta ausente e separa o resultado do menu

Se `repols init <pasta>` aponta para uma pasta que não existe, o terminal pergunta se cria. `Sim` cria. `Não`, `Sair` e Esc param. Fora do terminal, a pasta não é criada. Depois do menu do git, o `OK` começa com uma linha em branco. Depois do menu do template, a frase de entrega também.

## 2026-12-25 — CCIA gravado antes do commit

Quando o turno inclui commit, o CCIA atual é gravado antes do commit e entra no mesmo commit. Depois do commit o CCIA não é gravado de novo. A regra entra neste repo e no template. O template passa a `1.6.0`.

## 2026-12-25 — título gerenciador de repositórios

A primeira linha de toda tela passa a `GERENCIADOR DE REPOSITÓRIOS` em `pt-br` e `REPOSITORY MANAGER` em `en`.

## 2026-12-25 — marcadores de linha em branco retirados

Os `$$...$$` saíram do código. Cada ponto que imprimia o marcador volta a imprimir a linha em branco. Nas telas sem pergunta isso já pode ser conferido. As telas com pergunta mantêm branco só antes da pergunta e ainda esperam o ensaio manual.

## 2026-12-25 — ajuda de cada comando

`repols backup --help` e os outros comandos deixam de repetir a ajuda geral. O CLI lê o comando pedido e imprime o uso e os parâmetros dele, no idioma da tela. Subcomandos como `backup schedule` e `template update` têm a própria ajuda. `show` e `repo` abrem a ajuda de `view`.

## 2026-12-25 — branco só antes da pergunta e da tela

O CLI deixa de imprimir uma linha em branco própria depois do título. A tela ou a pergunta abre essa linha. A pergunta não imprime branco depois de si, para duas perguntas não ficarem separadas por duas linhas.

## 2026-12-25 — CCIA sem repetir a resposta no chat

A resposta no chat sai uma vez. O CCIA é gravado antes dessa única resposta. Gravar o CCIA não abre outra resposta. A regra entra neste repo e no template. O template passa a `1.5.0`.

## 2026-12-25 — release depois de cada modificação

Depois de modificar este repositório, o agente executa `repols release`. O append do CCIA, sozinho, não dispara o release. A regra ficou em `rules.md`, `flow.md` e `AGENTS.md`.

## 2026-12-25 — regras de UI e correção do teste de backup

`rules-ui-ux.md` guarda as regras da tela. O título ficou só `MANAGED REPOSITORIES` / `REPOSITÓRIOS GERENCIADOS`. Blocos de várias linhas e perguntas começam com linha em branco. O fim da execução passa por `trailing_blank`. INFO azul, WARN amarelo, erro vermelho, menu ciano. No Windows, acesso negado ao criar a tarefa de bloqueio pede para abrir o terminal como administrador e executar `repols backup schedule on`. A config do backup grava antes dessa pergunta.

## 2026-12-25 — template 1.4.0 aplicado neste repo

O template instalado passou a 1.4.0 e foi reentregue em `.repols/template/`. A adaptação conservou o `AGENTS.md` local e o desenho com `specs/doing/`, sem recriar `specs/optional/`. O CCIA literal e o relatório em `reports/` entram nos documentos que ainda falavam em gravação relevante. `core/scripts/release.sh` faz no Linux o mesmo release que `release.ps1` faz no Windows.

## 2026-12-24 — specs implementadas com pendência em doing

As specs 11, 12, 14, 15 e 16 já estavam implementadas e ainda tinham pendência, em geral ensaio manual. Os arquivos foram para `specs/doing/`. `specs/to-do/` ficou sem spec de implementação.

## 2026-12-24 — legenda da lista em duas linhas

A legenda do `list` deixa de caber numa linha só. A primeira linha fica com as siglas de git. A segunda começa em `T template` e segue com `BK backup`. Sem template, a segunda linha começa em `BK backup`.

## 2026-12-24 — pasta atual e alvo `.`

Sem `<repo>`, dentro da pasta de um repo registrado ou de uma subpasta, o comando cabível usa esse repo. `.` e `..` viram o caminho da pasta atual ou da pasta acima e seguem a resolução de caminho. `repols init` sem caminho usa a pasta atual. Fora do registro, cada comando mantém o comportamento anterior sem alvo. A spec 15 continua em `specs/doing/` até o ensaio manual.

## 2026-12-24 — instalação do executável

Sem `repols.json` ao lado e sem config anterior da plataforma, o `repols` pergunta o local, copia o executável e grava a config. Pasta com `download` ou `document` no nome é recusada. `--install-path` instala sem pergunta. Config anterior em `%APPDATA%\repols\` ou `~/.config/repols/` dispensa a pergunta. A spec 16 continua em `specs/doing/` até o ensaio manual.

## 2026-12-24 — cabeçalho da tabela dos scripts

O cabeçalho da tabela dos scripts passa a ser `Script` e o nome do arquivo. `Campo` e `Valor` saem. A linha `Função` continua abaixo. A regra muda em `rules-scripts.md` e no template. O template passa a `1.4.0`.

## 2026-12-24 — release sem alvo e spec 15

`repols release` sem repositório, dentro da pasta registrada, usa esse repo. Fora dela, lista os repos cujo script já rodou; se nenhum rodou, configura o caminho; se o caminho já está gravado, mostra a ajuda. A spec 15 descreve o mesmo substituto de `<repo>` para os outros comandos cabíveis.

## 2026-12-24 — release.ps1 do repols

`core/scripts/release.ps1` compila o `repols` em release e copia o executável para `--local-dest`.

## 2026-12-24 — `repols release`

`repols release --path` grava a pasta comum. `repols release <repo>` exige repo gerenciado com template, confere disco e PATH, e executa `core/scripts/release.ps1` ou `release.sh` com `--local-dest`. O CLI e o `.managed-repo` passam a `0.5.0`. O template passa a `1.3.0` e entrega o esqueleto dos dois scripts. A spec 14 continua em `specs/to-do/` até o ensaio manual.

## 2026-12-24 — spec 14 do release pelo script do repo

A spec `specs/to-do/spec-14-cli-release.md` passa a descrever `repols release <repo>`. O comando vale para repo gerenciado que aderiu ao template, garante a pasta comum gravada com `--path`, confere disco e PATH, e executa `core/scripts/release.ps1` ou `release.sh` com `--local-dest`. Sucesso é código `0`. A regra entra no `.managed-repo`. Os textos são proposta. A implementação ainda não começou.

## 2026-12-24 — spec 14 do cli-release

A spec `specs/to-do/spec-14-cli-release.md` formaliza `repols cli-release <repo>`. O comando pergunta o arquivo de release, sugere o que achar no repo, copia para uma pasta comum gravada no `repols.json` e acrescenta essa pasta ao PATH do usuário. Os textos são proposta. A implementação ainda não começou.

## 2026-12-24 — tela da cópia do backup

A cópia lista o arquivo atualizado em verde, o arquivo sem gêmeo na origem em amarelo e a falha em vermelho. Os totais saem em azul claro. No terminal, mais de um segundo sem linha abre os pontos.

## 2026-12-23 — categorias de `R:\repos\` no plural

`devices`, `documents`, `objects` e `others` substituem o singular na spec 12, na ideia e em `create-disk-folders.ps1`. `R:\repos\` já estava com esses nomes. A taxonomia interna de `infra-local` fica para decisão posterior.

## 2026-12-23 — release do `repols` 0.4.0

`core/scripts/build.ps1` gerou `core/target/release/repols.exe`. A ajuda lista `archive` e `backup`. `repols archive` no release respondeu que não há repositório arquivado.

## 2026-12-23 — spec 12: árvore em `R:` e cache do pnpm

`create-disk-folders.ps1` criou `R:\repos\` e `R:\resources\`. `configure-cache-folders.ps1` gravou `storeDir` e `cacheDir` do pnpm em `R:\resources\cache\`. O script saiu com `FAIL` na conferência: `pnpm store path` devolve `R:\resources\cache\pnpm-store\v11`. O release do `repols` em `core/target/release/repols.exe` continua o de 2026-12-16, sem `archive` e sem `backup`.

## 2026-12-22 — spec 12: scripts do volume, sem formatar

Os scripts `create-disks.ps1`, `create-disk-folders.ps1` e `configure-cache-folders.ps1` estão em `scripts/infra/repo-disks/`. O ensaio listou os dois Samsung, recusou `--quiet` sem `--force` e parou pasta e cache sem `R:`. Os discos continuam RAW. A formatação espera confirmação nova.

## 2026-12-22 — spec 13: `repols archive`

`repols archive` lista os arquivados, `repols archive <repo>` move o repo e `--unarchive` devolve. `--path` grava a pasta. O `list` omite o arquivado e informa a quantidade. Testes e ensaio manual em pasta temporária.

## 2026-12-22 — spec 11: `repols backup`

O comando `repols backup` copia o repo gerenciado, grava a configuração no `repols.json` e cria `.bkpignore`. O `list` mostra `BK` e o `view` mostra a linha `backup`. Testes em pasta temporária e ensaio manual da cópia. `schedule on` e `schedule off` existem, mas neste processo o Agendador de Tarefas recusou a criação com acesso negado. A spec continua em `specs/to-do/`.

## 2026-12-22 — spec 12: só o pnpm muda de cache

A spec `specs/to-do/spec-12-volume-refs.md` e `scripts/infra/repo-disks/cache-manifest.md` passam a mover só o store e o cache do pnpm para `R:\resources\cache\`. O npm permanece no caminho padrão. nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as outras ferramentas ficam no caminho de origem. A implementação ainda não começou.

## 2026-12-22 — spec 12 em scripts e spec 13 do archive

A spec `specs/to-do/spec-12-volume-refs.md` passa o volume `R:` para três scripts em `scripts/infra/repo-disks/`: discos, pastas e caches. O manifesto das ferramentas está em `scripts/infra/repo-disks/cache-manifest.md`. A spec `specs/to-do/spec-13-archive.md` formaliza `repols archive`, `--unarchive` e `--path`. Os textos são proposta. A implementação ainda não começou.

## 2026-12-22 — spec 12 do volume ReFS

A spec `specs/to-do/spec-12-volume-refs.md` formaliza `repols volume` e `repols volume create`. A unidade é `R:`, rótulo `Repository`, ReFS, Dev Drive, integrity streams desligados, espelho dos dois Samsung. A árvore é `R:\repos\` e `R:\resources\`. Os textos são proposta. A implementação ainda não começou.

## 2026-12-22 — rótulo Repository e integrity streams desligados

A nota `ideas/organizacao-repos-refs.md` fecha o rótulo `Repository` e deixa integrity streams desligados. Ainda não é spec.

## 2026-12-22 — árvore de resources confirmada

A nota `ideas/organizacao-repos-refs.md` fecha `R:\resources\active-directory` e `R:\resources\cache\` com `npm`, `pnpm`, `maven` e `nvm`. Ainda não é spec. Faltam o rótulo de `R:` e os integrity streams do ReFS.

## 2026-12-22 — pasta das libs chama-se `cache`

A nota `ideas/organizacao-repos-refs.md` confirma o nome `cache`. Ainda não é spec. Faltam o caminho de `resources`/`cache`, o rótulo de `R:` e os integrity streams do ReFS.

## 2026-12-22 — `_scratch` fora da árvore

A nota `ideas/organizacao-repos-refs.md` tira `_scratch`. Ainda não é spec. Falta o nome da pasta das libs e o fechamento de `R:\resources\`.

## 2026-12-22 — os dois Samsung na placa-mãe

A nota `ideas/organizacao-repos-refs.md` registra os dois Samsung na placa-mãe, limpos e não inicializados. Os repositórios de `D:` ficam de fora desta tarefa. A pasta de arquivados fica para `archive --path`. Ainda não é spec. `R:\resources\` e `_scratch` continuam em aberto.

## 2026-12-22 — árvore em R:\repos e disco 2 no slot 3

A nota `ideas/organizacao-repos-refs.md` passa as categorias para `R:\repos\`, para um atalho no acesso rápido do Windows. O Samsung HP está no M.2 externo e, na próxima reinicialização, vai ao slot 3. As partições do Kingston ficam. O cache é só de libs de ferramenta. Ainda não é spec. O prefixo das auxiliares e o lugar de `active-directory` continuam em aberto.

## 2026-12-22 — discos do espelho ReFS medidos de novo

A nota `ideas/organizacao-repos-refs.md` registra o Windows no Kingston de 2 TB e os dois Samsung de 512 GB limpos e não inicializados: o Lenovo no NVMe interno e o HP no USB. Ainda não é spec. A árvore (`R:\` ou `R:\repos\`, `_` ou `.`) continua em aberto.

## 2026-12-22 — ideia de organização e espelho ReFS

A proposta de pastas, categorias e espelho ReFS ficou em `ideas/organizacao-repos-refs.md`. A unidade de repositórios será `R:`. O `repols` fica responsável por formatar os discos, ativar o Dev Drive, criar o espelhamento e criar o modelo de pastas. Ainda não é spec. O par de discos do espelho continua em aberto.

## 2026-12-20 — specs 08 e 09 em done

As specs 08 e 09 foram para `specs/done/`. O código das duas já estava feito. O CCIA de 2026-12-13 registra o mini-repo real no `mayte` e `repols template path` apontando para `core/template`. O `auditoria` aparece no CCIA no `browse` e na regra do CCIA. Continua pendente rodar `package.sh` e instalar o pacote numa máquina.

## 2026-12-19 — spec 11 de backup

A spec `specs/to-do/spec-11-backup.md` formaliza `repols backup`. A configuração fica no `repols.json`. A cópia guarda também o que está no `.gitignore`. Filho pede configuração própria. O `list` mostra `BK`. No Windows, `schedule on` agenda `--all` no bloqueio. Os textos da tela são proposta. A implementação ainda não começou.

## 2026-12-19 — ideia de backup

A conversa de backup de repositórios ficou em `ideas/backup-de-repositorios.md`. O comando recomendado é `repols backup`. A configuração fica no `repols.json`. `.git` e `node_modules` nunca entram. O `.bkpignore` nasce com `.venv/`, `target/`, `dist/` e `build/`. O `list` mostra `BK`. Filho pede configuração própria, e input em branco interrompe o registro. Arquivo sumido da fonte fica no destino, salvo escolha do repo. A varredura inclui todo `.git` aninhado, pasta ou arquivo com `gitdir` válido. Os parâmetros seguem o padrão GNU.

## 2026-12-19 — nota do usuário

A ficha chama de `agent-note` o campo `observacao`. `user-notes` é a nota do usuário, gravada no `repols.json` por `repols note <repo>`. Sem texto, o terminal pede a nota. Enter vazio pergunta se apaga a anterior. `--clear` apaga. Em `pt-br` os rótulos são `nota do agente` e `nota do usuário`.

## 2026-12-16 — browse

`repols browse <repo>` abre a pasta numa janela nova do Explorer. O caminho vai entre aspas: `explorer.exe /n,"<pasta>"`. `open` continua só no editor.

## 2026-12-15 — template 1.2.0

O mini-repo sobe para `1.2.0`. A seção `Sempre` do `AGENTS.md` já traz a gravação literal do CCIA ao fim do turno. Ela vale quando o gatilho do CCIA sai. O sim não apaga esse item. O não apaga.

## 2026-12-15 — CCIA no fim de cada turno

A seção `Sempre` do `AGENTS.md` manda gravar, ao fim do turno, o prompt literal e a resposta final literal. Não resumir, não inventar e não reconstituir depois. Não ler o arquivo antigo não dispensa gravar. Commit+Push exclusivo continua sem CCIA.

## 2026-12-15 — relatório pedido vai para reports

A regra do template manda gravar em `reports/` o relatório que o usuário pediu. O chat informa o caminho e não substitui o arquivo. Entrega material continua gerando relatório nessa pasta.

## 2026-12-15 — merge dos dois AGENTS.md

A regra do `.managed-repo` manda mesclar o `AGENTS.md` do repositório com `_AGENTS.md`. O texto do usuário permanece. Entram a regra do repols e as regras do template. Um repositório já usado não perde o arquivo.

## 2026-12-15 — init pergunta git e template

`repols init` ganha `--git`, `--no-git`, `--template` e `--no-template`. Sem `.git` e sem flag, o terminal pergunta se cria o repositório. Sem flag de template, pergunta se entrega. Fora do terminal, as duas perguntas só informam. `Exit` na pergunta do git para antes de registrar.

## 2026-12-15 — editor registrado pelo nome

`repols open atom --path <arquivo>` grava um editor que não está na lista fixa. `repols open atom <repo>` abre esse arquivo e passa a pasta. Sem caminho gravado, o nome continua desconhecido.

## 2026-12-15 — init com template

`repols init <pasta> --template` registra a pasta e entrega o template no mesmo comando. Sem a flag, o `init` continua só com o `.managed-repo`.

## 2026-12-13 — executável solto

Um `repols` sem `repols.json` na mesma pasta copia-se para a pasta da config, cria esse arquivo se ele não existir e acrescenta a pasta ao PATH do usuário. Sem permissão para o PATH, pede administrador no Windows ou `sudo` no Linux e não copia. Com git, baixa o template. `repols template` faz a mesma busca quando a pasta ainda não está lá. O binário gerado dentro do repositório não segue esse caminho.

## 2026-12-13 — template na instalação

Sem `template.zip`, `install.ps1` e `install.sh` clonam `https://github.com/eduardoalcantara/repols-template.git`. Com o zip, depois da extração, comparam o commit local com o remoto e fazem `git pull --ff-only` quando a cópia está atrás. Se o git, a rede ou o fast-forward não estiverem disponíveis, a cópia extraída permanece e a instalação termina.

## 2026-12-13 — idioma da tela

`repols lang en` e `repols lang pt-br` gravam a escolha em `repols.json`. Sem essa escolha, o terminal pergunta antes do título. Os rótulos saem de `core/src/text/en.rs` ou `core/src/text/pt_br.rs`.

## 2026-12-13 — detecção de ausência do .managed-repo e remove com argumento

Repos registrados cuja pasta existe mas não contém `.managed-repo` passam a ser tratados como `NOT FOUND` pelo `list`, `view` e `scan`, acionando a pergunta de remoção do registro. O comando `repols remove <alvo>` agora aceita argumento opcional de repositório para remoção direta sem menu interativo.

## 2026-12-13 — linha em branco no list e no scan

No terminal, os comandos `list` e `scan` passam a imprimir uma quebra de linha extra ao final antes de sair, mantendo a linha em branco de respiro entre a saída do programa e o prompt do terminal.

## 2026-12-13 — melhoria visual nas perguntas e opções de resposta

As linhas de pergunta passam a ser exibidas sempre em branco claro (`\u{1b}[97m`). Na linha de opções (menus horizontais de ações), a opção selecionada fica destacada com fundo em vermelho claro e texto em branco claro, enquanto as opções não selecionadas mantêm fundo padrão e texto em vermelho claro.

## 2026-12-13 — regra de produto preserva repositórios filhos

A regra de conteúdo fim no `.managed-repo` e no template 1.1.0 explicita que repositórios filhos (pastas com `.git` próprio) são autônomos e não devem ser movidos ou alterados sem pergunta e confirmação explícita do usuário.

## 2026-12-13 — prompt na ficha

O `prompt` longo da ficha cabe na linha e termina em `...`. `repols view <repo> --last-prompt` imprime o texto inteiro.

## 2026-12-13 — regra no .managed-repo

Ao entregar o template, o repols grava no `.managed-repo` a regra de conteúdo fim. A IA do repo lê esse arquivo.

## 2026-12-13 — template 1.1.0

A seção `1.1.0` de `template-changes.md` pede à IA do repo que diga se o repo é novo ou se já tem conteúdo fim. Se já tem, ela define o que vai para `core/` e atualiza as referências nos objetos movidos e nos que ficam.

## 2026-12-13 — linha em branco no view

No terminal, o `view` imprime uma quebra a mais antes de sair. Fora do terminal, a linha continua vindo de `trailing_blank`.

## 2026-12-13 — All e um prompt

A pergunta de atualização do `.managed-repo` e a de template atrasado ganham `All (x)`. O prompt para a IA sai uma vez quando ao menos um repo foi gravado.

## 2026-12-13 — modelo 0.4.0

O CLI e o `.managed-repo` passam a `0.4.0`. A seção 2 ganha `llm`. A IA grava o modelo que respondeu o prompt. Se a escolha foi auto, grava o modelo que de fato respondeu.

## 2026-12-13 — remote vazio

Sem URL de remoto, a ficha mostra `none` na linha `remote`.

## 2026-12-13 — notes na ficha

A ficha chama de `notes` o campo `observacao` do `.managed-repo`. O nome no arquivo continua `observacao`.

## 2026-12-13 — tasks vazio

Sem task, a ficha mostra `none` no lugar da linha vazia.

## 2026-12-13 — readme não é task

`readme.md` dentro de `to-do`, `doing` ou `done` deixa de contar como task. No mayte, `specs/to-do/readme.md` e `specs/done/readme.md` eram o `1 to-do, 1 done`.

## 2026-12-13 — coluna do root e prompt da IA

No `view`, o grupo com mais itens da raiz fica na primeira coluna. Empate deixa as pastas. Depois de gravar um `.managed-repo` ou entregar o template, o fim da execução imprime um prompt para colar na IA daquele repo.

## 2026-12-13 — caminho do editor

`repols open <ferramenta> --path <executável>` grava o arquivo usado quando a ferramenta não está no PATH. Nesta máquina o app é `D:\app\dev\cursor\Cursor.exe`. O comando `cursor` é `D:\app\dev\cursor\resources\app\bin\cursor.cmd`.

## 2026-12-13 — abrir o repo

`repols open --default <ferramenta>` grava `cursor`, `grok`, `code`, `codex` ou `claude`. `repols open <repo>` abre com essa ferramenta. `repols open <ferramenta> <repo>` vale só nessa vez.

## 2026-12-13 — template ainda não aplicado

A linha `template` do `view`, quando `template_version` está vazio, diz `{versão} (not implemented)`.

## 2026-12-13 — modelo 0.3.0

O CLI e o `.managed-repo` passam a `0.3.0`. Aceitar a atualização de um arquivo sem `implemented_version` grava um arquivo novo, sem a frase de `observacao`. Arquivo que já tem `implemented_version` continua só trocando as regras.

## 2026-12-13 — implementação do modelo

`.managed-repo` ganha `implemented` e `implemented_version`. `implemented` nasce `false` e não volta. O `view` mostra `(not implemented)` ou `(implemented {versão})` quando `implemented_version` é menor que `version`. A seção 1 manda a IA preencher os dois. Arquivo já em `0.2.0` só recebe essas frases na próxima subida do modelo.

## 2026-12-13 — legenda do template

A legenda da lista nomeia o `T`: `T template up to date, T^ outdated, T? no version, T! not used`.

## 2026-12-13 — duas perguntas de atualização

A pergunta do `.managed-repo` diz `needs a management update from {from} to {to}`. A do template atrasado já dizia `needs a template update from {from} to {to}`.

## 2026-12-13 — mini-repo no remoto

O mini-repo em `core/template` foi enviado para `https://github.com/eduardoalcantara/repols-template.git`, commit `f59b515`, sem o `LICENSE` da raiz. `repols template path` aponta para essa pasta. O repols apaga `LICENSE`, `LICENSE.md`, `_LICENSE` e `_LICENSE.md` da raiz quando usa o mini-repo, e não os copia para `.repols/template/`.

## 2026-12-13 — remoto do mini-repo

`core/template` usa o remoto `https://github.com/eduardoalcantara/repols-template.git`. O endereço também está em `core/readme.md`. A pasta ainda não tem commit.

## 2026-12-13 — validação, table-cli e scripts

A validação da árvore roda depois de implementar o template e depois de cada atualização. O `table-cli` é pergunta no início, com o repositório `https://github.com/eduardoalcantara/table-cli.git`. Modo ativo e passivo fica na regra de script do template, não no produto de cada repo.

## 2026-12-13 — prompt para a IA do template

A cola para o repo do template implementar a montagem do mini-repo está em `prompts/prompt-ia-template-montagem-minirepo.md`.

## 2026-12-13 — ensaio manual e spec do mini-repo

A lista de ensaio das specs 07, 08 e 09 está em `reports/ensaio-manual-2026-12-13.md`. A spec para o script de montagem fica no repo do template. A cópia para levar está em `prompts/spec-montagem-minirepo-para-o-template.md`. O repols não passa a ser o dono do template.

## 2026-12-13 — `template path` no binário

`repols template path` grava ou apaga a chave `template`. A cópia leva o `.git`. Pasta que já tem a estrutura só muda a referência. Fora dela, a pergunta é `Exit` ou `Replace`.

## 2026-12-13 — spec 09, caminho do template

A nota `ideas/caminho-do-template.md` virou `specs/to-do/spec-09-caminho-do-template.md`. `repols template path` grava ou apaga a chave `template`.

## 2026-12-13 — referência só no padrão do template

Pasta fora da estrutura do mini-repo não vira referência. A pergunta oferece `Replace` ou `Exit`. `--reference` nessa pasta para.

## 2026-12-13 — textos do caminho do template

Pasta ausente copia. `--copy` substitui sem perguntar quando a estrutura não bate. `--reference` só aponta. `--default` apaga a chave e deixa a pasta. A pergunta é `{path} does not match the template. Do you want to: ` com `Exit`, `Reference`, `Replace`.

## 2026-12-13 — pasta de destino do template

Os parâmetros do caminho customizado são `repols template path`, `--copy`, `--reference` e `--default`. Pasta que já tem a estrutura do mini-repo só muda a referência. Pasta com outra estrutura pergunta se substitui o conteúdo.

## 2026-12-13 — cópia do template com git

A cópia do mini-repo para o caminho customizado inclui o `.git`. Ao voltar à pasta padrão, o repols procura atualização nela com o mesmo `git ls-remote` de `repols template`.

## 2026-12-13 — caminho customizado do template

Nota em `ideas/caminho-do-template.md`. Ao apontar outro lugar para o mini-repo, o repols pergunta se copia ou só muda a referência, e parâmetros fazem cada escolha sem perguntar. Outro parâmetro volta à pasta padrão. Ainda não é spec.

## 2026-12-13 — view e template no binário

`repols view` (aliases `show` e `repo`) mostra a ficha. `repols template` mostra o template, traz com `--pull` e entrega com `install` e `update`. A spec 07 foi para `specs/done/`. A spec 08 continua em `specs/to-do/` até o remoto real e a instalação do pacote.

## 2026-12-13 — pastas na detecção do template

A lista de comparação da spec 08 ganhou as pastas `core/`, `docs/`, `specs/` e `scripts/`. "Sem versão" exige os nove arquivos e as quatro pastas.

## 2026-12-13 — specs 07 e 08 fechadas

Todas as propostas confirmadas. A recusa de template vale até a versão do template em uso subir. `template install|update` dentro de `template`, com `update --all`. `view` ganha o alias `show`, `--fetch` e `--quiet`. A regra "Modos ativo e passivo do CLI" entrou em `rules.md`.

## 2026-12-13 — template: nomes, recusa e modos

Os arquivos de controle do mini-repo são `.template-version` e `template-changes.md`. No `view`, a recusa da pergunta de template fica gravada no `repols.json` e a pergunta não volta. Cada ação de template tem modo passivo (o repols pergunta) e ativo (`repols template --pull`, `install <repo>`, `update <repo>`).

## 2026-12-13 — spec 08 com as decisões

O mini-repo fica em `core/template/` e é montado por um script do template original, que já põe o `_`. O pacote leva o mini-repo com `.git`, e o repols instalado guarda a pasta descompactada para comparar commits. O `.managed-repo` continua `0.2.0` e ganha `template_version`. O `list` ganha uma sigla de template. A detecção de repo antigo olha nove arquivos.

## 2026-12-13 — spec 08: template governado

Escrita em `specs/to-do/spec-08-template-governado.md`: mini-repo do template, pacote de instalação com executável e template zipado, detecção da versão em cada repo e entrega em `.repols/template/` com prefixo `_`. A spec 07 ganhou a linha e a pergunta de template, e corrigiu a quebra de linha (`--wrap` ou `--max-col-width`). Há decisões pendentes listadas na spec 08.

## 2026-12-13 — ideia: template governado pelo repols

Registrada em `ideas/melhorar-repo.md`. O mini-repo do template fica numa pasta `template/` com git e remoto próprios, fora do binário. O repols copia o mini-repo completo para `.repols/template/` no repo alvo, e a IA do repo aplica. Não é spec.

## 2026-12-13 — spec 07: comando view

Escrita em `specs/to-do/spec-07-comando-view.md`. Ficha detalhada do repositório em tabela chave/valor nativa de duas colunas, listagem em duas colunas da raiz (`ROOT`) e perguntas interativas no fechamento.

## 2026-12-12 — nome amarelo e Update por último

O menu de atualizar o `.managed-repo` é `Exit`, `Skip`, `Update`. Na lista e na lista `Managed` do `scan`, o nome do repo atrasado fica amarelo.

## 2026-12-12 — a pergunta diz as versões

A pergunta amarela de atualizar o `.managed-repo` diz de qual versão para qual: `needs an update from 0.1.0 to 0.2.0`.

## 2026-12-12 — to-do: melhorar o repo

Nota em `ideas/melhorar-repo.md`. No futuro, o repols poderá melhorar o repo com boas práticas ainda não definidas. Não é spec.

## 2026-12-12 — fluxo interno em docs

`rules.md` passa a exigir o fluxo do programa em `docs/*_flow.md`, com guias separados para quem usa, quem altera o código e a IA. `flow.md` continua sendo só a sequência do agente. Os primeiros fluxos do repols estão em `docs/`.

## 2026-12-12 — observacao no .managed-repo

A versão continua `0.2.0`. A atualização grava em `observacao` que o modelo foi de uma versão para outra, com a data. A regra manda a IA ler esse texto e preencher os campos vazios. Uma frase igual não se repete.

## 2026-12-12 — pergunta de versão em amarelo

A pergunta de atualizar o `.managed-repo` fica amarela. O vermelho continua no `NOT FOUND`.

## 2026-12-12 — NOT FOUND e versão 0.2.0

Um caminho registrado que não é mais pasta continua na lista, em vermelho, com status `NOT FOUND` e sem git nem tasks. No fim do `list` e do `scan`, um `.managed-repo` antigo pergunta `Exit`, `Update` ou `Skip`, um por vez. A versão do arquivo passa a `0.2.0` e as regras pedem `stack` e `description`. O que já estava preenchido permanece.

## 2026-12-12 — uma linha em branco no terminal

A última linha da tela já fecha sozinha. No terminal, a linha em branco do fim do programa aparecia como a segunda. Essa linha fica só quando a saída não é um terminal.

## 2026-12-12 — uma linha em branco

A ajuda sem comando já traz a quebra final. O `println!` em cima dela, somado ao fim do programa, deixava duas linhas em branco.

## 2026-12-12 — GX

`GX` é o remoto fora de GitHub e GitLab. `G2` fica para o repo que tem os dois.

## 2026-12-12 — legenda das siglas

O `list` fecha com uma linha que explica `GH`, `GL`, `G2`, `G!`, `R:!`, `R:`, `L:`, `-` e `*`.

## 2026-12-12 — espaço entre os grupos

A linha ganha um espaço a mais entre data e nome, status e git. Entre o git e as barras continua um espaço.

## 2026-12-12 — barras no fim

A coluna de tasks passa a ser a última. A coluna de git fica entre o status e as barras.

## 2026-12-12 — --no-color

`--no-color` tira a cor em qualquer comando, antes ou depois do nome. As barras mostram a largura com `|`.

## 2026-12-12 — amarelo e barras sem fundo

A barra de to-do usa amarelo básico. Sem cor (`NO_COLOR`, saída redirecionada ou `TERM=dumb`), o vazio da barra vira `|`, e o espaço antes e depois do texto permanece.

## 2026-12-12 — marcador e barras

`Exit` é a primeira opção do aviso de caminho ausente. O item marcado usa `»`. As barras de to-do, doing e done ficam coladas e dividem todo o espaço livre.

## 2026-12-12 — aviso vermelho

O caminho ausente aparece em vermelho: `was not found. Do you want to:`.

## 2026-12-12 — caminho sumido

No fim do `list` e do `scan`, cada caminho do registro que não é mais uma pasta pergunta `Remove`, `Maintain` ou `Exit`. O destaque começa em `Exit`. `Remove` tira só o registro.

## 2026-12-12 — rótulos do scan

O menu do scan é `Exit`, `Select repos from list above` e `Manage all repos above`. A contagem de quem está de fora se chama `Not Managed`.

## 2026-12-12 — menu e rótulo da barra

Uma linha em branco separa a lista do menu. No `remove` e no `scan`, outra linha em branco fica depois da opção escolhida, antes do resultado. A barra curta mostra `7 to-do` antes de cair para `7`.

## 2026-12-12 — remove

`repols remove` marca repos na lista e confirma com `cancel`, `remove from this list only` ou `remove from this list and the config from the repo folder`. A segunda opção troca o `.managed-repo` por uma regra pedindo para apagar o arquivo e as regras que apontam para ele.

## 2026-12-11 — data no init

O `list` não varre mais o disco. Sem commit e com `updated_at` vazio, o `init` grava nesse campo a data do arquivo mais recente, antes de criar o `.managed-repo` e de alterar os arquivos de agente. Um campo já preenchido permanece. Um commit deixa o campo vazio.

## 2026-12-11 — lista: data e barras

Toda saída termina com uma linha em branco. Sem data no `.managed-repo` e sem commit, a data vem do arquivo mais recente, fora de `.git`, `node_modules` e `target`. As barras dividem o espaço na proporção das tasks, já descontado o espaço entre elas.

## 2026-12-11 — texto do resultado

Sucesso: caminho completo em verde e ` is now managed by me.` Falha: caminho em vermelho e ` could not be managed because:`, com o motivo na linha seguinte entre `[]`.

## 2026-12-11 — resultado da inicialização

Cada repositório inicializado aparece na hora: verde se deu certo, vermelho se falhou, com o motivo na linha seguinte. O `OK` único saiu.

## 2026-12-11 — scan: caminho, menu e ESC

O `\\?\` sai do caminho mostrado. O item marcado leva espaço antes e depois, na mesma cor. `Select` reescreve a mesma lista. ESC sai da lista e do menu. Sair deixa uma linha em branco, sem `OK`.

## 2026-12-11 — menu, pontos e inglês

O `scan` escolhe com setas: Exit, Manage all e Select na horizontal; a lista de repositórios na vertical, espaço marca, Enter confirma. Um `.` por segundo ocupa a linha de baixo do cabeçalho enquanto `list` ou `scan` preparam a lista. O texto do executável e dos scripts de produto passou para inglês.

## 2026-12-11 — cabeçalho em toda tela

A primeira linha de toda saída do `repols` é `MANAGED REPOSITORIES by Eduardo Alcântara`, com uma linha em branco em seguida. Antes isso só aparecia no `list`.

## 2026-12-11 — spec 06

Scripts de build, teste e instalação em PowerShell e Bash. O `.ps1` compilou, testou, instalou e desinstalou. O `.sh` não rodou neste shell. Relatório em `reports/validacao-2026-12-11.md`. Ciclo inicial fechado.

## 2026-12-11 — spec 03

`init`, `scan` e `update`. A regra entra por acréscimo. O `update` preserva a seção 2. Testes em pasta temporária; irmãos de `core/tool` não foram inicializados. Spec em `specs/done/`.

## 2026-12-11 — spec 05

`repols list` mede a largura, não corta o nome e encolhe as barras. `--sort` padrão `updated`; `--fetch` desligado. Spec em `specs/done/`.

## 2026-12-11 — spec 04

Coleta de git sem `fetch` por padrão, contagem recursiva de tasks e status por dias. Host fora de GitHub/GitLab, ou os dois, fica `G2`. Spec em `specs/done/`.

## 2026-12-11 — spec 02

Formato TOML do `.managed-repo`, leitura da seção 2 vazia, criação única e `needs_update`. Spec em `specs/done/`.

## 2026-12-11 — spec 01

Núcleo Rust em `/core`: domínio sem IO, config `repols/repols.json`, ajuda sem parâmetros. Testes verdes. Spec em `specs/done/`.

## 2026-12-11 — specs de implementação

Confirmado: o repols escreve o `.managed-repo` uma vez e depois só lê; sem remoto `R:!`; sem `.git` `G!`. Escritas as specs em `specs/to-do/`: `spec-repols.md` (macro) e `spec-01` a `spec-06`. Stack Rust e git via binário `git` como padrão. Nenhuma implementação ainda.

## 2026-12-11 — decisões do contrato (turno 9)

Task é um arquivo em pasta de estado, contado recursivamente; contêiner `specs/` ou `tasks/`; rótulo `tasks`. Timestamp `now()` ao fim da tarefa, com campos à la `.prompt-status`. `.managed-repo` versionado e atualizado antes do commit. Status customizado por opt-in, regras no próprio repo. Remoto lido ao vivo do git. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — tela do terminal e remoto

Desenho da lista no terminal em `ideas/visual-terminal.md`. Remoto deste repositório: `https://github.com/eduardoalcantara/repols.git`. Nenhuma spec.

## 2026-12-11 — compatibilidade sem destruir o repo

A tabela usa todos os arquivos da pesquisa. Ao achar um ou mais, o CLI acrescenta a regra de usar também o `.managed-repo` como arquivo de regras. Não move nem apaga o que já está. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — pesquisa dos arquivos de agente

Catálogo do arquivo de regras dos agentes mais citados, com fonte. Detalhe em `ideas/pesquisa-arquivos-de-agente.md`. Não escolhe quais a tabela de compatibilidade migra. Nenhuma spec.

## 2026-12-11 — compatibilidade do AGENTS.md

Tabela de compatibilidade: sem `AGENTS.md`, procura `.cursorrules`, `CLAUDE.md` ou outro arquivo conhecido de agente; cria o `AGENTS.md`, move as regras e deixa no arquivo anterior só o ponteiro. No final do `AGENTS.md`, novo ou já existente, entra a regra de ler e obedecer o `.managed-repo`. Repo sem git inicializado usa a sigla `G!`. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — procura, host e versão

Coluna `GH`/`GL`. Comando de procura recursiva no disco ou numa pasta: absorve quem já tem `.managed-repo`, mostra quem não tem, e no final pergunta se termina, se inicializa todos os de fora ou se a escolha é ticada na lista. `.managed-repo` leva versão alinhada ao CLI, com função para atualizar as regras. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — contrato em formação anotado

`init` cria `.managed-repo`, uma regra no `AGENTS.md` do alvo e uma entrada no config do repols. O arquivo tem regras de compatibilidade e dados preenchidos pela IA. Detalhe em `ideas/contrato-managed-repo.md`. Parte visual ainda não discutida. Nenhuma spec.

## 2026-12-11 — visão global e brainstorm

Objetivo ajustado: visão global dos repositórios locais assistidos por IA, como irmão dos sub-repos de `core/tool`. Validação de árvore só quando o usuário pedir. Brainstorm aberto em quatro assuntos (contrato por repo, o que mostrar, como mostrar, ativo ou passivo). Nenhuma spec.

## 2026-12-11 — CCIA ligado e identidade inicial

A pedido, CCIA fica ligado neste repositório. Nome e propósito inicial registrados: repols (repository ls). Detalhes da CLI ficam para a conversa seguinte. Nenhuma spec e nenhuma implementação.

## 2026-12-11 — saiu do modo template

Saiu do modo template porque o nome da pasta raiz não contém `template`.
