# Abrir — fluxo interno

`repols open` abre um repositório já registrado. O alvo resolve como no `view`: nome, caminho ou pedaço final. `.` e `..` viram a pasta atual ou a pasta acima. Sem argumento, dentro da pasta de um repo registrado, abre esse repo com a ferramenta gravada. `repols open <ferramenta>` sem repo, dentro dessa pasta, abre esse repo nessa ferramenta. Mais de um resultado lista os caminhos e para. Pasta que não existe mais não abre.

## Comandos

| Comando | Efeito |
|---|---|
| `repols open --default <ferramenta>` | Grava a ferramenta no config, campo `opener`. Não abre repo. |
| `repols open <repo>` | Abre com o `opener` gravado. |
| `repols open` | Dentro da pasta registrada, abre esse repo com o `opener` gravado. Fora dela, pede o repo. |
| `repols open <ferramenta>` | Dentro da pasta registrada, abre esse repo nessa ferramenta. Fora dela, o argumento continua sendo o repo. |
| `repols open <ferramenta> <repo>` | Abre com essa ferramenta só nessa vez. O `opener` fica. |
| `repols open <ferramenta> --path <executável>` | Grava o executável no campo `opener_paths`. Não abre repo. Um nome que não está na lista também é gravado. |
| `repols open <repo> --admin` | Abre o repositório no modo elevado (administrador). Também aceita `-a`. |

Um argumento só é o repo, mesmo quando o texto é `cursor` ou `code`. `--default` junto com um repo para, sem gravar e sem abrir. Sem `opener`, `repols open <repo>` para e pede `repols open --default cursor`.

A lista fixa é `cursor`, `grok`, `code`, `codex`, `claude`. Um nome fora dela, sem caminho gravado, para e diz para registrar com `repols open <nome> --path <arquivo>`. Com o caminho gravado, `repols open <nome> <repo>` abre esse arquivo e passa a pasta como único argumento. `repols open --default <nome>` aceita esse nome depois que o caminho existe.

Config antigo sem `opener` continua carregando.

## Como cada ferramenta recebe a pasta

| Ferramenta | Processo | Terminal |
|---|---|---|
| `cursor` | `cursor <pasta>` | devolve o prompt quando o comando termina |
| `code` | `code <pasta>` | devolve o prompt quando o comando termina |
| `grok` | `grok --cwd <pasta>` | fica até o agente sair |
| `codex` | `codex -C <pasta>` | fica até o agente sair |
| `claude` | `claude`, com o diretório de trabalho na pasta | fica até o agente sair |

`claude` não recebe a pasta como argumento, para o caminho não virar prompt. `cursor` abre o app. `grok` é o agente de terminal. O comando do VS Code é `code`. Um nome registrado pelo usuário recebe a pasta como o `cursor`: `<arquivo> <pasta>`.

O repols espera o processo terminar. Sem caminho gravado, procura o nome no PATH. Se não achar, a mensagem é `{nome} was not found.` Com caminho gravado, o processo é esse arquivo. Se o arquivo sumiu, a mensagem diz que não é um arquivo.

`--path` exige o nome da ferramenta e um arquivo que exista. Junto com um repo, ou junto com `--default`, para sem gravar. Ao gravar, a tela diz `Opener {ferramenta} is {arquivo}.`

Antes de abrir, a tela diz `Opening {pasta} with {ferramenta}.` Se houver caminho gravado, o segundo campo é esse arquivo. Ao gravar o padrão, diz `Default opener is {ferramenta}.`

O `update` não abre o repo.

## Modo elevado (`--admin` / `-a`)

`repols open <repo> --admin` (ou `-a`) executa o editor no modo elevado. No Windows, o processo é iniciado através do PowerShell com `-Verb RunAs` (elevando privilégios com o UAC). No Linux, o processo é disparado via `sudo`. Funciona tanto com o opener padrão quanto com ferramenta explícita (`repols open code <repo> --admin`) ou diretório atual (`repols open --admin`).

