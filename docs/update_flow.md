# UPDATE_FLOW — versão do arquivo

## Relação

O que é gravado está em [`managed_repo_flow.md`](managed_repo_flow.md). A pergunta entra no fim do `list` e do `scan` só se [`missing_flow.md`](missing_flow.md) não terminou em `Exit`.

## Quem precisa

`needs_update` é verdadeiro quando a versão do arquivo é menor que `CLI_VERSION` (`0.6.0`). A comparação é numérica por trecho (`0.1.0` < `0.2.0`). Arquivo igual ou mais novo não entra.

`outdated_repos` olha só pasta que existe e cujo `.managed-repo` lê e está atrasado. Pasta ausente não é atualizada.

## Pergunta no list e no scan

`review_updates`. A frase leva a versão do arquivo e a do CLI: `{path} needs a management update from {arquivo} to {cli}. Do you want to: `. Sem terminal, imprime isso e não grava.

Com terminal: uma linha em branco, a frase da pergunta em branco claro (`97`), o menu na linha seguinte. Menu `menu::ask_update`: `Exit`, `Skip`, `Update`, `All (x)`. `x` é quantos ainda faltam perguntar, contando o atual. `All (x)` é a última opção. O botão selecionado fica em fundo ciano com texto em branco claro; as opções não selecionadas ficam em texto ciano e fundo normal. Destaque inicial em `Exit`. Esc vale `Exit`.

Na lista, o nome desse repo sai amarelo (`93`). No `scan`, o mesmo amarelo fica no nome, dentro do caminho da lista `Managed`. Sem cor, o nome continua sem escape. `NOT FOUND` continua a linha inteira em vermelho.

| Escolha | Efeito |
|---|---|
| `Exit` ou Esc | Para as próximas perguntas de versão. |
| `Skip` | O arquivo fica como está. |
| `Update` | `ManagedFile::apply_version` só neste arquivo. Sem `implemented_version`, troca o arquivo inteiro por um criado na versão do CLI. Com `implemented_version`, `replace_rules` mantém a seção 2. Sucesso: `{path} is updated.` em verde. Falha: `{path} could not be updated because:` e `[motivo]` em vermelho. Segue para o próximo. |
| `All (x)` | O mesmo efeito de `Update` no atual e em cada um que ainda seria perguntado. Uma falha não interrompe os outros. Não pergunta de novo. |

## Comando update

Sem pasta e sem `--all`, dentro da pasta de um repo registrado, `update_folder` usa esse repo. `.` e `..` viram a pasta atual ou a pasta acima. Fora dessa pasta, o comando continua pedindo o caminho ou `--all`.

`update::plan` lista `caminho: versão antiga -> versão do CLI`. Arquivo sem `implemented_version` avisa `This file was not implemented. The update replaces .managed-repo.` Se algum arquivo já tem `implemented_version`, imprime `Section 2 stays where the file was already implemented. Section 1 becomes:` e as regras. `ask_confirm`: `1` grava, `0` ou Enter imprime `SKIP`. `--quiet` sem `--force` devolve erro. `--force` grava sem perguntar.

`update::apply` chama `apply_version`. A `observacao` só entra quando o arquivo já tinha `implemented_version`.

Depois que ao menos um arquivo foi gravado, no fim da execução, o repols imprime o prompt uma vez. A frase começa com `Copy this prompt into the AI of each updated repository:`. O texto pede para gravar `llm` com o modelo que respondeu o prompt do usuário. Se a escolha foi auto, o modelo que de fato respondeu, não a palavra auto. O mesmo texto sai no fim do `list`, do `scan`, do `view` e do `update` quando a gravação aconteceu. `Exit` no meio ainda mostra esse prompt se algum arquivo já foi gravado. Sem gravação, não há prompt.
