# Manifesto de cache das ferramentas

Pesquisa de 2026-12-22. O script `configure-cache-folders.ps1` lê esta tabela. Só o pnpm muda de pasta. Sem pnpm, `SKIP`.

Destino do pnpm: `R:\resources\cache\pnpm-store` e `R:\resources\cache\pnpm-cache`.

O npm permanece no caminho padrão. O operador escolhe npm ou pnpm em cada repo.

nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as outras ferramentas ficam no caminho de origem.

O script pergunta o caminho atual ao próprio pnpm. Não assume o padrão da documentação. Escopo de máquina (`/M`) fica de fora.

Não move `node_modules`, `target`, `.venv`, `.gradle` de projeto, nem o cache de compilação do Go (`GOCACHE`).

## Tabela

| Pasta | Ferramenta | Como detectar | Como ler o caminho atual | Como apontar | O que preservar | Fonte |
|---|---|---|---|---|---|---|
| `pnpm-store` | pnpm | `pnpm` no PATH | `pnpm store path` | `pnpm config set store-dir <pasta>` | O store atual. `pnpm store path` muda com o disco do diretório corrente: em `C:\` aponta `%LOCALAPPDATA%\pnpm\store\v11`; em `D:\` aponta `D:\.pnpm-store\v11`. A pasta ainda não existia em 2026-12-22 | [pnpm storeDir](https://pnpm.io/settings/store) |
| `pnpm-cache` | pnpm | `pnpm` no PATH | `pnpm config get cache-dir` | `pnpm config set cache-dir <pasta>` | O cache de metadados, separado do store | [pnpm cacheDir](https://pnpm.io/settings/other) |

## Ficam na origem

| Ferramenta | Caminho típico neste host | Motivo |
|---|---|---|
| npm | cache padrão do npm; `.npmrc` do usuário se existir | Confirmado: npm não muda. npm já copia para o `node_modules` do repo |
| nvm | `C:\Users\ed0\AppData\Local\nvm` | Caminho de origem |
| Maven | `%USERPROFILE%\.m2` | Caminho de origem |
| Gradle | `%USERPROFILE%\.gradle` | Caminho de origem |
| Go | `GOMODCACHE` padrão | Caminho de origem |
| Cargo | `%USERPROFILE%\.cargo` | Caminho de origem |
| rustup | `%USERPROFILE%\.rustup` | Caminho de origem |
| NuGet | `%USERPROFILE%\.nuget\packages` | Caminho de origem |
| pip | cache padrão do pip | Caminho de origem |

Yarn, Bun, Deno, uv, Poetry, conda, Composer e vcpkg também ficam na origem. Não estão no manifesto do workstation deste host.

## Regras do script

1. Detectar o pnpm. Sem pnpm, `SKIP`.
2. Ler o store e o cache atuais pelo comando da tabela. Ler `pnpm store path` a partir de `C:\`.
3. Criar `R:\resources\cache\pnpm-store` e `R:\resources\cache\pnpm-cache` se faltarem.
4. Copiar o conteúdo atual para o destino quando a origem existir e o destino estiver vazio.
5. Apontar o pnpm pelo mecanismo da tabela, com caminho absoluto em `R:`.
6. Conferir de novo o caminho atual. Se não for o destino, `FAIL` e não apagar a origem.
7. Guardar o caminho anterior para o `--uninstall`.
8. `--uninstall` devolve o caminho anterior e não apaga `R:\resources\cache`.

O pnpm pede store no mesmo volume do projeto. Com os repositórios em `R:`, o store e o cache ficam em `R:\resources\cache\`.
