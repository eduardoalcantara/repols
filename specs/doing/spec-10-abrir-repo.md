# Spec 10 — Abrir um repositório numa ferramenta

## Objetivo

Abrir um repositório já gerenciado na ferramenta escolhida, sem procurar o caminho à mão depois de uma atualização.

## Dependências

- Relação com `spec-root.md`: a visão global já sabe qual pasta o nome aponta. Abrir essa pasta é o passo seguinte a uma atualização.
- Specs anteriores: `spec-01` (config), `spec-07` (resolução do alvo no `view`).
- Pré-requisitos técnicos: o executável da ferramenta precisa estar no PATH no momento de abrir. Gravar o padrão não exige que ele exista.

## Escopo

- `repols open --default <ferramenta>` grava a ferramenta e não abre repo.
- `repols open <repo>` abre com a ferramenta gravada.
- `repols open <ferramenta> <repo>` abre com essa ferramenta só nessa vez e não muda o padrão.
- Ferramentas: `cursor`, `grok`, `code`, `codex`, `claude`.
- O alvo resolve como no `view`: nome, caminho ou pedaço final. Mais de um resultado lista os caminhos e para.
- `cursor <pasta>` e `code <pasta>` abrem a pasta e devolvem o prompt quando o comando deles termina.
- `grok --cwd <pasta>`, `codex -C <pasta>` e `claude` com diretório de trabalho na pasta tomam o terminal até sair.
- Se o executável não está no PATH, a mensagem diz o nome e o programa sai.
- A escolha fica no config, campo `opener`. Config antigo sem o campo continua válido.

## Fora de escopo

- Abrir sozinho no fim do `update`.
- Instalar `cursor`, `grok`, `code`, `codex` ou `claude`.
- O nome `vscode`. O comando do VS Code é `code`.
- `grok-build`. O app abre com `cursor`. `grok` é o agente de terminal.
- Menu, `--quiet` ou `--force`.

## Requisitos

1. Sem padrão gravado, `repols open <repo>` para e diz para usar `repols open --default cursor`.
2. Ferramenta fora da lista para e lista os cinco nomes.
3. `--default` junto com um repo para, sem gravar e sem abrir.
4. Pasta registrada que não existe mais não é aberta.
5. Um argumento só é sempre o repo, mesmo que o texto seja o nome de uma ferramenta.

## Resultado esperado

Depois de `repols open --default cursor`, `repols open mayte` abre a pasta registrada `mayte` com `cursor`.

## Critérios de aceite

- [x] `repols open --default cursor` grava `opener` e deixa o resto do config.
- [x] `repols open <repo>` usa esse `opener`.
- [x] `repols open code <repo>` usa `code` sem trocar o padrão.
- [x] Alvo ambíguo ou ausente usa a mesma frase do `view`.
- [x] Executável ausente produz `cursor was not found.` (com o nome real).
- [x] Testes do crate passam na toolchain GNU.
- [x] `docs/open_flow.md`, `docs/usuario.md`, `docs/tecnica.md`, `status.md` e `timeline.md` atualizados.

## Impacto

- Usuários / operadores: um comando a mais para abrir o repo já resolvido.
- Arquitetura: módulo `open` e o campo `opener` no config.
- Documentação: fluxo novo e a linha no guia de quem usa.

## Arquivos afetados

- `core/src/open/mod.rs`
- `core/src/cli/mod.rs`
- `core/src/config/mod.rs`
- `docs/open_flow.md`
- `docs/usuario.md`
- `docs/tecnica.md`
- `docs/readme.md`
- `docs/ia.md`

## Validações

- [x] `cargo +stable-x86_64-pc-windows-gnu test --offline --lib`
- [x] Build release para o `repols.exe` que já está em uso.

## Riscos

- `claude` não tem flag de pasta. O caminho vai no diretório de trabalho, para não virar prompt.
- `cursor` e `code` nesta máquina são `.cmd`. O processo espera o comando terminar. Se o comando não devolver o prompt, a limitação fica declarada.

## Acréscimo — executável fora do PATH

- `repols open <ferramenta> --path <executável>` grava o arquivo dessa ferramenta em `opener_paths`.
- A abertura seguinte dessa ferramenta usa o arquivo gravado.
- O arquivo precisa existir. `--path` com um repo não grava.

## Acréscimo — ajuda do comando e `--default` com `--path`

- `repols <comando> --help` lista as opções daquele comando e `--no-color`. Não lista `--install-path` nem `--install-git`.
- `repols --help` continua listando `--install-path` e `--install-git`.
- As duas flags de instalação continuam globais: valem antes ou depois do comando. Só saem da ajuda do comando.
- `repols open --default <ferramenta> --path <executável>` grava o arquivo dessa ferramenta e também a torna o padrão. Não abre repo.
- `--default` junto com um repo continua parando, sem gravar e sem abrir.
- `--path` junto com um repo continua parando, sem gravar.
- O arquivo de `--path` precisa existir.
- A combinação `--default` com `--path` ainda não está no código. Hoje o comando para e diz para usar um ou o outro.

## Acréscimo — modo elevado (`--admin` / `-a`)

- `repols open <repo> --admin` (ou `-a`) executa o editor no modo elevado (como Administrador no Windows via PowerShell `Start-Process -Verb RunAs`, ou `sudo` no Linux).
- Funciona com ferramenta explícita (`repols open code <repo> --admin`), ferramenta padrão, ou repositório do diretório de trabalho (`repols open --admin`).

## Próxima spec

- a definir
