# Spec 09 — Caminho do mini-repo

## Objetivo

O usuário grava ou apaga, pelo comando `repols template path`, a chave `template` do `repols.json`. A pasta indicada passa a ser o mini-repo em uso. A pasta padrão da instalação continua o fallback quando a chave não existe.

## Dependências

- Relação com `spec-root.md`: o mesmo mini-repo da governança comum, agora com um lugar escolhido pelo usuário.
- Specs anteriores: `spec-08` (a chave `template`, `template::locate`, a procura de atualização com `git ls-remote` e o menu `Exit`, `Skip`, `Pull`).
- Ideia de origem: `ideas/caminho-do-template.md`. A spec manda.
- Regra "Modos ativo e passivo do CLI" em `rules.md`.

## Decisões confirmadas (2026-12-13)

- Parâmetros: `repols template path <dir>`, `--copy`, `--reference`, `--default`.
- A cópia inclui o `.git`.
- Pasta com a estrutura do mini-repo em uso só muda a referência, mesmo com `--copy`.
- Pasta fora dessa estrutura não vira referência. A pergunta oferece `Replace` ou `Exit`. `--reference` nessa pasta para.
- `--default` apaga a chave, deixa a pasta customizada no disco e procura atualização na pasta padrão.
- Textos em inglês, como estão nesta spec.

## Escopo

### Comando

- `repols template path <dir>` grava a chave `template` com esse caminho.
- `repols template path --default` apaga a chave. A pasta customizada permanece no disco.
- `--copy` copia ou substitui sem perguntar.
- `--reference` só grava a chave, sem copiar, quando a pasta tem a estrutura exigida.
- `--quiet`, ou a falta de terminal, não pergunta.
- `--copy` e `--reference` juntos são erro: `--copy and --reference cannot be used together`.
- `--default` com `<dir>`, `--copy` ou `--reference` é erro: `--default applies to `repols template path` without a folder`.
- `repols template path` sem `<dir>` e sem `--default` é erro: `template path requires a folder or --default`.
- `--pull` continua valendo só para `repols template` sem subcomando. Com `path`, o erro passa a ser `--pull applies to `repols template` without install, update or path`.

### De onde sai a cópia

- A origem é o mini-repo que `template::locate` acha antes de gravar a chave nova.
- Sem origem, cópia e `Replace` param com `template not found`. A chave não muda.

### Estrutura

A comparação é de presença. O conteúdo dos arquivos não entra.

Com mini-repo em uso, a pasta de destino corresponde quando cada caminho relativo da origem existe nela, do mesmo tipo (arquivo ou pasta). Caminhos que só existem no destino não reprovam. O interior de `.git` não é comparado; a pasta `.git` precisa existir.

Sem mini-repo em uso, a pasta corresponde quando tem `.git` como pasta e os arquivos `.template-version` e `template-changes.md`.

### Passivo

Sem `--copy` e sem `--reference`:

- Pasta ausente: copia a origem, com `.git`, cria o destino e grava a chave. Sem origem, `template not found`.
- Pasta com a estrutura: só grava a chave.
- Pasta sem a estrutura, e com origem: pergunta. Sem origem, `template not found` e não pergunta.

A pergunta é:

`{path} does not match the template. Do you want to: `

Menu: `Exit`, `Replace`.

- `Replace` substitui o conteúdo do destino pela origem, com `.git`, e grava a chave.
- `Exit` termina sem gravar a chave e sem código de erro.

### Ativo

- `--copy` com pasta ausente, ou com pasta sem a estrutura: copia ou substitui sem perguntar, com `.git`, e grava a chave.
- `--copy` com pasta que já tem a estrutura: só grava a chave.
- `--reference` com pasta que tem a estrutura: só grava a chave.
- `--reference` com pasta ausente: para, não grava, e imprime `{path} was not found.`
- `--reference` com pasta sem a estrutura: para, não grava, e imprime `{path} does not match the template.`
- `--quiet`, ou sem terminal, quando a pergunta seria necessária: para, não grava, e imprime `template path with --quiet requires --copy`.

### Depois de gravar ou apagar

- Ao gravar a chave, imprime `The template is at {path}.`
- `--default` em seguida faz a mesma procura de `repols template`: `git ls-remote` contra o HEAD da pasta padrão. Remoto mais novo usa o menu `Exit`, `Skip`, `Pull`. `--pull` não se soma a `path`. `--quiet`, ou sem terminal, só informa. Pasta padrão ausente imprime `template not found`.

## Fora de escopo

- Montar `core/template/` e criar o remoto do mini-repo. Continuam na spec 08.
- Apagar a pasta customizada ao voltar ao padrão.
- Aceitar como referência uma pasta que não tem a estrutura do mini-repo.
- Mudar a comparação de versão do template nos repositórios gerenciados.

## Resultado esperado

`list`, `view` e `template` usam a pasta gravada na chave. Sem a chave, usam a pasta padrão da instalação. Uma pasta de outro modelo não entra como mini-repo.

## Critérios de aceite

- [x] `repols template path <dir>` grava a chave. Pasta ausente é copiada com `.git`. Pasta com a estrutura só muda a referência, mesmo com `--copy`.
- [x] Pasta sem a estrutura pergunta `Exit` e `Replace`. `Replace` substitui o conteúdo, com `.git`, e grava a chave. `Exit` não grava.
- [x] `--reference` grava a chave só quando a estrutura confere. Pasta ausente imprime `{path} was not found.` Pasta fora da estrutura imprime `{path} does not match the template.` A chave não muda.
- [x] `--quiet`, ou sem terminal, não pergunta. Se a pergunta seria necessária, imprime `template path with --quiet requires --copy` e não grava.
- [x] `--default` apaga a chave, deixa a pasta customizada no disco e procura atualização na pasta padrão com o mesmo `git ls-remote` e o mesmo menu de `repols template`.
- [x] `--copy` com `--reference`, `--default` com pasta ou com essas flags, `path` sem pasta e sem `--default`, e `--pull` com `path` terminam em erro, com os textos desta spec.
- [x] Sem mini-repo em uso, cópia e `Replace` imprimem `template not found`. `--reference` aceita a pasta que tem `.git`, `.template-version` e `template-changes.md`.
- [x] Testes cobrem esses casos com config e pastas temporárias.
- [x] `docs/template_flow.md`, `docs/usuario.md`, `docs/tecnica.md`, `status.md` e `timeline.md` atualizados.

## Impacto

- Usuários / operadores: um lugar escolhido para o mini-repo, ao lado dos outros repositórios, ou a volta à pasta da instalação.
- Arquitetura: a chave `template` deixa de ser só edição manual do `repols.json`. `template::locate` não muda de contrato.
- Documentação: o fluxo do template passa a descrever `path`.

## Arquivos afetados

- `core/src/cli/mod.rs`
- `core/src/template/mod.rs`
- `core/src/menu.rs`
- `docs/template_flow.md`
- `docs/usuario.md`
- `docs/tecnica.md`
- `status.md`
- `timeline.md`

## Validações

- [x] `cargo test` com a toolchain GNU, filtro dos testes novos e da suíte.
- [x] Um caso manual de `path` com o mini-repo real. Em 2026-12-13, `repols template path` gravou `The template is at d:\proj\infra-local\core\tool\repols\core\template.`

## Riscos

- Substituir o conteúdo apaga o que estava na pasta de destino, inclusive um `.git` que não era o do mini-repo. A pergunta e o `--copy` explícito são a confirmação.
- A presença dos caminhos do mini-repo em uso fica mais exigente quando a origem ganha um arquivo novo: um clone antigo deixa de corresponder e a pergunta de `Replace` aparece. O interior de `.git` fica de fora para dois clones do mesmo mini-repo ainda corresponderem.

## Fechamento

O comando `repols template path` está feito. Em 2026-12-13 o CCIA registra `repols template path` apontando para `core/template`. O `auditoria` não entra nesse ensaio.

## Próxima spec

- A definir.
