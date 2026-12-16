## Estrutura de Módulos (Rust 2018+)

- **Proibido o uso de `mod.rs`** em qualquer crate, workspace ou submódulo.
- **Módulo simples (sem submódulos):** criar como arquivo plano `src/<modulo>.rs` (ex.: `src/cli.rs`, `src/config.rs`).
- **Módulo composto (com submódulos):** usar o arquivo raiz `src/<modulo>.rs` e a pasta `src/<modulo>/` para os submódulos internos (ex.: `src/text.rs` + `src/text/pt_br.rs`).
- **Raiz de `src/`:** manter apenas `main.rs` e/ou `lib.rs` como pontos de entrada, além dos arquivos de módulos de primeiro nível.
