# SAIDA_FLOW — título e linha em branco

## Relação

Todo comando passa por aqui antes e depois da área dele. A lista em si está em [`list_flow.md`](list_flow.md).

## Visão geral

1. `cli::run` resolve o idioma em [`lang_flow.md`](lang_flow.md) e depois chama `render::print_opening`. Em `en`, a primeira linha é `REPOSITORY MANAGER`. Em `pt-br`, é `GERENCIADOR DE REPOSITÓRIOS`.
2. Depois do título, a tela ou a pergunta imprime a linha em branco. `cli::run` não imprime outra. `render::begin_body` abre o corpo quando a primeira saída ainda não começou. Os pontos de espera do `list`, do `scan` e do `view` saem depois dessa linha em branco.
3. Sem argumentos, `localized_help` imprime a ajuda geral. Com `--help` ou `-h`, `localized_help_for_args` lê os argumentos e imprime a ajuda do comando ou do subcomando pedido. Sem comando nesse caminho, continua a ajuda geral. `render_help` já termina com uma quebra. O código imprime com `print!`, não com `println!`.
4. Erro de parse do clap: `print_opening(false)`, `leading_blank()`, `err.print()`, `trailing_blank()`, `process::exit`. Esse caminho não volta ao `main`.
5. `main`, no sucesso e no erro, chama `cli::trailing_blank`. No erro, imprime `FAIL {err}` em vermelho (`31`) e depois a linha em branco. Se o título já saiu e o corpo ainda não começou, `begin_body` abre a linha antes do `FAIL`.
6. `trailing_blank` é o fim da execução. Sempre imprime uma linha em branco.
7. `scan`, `remove` e a entrega de template, quando falham no meio e chamam `process::exit(1)`, chamam `trailing_blank` antes, porque o `main` não corre.
8. Cada pergunta começa com `leading_blank`. A pergunta não imprime linha em branco depois de si. O menu vem na linha seguinte. A pergunta seguinte não fica colada no menu da anterior. A mensagem de resultado depois do menu também começa com `leading_blank`. No `init`, o `OK` depois da pergunta do git faz isso. `report_delivery` imprime essa linha em branco antes da frase de entrega do template.

## Cor

`use_color` liga a cor quando a saída é terminal, `--no-color` não foi passado e `NO_COLOR` não está no ambiente. `TERM=dumb` também desliga.

INFO sai em azul claro (`94`). WARN sai em amarelo (`93`). Erro e `FAIL` saem em vermelho (`31`). O menu usa ciano: opção selecionada com fundo ciano e texto branco; as outras, texto ciano. As regras permanentes estão em [`../rules-ui-ux.md`](../rules-ui-ux.md).
