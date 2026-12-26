# INIT_FLOW — registrar um repositório

## Relação

O arquivo está em [`managed_repo_flow.md`](managed_repo_flow.md). A data, quando cai no commit, está em [`git_status_flow.md`](git_status_flow.md).

## Visão geral

`run_init` decide a pasta, o git, a categoria e o template. Sem caminho, `init_folder` usa a pasta atual. `.` e `..` viram o caminho absoluto da pasta atual ou da pasta acima. O registro em si é `init_with_category`. O `scan` chama `init_with` direto e não faz estas perguntas: a pasta que ele acha já tem `.git`, e `category` nasce vazio. Depois do registro, se a pasta contém outro repositório git, o `init` faz a mesma procura e a mesma pergunta do `scan`.

O `OK` do registro começa com uma linha em branco. `report_delivery` imprime a linha em branco antes da frase de entrega.

### Pasta

A pasta que já existe segue sem pergunta.

| Entrada | Efeito |
|---|---|
| Pasta existe | Segue. |
| Caminho existe e não é pasta | Para: `não é uma pasta`. |
| Pasta não existe, no terminal | Pergunta `Esta pasta não existe. Criar a pasta?`. Menu `Sair`, `Não`, `Sim`. `Sim` cria a pasta, com os pais que faltarem. `Não`, `Sair` e Esc param antes de registrar. |
| Pasta não existe, fora do terminal | Imprime a pergunta, não cria e para: `não é uma pasta`. |

### Git

A pasta que já tem `.git` segue sem pergunta e sem outro `git init`.

| Entrada | Efeito |
|---|---|
| `--git` | `git::init_repo` se `.git` ainda não existe. Sem terminal também. |
| `--no-git` | Não cria e não pergunta. |
| Sem as duas, no terminal, sem `.git` | Pergunta. Menu `Exit`, `No`, `Yes`. `Yes` cria. `No` segue. `Exit` e Esc param antes de registrar. |
| Sem as duas, fora do terminal, sem `.git` | Imprime a pergunta e não cria. |

`--git` junto de `--no-git` o clap recusa.

### Categoria

Acontece depois da pergunta do git e antes do registro. O fluxo está em [`category_flow.md`](category_flow.md).

| Entrada | Efeito |
|---|---|
| `--category <cat>` | Grava essa categoria. Precisa estar registrada. |
| Sem o parâmetro, no terminal, com categoria registrada | Pergunta. Menu: categorias registradas, `Skip`, `Exit`. `Skip` deixa vazio. `Exit` e Esc param antes de registrar. |
| Sem categoria registrada | Não pergunta. O campo nasce vazio. |
| Sem o parâmetro, fora do terminal | Imprime a pergunta, o campo nasce vazio e o registro segue. |
| Arquivo já existe | Não reescreve `category`. |

### Template

Acontece depois do `OK` do registro.

| Entrada | Efeito |
|---|---|
| `--template` | Se o repo ainda não tem versão, a entrega de `repols template install`. Se está atrasado, a entrega de `repols template update`. Se já está em dia ou já recebeu a versão em uso, não entrega. |
| `--no-template` | Não entrega e não pergunta. |
| Sem as duas, no terminal, sem versão | Pergunta `Instalar o template neste repositório?`. O mesmo menu. `Yes` entrega. `No` termina. `Exit` e Esc terminam com o registro já feito. |
| Sem as duas, no terminal, atrasado | Pergunta `Este repositório tem o template {from}. Atualizar para {to}?`. O mesmo menu. `Yes` atualiza. |
| Sem as duas, no terminal, em dia ou já entregue | Não pergunta. |
| Sem as duas, fora do terminal | Imprime a pergunta cabível e não entrega. Em dia ou já entregue, não imprime pergunta. |

`--template` junto de `--no-template` o clap recusa.

`Exit` na pergunta do template deixa o registro feito e ainda oferece os filhos.

### Filhos

Depois do registro, `scan::discover` caminha a pasta alvo. Sem outro repositório git além da própria pasta, o `init` termina. Com filho, imprime `Managed` e `Not Managed` e, no terminal, o menu `Exit`, `Select repos from list above`, `Manage all repos above`. O menu pinta os caminhos de fora, como no `scan`. A escolha chama `scan::execute`. Cada iniciado imprime `{path} is now managed by me.`. `Manage all` e `Select` só iniciam quem está em `Not Managed`. Se essa escolha não inicia ninguém e ninguém falha, a tela diz `No repository was started.`. `Exit` não imprime essa frase. Fora do terminal, os caminhos de fora também saem na lista e ninguém é iniciado. O `scan` continua o comando próprio dessa procura.

### Registro

`init_with_category(pasta, config, category)`:

1. A pasta tem de existir. O caminho é o canônico, sem prefixo `\\?\`.
2. Se não há `.managed-repo`, ou há e `updated_at` está vazio, e `git::inspect` não tem último commit: `newest_file_stamp` antes de escrever. Pula `.git`, `node_modules`, `target`, atalho, o próprio `.managed-repo` e os arquivos de agente que já existem.
3. Sem arquivo: `ManagedFile::create_with_category` com essa data, se houver, e com `category`.
4. Com arquivo e data achada: `set_updated_at`. Data já preenchida não muda. Se há commit, a data do arquivo fica vazia e a lista usa o commit.
5. `compat::apply`.
6. `Config::add` e `save`.
7. Devolve o caminho. `run_init` imprime uma linha em branco e `OK   {caminho}`.

## Arquivos de agente

`compat::apply` acrescenta `AGENT_RULE` se o arquivo existe e ainda não cita `.managed-repo`. Arquivo único: a regra vai no fim. Diretório de regras: arquivo novo dentro dele (`repols.mdc` em `.cursor/rules`, com `alwaysApply: true`). Arquivo existente de regras não é reescrito.

Se nenhum arquivo de agente existe, cria `AGENTS.md` com a regra.

A regra, em inglês: ler e seguir o `.managed-repo` na raiz do repo.

Na entrega do template, a regra do `.managed-repo` manda mesclar esse `AGENTS.md` com `_AGENTS.md`. O texto que o usuário já escreveu permanece. Entram a regra do repols e as regras do template. Um repositório usado há tempos não perde o arquivo.
