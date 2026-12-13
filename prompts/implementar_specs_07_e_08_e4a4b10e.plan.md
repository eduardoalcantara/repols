---
name: Implementar specs 07 e 08
overview: Implementar o comando `view` (spec 07) e depois o template governado (spec 08), que acrescenta ao `view` a linha e a pergunta de template, a sigla no `list`, o comando `template` e os scripts de pacote e instalação. A versão do CLI continua 0.2.0.
todos:
  - id: a-cli-resolve
    content: "Spec 07: comando View com aliases show e repo, flags e resolução do alvo"
    status: pending
  - id: a-git-details
    content: "Spec 07: git::details (branch, commit, remoto, sincronização) e --fetch"
    status: pending
  - id: a-table
    content: "Spec 07: tabela nativa de 2 colunas com largura ANSI-safe e quebra só por flag"
    status: pending
  - id: a-root
    content: "Spec 07: bloco ROOT em duas colunas com queda para uma coluna"
    status: pending
  - id: a-questions-docs
    content: "Spec 07: perguntas missing e update, --quiet, testes e docs/view_flow.md"
    status: pending
  - id: b-config-managed
    content: "Spec 08: campos novos no Config e template_version e regra da IA no .managed-repo"
    status: pending
  - id: b-template-mod
    content: "Spec 08: módulo template (locate, info, detect, deliver, recusas)"
    status: pending
  - id: b-command
    content: "Spec 08: comando template com pull passivo e ativo, install, update e --all"
    status: pending
  - id: b-list-view
    content: "Spec 08: sigla no list com legenda, e linha e pergunta de template no view"
    status: pending
  - id: b-scripts
    content: "Spec 08: package.ps1/.sh e extração do template em install.ps1/.sh"
    status: pending
  - id: b-repo-docs
    content: "Spec 08: .gitignore, core/readme.md, setup.md, testes e docs/template_flow.md"
    status: pending
  - id: close
    content: Suíte, build release, validação no terminal, relatório, specs para done, status, timeline e CCIA
    status: pending
isProject: false
---

# Plano: specs 07 (`view`) e 08 (template governado)

Fontes do escopo: [specs/to-do/spec-07-comando-view.md](specs/to-do/spec-07-comando-view.md) e [specs/to-do/spec-08-template-governado.md](specs/to-do/spec-08-template-governado.md). Regra nova em [rules.md](rules.md), na seção "Modos ativo e passivo do CLI". Este plano não acrescenta requisito. Se a spec e o plano divergirem, vale a spec.

## Restrições que valem durante toda a implementação

- Build e teste a partir de `core/`, com `cargo +stable-x86_64-pc-windows-gnu test --offline` e `build --release --offline`. Se `repols.exe` estiver rodando e travar o build, parar o processo e avisar o usuário.
- `CLI_VERSION` continua `0.2.0` no [core/Cargo.toml](core/Cargo.toml). O `.managed-repo` usa a versão do CLI (`managed::needs_update`), então subir o CLI faria todos os repos pedirem atualização.
- Não editar à mão `%APPDATA%\repols\repols.json`, nem repos gerenciados reais (`M:\music` e outros). Os testes usam `tempfile` e config temporário.
- Não executar `validate-structure`. Não fazer commit sem pedido.
- Comentários de código em português. Textos do produto em inglês, exatamente como estão nas specs.
- A cada área tocada, atualizar o `docs/*_flow.md` dela no mesmo trabalho, como manda [rules.md](rules.md).

## Fase A: spec 07, sem a parte de template

```mermaid
flowchart LR
  cli["cli: View e aliases show e repo"] --> resolve["view::resolve alvo"]
  resolve --> collect["collect + git::details"]
  collect --> table["render::table nativo"]
  table --> root["view::root duas colunas"]
  root --> ask["perguntas: missing e update"]
```

1. **CLI**: em [core/src/cli/mod.rs](core/src/cli/mod.rs), adicionar `Command::View { target, fetch, quiet, wrap, max_col_width }` com `#[command(visible_aliases = ["show", "repo"])]`. `--max-col-width` também liga a quebra.
2. **Resolução do alvo** (novo `core/src/view/mod.rs`): procurar o alvo no `Config` pelo nome (último componente do caminho) ou pelo caminho, parcial ou completo, sem diferenciar maiúsculas no Windows (reusar a lógica de `paths_match` do render). Com mais de um resultado, desempatar pelo caminho exato; se continuar ambíguo, listar os caminhos e sair com erro.
3. **Dados de git da ficha**: em [core/src/git/mod.rs](core/src/git/mod.rs), um `details(path)` com branch, hash curto e assunto do último commit, URL do remoto e o estado de sincronização (`no remote configured`, `no upstream branch`, `remote ahead X, local ahead Y`). Usa o mesmo `run` que já existe. Com `--fetch`, faz o fetch antes, como no `list`.
4. **Tabela nativa** (novo `core/src/render/table.rs`): duas colunas com `┌ ─ ┬ ┐ │ └ ┴ ┘`. A largura visível ignora as sequências ANSI e usa `UnicodeWidthStr`. Por padrão, uma linha por célula; com `--wrap` ou `--max-col-width`, quebra dentro da célula. Os campos são os de 1 a 14, 16 e 17 da spec. As cores de `status` e `tasks` vêm das constantes do [core/src/render/mod.rs](core/src/render/mod.rs). `updated` fica numa linha só, com `(from last commit)` ou `(from updated_at)`. A versão aparece como `repols ver`, com o aviso amarelo quando a versão é menor que a do CLI.
5. **Bloco ROOT** (em `view`): ler só o primeiro nível, sem `.git`, em ordem alfabética. Duas colunas, `FOLDERS` e `FILES`, com data `YYYY-MM-DD HH:MM`. Se faltar um dos tipos, ou se o terminal tiver menos de 70 colunas, cai para uma coluna.
6. **Perguntas**: reusar `review_missing` e `review_updates`, passando um repo só. Com `--quiet` ou sem terminal, imprimir só a frase, sem menu. Fechar com `trailing_blank`.
7. **Testes**: resolução do alvo (nome, caminho, ambiguidade), largura com ANSI, bordas alinhadas com cores, quebra só com flag, ROOT em duas colunas e em uma, parse de `show` e `repo`, `--fetch` e `--quiet`.
8. **Docs**: criar `docs/view_flow.md`; atualizar `docs/readme.md`, `docs/usuario.md`, `docs/tecnica.md` e `docs/ia.md`.

## Fase B: spec 08 (template governado)

```mermaid
flowchart TD
  locate["template::locate: config ou pasta instalada"] --> info["versão, HEAD, árvore suja, ls-remote"]
  info --> cmd["repols template: passivo pergunta Pull, ativo --pull"]
  locate --> detect["template::detect por repo: 5 estados"]
  detect --> sigil["list: sigla T, T^, T?, T!"]
  detect --> viewLine["view: linha template e pergunta 3"]
  viewLine --> deliver["template::deliver em .repols/template"]
  cmd2["template install ou update repo, update --all"] --> deliver
  viewLine --> decline["Don't ask again: grava path e versão"]
```

1. **Config** ([core/src/config/mod.rs](core/src/config/mod.rs)): novos campos, todos com `#[serde(default)]`, para que um `repols.json` antigo continue sendo lido:
   - `template: Option<PathBuf>`, para apontar outro template;
   - `template_seen_head: Option<String>`, o último HEAD visto;
   - `template_declined: Vec<Declined { path, version }>`, as recusas.

   Testes de leitura do formato antigo e de ida e volta com os campos novos.
2. **`.managed-repo`** ([core/src/managed/mod.rs](core/src/managed/mod.rs)):
   - `ManagedData` ganha `template_version: String`, com `#[serde(default)]`.
   - `COMPAT_RULES` ganha a regra da IA sobre `.repols/template/`, em inglês, como está na spec 08.
   - A versão do modelo continua `0.2.0`.
   - Atualizar o teste de texto das regras.
3. **Módulo novo `core/src/template/mod.rs`**:
   - `locate(config)`: usa a chave `template` do config; sem ela, a pasta instalada (`%LOCALAPPDATA%\repols\template` ou `~/.local/share/repols/template`).
   - `info(path)`: versão de `.template-version`, HEAD, árvore suja e remoto. A consulta ao remoto (`git ls-remote`) fica separada, para o `list` não usar rede.
   - Comparação de versão numérica, `x.y.z`.
   - `detect(repo, template_version_em_uso)`, com os cinco estados e a lista de comparação: nove arquivos e as pastas `core/`, `docs/`, `specs/` e `scripts/`. A detecção olha só a presença; "sem versão" exige todos os itens.
   - `deliver(repo, template_path)`: recusa `.repols/template/` sem `.template-version`; apaga e recria a pasta copiando o mini-repo sem `.git`.
   - `declined(config, repo, versão)`, `decline(...)` e `clear_decline(...)`.
4. **Menu** ([core/src/menu.rs](core/src/menu.rs)):
   - `PULL_ACTIONS = ["Exit", "Skip", "Pull"]`.
   - `TEMPLATE_ACTIONS = ["Exit", "Don't ask again", "Update"]` e a variante com `Implement`.
   - Escolhas e testes no mesmo modelo de `update_choice`.
5. **Comando `template`** (CLI): `Template { action: Option<TemplateAction>, pull, quiet }`.
   - `TemplateAction::Install { repo }`.
   - `TemplateAction::Update { repo: Option, all, quiet, force }`. `repo` e `--all` não vão juntos.
   - Sem subcomando, mostra o estado com os avisos amarelos, pergunta `Pull` e faz `git pull --ff-only`. Depois de mostrar, grava `template_seen_head`.
   - `install` e `update` recusam o estado errado e indicam o outro comando. Os dois apagam a recusa.
   - `--all` pula os repos recusados para a versão em uso, mostrando `SKIP`.
   - Com `--quiet`, exige `--force`. Sem terminal, vale como `--quiet`.
6. **`list`**: sigla de template depois da coluna de git, em [core/src/render/mod.rs](core/src/render/mod.rs). `T^` e `T?` em amarelo `93`. A legenda ganha as quatro siglas. Linha `NOT FOUND` não tem sigla. Sem template encontrado, a coluna não aparece. O `list` não pergunta e não usa rede. Ajustar o cálculo de largura das barras e os testes de render.
7. **`view`**:
   - O campo 15 `template` mostra os seis textos da spec 07.
   - A pergunta 3 vem depois das outras duas, só se nenhuma terminou em `Exit`, e é omitida se o repo tem recusa para a versão em uso.
   - Sucesso em verde e falha em vermelho, com os textos da spec.
8. **Scripts de produto**, seguindo [rules-scripts.md](rules-scripts.md):
   - Novos `core/scripts/package.ps1` e `package.sh`. Árvore suja em `core/template/` termina em `FAIL`, salvo com `--force`. Geram `template.zip` com `.git` e `core/dist/repols-<ver>-<os>-x64.zip`. Um pacote existente só é trocado com `--force`.
   - [core/scripts/install.ps1](core/scripts/install.ps1) e `install.sh`: extrair `template.zip` quando ele estiver ao lado do script; sem ele, clonar `core/template/` se existir.
   - Recusar uma pasta de destino que não foi criada pelo script, salvo com `--force`.
   - Registrar a pasta no `install-manifest.txt`. `--uninstall` remove só o que o script criou.
   - Atualizar [core/scripts/readme.md](core/scripts/readme.md).
9. **Repo**:
   - `.gitignore` ganha `core/template/` e `core/dist/`.
   - [core/readme.md](core/readme.md) ganha a linha do remoto do mini-repo, com o campo vazio até o usuário criar o remoto.
   - Atualizar `setup.md`.
10. **Testes**: os cinco estados de detecção, incluindo um repo com os nove arquivos e sem uma das quatro pastas, que deve dar "não usa"; a entrega e a recusa da entrega; o `pull` passivo, o ativo e o `--quiet`; `install` e `update` em estado errado; a recusa que volta quando a versão sobe; `--all` com recusados. Os testes que dependem de git criam em pasta temporária um repo e um remoto bare locais, sem rede.
11. **Docs**: criar `docs/template_flow.md`; atualizar `list_flow.md`, `view_flow.md`, `usuario.md`, `tecnica.md`, `ia.md` e `readme.md`.

## Fechamento

- Rodar a suíte completa e o build release.
- No terminal real, rodar `repols view repols`, `repols show repols`, `repols repo repols`, `repols view repols --quiet` e `repols template` sem template instalado (espera-se `template not found` e nenhuma pergunta).
- Testar `package.ps1` sem `core/template/` (espera-se `FAIL`) e com um mini-repo falso em pasta temporária.
- Registrar em `reports/` o que foi e o que não foi validado.
- Mover as specs 07 e 08 para `specs/done/` só com os critérios de aceite cumpridos. Atualizar `status.md`, `timeline.md` e o CCIA.

## Fora deste plano, porque depende do usuário

- O script de montagem do mini-repo, no repo do template original.
- Criar o remoto do mini-repo no GitHub.
- Montar `core/template/` de verdade e fazer a primeira entrega a um repo real.
- O modo ativo do `repols remove`, anotado em `status.md`.
