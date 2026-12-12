# Validação — 2026-12-11

Ciclo inicial do `repols` (specs 01, 02, 04, 05, 03 e 06).

## O que rodou

Toolchain usada: `stable-x86_64-pc-windows-gnu`, via `RUSTUP_TOOLCHAIN`. Os scripts chamam `cargo` sem fixar a toolchain.

- `cargo test` em `/core`: 42 testes, verdes.
- `core/scripts/build.ps1 -Ssh`: release em `core/target/release/repols.exe`. Cabeçalho desenhado pelo `table-cli`.
- `core/scripts/test.ps1 -Ssh`: `cargo test`, ajuda sem parâmetros (código 0) e `list` sem `--fetch`.
- `core/scripts/install.ps1 -Ssh`: copiou o binário para `%LOCALAPPDATA%\repols\bin` e acrescentou essa pasta ao PATH do usuário.
- `core/scripts/install.ps1 -Uninstall -Force -Ssh`: removeu o binário, o manifesto, a pasta e a entrada de PATH. O PATH do usuário voltou ao valor anterior.
- `install.ps1 -Uninstall -Ssh` sem `-Force`: `FAIL: desinstalação com --quiet ou --ssh exige --force`.

## O que não rodou

- Scripts `.sh`. `bash` neste PATH é o WSL e não chegou a abrir. Não há Git Bash em `C:\Program Files\Git\bin\bash.exe`. O contrato dos `.sh` espelha o dos `.ps1`, mas eles não foram executados.
- Toolchain MSVC padrão. `cargo test` sem override não linka neste shell: falta `kernel32.lib`.
- Ramo do cabeçalho sem `table-cli`. O binário está instalado, então o `FAIL` de ausência não foi provocado.
- `repols scan` no disco inteiro.
- `init` nos irmãos de `core/tool`. Os testes de `init`, `scan` e `update` usaram pasta temporária e um config temporário. O binário grava no config real do usuário; não foi apontado para os irmãos.
- Redimensionar o terminal à mão. O `list` real, com o config vazio, só imprimiu o cabeçalho. Larguras 12, 60, 100, 120, 140 e 160 foram injetadas no teste de layout.
- Perguntas interativas no teclado (menu do `scan`, confirmação do `update` e do uninstall). Os parsers numéricos estão cobertos por teste. O uninstall com `--ssh` sem `--force` foi executado e recusou.
