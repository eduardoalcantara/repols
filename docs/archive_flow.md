# ARCHIVE_FLOW — repositório arquivado

## Relação

| Documento | Papel |
|---|---|
| [`list_flow.md`](list_flow.md) | Lista viva e a linha da quantidade arquivada |
| [`view_flow.md`](view_flow.md) | Resolução do alvo |
| [`backup_flow.md`](backup_flow.md) | A sigla `BK` segue o caminho atual do repo |

## Visão geral

1. `repols archive` lista só os arquivados, com as mesmas colunas de `repols list`. Sem arquivado, imprime `No archived repositories.` Dentro da pasta de um repo registrado, sem alvo e sem `--path`, arquiva esse repo.
2. `repols archive --path <pasta>` grava a pasta. Sem pasta, no terminal, pede `Archive path: `. `--quiet` sem pasta para e pede `--path`. `--path` sem alvo não usa a pasta atual.
3. `repols archive <repo>` resolve o alvo como o `view`. `.` e `..` viram a pasta atual ou a pasta acima. Sem pasta gravada, pede o caminho pela mesma função de `--path`.
4. No terminal, pergunta `Do you confirm to send {repo} to the archive folder?` com menu `Exit`, `No`, `Yes`. `--force` arquiva sem essa pergunta. `--quiet` sem `--force` não move.
5. O repo vai para a pasta de arquivados com o mesmo nome. O gerenciamento permanece. O `repols.json` guarda o caminho de origem. Nota, backup e recusa de template acompanham o caminho novo.
6. `repols list` omite o arquivado. Se houver ao menos um, a linha depois da lista é `there are more {n} repo{s} archived not shown in this list.`
7. `repols archive <repo> --unarchive` devolve o repo ao caminho de origem. Origem ocupada para com `{caminho} already exists.` `--unarchive` com `--path` é erro.
8. Repo já arquivado não arquiva de novo. `--unarchive` em repo vivo para.

## Textos

- Confirmação: `Do you confirm to send {repo} to the archive folder?`
- Sem pasta no quiet: `archive path is not set. Use --path.`
- Quiet sem force: `--quiet requires --force.`
- Em `pt-br`, a linha do `list` é `há mais {n} repo{s} arquivado{s} fora desta lista.`
