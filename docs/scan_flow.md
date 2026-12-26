# SCAN_FLOW — procurar repositórios

## Relação

O que acontece com cada pasta de fora é [`init_flow.md`](init_flow.md). As perguntas do fim são [`missing_flow.md`](missing_flow.md) e [`update_flow.md`](update_flow.md).

## Procura

`scan::discover` caminha a partir da pasta. Sem pasta, `discover_all_drives` percorre os discos do Windows. Não rode isso sem o usuário pedir. O `init`, depois de registrar a pasta alvo, usa a mesma procura quando encontra outro repositório git dentro dela.

Entra na conta quem tem `.git` e não é atalho. Pula diretório de nome `.git`, `node_modules` ou `target`. Quem já tem `.managed-repo` vai para `managed`. Os outros, para `outsiders`. Os dois vetores saem ordenados.

Depois do título, `run_scan` abre o corpo com `render::begin_body`. A tela, ainda sob os pontos de espera, imprime `Managed: N` e os caminhos, depois `Not Managed: N`. O nome de um caminho `Managed` cujo `.managed-repo` está atrasado sai amarelo (`93`).

## Menu

`scan::resolve_choice`: `--quiet` sem `--force` é `Stop`. `--quiet --force` é `InitAll`. Sem esses flags, `menu::ask_outside`.

Ações: `Exit`, `Select repos from list above`, `Manage all repos above`. Destaque em `Exit`. Esquerda e direita não dão a volta. Esc sai. Uma linha em branco separa a lista do menu.

| Escolha | Efeito |
|---|---|
| `Exit` ou Esc | `Choice::Stop`. Ninguém é iniciado. |
| `Manage all` | `InitAll`. Uma linha em branco e então cada resultado. |
| `Select` e Enter | `Pick` com os índices marcados com espaço. |

`scan::execute` chama `init` em cada escolhido. Sucesso, em verde: `{path} is now managed by me.` Falha, em vermelho: `{path} could not be managed because:` e `[motivo]`. Uma falha não impede a próxima. `Manage all` e `Select` só iniciam quem está em `Not Managed`. Se essa escolha não inicia ninguém e ninguém falha, a tela diz `No repository was started.`. `Exit` não imprime essa frase. Se houve falha, `trailing_blank` e `process::exit(1)`.

Depois, `review_missing` e, se não foi `Exit`, `review_updates`.
