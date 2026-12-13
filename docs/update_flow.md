# UPDATE_FLOW — versão do arquivo

## Relação

O que é gravado está em [`managed_repo_flow.md`](managed_repo_flow.md). A pergunta entra no fim do `list` e do `scan` só se [`missing_flow.md`](missing_flow.md) não terminou em `Exit`.

## Quem precisa

`needs_update` é verdadeiro quando a versão do arquivo é menor que `CLI_VERSION`. A comparação é numérica por trecho (`0.1.0` < `0.2.0`). Arquivo igual ou mais novo não entra.

`outdated_repos` olha só pasta que existe e cujo `.managed-repo` lê e está atrasado. Pasta ausente não é atualizada.

## Pergunta no list e no scan

`review_updates`. A frase leva a versão do arquivo e a do CLI: `{path} needs a management update from {arquivo} to {cli}. Do you want to: `. Sem terminal, imprime isso e não grava.

Com terminal: a frase em amarelo (`93`), para não parecer `NOT FOUND`. Menu `menu::ask_update`: `Exit`, `Skip`, `Update`. `Update` é a última opção. Destaque em `Exit`. Esc vale `Exit`.

Na lista, o nome desse repo sai amarelo (`93`). No `scan`, o mesmo amarelo fica no nome, dentro do caminho da lista `Managed`. Sem cor, o nome continua sem escape. `NOT FOUND` continua a linha inteira em vermelho.

| Escolha | Efeito |
|---|---|
| `Exit` ou Esc | Para as próximas perguntas de versão. |
| `Skip` | O arquivo fica como está. |
| `Update` | `ManagedFile::apply_version`. Sem `implemented_version`, troca o arquivo inteiro por um criado na versão do CLI. Com `implemented_version`, `replace_rules` mantém a seção 2. Sucesso: `{path} is updated.` em verde. Falha: `{path} could not be updated because:` e `[motivo]` em vermelho. Segue para o próximo. |

## Comando update

`update::plan` lista `caminho: versão antiga -> versão do CLI`. Arquivo sem `implemented_version` avisa `This file was not implemented. The update replaces .managed-repo.` Se algum arquivo já tem `implemented_version`, imprime `Section 2 stays where the file was already implemented. Section 1 becomes:` e as regras. `ask_confirm`: `1` grava, `0` ou Enter imprime `SKIP`. `--quiet` sem `--force` devolve erro. `--force` grava sem perguntar.

`update::apply` chama `apply_version`. A `observacao` só entra quando o arquivo já tinha `implemented_version`.

Depois que ao menos um arquivo foi gravado, no fim da execução, o repols imprime um prompt para colar na IA de cada repo atualizado. A frase começa com `Copy this prompt into the AI of {caminho}:`. O mesmo prompt sai no fim do `list`, do `scan` e do `view` quando a escolha `Update` gravou. `Exit` no meio ainda mostra o prompt dos que já foram gravados. Sem gravação, não há prompt.
