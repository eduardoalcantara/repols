# Spec 15 — Repositório da pasta atual

## Objetivo

Quando o `repols` roda dentro da pasta de um repositório e o comando aceita `<repo>`, a omissão desse argumento usa esse repositório. Fora dessa pasta, cada comando mantém o comportamento que já tem sem o alvo.

## Dependências

- Relação com `spec-root.md`: a visão global dos repositórios locais passa a valer também para quem já está na pasta de um repo.
- Specs anteriores: `spec-03` (`init` e `update`), `spec-07` (`view` e resolução do alvo), `spec-08` (template), `spec-10` (`open` e `browse`), `spec-11` (`backup`), `spec-13` (`archive`), `spec-14` (`release`).
- Norma de comando: `rules.md`, modos passivo e ativo.
- Pré-requisitos técnicos: o diretório de trabalho do processo. O registro no `repols.json`.

## Decisões confirmadas (2026-12-24)

- O substituto vale para todo comando cabível: o que hoje pede nome, caminho ou pedaço final de um repositório.
- Dentro da pasta, `repols <ação>` equivale a `repols <ação> <repo da pasta atual>`.
- A pasta atual conta quando ela é a raiz registrada, ou quando uma pasta acima é essa raiz. Vale a raiz registrada mais próxima.
- `init` é a exceção de registro: a pasta ainda pode não estar gerenciada. Sem caminho, `repols init` usa a pasta atual.
- Fora da pasta de um repo registrado, o comando sem alvo continua como hoje.
- `repols release` sem alvo e fora de um repo segue a spec 14, não o `FALHA` atual.
- `.` e `..` viram o caminho absoluto da pasta atual, ou da pasta acima, e seguem a resolução de caminho. Vale para todo comando que aceita `<repo>`.
- A spec 14 implementa só o `release`. Esta spec cobre os outros comandos cabíveis.

## Escopo

### Quando a pasta atual substitui `<repo>`

- O processo está na raiz de um repositório registrado, ou numa subpasta dessa raiz.
- O comando foi chamado sem o argumento do repositório.
- Um argumento explícito continua mandando. A pasta atual não troca um alvo que a pessoa passou.
- `.` e `..` são caminho: expandem para a pasta atual ou a pasta acima e resolvem como caminho, inclusive quando essa pasta está dentro de um repo registrado.

### Comandos cabíveis

- `repols init` — a pasta atual, mesmo ainda sem registro.
- `repols update` — o repo da pasta atual. `--all` continua sendo o lote.
- `repols remove` — o repo da pasta atual, no mesmo efeito de `repols remove <alvo>`.
- `repols view`, `repols show` e `repols repo`.
- `repols template install` e `repols template update` sem `--all`.
- `repols open` — o repo da pasta atual, com a ferramenta gravada. `repols open <ferramenta>` sem repo, dentro da pasta, abre esse repo nessa ferramenta.
- `repols browse`.
- `repols note`.
- `repols archive` e `repols archive --unarchive`.
- `repols backup`, inclusive as flags que hoje exigem o repo.
- `repols release`.

### Fora da pasta de um repo

- `view`, `browse`, `note`, `open`, `update`, `backup` e `template install` / `template update` sem `--all` continuam pedindo o alvo, como hoje.
- `init` sem caminho continua usando a pasta atual, mesmo fora do registro.
- `remove` sem alvo continua abrindo a lista interativa.
- `archive` sem alvo continua listando os arquivados.
- `release` sem alvo segue a spec 14: lista os repos que já tiveram release, ou configura o caminho, ou mostra a ajuda.

### Fora desta regra

- `list`, `scan`, `lang`, `repols template` sem subcomando, `repols template path`, `repols backup --all`, `repols backup schedule`, `repols archive --path` sem alvo e `repols release --path` sem alvo.
- `scan` sem pasta continua percorrendo os discos. A pasta opcional do `scan` é a raiz da procura, não o alvo de um repo gerenciado.

## Fora de escopo

- Trocar um `<repo>` que a pessoa passou.
- Adivinhar o repo pelo nome da pasta quando ela não está no registro, salvo o `init`.
- Mudar o comportamento de `scan`.

## Requisitos

1. Sem `<repo>`, dentro da pasta de um repo registrado, cada comando cabível usa esse repo.
2. Subpasta da raiz registrada também vale. Vale a raiz registrada mais próxima.
3. `repols init` sem caminho usa a pasta atual.
4. Fora da pasta de um repo registrado, cada comando mantém o comportamento atual sem alvo, salvo o `release`, que segue a spec 14.
5. Argumento explícito prevalece sobre a pasta atual.
6. `--quiet` e a falta de terminal não mudam a escolha do repo. Só calam pergunta, como hoje.
7. `.` e `..` viram o caminho da pasta atual ou da pasta acima e seguem a resolução de caminho.

## Resultado esperado

Dentro de `table-cli`, `repols view` mostra a ficha de `table-cli`. `repols release` executa o script desse repo. Fora de qualquer repo registrado, `repols view` continua pedindo o alvo, e `repols release` segue a spec 14.

## Critérios de aceite

- [x] Cada comando cabível, sem alvo e dentro da pasta registrada, age sobre esse repo.
- [x] Subpasta da raiz registrada resolve para essa raiz.
- [x] `repols init` sem caminho usa a pasta atual.
- [x] Fora de um repo registrado, os comandos cabíveis mantêm o comportamento atual sem alvo, salvo o `release`.
- [x] Alvo explícito ignora a pasta atual.
- [x] `.` e `..` resolvem o repo da pasta atual ou da pasta acima.
- [x] Testes do crate passam em pasta temporária.
- [x] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: dentro do repo, o comando deixa de exigir o nome.
- Arquitetura: uma resolução comum da pasta atual para os comandos que recebem `<repo>`.
- Documentação: `usuario.md` e os fluxos dos comandos cabíveis.

## Arquivos afetados

- `specs/doing/spec-15-repo-da-pasta-atual.md`
- `specs/doing/readme.md`
- `status.md`
- `timeline.md`
- Na implementação: `core/src/cli/mod.rs`, `core/src/view/mod.rs` ou módulo novo de resolução, `docs/`

## Validações

- [x] `cargo test --offline` com pasta temporária: raiz, subpasta, `.`, `..`, fora do registro, alvo explícito e `init` sem caminho.
- [ ] Ensaio manual dentro e fora de um repo registrado.

## Riscos

- `remove` e `archive` hoje usam a chamada sem alvo para outra ação. Mitigação: dentro da pasta, a omissão vira o repo atual; fora, permanece a ação atual.
- `open` aceita ferramenta e repo. Mitigação: um único argumento que não é ferramenta conhecida, dentro da pasta, continua sendo a ferramenta só se o comando já tratar assim; a spec da implementação fecha o parse com teste.
- Repo aninhado. Mitigação: a raiz registrada mais próxima.

## Próxima spec

- Spec 11 de backup, em `specs/doing/spec-11-backup.md`.
- Spec 12 do volume, em `specs/doing/spec-12-volume-refs.md`.
- Spec 14 de release, em `specs/doing/spec-14-cli-release.md`.
