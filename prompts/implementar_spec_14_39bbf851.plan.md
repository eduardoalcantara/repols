---
name: Implementar spec 14
overview: "Implementar `repols release` conforme a spec 14 reescrita: pasta comum com `--path`, conferência de disco e PATH, disparo do script do repo com `--local-dest`, e subida de versão do CLI, do `.managed-repo` e do template."
todos:
  - id: cli-config-path
    content: Comando release, campo release_path, PATH do usuário reutilizável e textos en/pt-br
    status: completed
  - id: release-module
    content: "Módulo release: resolução, template, script, --local-dest, conferência de disco e PATH"
    status: completed
  - id: managed-version
    content: Regra no .managed-repo e versão 0.5.0 do CLI
    status: completed
  - id: template-skeleton
    content: Esqueleto release.ps1/sh no mini-repo, min-tree e template 1.3.0
    status: completed
  - id: tests-docs
    content: cargo test em pasta temporária, fluxos, usuario.md, status e timeline
    status: completed
isProject: false
---

# Implementar spec 14 — `repols release`

## Escopo

A spec em [specs/to-do/spec-14-cli-release.md](specs/to-do/spec-14-cli-release.md) manda. O `repols` não escolhe arquivo de release. Ele garante a pasta comum e executa o script do repo.

Versões propostas, no mesmo passo das subidas anteriores: CLI e `.managed-repo` `0.4.0` → `0.5.0`; template `1.2.0` → `1.3.0`.

## Fluxo

```mermaid
flowchart TD
  cmd["repols release"]
  pathOnly{"so --path?"}
  savePath["grava pasta, cria se faltar, tenta PATH"]
  resolve["view::resolve"]
  managed{"gerenciado e template_version?"}
  script{"script da plataforma existe?"}
  initPath{"pasta gravada?"}
  initFn["mesma funcao de --path"]
  check["confere disco e PATH"]
  runScript["executa release.ps1 ou release.sh com --local-dest"]
  code{"codigo 0?"}
  ok["sucesso"]
  fail["falha com o codigo"]

  cmd --> pathOnly
  pathOnly -->|sim| savePath
  pathOnly -->|nao| resolve
  resolve --> managed
  managed -->|nao| fail
  managed -->|sim| script
  script -->|nao| fail
  script -->|sim| initPath
  initPath -->|nao| initFn
  initFn --> check
  initPath -->|sim| check
  check --> runScript
  runScript --> code
  code -->|sim| ok
  code -->|nao| fail
```

## Código

Novo módulo [core/src/release/mod.rs](core/src/release/mod.rs), no mesmo feitio de [core/src/archive/mod.rs](core/src/archive/mod.rs):

- `repols release --path <pasta>`: cria a pasta, grava `release_path` no `repols.json`, tenta PATH, não executa script.
- `repols release <repo>`: `view::resolve`, exige `.managed-repo` com `template_version`, exige `core/scripts/release.ps1` no Windows ou `release.sh` no Linux.
- Sem pasta gravada: chama a mesma função de `--path`. `--quiet` ou sem terminal para com o texto da spec.
- Com pasta gravada: se faltar no disco, avisa e cria; se faltar no PATH do usuário, avisa e acrescenta no fim; falha de elevação não impede o script e o aviso sai no fim.
- Executa o script com cwd na raiz do repo, `--local-dest <pasta>` e `--quiet` quando o comando veio com `--quiet`. Código `0` é sucesso.

CLI em [core/src/cli/mod.rs](core/src/cli/mod.rs): variante `Release { target, path, quiet }`, despacho, ajuda localizada.

Config em [core/src/config/mod.rs](core/src/config/mod.rs): campo `release_path`.

PATH: expor em [core/src/bootstrap.rs](core/src/bootstrap.rs) a leitura e a escrita do PATH do usuário. Hoje `windows_path_script(..., false)` só testa se a chave do registro abre; a conferência do `release` precisa ver se a pasta da config está na lista.

`.managed-repo`: acrescentar a regra do release em `COMPAT_RULES` de [core/src/managed/mod.rs](core/src/managed/mod.rs). Subir [core/Cargo.toml](core/Cargo.toml) para `0.5.0`. Ajustar testes que ainda gravam `0.4.0` como versão corrente.

Textos da spec em [core/src/text/en.rs](core/src/text/en.rs), [core/src/text/pt_br.rs](core/src/text/pt_br.rs) e [core/src/text/mod.rs](core/src/text/mod.rs). Incluir ajuda do comando.

## Template

[core/template/](core/template/) é git próprio e está no `.gitignore` deste repo. A entrega mexe nessa pasta:

- `core/scripts/_release.ps1` e `_release.sh`: aceitam `--local-dest` e `--quiet`, terminam em falha até o repo preencher.
- `_min-tree.txt`, `_readme.md` de `core/scripts/`, `.template-version` `1.3.0`, `template-changes.md`.

O esqueleto no mini-repo usa `_` no nome, como o restante dessa árvore.

Este repo só ganha `core/scripts/release.ps1` e `release.sh` preenchidos quando a IA daqui aplicar o template. A spec 14 não pede o release real do `repols` nesta entrega. Os testes usam script de prova em pasta temporária.

## Testes

`cargo test` com config e repos temporários, PATH injetado para não alterar o PATH real desta máquina:

- parse de `release`, `--path` e `--quiet`
- `--path` grava e não dispara script
- `--quiet` sem pasta pede `--path`
- recusa repo fora do registro, sem `template_version` e sem script
- script de prova recebe `--local-dest`
- código diferente de `0` falha
- pasta ausente no disco é recriada

Toolchain: `cargo +stable-x86_64-pc-windows-gnu test`, como nas specs anteriores.

## Documentação

No mesmo trabalho: [docs/release_flow.md](docs/release_flow.md), [docs/readme.md](docs/readme.md), [docs/usuario.md](docs/usuario.md), [docs/tecnica.md](docs/tecnica.md), [docs/ia.md](docs/ia.md), [docs/managed_repo_flow.md](docs/managed_repo_flow.md), [docs/template_flow.md](docs/template_flow.md), [status.md](status.md), [timeline.md](timeline.md). Spec 14 só vai para `specs/done/` depois dos testes e do ensaio manual.

## Fora desta entrega

- Commit e push, salvo pedido.
- Preencher o release real de cada irmão (`table-cli`, `daedalus`, o próprio `repols`).
- Rodar `validate-structure`.
- Gravar `R:\cli\` como padrão fixo.