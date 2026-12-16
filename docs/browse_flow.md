# Browse — fluxo interno

`repols browse <repo>` abre a pasta de um repositório já registrado numa janela nova do Explorer. O alvo resolve como no `view`: nome, caminho ou pedaço final. Mais de um resultado lista os caminhos e para. Pasta que não existe mais não abre.

O comando chama `explorer.exe /n,"<pasta>"`. `/n` pede a janela nova. A vírgula cola o caminho nessa opção e as aspas preservam o espaço. Sem isso, o Explorer abre Documentos. O prompt volta assim que a janela abre. A tela diz `Opening {pasta} in Explorer.`

Fora do Windows, a mensagem é `browse opens a folder in Windows Explorer.`
