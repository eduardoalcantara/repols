# scripts/infra/repo-disks/

Scripts deste host para o volume `R:`. Não entram no `repols`.

| Script | Função |
|---|---|
| `create-disks.ps1` | Localiza os dois Samsung e cria o espelho `R:`. Apaga os dois discos. Só formata com confirmação, ou com `--quiet --force`. |
| `create-disk-folders.ps1` | Cria `R:\repos\` e `R:\resources\`. Sem `R:`, para. |
| `configure-cache-folders.ps1` | Lê `cache-manifest.md` e aponta só o pnpm. `--uninstall` devolve o caminho anterior. |
| `cache-manifest.md` | Detecção, leitura e destino do pnpm. |

A criação de `R:` não roda sem confirmação nova. `--quiet` sem `--force` não formata e não troca cache.
