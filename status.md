# status.md — snapshot do estado atual

Pendências e estado deste repositório.

## Última atualização

2026-12-11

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

Toda saída termina com uma linha em branco. No terminal essa linha é a quebra que já fecha a última linha da tela; fora do terminal, o fim do programa imprime a linha. Sem commit e com `updated_at` vazio, o `init` grava nesse campo a data do arquivo mais recente. O `list` só lê. As barras ocupam a fatia proporcional das tasks. `remove` tira repos da lista e, na outra opção, troca o `.managed-repo` por uma regra de saída. A lista e o menu ficam separados por uma linha em branco. O resultado do scan também. O menu do scan é `Exit`, `Select repos from list above` e `Manage all repos above`. A contagem de fora se chama `Not Managed`. No fim do `list` e do `scan`, um caminho que não é mais pasta pergunta `Remove`, `Maintain` ou `Exit`. A barra curta guarda o estado (`7 to-do`) e só então cai para o número. A coluna de tasks é a última; a de git fica antes dela. Há um espaço a mais entre data e nome, status e git. Entre o git e as barras fica um espaço. O `list` termina com a legenda das siglas de git. `GX` é o remoto fora de GitHub e GitLab. `G2` fica para os dois no mesmo repo. Um caminho que não é mais pasta aparece na lista em vermelho, com status `NOT FOUND` e sem os dados que a pasta não tem mais como entregar. A versão do `.managed-repo` é `0.2.0`. As regras pedem `stack` e `description` em poucas palavras. No fim do `list` e do `scan`, cada arquivo antigo pergunta se atualiza, um por vez: `Exit`, `Update`, `Skip`. A seção 2 preenchida fica. Na ficha, as siglas de git saem por extenso.

## Tarefas concluídas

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

## Tarefas pendentes

- Nenhuma spec do ciclo inicial. Inicializar os irmãos de `core/tool` fica para quando for pedido.

## Riscos

## Próximos passos

- Quando for pedido, inicializar os irmãos de `core/tool` com `repols init`, depois do teste em pasta temporária que já foi feito.

## Mudanças recentes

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
