# Validação — 2026-12-19

Nota do usuário e rótulos da ficha.

## O que rodou

Toolchain: `cargo` com a toolchain MSVC padrão deste shell (`stable-x86_64-pc-windows-msvc`).

- `cargo test`: 138 testes, verdes.
- `cargo build`: `core/target/debug/repols.exe`.
- `repols --help`: o comando `note` aparece na lista.
- `repols note` sem repositório: o clap pede o argumento `target`.

## O que não rodou

- O pedido da nota no terminal, o Enter vazio e o menu de apagar. O shell desta sessão não é o terminal interativo do usuário.
- Gravação numa config real. Os testes usaram pasta temporária.
- `repols view` num repositório registrado, para ver `agent-note` e `user-notes` na ficha ao vivo. O teste da ficha cobre os dois rótulos.
