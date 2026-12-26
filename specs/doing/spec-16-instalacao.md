# Spec 16 — Instalação do executável solto

## Objetivo

Quando o `repols` em uso não tem `repols.json` ao lado e ainda não há config anterior, o programa pergunta onde instalar, copia o executável para o lugar escolhido e grava a config. `--install-path` faz o mesmo sem pergunta.

## Dependências

- Relação com `spec-root.md`: o `repols` passa a se instalar no lugar que o usuário escolhe, com config ao lado ou, no Linux, no padrão UNIX.
- Specs anteriores: `spec-01` (config), bootstrap atual do executável solto.
- Norma de comando: `rules.md`, modos passivo e ativo.
- Pré-requisitos técnicos: PATH do usuário no Windows; `~/.profile` no Linux. A conferência quiet usa o PATH do processo, o mesmo que o `SET` mostra.

## Decisões confirmadas (2026-12-24)

- Sem `repols.json` ao lado do executável, a instalação entra em cena. O binário deste repositório também se copia.
- Se não houver `repols.json` ao lado, o Windows procura `%APPDATA%\repols\repols.json`. O Linux procura `~/.config/repols/repols.json`. Se esse arquivo existir, a instalação anterior vale, o programa usa essa config e segue. A pergunta não volta.
- Sem config ao lado e sem essa config anterior, o terminal pergunta: `Você deseja instalar o repols em qual local: [Sair] [Pasta do usuário] [Outra pasta]`.
- Pasta cujo nome, sem distinguir maiúsculas e minúsculas, contém `download` ou `document`, não recebe instalação nem `repols.json`. `Downloads`, `My Documents` e `download-old` entram.
- Windows, `[Pasta do usuário]`: `%APPDATA%\repols\`, executável e `repols.json` juntos.
- Linux, `[Pasta do usuário]`: executável em `~/.local/bin`, config em `~/.config/repols/repols.json`. Sem elevação.
- `[Outra pasta]`: o usuário informa o caminho absoluto. Executável e `repols.json` ficam juntos nessa pasta.
- A pasta do executável entra no PATH do usuário se ainda não estiver. Se a gravação falhar, o programa pede para o usuário colocar a pasta no PATH e segue.
- `--install-path <pasta>` instala sem pergunta e sem terminal.
- No Linux, `--install-path ~/.local/bin` instala separado, como `[Pasta do usuário]`. Qualquer outro `--install-path` instala junto.
- `--quiet` sem `--install-path`, com o `repols` ainda não instalado ou com a pasta do executável fora do PATH do processo, retorna erro.
- Sem terminal, vale o mesmo que `--quiet`.
- Na primeira execução, a pasta do template fica ao lado do `repols.json` escolhido. A chave `template` grava esse caminho. O download do mini-repo vai para essa pasta.

## Escopo

### Quando a instalação roda

- `repols.json` ao lado do executável: já instalado. Segue.
- Sem esse arquivo, e com a config anterior da plataforma: usa essa config e segue.
- Sem os dois: precisa instalar.
- O binário compilado dentro deste repositório também instala.

### Pergunta e pastas proibidas

- A pergunta sai nas duas línguas, porque o idioma ainda pode não ter sido escolhido.
- `[Sair]` e Esc param sem copiar.
- `[Outra pasta]` pede o caminho absoluto.
- A pasta do executável em uso, se for proibida, não recebe `repols.json`. A pergunta continua.
- O destino escolhido, se for proibido, é recusado.

### Destino

- Copia o executável para a pasta de destino. Cria a pasta se faltar.
- Junto: grava `repols.json` nessa pasta, se ainda não existir. Config anterior da plataforma, se existir e o destino ainda não tiver o arquivo, é copiada para o destino.
- Linux separado: grava `repols.json` em `~/.config/repols/`, se ainda não existir. A config anterior, se existir, permanece.
- O restante desta execução lê a config do lugar da instalação.

### PATH

- Confere o PATH do usuário. Se a pasta do executável já estiver lá, não acrescenta de novo.
- Se faltar, tenta acrescentar. Terminal já aberto não vê a alteração.
- Falha na gravação: pede para o usuário colocar a pasta no PATH. A instalação já feita permanece.

### `--install-path` e `--quiet`

- `--install-path <pasta>` é o modo ativo. Sem terminal, instala.
- `--quiet` sem `--install-path`: se não estiver instalado, ou se a pasta do executável não estiver no PATH do processo, para com erro.
- `--quiet` com instalação já feita e pasta no PATH do processo: segue.
- `--install-path` com pasta proibida para com erro.

## Textos propostos

Inglês:

- Pergunta: `Where do you want to install repols?`
- Sair: `Exit`
- Pasta do usuário: `User folder`
- Outra pasta: `Other folder`
- Caminho: `Install path: `
- Pasta proibida: `{path} cannot receive the repols install.`
- Quiet sem instalação: `repols is not installed. Use --install-path.`
- Quiet sem PATH: `{path} is not on PATH. Use --install-path.`
- PATH recusado: `Add {path} to your PATH.`
- Copiado: `repols was copied to {path}.`
- Config criada: `The config file was created at {path}.`

`pt-br`:

- Pergunta: `Você deseja instalar o repols em qual local?`
- Sair: `Sair`
- Pasta do usuário: `Pasta do usuário`
- Outra pasta: `Outra pasta`
- Caminho: `Caminho da instalação: `
- Pasta proibida: `{path} não pode receber a instalação do repols.`
- Quiet sem instalação: `o repols não está instalado. Use --install-path.`
- Quiet sem PATH: `{path} não está no PATH. Use --install-path.`
- PATH recusado: `Coloque {path} no seu PATH.`
- Copiado: `o repols foi copiado para {path}.`
- Config criada: `O arquivo de configuração foi criado em {path}.`

## Fora de escopo

- Alterar o PATH da máquina.
- Instalar em pasta cujo nome contém `download` ou `document`.
- Spec 15 da pasta atual.
- Ensaio manual da spec 14.

## Requisitos

1. Sem `repols.json` ao lado e sem config anterior da plataforma, o terminal pergunta o local.
2. Config anterior em `%APPDATA%\repols\repols.json` ou `~/.config/repols/repols.json` dispensa a pergunta.
3. Pasta com `download` ou `document` no nome, em qualquer caixa, não recebe instalação.
4. Windows, pasta do usuário: `%APPDATA%\repols\`, junto. Linux, pasta do usuário: `~/.local/bin` e `~/.config/repols/`.
5. Outra pasta e `--install-path` diferente de `~/.local/bin` no Linux instalam junto.
6. `--install-path ~/.local/bin` no Linux instala separado.
7. A pasta do executável entra no PATH do usuário se faltar. Falha pede ao usuário e segue.
8. `--quiet` sem `--install-path` exige instalação e PATH do processo.
9. O binário deste repositório também se copia.
10. `Config::path()` lê o `repols.json` ao lado do executável; senão, a config anterior da plataforma.
11. Na primeira execução, a pasta do template fica ao lado do `repols.json` escolhido. A chave `template` grava esse caminho.

## Resultado esperado

Um `repols.exe` em `Downloads`, sem config anterior, pergunta o local, copia-se para a pasta escolhida e grava a config. Com `%APPDATA%\repols\repols.json` já presente, o mesmo executável usa essa config e não pergunta. `repols --install-path R:\cli` instala junto em `R:\cli` sem pergunta.

## Critérios de aceite

- [ ] Sem config ao lado e sem config anterior, o terminal pergunta o local.
- [x] Config anterior da plataforma dispensa a pergunta e é usada.
- [x] Pasta com `download` ou `document` no nome é recusada.
- [ ] Windows, pasta do usuário, instala junto em `%APPDATA%\repols\`.
- [ ] Linux, pasta do usuário e `--install-path ~/.local/bin`, instalam separado.
- [x] Outro `--install-path` instala junto.
- [ ] PATH ausente é acrescentado. Falha pede ao usuário e segue.
- [ ] `--quiet` sem `--install-path` para se não estiver instalado ou se a pasta estiver fora do PATH do processo.
- [ ] O binário deste repositório também se copia.
- [x] Testes do crate passam em pasta temporária.
- [x] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)
- [ ] Na primeira execução, o template fica ao lado do `repols.json` escolhido.

## Impacto

- Usuários / operadores: a primeira execução pergunta o local. Config antiga continua valendo.
- Arquitetura: `bootstrap` pergunta e copia; `Config::path()` passa a procurar ao lado do executável.
- Documentação: `bootstrap_flow.md`, `usuario.md`, `tecnica.md`.

## Arquivos afetados

- `specs/doing/spec-16-instalacao.md`
- `specs/doing/readme.md`
- `core/src/bootstrap.rs`
- `core/src/config/mod.rs`
- `core/src/cli/mod.rs`
- `core/src/menu.rs`
- `core/src/text/en.rs`
- `core/src/text/pt_br.rs`
- `core/src/text/mod.rs`
- `docs/bootstrap_flow.md`
- `docs/usuario.md`
- `docs/tecnica.md`
- `docs/readme.md`
- `status.md`
- `timeline.md`

## Validações

- [ ] `cargo test --offline` cobre config ao lado, config anterior, pasta proibida, junto, separado no Linux, `--install-path`, quiet e PATH do processo.
- [ ] Ensaio manual da pergunta fica para o usuário, depois do `release.ps1`.

## Riscos

- Config antiga em `%APPDATA%\repols\` faz um executável novo em outra pasta seguir sem perguntar. Mitigação aceita: essa config já é instalação anterior.
- `includes` recusa pasta como `download-old`. Mitigação aceita pelo usuário.
- PATH do usuário só vale em terminal novo.

## Próxima spec

- Spec 15 do repositório da pasta atual, em `specs/doing/spec-15-repo-da-pasta-atual.md`.
- Spec 14 do release, em `specs/doing/spec-14-cli-release.md`.
