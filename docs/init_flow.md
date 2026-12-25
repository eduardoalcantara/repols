# INIT_FLOW — registrar um repositório

## Relação

O arquivo está em [`managed_repo_flow.md`](managed_repo_flow.md). A data, quando cai no commit, está em [`git_status_flow.md`](git_status_flow.md).

## Visão geral

`run_init` decide o git e o template. Sem caminho, `init_folder` usa a pasta atual. `.` e `..` viram o caminho absoluto da pasta atual ou da pasta acima. O registro em si é `init_with`. O `scan` chama `init_with` direto e não faz estas perguntas: a pasta que ele acha já tem `.git`.

### Git

A pasta que já tem `.git` segue sem pergunta e sem outro `git init`.

| Entrada | Efeito |
|---|---|
| `--git` | `git::init_repo` se `.git` ainda não existe. Sem terminal também. |
| `--no-git` | Não cria e não pergunta. |
| Sem as duas, no terminal, sem `.git` | Pergunta. Menu `Exit`, `No`, `Yes`. `Yes` cria. `No` segue. `Exit` e Esc param antes de registrar. |
| Sem as duas, fora do terminal, sem `.git` | Imprime a pergunta e não cria. |

`--git` junto de `--no-git` o clap recusa.

### Template

Acontece depois do `OK` do registro.

| Entrada | Efeito |
|---|---|
| `--template` | A entrega de `repols template install`. |
| `--no-template` | Não entrega e não pergunta. |
| Sem as duas, no terminal | Pergunta. O mesmo menu. `Yes` entrega. `No` termina. `Exit` e Esc terminam com o registro já feito. |
| Sem as duas, fora do terminal | Imprime a pergunta e não entrega. |

`--template` junto de `--no-template` o clap recusa.

### Registro

`init_with(pasta, config)`:

1. A pasta tem de existir. O caminho é o canônico, sem prefixo `\\?\`.
2. Se não há `.managed-repo`, ou há e `updated_at` está vazio, e `git::inspect` não tem último commit: `newest_file_stamp` antes de escrever. Pula `.git`, `node_modules`, `target`, atalho, o próprio `.managed-repo` e os arquivos de agente que já existem.
3. Sem arquivo: `ManagedFile::create_with` com essa data, se houver.
4. Com arquivo e data achada: `set_updated_at`. Data já preenchida não muda. Se há commit, a data do arquivo fica vazia e a lista usa o commit.
5. `compat::apply`.
6. `Config::add` e `save`.
7. Devolve o caminho. `run_init` imprime `OK   {caminho}`.

## Arquivos de agente

`compat::apply` acrescenta `AGENT_RULE` se o arquivo existe e ainda não cita `.managed-repo`. Arquivo único: a regra vai no fim. Diretório de regras: arquivo novo dentro dele (`repols.mdc` em `.cursor/rules`, com `alwaysApply: true`). Arquivo existente de regras não é reescrito.

Se nenhum arquivo de agente existe, cria `AGENTS.md` com a regra.

A regra, em inglês: ler e seguir o `.managed-repo` na raiz do repo.

Na entrega do template, a regra do `.managed-repo` manda mesclar esse `AGENTS.md` com `_AGENTS.md`. O texto que o usuário já escreveu permanece. Entram a regra do repols e as regras do template. Um repositório usado há tempos não perde o arquivo.
