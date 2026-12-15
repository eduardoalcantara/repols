# GIT_STATUS_FLOW — data, status e git

## Relação

A coluna na lista está em [`list_flow.md`](list_flow.md). A origem de `updated_at` está em [`managed_repo_flow.md`](managed_repo_flow.md) e [`init_flow.md`](init_flow.md).

## Data que a lista mostra

`status::derive` escolhe `updated_at` do arquivo quando o campo tem texto. Vazio: o último commit, `git log -1 --format=%cI`. Sem os dois: `NO INFO` e a data fica em branco.

A lista não caminha o disco para achar o arquivo mais novo. Esse caminhar só existe no `init`, e só quando não há commit e o campo está vazio.

Árvore suja não muda a data. O `*` marca a sujeira.

## Status por dias

Idade em dias inteiros, `(agora - data) / 86400`. Data no futuro conta 0. `custom_status` preenchido ganha do dia e do `NO TASKS`. `NO TASKS` quando `done > 0` e `todo` e `doing` são 0.

| Dias | Status |
|---|---|
| 0 a 7 | `ACTIVE` |
| 8 a 31 | `LATE` |
| 32 a 180 | `INACTIVE` |
| 181 ou mais | `FORGOTTEN` |

`NOT FOUND` não passa por essa conta. A pasta não existe.

## Tasks

`tasks::count`. Um arquivo dentro da pasta de estado é uma task, recursivo. `readme.md` não conta, em qualquer maiúscula e em qualquer subpasta. O contêiner é `container`, `specs` ou `tasks`. Pasta de estado ausente conta zero. Pasta extra só conta se `extra` a mapeia para `to-do`, `doing` ou `done`.

## Git

`git::init_repo` roda `git init` e guarda a saída do git. O `init` chama isso quando a pasta ainda não tem `.git`.

`git::inspect`. Sem `.git`: `G!`. Com git e sem remoto: `R:!`, e ` *` se sujo. Com remoto, a sigla e `R:{behind} L:{ahead}`. Sem upstream: `R:- L:-`.

| Sigla | Host |
|---|---|
| `GH` | GitHub |
| `GL` | GitLab |
| `G2` | GitHub e GitLab no mesmo repo |
| `GX` | Remoto que não é nenhum dos dois |
| `G!` | Sem `.git` |

`*` é árvore suja. `list` não dá `fetch` sem `--fetch`. A URL do remoto serve para classificar e não aparece na lista.
