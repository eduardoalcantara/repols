# Validação — 2026-12-13

Specs 07 (`view`) e 08 (template governado).

## O que rodou

Toolchain: `cargo +stable-x86_64-pc-windows-gnu`, com `--offline`.

- `cargo test --lib`: 90 testes, verdes.
- `cargo build --release`: `core/target/release/repols.exe`, sem aviso.
- `repols view cast --quiet`, `repols show cast --quiet` e `repols repo cast --quiet --max-col-width 24`. A ficha saiu em tabela, o `ROOT` em duas colunas, sem `.git`, e a pergunta de versão foi só texto. O shell do agente não é terminal, então não houve cor nem menu.
- `repols template`, sem template instalado: `template not found`, saída 0.
- `repols list --no-color`: a coluna de template não apareceu, e a legenda ficou só com as siglas de git. As perguntas de versão saíram como texto, sem gravar.
- `package.ps1 -Quiet` sem `core/template`: `FAIL: core/template is missing`.
- Com um mini-repo falso em `core/template`, o pacote `core/dist/repols-0.2.0-windows-x64.zip` saiu com `repols.exe`, `install.ps1` e `template.zip`. Dentro do `template.zip` está `.git`. Árvore suja sem `--force`: `FAIL`. A pasta falsa e o zip foram apagados depois.

## O que não rodou

- `package.sh` e `install.sh`. Neste Windows não foram executados.
- `install.ps1` com o pacote. Ele escreveria em `%LOCALAPPDATA%\repols`. Não foi apontado para a instalação real.
- Menu no teclado: `Don't ask again`, `Pull` e `update --all`. Os mapeamentos de tecla estão em teste. A pergunta ao vivo não abriu menu.
- `repols template` com um template de verdade: versão, commit, remoto e aviso amarelo. O teste de `pull --ff-only` usou um remoto bare local.
- Entrega em um repo registrado de verdade. `install` e `update` foram exercitados em pasta temporária.
- Cor no terminal real. O teste da tabela compara a largura com e sem ANSI, e o da lista cobre o amarelo de `T^`.
