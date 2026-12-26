# Técnico — mapa do código

O crate está em `core/`. A versão do CLI e a versão gravada no `.managed-repo` saem de `Cargo.toml` por `CLI_VERSION` em `core/src/domain/mod.rs`. Hoje é `0.6.0`.

Não há `chrono`. Data local no Windows usa `GetLocalTime` ou `FileTime`. Git é o binário `git`, não libgit2.

## Módulos

| Módulo | Fluxo | Papel |
|---|---|---|
| `bootstrap` | [`bootstrap_flow.md`](bootstrap_flow.md) | Sem `repols.json` ao lado e sem config anterior, pergunta o local, copia o executável, ajusta o PATH, pode instalar o git e baixa o template para a pasta ao lado da config |
| `git_setup` | [`bootstrap_flow.md`](bootstrap_flow.md) | Instala o git e acha o executável mesmo com o PATH antigo |
| `category` | [`category_flow.md`](category_flow.md) | Registra categorias no `repols.json` e troca o caminho gravado |
| `cli` | todos | Comandos, perguntas do fim do `list`, do `scan` e do `view`, linha em branco do fim |
| `main` | [`saida_flow.md`](saida_flow.md) | `FAIL` em vermelho e `trailing_blank` |
| `render` | [`list_flow.md`](list_flow.md) | Linha, barras, legenda, pontos de espera, título |
| `render::table` | [`view_flow.md`](view_flow.md) | Tabela de duas colunas, largura sem ANSI |
| `view` | [`view_flow.md`](view_flow.md) | Alvo, ficha e listagem da raiz |
| `open` | [`open_flow.md`](open_flow.md) | Abre o repo na ferramenta gravada, na desta vez, ou no executável gravado com `--path` |
| `browse` | [`browse_flow.md`](browse_flow.md) | Abre a pasta do repo numa janela nova do Explorer |
| `note` | [`note_flow.md`](note_flow.md) | Grava, mostra e apaga a nota do usuário no `repols.json` |
| `backup` | [`backup_flow.md`](backup_flow.md) | Copia o repo gerenciado, lista atualizados, zumbis e erros, lê `.bkpignore` e agenda o bloqueio no Windows |
| `archive` | [`archive_flow.md`](archive_flow.md) | Move o repo gerenciado para a pasta de arquivados e devolve com `--unarchive` |
| `release` | [`release_flow.md`](release_flow.md) | Garante a pasta comum, executa o script de release do repo com `--local-dest` e registra o repo em `released` |
| `template` | [`template_flow.md`](template_flow.md) | Template em uso, detecção, entrega, recusa, pull e `path` |
| `collect` | [`list_flow.md`](list_flow.md) | Monta `ManagedRepo`; `not_found` para pasta ausente |
| `config` | [`missing_flow.md`](missing_flow.md) | `repols.json` ao lado do executável ou na pasta da plataforma, `missing()`, a nota do usuário, o backup, o arquivo, `released` e `categories` |
| `managed` | [`managed_repo_flow.md`](managed_repo_flow.md) | Leitura, criação, `replace_rules`, `update_note` |
| `update` | [`update_flow.md`](update_flow.md) | Plano e `apply` do comando `update` |
| `init` | [`init_flow.md`](init_flow.md) | Cria o arquivo, data inicial, registro |
| `compat` | [`init_flow.md`](init_flow.md) | Regra nos arquivos de agente |
| `scan` | [`scan_flow.md`](scan_flow.md) | Procura e executa a escolha |
| `remove` | [`remove_flow.md`](remove_flow.md) | Tira do registro; a outra opção troca o arquivo |
| `menu` | scan, remove, missing, update | Teclado, `»`, menus em ciano |
| `git` | [`git_status_flow.md`](git_status_flow.md) | Host, ahead, behind, dirty, último commit, `init_repo`; `card` para a ficha |
| `status` | [`git_status_flow.md`](git_status_flow.md) | Faixas de dias e `NO TASKS` |
| `tasks` | [`git_status_flow.md`](git_status_flow.md) | Contagem recursiva |
| `text` | [`lang_flow.md`](lang_flow.md) | Constantes de `en` e `pt-br`; `mod.rs` escolhe o arquivo pela config |
| `domain` | todos | Tipos sem IO |

## Onde a tela nasce

`cli::run` resolve o idioma, chama `render::print_opening` e depois o comando. Sem comando, imprime a ajuda geral. Com `--help` ou `-h`, imprime a ajuda do comando pedido. Erro de parse e `--version` também passam pelo título. `list` e `scan` terminam em `review_missing` e, se a pessoa não escolheu `Exit`, em `review_updates`.
