# REMOVE_FLOW — tirar do registro

## Relação

O arquivo trocado na segunda opção está em [`managed_repo_flow.md`](managed_repo_flow.md). A pergunta de caminho ausente, que também tira do registro, está em [`missing_flow.md`](missing_flow.md).

## Visão geral

`repols remove` carrega o registro. Vazio: `No managed repositories.` e volta.

Com argumento (`repols remove <repo>`): resolve o repo por nome ou caminho via `view::resolve` e remove do registro (`ListOnly`) sem abrir menus. `.` e `..` resolvem como no `view`. Sucesso: `{path} was removed from the list.`

Sem argumento (`repols remove`), dentro da pasta de um repo registrado, remove esse repo, no mesmo efeito de `repols remove <alvo>`. Fora dessa pasta, abre o fluxo interativo. `menu::ask_remove` mostra os caminhos. Espaço marca. A dica é a de seleção. Esc nessa lista cancela.

Enter abre o segundo menu: `cancel`, `remove from this list only`, `remove from this list and the config from the repo folder`. Esc ou `cancel` volta sem gravar.

Uma linha em branco separa a escolha do resultado.

| Modo | Efeito |
|---|---|
| `ListOnly` | `Config::remove` e `save`. A pasta e o `.managed-repo` ficam. |
| `ListAndFolder` | O mesmo, e o `.managed-repo` passa a conter só `LEAVE_RULE`: tirar esse arquivo e as regras que apontam para ele. Não apaga o diretório do repo. |

Sucesso: `{path} was removed from the list.` ou `{path} was removed from the list and the repo folder.` Falha: `{path} could not be removed because:` e `[motivo]`. Uma falha não impede a próxima. Se houve falha, `trailing_blank` e `process::exit(1)`. O menu de `remove` usa ciano.
