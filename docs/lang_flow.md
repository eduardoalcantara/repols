# LANG_FLOW — idioma da tela

## Relação

O título que abre toda tela está em [`saida_flow.md`](saida_flow.md). Os textos em si estão em `core/src/text/en.rs` e `core/src/text/pt_br.rs`. Os dois arquivos têm os mesmos nomes.

## Visão geral

1. A config guarda `lang` em `repols.json`: `en` ou `pt-br`. Campo vazio significa que a pessoa ainda não escolheu.
2. `repols lang en` e `repols lang pt-br` gravam a escolha e imprimem a confirmação. Não abrem menu.
3. `repols lang` sem código, no terminal, pergunta de novo. Esc sai sem gravar.
4. Qualquer outro comando, no terminal, sem `lang` na config, pergunta antes do título. A frase sai dos dois arquivos ao mesmo tempo: `Choose the language for repols / Escolha o idioma do repols: `. Os botões são `en` e `pt-br`. O destaque começa em `en`. Esc sai sem gravar e sem rodar o comando.
5. Sem terminal, e sem `lang` na config, a tela fica em inglês e a config não muda. `repols lang` sem código, fora do terminal, para com erro e diz como gravar.
6. `--quiet` não existe neste comando. Fora do terminal vale o mesmo que não perguntar.
7. Um código diferente de `en` e `pt-br` para com erro. A frase usa o idioma já gravado, ou inglês se ainda não houver escolha.

## O que muda de idioma

Rótulos, menus, perguntas, status, legenda, ficha, ajuda dos comandos e as frases de erro que o repols escreve. O título passa a `GERENCIADOR DE REPOSITÓRIOS` em `pt-br`.

O que o repols grava dentro de um repositório (regras do `.managed-repo`, regra de saída, regra de agente) continua no texto fixo do arquivo. Não segue o idioma da tela.

A frase de erro de parse, como subcomando não reconhecido ou argumento inesperado, sai em `FALHA` / `FAIL` no idioma da config. A ajuda que o repols imprime sem comando, com `--help` e com `-h` usa os textos do idioma, inclusive `Uso`, `Argumentos`, `Opções`, `Comandos`, `[OPÇÕES]`, `[COMANDO]`, `Imprime a ajuda` e `Imprime a versão`. `repols <comando> --help` usa os textos daquele comando.
