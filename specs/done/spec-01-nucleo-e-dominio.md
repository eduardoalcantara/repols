# Spec 01 — Núcleo, domínio, config e esqueleto da CLI

## Objetivo

Criar o projeto Rust em `/core`, o modelo de domínio do repols, o arquivo de configuração que lista os repositórios gerenciados, e o esqueleto da CLI com a ajuda exibida quando não há parâmetros.

## Dependências

- Relação com `spec-root.md`: primeira entrega de código em `/core`.
- Specs anteriores: `spec-repols.md` (macro).
- Pré-requisitos técnicos: Rust estável instalado; `git` no `PATH` (usado a partir da spec 04).

## Escopo

- `core/Cargo.toml` com o pacote e binário `repols` e as dependências da macro (`clap`, `crossterm`, `unicode-width`, `serde`, `serde_json`, `dirs`).
- Módulo `core/src/domain/` com as entidades, sem IO:
  - `ManagedRepo` — um repositório gerenciado: nome, caminho absoluto, e os dados derivados (estado git, contagem de tasks, status, data de atualização) preenchidos por specs posteriores.
  - `RepoStatus` — enum: `Active`, `Late`, `Inactive`, `Forgotten`, `NoInfo`, `NoTasks`, `Custom(String)`.
  - `TaskCounts` — `todo`, `doing`, `done` (inteiros).
  - `GitInfo` — `host` (`GitHub`/`GitLab`/`None`/`NoGit`), `ahead`, `behind` (`Option`), `dirty` (bool), `has_remote` (bool).
  - Tipos de configuração do `.managed-repo` entram na spec 02.
- Módulo `core/src/config/` — configuração do repols (a lista de repositórios gerenciados):
  - `Config::load()`, `Config::save()`, `Config::path()`.
  - Local: pasta de config do usuário via `dirs`, em `repols/repols.json`.
  - Conteúdo mínimo: lista de caminhos absolutos dos repositórios gerenciados.
- Constante de versão do CLI (`CLI_VERSION`), usada pela spec 02 para casar com a versão do `.managed-repo`.
- Esqueleto da CLI com `clap`, subcomandos declarados (`list`, `init`, a procura e `update` entram vazios ou com stub), e **ajuda quando não há parâmetros**.

## Fora de escopo

- Qualquer leitura de git, tasks ou render (specs 04 e 05).
- O formato do `.managed-repo` (spec 02).

## Requisitos

1. `cargo build` e `cargo run` funcionam em `/core`.
2. `repols` sem argumentos imprime a ajuda e sai com código 0.
3. O domínio não faz IO: sem chamadas a FS, git ou terminal dentro de `domain/`.
4. `Config::load()` cria um config vazio válido quando o arquivo não existe, sem falhar.
5. `Config::save()` grava JSON legível e relê igual (round-trip).
6. `CLI_VERSION` existe e é a única fonte da versão.
7. Pelo menos um teste unitário por tipo de domínio com lógica, e round-trip do config.

## Resultado esperado

Projeto Rust compilando, com domínio e config testados, e a CLI respondendo à ausência de parâmetros com a ajuda.

## Critérios de aceite

- [x] `cargo build` e `cargo test` verdes em `/core`.
- [x] `repols` sem argumentos mostra a ajuda.
- [x] `domain/` sem IO.
- [x] Round-trip do config coberto por teste.
- [x] Documentação atualizada (`status.md`, `timeline.md`).

## Impacto

- Arquitetura: fixa a fronteira domínio × IO que as próximas specs respeitam.

## Arquivos afetados

- `core/Cargo.toml`, `core/src/main.rs`, `core/src/domain/mod.rs`, `core/src/config/mod.rs`, `core/src/cli/mod.rs`.

## Validações

- [x] `cargo test` cobre domínio e config.
- [x] Execução manual de `repols` sem args.

## Riscos

- Pasta de config divergente entre Windows e Linux: `dirs` resolve; cobrir com um teste do caminho esperado por plataforma quando viável.

## Próxima spec

- `spec-02-managed-repo.md`
