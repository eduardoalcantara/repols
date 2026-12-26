# IA — por onde investigar

Leia isto antes de alterar o comportamento do `repols`.

## Ordem

1. A área tem um `docs/*_flow.md`. Leia esse arquivo. O índice está em [`readme.md`](readme.md).
2. O mapa dos módulos está em [`tecnica.md`](tecnica.md). O que a pessoa vê está em [`usuario.md`](usuario.md). As regras permanentes da tela estão em [`../rules-ui-ux.md`](../rules-ui-ux.md).
3. `status.md` e `timeline.md` dizem o que mudou. Não descrevem o caminho do código.
4. O CCIA em `prompts/` é a conversa literal. Não é o fluxo. Não leia o CCIA sem o usuário apontar o arquivo.

## No mesmo trabalho

Mudou o que uma área faz: atualize o `*_flow.md` dessa área antes de encerrar. Mudou texto ou ordem na tela: `usuario.md`. Mudou qual módulo faz o quê: `tecnica.md`.

Se o fluxo e o código discordarem, vale o código do escopo confirmado. Corrija o fluxo na mesma entrega.

## Ficha

O idioma da tela está em [`lang_flow.md`](lang_flow.md). Um rótulo novo entra nos dois arquivos de `core/src/text/`, com o mesmo nome. `view`, `show` e `repo` são o mesmo comando. O fluxo está em [`view_flow.md`](view_flow.md). Sem `<repo>`, dentro da pasta registrada, o comando cabível usa esse repo. `.` e `..` viram a pasta atual ou a pasta acima. Na ficha, o git sai por extenso. A lista continua com a sigla. O template está em [`template_flow.md`](template_flow.md). A IA do repo alvo aplica `.repols/template/`; o repols só entrega a pasta. `repols open` abre um repo já registrado; o fluxo está em [`open_flow.md`](open_flow.md). `repols browse` abre a pasta no Explorer; o fluxo está em [`browse_flow.md`](browse_flow.md). `repols note` grava a nota do usuário; o fluxo está em [`note_flow.md`](note_flow.md). Na ficha, `agent-note` é `observacao` e `user-notes` é essa nota. `repols backup` copia o repo gerenciado; o fluxo está em [`backup_flow.md`](backup_flow.md). A sigla `BK` do `list` e a linha `backup` do `view` saem desse módulo. `repols archive` tira o repo da lista viva sem perder o gerenciamento; o fluxo está em [`archive_flow.md`](archive_flow.md). `repols release` executa o script de release do repo; o fluxo está em [`release_flow.md`](release_flow.md). A categoria está em [`category_flow.md`](category_flow.md). A instalação do git na primeira execução está em [`bootstrap_flow.md`](bootstrap_flow.md).
