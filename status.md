# status.md — snapshot do estado atual

Pendências e estado deste repositório.

## Última atualização

2026-12-31

## Resumo do estado atual

Repositório fora do modo template. CCIA ligado. Objetivo: visão global dos repositórios locais assistidos por IA. Irmão dos sub-repos de `core/tool`.

A validação de árvore (`validate-structure.ps1` / `.sh`) só roda quando o usuário pedir. A da inicialização já foi feita.

Especificações escritas em `specs/to-do/` (turno 11): `spec-repols.md` (macro) e filhas `spec-01` a `spec-06`. Fonte do escopo: `ideas/contrato-managed-repo.md` e `ideas/visual-terminal.md`. Remoto: `https://github.com/eduardoalcantara/repols.git`.

Decisões fechadas: repols escreve o `.managed-repo` uma só vez (na criação) e depois só lê; sem remoto no repo → `R:!`; sem `.git` → `G!`; task = um arquivo em pasta de estado (recursivo), contêiner `specs/` ou `tasks/`, rótulo `tasks`; timestamp `now()` ao fim da tarefa, campos à la `.prompt-status`; campo vazio cai para a data do último commit, `NO INFO` só sem data e sem git; `.managed-repo` versionado e atualizado antes do commit; status customizado por opt-in; barra extra só se mapeada a um dos três estados.

Padrões confirmados na execução: stack Rust; git lido via binário `git`; `list` sem `fetch` por padrão, com `--fetch` opcional; ordem `--sort`; subcomando de procura `scan`; os dois hosts no mesmo repo usam `G2`; remoto fora de GitHub e GitLab usa `GX`.

Spec 01 concluída e em `specs/done/`: núcleo Rust, domínio sem IO, config e ajuda sem parâmetros. `cargo test` verde com a toolchain GNU (`+stable-x86_64-pc-windows-gnu`); a toolchain MSVC padrão deste shell não achou `kernel32.lib`. O host não reconhecido no domínio é `GitHost::Other`, sigla `G2`.

Spec 02 concluída e em `specs/done/`: `.managed-repo` em TOML, leitura tolerante à seção 2 vazia, `create` como única escrita, `needs_update`.

Spec 04 concluída e em `specs/done/`: git via binário, contagem recursiva, status por dias com fallback para o último commit. `list` ainda não busca (`fetch` só quando pedido). Leitura só de leitura do irmão `table-cli` coberta por teste; os irmãos não foram inicializados.

Spec 05 concluída e em `specs/done/`: `repols list` com `--sort` (padrão `updated`) e `--fetch` desligado. Larguras diferentes cobertas por teste com largura injetada. O `list` no terminal real só mostrou o cabeçalho: o config ainda não tem repositórios, e o terminal não foi redimensionado à mão.

Spec 03 concluída e em `specs/done/`: `init`, `scan` e `update`. O `update` troca só a seção 1. Testes em pasta temporária, com config temporário. Os irmãos de `core/tool` não foram inicializados. A procura no disco inteiro não foi executada.

Spec 06 concluída e em `specs/done/`: `build`, `test` e `install` em `.ps1` e `.sh`. Nesta máquina rodou o `.ps1`, incluindo instalação e desinstalação. O relatório está em `reports/validacao-2026-12-11.md`.

O ciclo inicial está fechado. A macro também está em `specs/done/`.

Toda saída termina com uma linha em branco. No terminal essa linha é a quebra que já fecha a última linha da tela; fora do terminal, o fim do programa imprime a linha. Sem commit e com `updated_at` vazio, o `init` grava nesse campo a data do arquivo mais recente. O `list` só lê. As barras ocupam a fatia proporcional das tasks. `remove` tira repos da lista e, na outra opção, troca o `.managed-repo` por uma regra de saída. A lista e o menu ficam separados por uma linha em branco. O resultado do scan também. O menu do scan é `Exit`, `Select repos from list above` e `Manage all repos above`. A contagem de fora se chama `Not Managed`. No fim do `list` e do `scan`, um caminho que não é mais pasta pergunta `Remove`, `Maintain` ou `Exit`. A barra curta guarda o estado (`7 to-do`) e só então cai para o número. A coluna de tasks é a última; a de git fica antes dela. Há um espaço a mais entre data e nome, status e git. Entre o git e as barras fica um espaço. O `list` termina com a legenda das siglas de git. `GX` é o remoto fora de GitHub e GitLab. `G2` fica para os dois no mesmo repo. Um caminho que não é mais pasta aparece na lista em vermelho, com status `NOT FOUND` e sem os dados que a pasta não tem mais como entregar. A versão do `.managed-repo` é `0.3.0`. As regras pedem `stack` e `description` em poucas palavras. `observacao` é do repols: na atualização ele grava que o modelo mudou de uma versão para outra, com a data, e a IA lê isso para preencher os campos vazios. No fim do `list` e do `scan`, cada arquivo antigo pergunta se atualiza, um por vez, em amarelo, dizendo de qual versão para qual (`needs a management update from 0.2.0 to 0.3.0`). O menu é `Exit`, `Skip`, `Update`. O nome desse repo fica amarelo na lista e na lista `Managed` do `scan`. Arquivo sem `implemented_version` é trocado por inteiro. Nos outros, a seção 2 preenchida fica. Na ficha, as siglas de git saem por extenso. O fluxo de cada área do programa está em `docs/*_flow.md`. Quem usa lê `docs/usuario.md`, quem altera o código lê `docs/tecnica.md`, e a IA começa por `docs/ia.md`. Esses arquivos se atualizam no mesmo trabalho que muda o comportamento. `repols open <repo>` abre o repo na ferramenta gravada com `repols open --default <ferramenta>`. `repols open <ferramenta> <repo>` abre só essa vez. `repols open <ferramenta> --path <executável>` grava o arquivo quando ele não está no PATH. `repols browse <repo>` abre a pasta numa janela nova do Explorer. Na ficha, `agent-note` é o campo `observacao`. `repols note <repo>` grava a nota do usuário no `repols.json`, e o `view` mostra essa nota em `user-notes`.

## Tarefas concluídas

- 2026-12-31: implementado o parâmetro `repols open <repo> --admin` (ou `-a`) para iniciar o editor no modo elevado (Administrador via PowerShell `Start-Process -Verb RunAs` no Windows, ou `sudo` no Linux). Coberto com testes no parser da CLI e no módulo `open`.
- 2026-12-31: spec 21 implementada no crate e na governança do template. Template passa a `1.8.0`. Inclusão do flag `.repols/template-update-pending` na entrega do template, gatilho explícito no `AGENTS.md` para priorizar a atualização do template, e suporte ao campo `target_os` (`windows`, `linux`, `both`, outro) no `.managed-repo` e em `ManagedData`. `cargo test --offline`: 205 testes.
- 2026-12-29: spec 20 escrita em `specs/to-do/spec-20-estado-ja-feito.md`. Estado já feito deixa de ser `FALHA`. A implementação espera o sim.
- 2026-12-31: implementados os acréscimos da spec 14: `repols release` passa a rodar quando o script existe mesmo sem `template_version`, e quando o script não existe ou falha por ser o esqueleto original não preenchido, o repols imprime o prompt para que a IA do repo alvo programe `core/scripts/release.*` com `--local-dest`. `cargo test --offline`: 203 testes.
- 2026-12-31: o prompt impresso para a IA do repo que recebe o template passa a abrir com as instruções (- Leia AGENTS.md...), inclui a pergunta ao usuário sobre ativar ou desativar o CCIA, pergunta se a regra local vence em conflito, e traz no final a explicação sobre o gerenciamento pelo repols e seus benefícios.
- 2026-12-29: a spec 14 ganhou o acréscimo de que o script em `core/scripts/` basta para `repols release`. A implementação espera o sim.
- 2026-12-26: spec 19 escrita em `specs/to-do/spec-19-ajuda-e-backup.md`. A ajuda de cada comando, `repols list --backup` e `repols backup add --decide` esperam o sim para implementar.
- 2026-12-26: a ajuda de cada comando deixa de listar `--install-path` e `--install-git`. `repols --help` continua listando as duas. A spec 10 voltou para `specs/doing/` com o acréscimo de `--default` junto com `--path`. Essa combinação ainda não está no código. `cargo test --offline`: 202 testes.
- 2026-12-26: a tela de erro, da ajuda e de `--version` abre com o título no idioma da config. Erro de parse sai como `FALHA` / `FAIL`. A ajuda traduz `Uso`, `Argumentos`, `Opções` e `Comandos`. Se o corpo já começou, o `FALHA` ganha uma linha em branco. `cargo test --offline`: 202 testes.
- 2026-12-26: spec 18 implementada. Na autoinstalação, sem git no PATH, o terminal pergunta se instala o git, avisando que ele é necessário para baixar o template. O sim instala e baixa. O não deixa os dois de fora. `cargo test --offline`: 201 testes. A spec está em `specs/done/`.
- 2026-12-26: spec 17 implementada no crate. Campo `category`, `repols category`, `init --category` e `list --sort category` / `--category`. CLI e `.managed-repo` em `0.6.0`. A spec está em `specs/doing/` até o ensaio manual.
- 2026-12-26: o prompt para a IA do repo que recebeu o template começa dizendo que a mudança é necessária para o repols gerenciar o repositório e trazer benefícios como centralização, ações em conjunto, backup, status de trabalho e as outras funções do repols.
- 2026-12-25: na lista, a coluna de git usa a largura do git mais largo, e a coluna da sigla de template usa a largura da sigla mais larga, para as barras de tasks alinharem. O template entregue e ainda não aplicado sai como `T*`.
- 2026-12-25: este repo gravou `template_version` `1.7.0`. A `1.7.0` não pedia mudança nos arquivos locais: os scripts de montagem e as citações já não estavam aqui.
- 2026-12-25: depois de `Manage all` ou `Select` sem repositório iniciado, o `init` e o `scan` dizem `Nenhum repositório foi iniciado.`
- 2026-12-25: o `init` pergunta se atualiza o template quando o repositório já tem uma versão atrasada.
- 2026-12-25: o mini-repo deixa de levar os scripts de montagem. O template passa a `1.7.0`.
- 2026-12-25: `release.ps1` e `release.sh` copiam `core/template` para `--local-dest/template` junto com o executável.
- 2026-12-25: na primeira execução, o template fica ao lado do `repols.json` escolhido. `cargo test --offline`: 184 testes.
- 2026-12-25: depois de registrar a pasta, o `init` procura repositórios git filhos e pergunta como o `scan`. `cargo test --offline`: 182 testes.
- 2026-12-25: `report_delivery` imprime a linha em branco antes da frase de entrega do template.
- 2026-12-25: se a pasta do `repols init` não existe, o terminal pergunta se cria. Depois do menu do git e do menu do template, o resultado começa com uma linha em branco. `cargo test --offline`: 181 testes.
- 2026-12-25: quando o turno inclui commit, o CCIA atual é gravado antes do commit e entra no mesmo commit. O template passa a `1.6.0`.
- 2026-12-25: o título da tela passa a `GERENCIADOR DE REPOSITÓRIOS` / `REPOSITORY MANAGER`.
- 2026-12-25: os marcadores `$$...$$` saíram. As telas sem pergunta voltam a ter só a linha em branco. As telas com pergunta ficam com o espaçamento já corrigido, ainda sem o ensaio manual.
- 2026-12-25: `repols <comando> --help` e `-h` mostram a ajuda daquele comando. Sem comando, a ajuda continua a lista geral. `cargo test --offline`: 180 testes.
- 2026-12-25: o título fica sozinho. A linha em branco depois dele sai da tela ou da pergunta. Cada pergunta tem branco só antes; o menu vem na linha seguinte.
- 2026-12-25: a resposta no chat sai uma vez. O CCIA é gravado antes dessa resposta. O template passa a `1.5.0`.
- 2026-12-25: depois de modificar este repositório, o agente executa `repols release`. O append do CCIA, sozinho, não dispara o release.
- 2026-12-25: a tela ganhou `rules-ui-ux.md`. O título ficou só `REPOSITÓRIOS GERENCIADOS` / `MANAGED REPOSITORIES`. Cada bloco de várias linhas e cada pergunta começa com linha em branco. `trailing_blank` fecha toda execução. INFO azul, WARN amarelo, erro vermelho, menu ciano. Acesso negado no agendamento pede terminal administrador e `repols backup schedule on`. A config do backup grava antes dessa pergunta.
- 2026-12-25: o template 1.4.0 foi aplicado neste repo. `spec-root.md`, `setup.md`, `flow.md` e `reports/readme.md` passam a gravar o CCIA literal e o relatório pedido em `reports/`. `core/scripts/release.sh` compila o `repols` e copia o binário para `--local-dest`. A árvore mínima inclui os dois scripts de release. `specs/optional/` continua de fora.
- 2026-12-24: a legenda do `list` passa a duas linhas. A primeira fica com as siglas de git. A segunda começa em `T template` e segue com `BK backup`.
- 2026-12-24: specs 11, 12, 14, 15 e 16, já implementadas e ainda com pendência, foram para `specs/doing/`.
- 2026-12-24: spec 15 implementada em `specs/doing/spec-15-repo-da-pasta-atual.md`. Sem `<repo>`, dentro da pasta registrada, o comando cabível usa esse repo. `.` e `..` viram a pasta atual ou a pasta acima. `repols init` sem caminho usa a pasta atual. `cargo test --offline`: 177 testes. A spec continua em `doing` até o ensaio manual.
- 2026-12-24: spec 16 em `specs/doing/spec-16-instalacao.md`. Sem `repols.json` ao lado e sem config anterior, o `repols` pergunta o local, copia o executável e grava a config. `--install-path` faz isso sem pergunta. `cargo test --offline`: 175 testes. A spec continua em `doing` até o ensaio manual.
- 2026-12-24: o cabeçalho da tabela dos scripts passa a ser `Script` e o nome do arquivo. `Campo` e `Valor` saem. A linha `Função` continua abaixo. O template passa a `1.4.0`.
- 2026-12-24: spec 15 em `specs/to-do/spec-15-repo-da-pasta-atual.md`. Sem `<repo>`, dentro da pasta registrada, o comando cabível usa esse repo. `.` e `..` viram a pasta atual ou a pasta acima.
- 2026-12-24: `repols release` sem alvo. Dentro da pasta registrada, usa esse repo. Fora dela, lista os repos cujo script já rodou; se nenhum rodou, configura o caminho; se o caminho já está gravado, mostra a ajuda.
- 2026-12-24: `core/scripts/release.ps1` compila o `repols` em release e copia o executável para `--local-dest`.
- 2026-12-24: `repols release` no crate. `--path` grava a pasta comum. O comando exige template e o script da plataforma, passa `--local-dest` e trata código `0` como sucesso. CLI e `.managed-repo` em `0.5.0`. Template em `1.3.0` com o esqueleto dos dois scripts. A spec 14 continua em `specs/to-do/` até o ensaio manual.
- 2026-12-24: spec 14 reescrita em `specs/to-do/spec-14-cli-release.md`. `repols release <repo>` executa `core/scripts/release.ps1` ou `release.sh` do repo que aderiu ao template, com `--local-dest` igual ao `--path` gravado. A implementação ainda não começou.
- 2026-12-24: spec 14 em `specs/to-do/spec-14-cli-release.md`. `repols cli-release <repo>` copia o release para uma pasta comum e acrescenta essa pasta ao PATH do usuário. A implementação ainda não começou.
- 2026-12-24: a cópia do backup lista arquivo atualizado em verde, zumbi ou excluído em amarelo, falha em vermelho e totais em azul claro. No terminal, a espera imprime pontos. A spec 11 continua em `specs/to-do/`.
- 2026-12-23: categorias de `R:\repos\` passam a `devices`, `documents`, `objects` e `others`. Spec 12, ideia e `create-disk-folders.ps1` acompanham. `R:` já estava com esses nomes. A taxonomia interna de `infra-local` fica para decisão posterior.
- 2026-12-23: release do `repols` 0.4.0 gerado em `core/target/release/repols.exe`. A ajuda lista `archive` e `backup`. `repols archive` no release respondeu que não há repositório arquivado.
- 2026-12-23: `R:` existe em ReFS, rótulo `Repository`, Dev Drive. `create-disk-folders.ps1` criou a árvore. O pnpm aponta store e cache para `R:\resources\cache\`. `configure-cache-folders.ps1` saiu com `FAIL` porque conferiu `pnpm store path` (`...\pnpm-store\v11`) contra `R:\resources\cache\pnpm-store`. A spec 12 continua em `specs/to-do/`.
- 2026-12-22: spec 12 ganhou os três scripts em `scripts/infra/repo-disks/`. O ensaio não formatou os Samsung. `R:` ainda não existe.
- 2026-12-22: spec 13 em `specs/done/`. `repols archive` lista, move e devolve o repo. `list` omite o arquivado e mostra a quantidade. Testes e ensaio manual em pasta temporária.
- 2026-12-22: spec 11 implementada no crate. `cargo test` verde. Ensaio manual de `repols backup` em pasta temporária. A tarefa de bloqueio do Windows não foi criada: o Agendador recusou com acesso negado.
- 2026-12-20: specs 08 e 09 foram para `specs/done/`. O CCIA registra o mini-repo real no `mayte` e o `template path` apontando para `core/template`. O `auditoria` aparece no `browse` e na regra do CCIA.
- 2026-12-19: a ficha mostra `agent-note` no lugar de `notes`. `repols note <repo>` grava a nota do usuário no `repols.json`, e o `view` mostra essa nota em `user-notes`.
- 2026-12-16: `repols browse <repo>` abre a pasta numa janela nova do Explorer.
- 2026-12-15: o mini-repo do template passa a `1.2.0`. A gravação literal do CCIA fica na seção `Sempre` da semente.
- 2026-12-15: o CCIA passa a ser obrigação de cada turno na seção `Sempre` do `AGENTS.md`: prompt e resposta literais, sem reconstituição.
- 2026-12-15: relatório pedido pelo usuário é arquivo em `reports/`. O chat informa o caminho.
- 2026-12-15: a regra do `.managed-repo` manda mesclar o `AGENTS.md` do usuário com o do template, sem substituir o texto que já existe.
- 2026-12-15: `repols init` pergunta pelo git, quando a pasta não tem `.git`, e pelo template. `--git` e `--template` fazem sem perguntar. `--no-git` e `--no-template` pulam.
- 2026-12-15: `repols open <nome> --path <arquivo>` registra um editor que o repols ainda não conhece. `repols open <nome> <repo>` abre esse arquivo.
- 2026-12-15: `repols init <pasta> --template` registra a pasta e entrega o template no mesmo comando.
- 2026-12-13: um executável sem `repols.json` ao lado copia-se para a pasta da config, ajusta o PATH do usuário e baixa o template quando há git.
- 2026-12-13: o instalador, sem `template.zip`, clona o remoto do template; com o zip, tenta um fast-forward se o remoto estiver à frente.
- 2026-12-13: idioma da tela em `en` e `pt-br`, com `repols lang` e pergunta quando a config ainda não tem a escolha.
- 2026-12-13: repols detecta repositório sem .managed-repo como NOT FOUND e oferece remoção; repols remove aceita argumento opcional de repositório.
- 2026-12-13: comandos list e scan imprimem linha em branco ao final no terminal antes de sair.
- 2026-12-13: melhoria estética nas telas do repols: perguntas sempre em branco claro (`97`), botões selecionados com fundo vermelho claro e texto branco claro, e opções não selecionadas com fundo normal e texto vermelho claro.
- Saída do modo template.
- CCIA ligado.
- Regra de validação da árvore registrada em `AGENTS.md`, `rules.md` e `flow.md`.
- Objetivo e público alinhados em `spec-root.md` e `readme.md`.
- Spec 01: núcleo, domínio sem IO, config e ajuda sem parâmetros.
- Spec 02: formato, leitura e criação única do `.managed-repo`.
- Spec 04: git, tasks e status por dias.
- Spec 05: `list`, barras, cores e `--sort`.
- Spec 03: `init`, `scan` e `update`, sem apagar regra existente.
- Spec 06: scripts de build, teste e instalação, com relatório.
- Spec 07: comando `view`, com aliases `show` e `repo`.
- Spec 10: `repols open`, com ferramenta padrão e ferramenta desta vez.
- Regra de produto fim no `.managed-repo` e template 1.1.0 preserva repositórios filhos autônomos.

## Tarefas pendentes

- Spec 20 em `specs/to-do/spec-20-estado-ja-feito.md`: estado já feito deixa de ser `FALHA`. A implementação espera o sim.
- Spec 19 em `specs/to-do/spec-19-ajuda-e-backup.md`: ajuda de cada comando, `repols list --backup` e `repols backup add --decide`. A implementação espera o sim.
- Spec 10 em `specs/doing/spec-10-abrir-repo.md`: a ajuda do comando já não lista as flags de instalação. Falta `repols open --default <ferramenta> --path <executável>` gravar o caminho e o padrão juntos.
- Spec 17 em `specs/doing/spec-17-categoria.md`: categoria implementada. Falta o ensaio manual de `category add`, `init` e `list`.
- Spec 14 em `specs/doing/spec-14-cli-release.md`: `repols release` implementado no crate. O acréscimo de 2026-12-29 diz que o script em `core/scripts/` basta, sem exigir `template_version`. Essa implementação espera o sim. Falta o ensaio manual de `--path`, do script de prova e do PATH com terminal novo. Os textos da tela continuam proposta.
- Spec 15 em `specs/doing/spec-15-repo-da-pasta-atual.md`: pasta atual e `.` implementados. Falta o ensaio manual dentro e fora de um repo registrado.
- Spec 16 em `specs/doing/spec-16-instalacao.md`: instalação perguntada implementada. Falta o ensaio manual da pergunta e dos destinos ainda não conferidos.
- Spec 11 em `specs/doing/spec-11-backup.md`: `repols backup` implementado. Cópia, `.bkpignore`, `BK` no `list` e linha `backup` no `view` conferidos em pasta temporária. Sem elevação, criar a tarefa de bloqueio falha com acesso negado; a mensagem agora pede terminal administrador. Falta o ensaio de `schedule on` e `schedule off` nesse terminal. A spec permanece em `doing`. Os textos da tela continuam proposta.
- Spec 12 em `specs/doing/spec-12-volume-refs.md`: os três scripts estão em `scripts/infra/repo-disks/`. O ensaio listou os dois Samsung, `--quiet` sem `--force` não formatou, e os scripts de pasta e cache pararam sem `R:`. Os discos continuam RAW. A criação de `R:` espera confirmação nova. Os textos são proposta.
- 2026-12-16: pasta no template com opções de regras de boas práticas para mesclar no `AGENTS.md`, conforme a stack que o usuário escolher. O desenho fica para a explicação do usuário.
- 2026-12-16: mudança de paradigma na montagem do CCIA para menor consumo de tokens. O desenho fica para a explicação do usuário.
- Pacote do template: falta rodar `package.sh` e instalar o pacote numa máquina. A spec 08 está em `specs/done/`. O script que monta o mini-repo fica no repo do template original.
- Nenhuma spec do ciclo inicial. Inicializar os irmãos de `core/tool` fica para quando for pedido.
- Melhorar o repo com boas práticas: a primeira forma, o template governado, está na spec 08. Histórico da conversa em `ideas/melhorar-repo.md`.

## Riscos

## Próximos passos

- Rodar `package.sh` e instalar o pacote do template numa máquina.
- Quando for pedido, inicializar os irmãos de `core/tool` com `repols init`, depois do teste em pasta temporária que já foi feito.
- Quando for pedido, especificar a capacidade de melhorar o repo com boas práticas. A nota está em `ideas/melhorar-repo.md`.

## Mudanças recentes

- 2026-12-22: spec 12 corrigida. Só o pnpm muda para `R:\resources\cache\`. npm, nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as outras ferramentas ficam no caminho de origem. A implementação ainda não começou.
- 2026-12-22: spec 12 reescrita. O volume `R:` sai por três scripts em `scripts/infra/repo-disks/`. O manifesto de cache está em `scripts/infra/repo-disks/cache-manifest.md`. Spec 13 do `archive` escrita. A implementação ainda não começou.
- 2026-12-22: spec 12 escrita em `specs/to-do/spec-12-volume-refs.md`. Comando proposto `repols volume create`. Os textos são proposta. A implementação ainda não começou.
- 2026-12-22: rótulo `Repository`. Integrity streams desligados. Ainda não é spec.
- 2026-12-22: árvore confirmada com `R:\resources\active-directory` e `R:\resources\cache\npm`, `pnpm`, `maven`, `nvm`. Ainda não é spec. Faltam o rótulo de `R:` e os integrity streams.
- 2026-12-22: a pasta das libs chama-se `cache`. A ideia ainda não virou spec: faltam o caminho de `resources`/`cache`, o rótulo de `R:` e os integrity streams.
- 2026-12-22: `_scratch` sai da árvore. O nome da pasta das libs (`cache`, `code-library` ou `library`) e `R:\resources\` continuam em aberto.
- 2026-12-22: os dois Samsung estão na placa-mãe, limpos. Repositórios de `D:` ficam de fora desta tarefa. `archive --path` define a pasta de arquivados depois. `resources/` e `_scratch` continuam em aberto.
- 2026-12-22: categorias em `R:\repos\`. Samsung HP no M.2 externo até a próxima reinicialização, depois slot 3. Partições do Kingston ficam. Cache só de libs. `active-directory` e o prefixo das auxiliares continuam em aberto.
- 2026-12-22: nota `ideas/organizacao-repos-refs.md` atualizada com o Windows no Kingston e os dois Samsung de 512 GB limpos. A árvore (`repos`, `_` ou `.`) continua em aberto. Ainda não é spec.
- 2026-12-22: nota `ideas/organizacao-repos-refs.md` com a proposta de pastas, categorias e espelho ReFS. A letra da unidade é `R:`. Ainda não é spec.
- 2026-12-20: o CCIA não registra ensaio de mini-repo no `auditoria`. O ensaio do template foi no `mayte`.
- 2026-12-20: specs 08 e 09 passaram para `specs/done/`. No `status.md` ficou só o pacote do template ainda pendente.
- 2026-12-19: spec 11 de backup escrita em `specs/to-do/spec-11-backup.md`. Os textos da tela são proposta.
- 2026-12-19: a nota de backup aceita `.git` como arquivo com `gitdir` válido e fecha os nomes GNU dos parâmetros. Ainda não é spec.
- 2026-12-19: a nota de backup passou a manter no destino o arquivo sumido da fonte, salvo escolha do repo, e a varrer todo `.git` aninhado. Ainda não é spec.
- 2026-12-19: a nota de backup recebeu as respostas da configuração, do `BK` no `list`, do `.bkpignore` e do modo quiet. Ainda não é spec.
- 2026-12-19: no backup, filho novo ainda sem configuração faz o repols perguntar se registra esse filho.
- 2026-12-19: repositório filho precisa de backup próprio. Ao registrar o pai, o repols sugere cada filho com o destino do pai mais o caminho relativo.
- 2026-12-19: o backup, no primeiro uso, pergunta se agenda `backup --all` no bloqueio do Windows. Um comando auxiliar liga e desliga isso.
- 2026-12-19: a conversa de backup de repositórios ficou em `ideas/backup-de-repositorios.md`. Ainda não é spec.
- 2026-12-19: a pendência da spec 08 deixa de pedir o remoto real do mini-repo. O remoto já existe.
- 2026-12-19: `notes` na ficha passou a `agent-note`. A nota do usuário entra por `repols note <repo> <texto>` e aparece em `user-notes`. Sem texto, o terminal pede a nota. Enter vazio pergunta se apaga a anterior. `--clear` apaga.
- 2026-12-16: `repols browse` passa o caminho entre aspas em `explorer.exe /n,"<pasta>"`. Sem aspas, um espaço faz o Explorer abrir Documentos.
- 2026-12-16: `repols browse <repo>` abre a pasta no Explorer. `open` continua no editor.
- 2026-12-15: o template em uso é `1.2.0`. A semente já contém, na seção `Sempre`, a ordem de gravar o CCIA literal ao fim do turno.
- 2026-12-15: gravar o CCIA deixa de depender de “prompt relevante”. Cada turno grava o texto literal, salvo Commit+Push exclusivo.
- 2026-12-15: um relatório pedido pelo usuário é gravado em `reports/`. A resposta no chat não substitui o arquivo.
- 2026-12-15: o `AGENTS.md` de um repo já usado é complementado com a regra do repols e com as regras do template. O texto do usuário fica.
- 2026-12-15: `repols init` sem `.git` pergunta se cria o repositório. Sem flag de template, pergunta se entrega. `--git`, `--no-git`, `--template` e `--no-template` respondem na linha.
- 2026-12-15: um nome novo em `repols open <nome> --path` passa a abrir o repositório, com a pasta como argumento.
- 2026-12-15: `repols init <pasta> --template` registra a pasta e entrega o template, como `repols template install`.
- 2026-12-13: `repols.exe` sem config ao lado instala-se em `%APPDATA%\repols`, pede administrador ou `sudo` se não puder alterar o PATH, e baixa o template se houver git. `repols template` repete essa busca.
- 2026-12-13: sem `template.zip`, `install.ps1` e `install.sh` clonam `https://github.com/eduardoalcantara/repols-template.git`. Com o zip, depois da extração, fazem pull só se o git alcançar o remoto e a cópia estiver atrás.
- 2026-12-13: `repols lang en` e `repols lang pt-br` escolhem o idioma da tela. Sem escolha na config, o terminal pergunta.
- 2026-12-13: o `prompt` da ficha cabe na linha e termina em `...`. `--last-prompt` imprime o texto inteiro.
- 2026-12-13: ao entregar o template, o repols grava no `.managed-repo` a regra de conteúdo fim. A seção 2 permanece.
- 2026-12-13: o template em uso é `1.1.0`. A IA do repo diz se ele é novo ou se já tem conteúdo fim, define o que vai para `core/` e atualiza as referências dos dois lados.
- 2026-12-13: no terminal, o `view` deixa uma linha em branco antes do prompt.
- 2026-12-13: a pergunta de atualização ganha `All (x)`. O prompt para a IA sai uma vez, se ao menos um repo foi gravado.
- 2026-12-13: o modelo do `.managed-repo` é `0.4.0`. A seção 2 ganha `llm`, preenchido pela IA com o modelo que respondeu o prompt.
- 2026-12-13: `remote` vazio na ficha mostra `none`.
- 2026-12-13: a ficha mostra `notes` no lugar de `observacao`. O campo no arquivo continua `observacao`.
- 2026-12-13: sem task, a ficha mostra `none`.
- 2026-12-13: `readme.md` numa pasta de estado não conta como task.
- 2026-12-13: no `view`, o grupo maior da raiz fica na primeira coluna. Depois de atualizar o `.managed-repo` ou entregar o template, o fim da execução imprime um prompt para a IA do repo.
- 2026-12-13: `repols open <ferramenta> --path <executável>` grava o arquivo usado quando a ferramenta não está no PATH.
- 2026-12-13: `repols open --default <ferramenta>` grava a ferramenta. `repols open <repo>` abre com ela. `repols open <ferramenta> <repo>` abre só nessa vez.
- 2026-12-13: a linha `template` sem `template_version` diz `{versão} (not implemented)`.
- 2026-12-13: o modelo do `.managed-repo` é `0.3.0`. Aceitar a atualização de um arquivo `not implemented` troca o arquivo inteiro.
- 2026-12-13: `.managed-repo` ganha `implemented` e `implemented_version`. O `view` mostra quando a IA ainda não terminou essa versão.
- 2026-12-13: a legenda da lista diz `T template up to date`. `T^`, `T?` e `T!` ficam sem repetir a palavra.
- 2026-12-13: a pergunta do `.managed-repo` diz `management update`; a do template atrasado diz `template update`.
- 2026-12-13: o mini-repo foi enviado em `f59b515`. `repols template path` aponta para `core/template`. A licença da raiz não entra na entrega.
- 2026-12-13: validação da árvore só depois de implementar o template e de cada atualização. `table-cli` é opt-in. Modo ativo e passivo é regra de script do template.
- 2026-12-13: prompt da IA do template em `prompts/prompt-ia-template-montagem-minirepo.md`.
- 2026-12-13: ensaio manual em `reports/ensaio-manual-2026-12-13.md`. A spec de montagem do mini-repo fica para o repo do template.
- 2026-12-13: `repols template path` implementado. 93 testes. O ensaio manual espera o mini-repo real.
- 2026-12-13: spec 09 em `specs/to-do/spec-09-caminho-do-template.md`.
- 2026-12-13: pasta fora da estrutura não vira referência. A pergunta oferece `Exit` e `Replace`.
- 2026-12-13: `repols template path` com `--copy`, `--reference` e `--default`. Pasta já com a estrutura do mini-repo só muda a referência.
- 2026-12-13: a cópia do caminho customizado inclui o `.git`. Voltar à pasta padrão procura atualização nela.
- 2026-12-13: nota `ideas/caminho-do-template.md`. Outro lugar para o mini-repo pergunta se copia ou só muda a referência; parâmetros fazem cada uma; outro parâmetro volta à pasta padrão.
- 2026-12-13: spec 07 em `specs/done/`. Comandos `view`, `show`, `repo` e `template`. Spec 08 implementada e ainda em `specs/to-do/`.
- 2026-12-13: specs 07 e 08 fechadas; regra "Modos ativo e passivo do CLI" em `rules.md`.
- 2026-12-13: spec 08 revista com as decisões: `core/template/`, `_` posto pelo script do template, pasta instalada com git, `template_version` no `.managed-repo` 0.2.0, sigla no `list`.
- 2026-12-13: spec 08 (template governado) escrita; spec 07 ganhou a pergunta de template.
- 2026-12-13: ideia do template governado pelo repols em `ideas/melhorar-repo.md`.
- 2026-12-13: escrita da spec 07 em `specs/to-do/spec-07-comando-view.md` (comando `view`).
- 2026-12-12: o menu de atualização é `Exit`, `Skip`, `Update`. O nome do repo atrasado fica amarelo na lista e no `scan`.
- 2026-12-12: a pergunta amarela de atualizar o `.managed-repo` diz de qual versão para qual.
- 2026-12-12: to-do sem spec em `ideas/melhorar-repo.md`. Melhorar o repo com boas práticas fica para especificar depois.
- 2026-12-11: spec 06 em `specs/done/`. Scripts de produto e relatório de validação.
- 2026-12-11: spec 03 em `specs/done/`. `init`, `scan` e `update` testados em pasta temporária.
- 2026-12-11: spec 05 em `specs/done/`. `list` alinhado, com barras que encolhem.
- 2026-12-11: spec 04 em `specs/done/`. Coleta de git, tasks e status.
- 2026-12-11: spec 02 em `specs/done/`. Leitura e criação única do `.managed-repo`.
- 2026-12-11: spec 01 em `specs/done/`. Núcleo, domínio, config e ajuda. Testes verdes na toolchain GNU.
- 2026-12-11: specs escritas em `specs/to-do/` (macro + 01 a 06). Confirmadas a escrita única do repols, `R:!` e `G!`.
- 2026-12-11: decisões do turno 9 sobre tasks, timestamp, fronteira do git, status customizado e remoto, em `ideas/contrato-managed-repo.md`.
- 2026-12-11: tela do terminal anotada em `ideas/visual-terminal.md`. Remoto `https://github.com/eduardoalcantara/repols.git`.
- 2026-12-11: tabela de compatibilidade com todos os arquivos da pesquisa; a regra do `.managed-repo` é acréscimo, sem apagar regras existentes.
- 2026-12-11: pesquisa dos arquivos de regras dos agentes em `ideas/pesquisa-arquivos-de-agente.md`.
- 2026-12-11: tabela de compatibilidade do `AGENTS.md` e sigla `G!` anotadas no contrato em formação.
- 2026-12-11: procura recursiva, coluna GH/GL e versão do `.managed-repo` anotadas no contrato em formação.
- 2026-12-11: contrato em formação anotado em `ideas/contrato-managed-repo.md`. Parte visual ainda não discutida.
- 2026-12-11: validação de árvore só sob pedido; objetivo ajustado para visão global; brainstorm dos quatro assuntos em aberto.
- 2026-12-11: saiu do modo template; CCIA ligado; identidade inicial em `readme.md` e `spec-root.md`.
