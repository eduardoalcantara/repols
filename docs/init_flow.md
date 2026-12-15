# INIT_FLOW — registrar um repositório

## Relação

O arquivo está em [`managed_repo_flow.md`](managed_repo_flow.md). A data, quando cai no commit, está em [`git_status_flow.md`](git_status_flow.md).

## Visão geral

`init_with(pasta, config)`:

1. A pasta tem de existir. O caminho é o canônico, sem prefixo `\\?\`.
2. Se não há `.managed-repo`, ou há e `updated_at` está vazio, e `git::inspect` não tem último commit: `newest_file_stamp` antes de escrever. Pula `.git`, `node_modules`, `target`, atalho, o próprio `.managed-repo` e os arquivos de agente que já existem.
3. Sem arquivo: `ManagedFile::create_with` com essa data, se houver.
4. Com arquivo e data achada: `set_updated_at`. Data já preenchida não muda. Se há commit, a data do arquivo fica vazia e a lista usa o commit.
5. `compat::apply`.
6. `Config::add` e `save`.
7. A tela imprime `OK   {caminho}`.
8. Com `--template`, em seguida vale a entrega de `repols template install` nessa pasta. Sem a flag, o template não entra.

## Arquivos de agente

`compat::apply` acrescenta `AGENT_RULE` se o arquivo existe e ainda não cita `.managed-repo`. Arquivo único: a regra vai no fim. Diretório de regras: arquivo novo dentro dele (`repols.mdc` em `.cursor/rules`, com `alwaysApply: true`). Arquivo existente de regras não é reescrito.

Se nenhum arquivo de agente existe, cria `AGENTS.md` com a regra.

A regra, em inglês: ler e seguir o `.managed-repo` na raiz do repo.
