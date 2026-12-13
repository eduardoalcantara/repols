# MISSING_FLOW — caminho ausente ou sem .managed-repo

## Relação

A linha na tabela está em [`list_flow.md`](list_flow.md). O `scan` também chega aqui, depois de executar a escolha. Ver [`scan_flow.md`](scan_flow.md).

## Visão geral

1. `Config::missing` devolve os caminhos do registro em que a pasta não existe ou não contém `.managed-repo`.
2. Na lista, esses caminhos também são linhas `NOT FOUND`. No scan, a tabela de `Managed` / `Not Managed` não os inclui; a pergunta sim.
3. `review_missing` não faz nada se a lista está vazia e devolve verdadeiro, para a pergunta de versão poder seguir.
4. Sem terminal, ou `view --quiet`: imprime `{path} was not found. Do you want to: ` (ou `{path} has no .managed-repo. Do you want to: ` se a pasta existe) sem cor e mantém o registro.
5. Com terminal: uma linha em branco, a frase em branco claro (`97`), outra linha em branco, o menu.

## Menu

`menu::ask_missing`. Ações: `Exit`, `Remove`, `Maintain`. O botão selecionado fica com fundo vermelho claro e texto branco claro; opções não selecionadas ficam com texto em vermelho claro e fundo normal. O destaque começa em `Exit`. `»` marca a opção. Esc vale `Exit`.

| Escolha | Efeito |
|---|---|
| `Exit` ou Esc | `review_missing` devolve falso. Para de perguntar, inclusive a atualização de versão. |
| `Maintain` | O caminho fica no registro. |
| `Remove` | `Config::remove` e `save`. A linha de resultado é `{path} was removed from the list.` Sucesso em verde, falha em vermelho. Não apaga pasta. |

Uma falha de remoção não embrulha o processo num segundo `FAIL`.
