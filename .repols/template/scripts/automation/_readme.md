# scripts/automation/

Scripts de tarefas repetíveis do repositório.

`assemble-mini-repo.ps1` e `assemble-mini-repo.sh` montam o mini-repo: a árvore do template com `_` no início do nome de cada arquivo, git próprio no destino, e os controles `.template-version` e `template-changes.md` sem `_`.

Mantenha equivalência `.sh` / `.ps1` quando ambos existirem.
