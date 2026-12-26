# rules-ui-ux.md — UI e UX do `repols`

Regras permanentes da tela e da operação no terminal. Valem para o CLI em `core/`. Scripts de repositório continuam em `rules-scripts.md`.

Quando uma alteração de tela conflitar com um pedido pontual, estas regras permanecem. Pedido novo de UI ou UX entra aqui no mesmo trabalho.

## Cabeçalho

Toda tela abre com o título sozinho:

- `en`: `REPOSITORY MANAGER`
- `pt-br`: `GERENCIADOR DE REPOSITÓRIOS`

O título não leva nome de pessoa.

Toda tela abre com o título, inclusive erro de parse, `--version`, `--help` e idioma inválido. O título segue o idioma da config.

## Linha em branco

- O título fica sozinho. A linha em branco depois do título é a primeira linha da tela ou da pergunta. O CLI não imprime outra linha em branco depois do título.
- Cada função que escreve várias linhas no terminal começa com uma linha em branco. `list` começa assim. Cada pergunta também.
- A pergunta não imprime linha em branco depois de si. O menu vem na linha seguinte.
- A pergunta seguinte começa com uma linha em branco e não fica colada no menu da pergunta anterior.
- A mensagem de resultado depois de um menu começa com uma linha em branco.
- A função que imprime a entrega do template começa com uma linha em branco.
- O fim da execução passa por uma função só, chamada sempre que o programa termina. Essa função imprime uma linha em branco.
- Se o corpo já começou, a linha de `FAIL` / `FALHA` começa com uma linha em branco.

## Cores

Com cor ligada:

| Tipo | Cor | Código |
|---|---|---|
| INFO | azul | `94` |
| WARN | amarelo | `93` |
| Erro e `FAIL` | vermelho | `31` |
| Pergunta | branco claro | `97` |
| Menu | ciano | texto ciano; opção selecionada com fundo ciano e texto branco |

Menu não usa vermelho. Vermelho fica para erro, `NOT FOUND` e estados de atraso já definidos nos fluxos.

`--no-color`, `NO_COLOR` e saída que não é terminal desligam a cor. O texto permanece.

Na lista, a coluna de git tem a largura do git mais largo daquela lista. A linha com git mais curto ganha espaços à direita. A coluna da sigla de template tem a largura da sigla mais larga daquela lista. `T` ganha espaço à direita. As barras de tasks começam na mesma coluna.

## Erro com correção

Quando a falha tem correção conhecida, a mensagem de erro diz o que aconteceu e o que a pessoa faz em seguida.

Erro de parse da linha de comando sai como `FAIL` / `FALHA`, no idioma da config, depois do título e da linha em branco. A ajuda usa o mesmo idioma nos títulos `Usage` / `Uso`, `Arguments` / `Argumentos`, `Options` / `Opções`, `Commands` / `Comandos`, em `[OPTIONS]` / `[OPÇÕES]`, `[COMMAND]` / `[COMANDO]`, e nos textos de `--help` e `--version`.

`repols <comando> --help` lista as opções daquele comando e `--no-color`. Não lista `--install-path` nem `--install-git`. `repols --help` lista as duas.

No Windows, se o Agendador recusar a tarefa de bloqueio do backup com acesso negado, a mensagem pede para abrir o terminal como administrador e executar `repols backup schedule on`.
