# SAIDA_FLOW — título e linha em branco

## Relação

Todo comando passa por aqui antes e depois da área dele. A lista em si está em [`list_flow.md`](list_flow.md).

## Visão geral

1. `cli::run` resolve o idioma em [`lang_flow.md`](lang_flow.md) e depois chama `render::print_opening`. Em `en`, a primeira linha é `MANAGED REPOSITORIES by Eduardo Alcântara`. Em `pt-br`, é `REPOSITÓRIOS GERENCIADOS por Eduardo Alcântara`.
2. Sem argumentos, `render_help` já termina com uma quebra. O código imprime com `print!`, não com `println!`.
3. Erro de parse do clap: `print_opening(false)`, `err.print()`, `trailing_blank()`, `process::exit`. Esse caminho não volta ao `main`.
4. `main`, no sucesso, chama `cli::trailing_blank`. No erro, imprime `FAIL {err}` e a linha em branco de stderr só quando stderr não é terminal.
5. `trailing_blank` imprime uma linha em branco só quando stdout não é terminal. No terminal a última linha da tela já está fechada, e outra quebra aparece como a segunda linha em branco.
6. `scan` e `remove`, quando falham no meio e chamam `process::exit(1)`, chamam `trailing_blank` antes, porque o `main` não corre.

## Cor

`use_color` liga a cor quando a saída é terminal, `--no-color` não foi passado e `NO_COLOR` não está no ambiente. `TERM=dumb` também desliga.
