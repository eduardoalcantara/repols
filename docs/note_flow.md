# NOTE_FLOW — nota do usuário

## Relação

O alvo resolve como no [`view_flow.md`](view_flow.md). A ficha mostra a nota em `user-notes`. O idioma está em [`lang_flow.md`](lang_flow.md).

## Visão geral

1. `repols note <repo> <texto>` grava a nota. Sem alvo, dentro da pasta registrada, usa esse repo. `.` e `..` resolvem como no `view`. As palavras da linha viram um texto só. O texto novo substitui o anterior. Fora de um repo registrado, sem alvo, o comando pede o repo.
2. A nota fica em `user_notes` no `repols.json`, chaveada pelo caminho do repositório. O `.managed-repo` não muda. Tirar o repo da lista apaga a nota.
3. Sem texto, no terminal e sem `--quiet`, o comando imprime `User note: ` e lê uma linha. Texto grava. Enter vazio, se já houver nota, pergunta `Delete the previous user note?` com o menu `Exit`, `No`, `Yes`. Enter vazio sem nota anterior sai sem gravar.
4. `repols note <repo> --clear` apaga sem perguntar. `--clear` com texto para com `--clear does not take note text`.
5. `--quiet`, ou saída sem terminal, não pergunta. Sem texto, imprime a nota atual, ou `{caminho}: no user note.`
6. Em `pt-br`, o pedido é `Nota do usuário: ` e a pergunta é `Apagar a nota anterior do usuário?`.

## Textos

- Gravou: `{caminho}: user note saved.`
- Apagou: `{caminho}: user note deleted.`
- Sem nota, no modo que só informa: `{caminho}: no user note.`
