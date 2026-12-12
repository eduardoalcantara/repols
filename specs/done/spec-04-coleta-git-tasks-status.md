# Spec 04 — Coleta de git, contagem de tasks e cálculo de status

## Objetivo

Reunir, para cada repositório gerenciado, os dados do git (sujo, à frente, atrás, host do remoto), a contagem de tasks por estado, a data de atualização e o status derivado.

## Dependências

- Relação com `spec-root.md`: a leitura que alimenta a visão global.
- Specs anteriores: `spec-01`, `spec-02`.
- Fonte do escopo: `ideas/contrato-managed-repo.md`, `ideas/visual-terminal.md`.
- Pré-requisito técnico: binário `git` no `PATH`.

## Escopo

### Git (`core/src/git/`)

Chamando `git` via `std::process`, em modo só leitura, sem abrir o repo em IDE:

- `dirty` — árvore de trabalho suja (`git status --porcelain`).
- `ahead` / `behind` — commits locais à frente e commits do remoto conhecido à frente do local (`git rev-list --count` contra a ref de upstream).
- `has_remote` — se há remoto configurado.
- `host` — a partir da URL do remoto lida ao vivo (`git remote get-url`): `GitHub`, `GitLab`, ou `G2` (`GitHost::Other`) quando o host não é nenhum dos dois ou quando os dois aparecem no mesmo repo.
- Sem `.git`: `GitInfo` com `host = NoGit` e sem contagens.

Regras das siglas, para a coluna git da spec 05:

- sem `.git`: só `G!`.
- com `.git` e sem remoto: o campo de remoto vira `R:!`.
- `fetch`: **não** é executado por padrão. A coleta usa o que o clone já buscou. Um flag opcional (`--fetch`, definido na spec 05) pode ligar o `fetch` antes de contar. Decisão padrão adotada; pode ser revista por pedido explícito.

### Tasks (`core/src/tasks/`)

- Cada arquivo dentro de uma pasta de estado é uma task.
- Contagem recursiva (subpastas contam).
- Contêiner: `specs/` ou `tasks/`, conforme o `.managed-repo`.
- Estados: `to-do`, `doing`, `done`. Pasta de estado ausente conta zero.
- Pasta extra sob o contêiner só é contada se o `.managed-repo` a mapear para um dos três estados.

### Status (`core/src/status/`)

A partir da data de atualização e das tasks:

- `updated_at` do `.managed-repo` quando presente.
- Campo ausente ou vazio: usar a data do último commit (`git log -1 --format=%cI`).
- `NO INFO` só quando não há `updated_at` nem git.
- Tabela por dias sem atividade:
  - `ACTIVE` — até 7 dias.
  - `LATE` — 8 a 31 dias.
  - `INACTIVE` — mais de 31 até 180 dias.
  - `FORGOTTEN` — a partir de 181 dias.
- `NO TASKS` — quando há tasks e todas estão em `done/`.
- `Custom(texto)` — quando a feature de status customizado estiver ativa e houver `custom_status`.

## Fora de escopo

- Qualquer render ou cor (spec 05).
- Status subjetivo calculado pela ferramenta (versão futura).

## Requisitos

1. A coleta funciona numa pasta qualquer, sem IDE aberto.
2. `dirty`, `ahead`, `behind`, `has_remote` e `host` corretos num repo de teste.
3. Sem `.git`: `NoGit`; com git e sem remoto: `has_remote = false` (vira `R:!` na spec 05).
4. Contagem recursiva correta para `specs/` e para `tasks/`, com pasta de estado ausente contando zero.
5. Fallback de data para o último commit quando `updated_at` falta; `NO INFO` só sem data e sem git.
6. Tabela de dias produz o status certo nos limites (7, 8, 31, 32, 180, 181).
7. `NO TASKS` quando todas as tasks estão em `done/`.
8. A coleta não executa `fetch` por padrão.
9. Testes dos limites de dias, do fallback, da contagem recursiva e dos casos `NoGit`/sem remoto.

## Resultado esperado

Para cada repositório, um `ManagedRepo` preenchido com `GitInfo`, `TaskCounts`, data e `RepoStatus`, pronto para o render.

## Critérios de aceite

- [x] Limites da tabela de dias cobertos por teste.
- [x] Fallback de data e `NO INFO` cobertos.
- [x] Contagem recursiva em `specs/` e `tasks/` coberta.
- [x] `NoGit` e sem remoto cobertos.
- [x] `fetch` não roda por padrão.
- [x] Documentação atualizada (`status.md`, `timeline.md`).

## Impacto

- Arquitetura: IO de git e FS isolado atrás de abstrações; o cálculo de status é puro e testável.

## Arquivos afetados

- `core/src/git/mod.rs`, `core/src/tasks/mod.rs`, `core/src/status/mod.rs`, `core/tests/`.

## Validações

- [x] `cargo test`.
- [x] Execução manual contra um dos repositórios irmãos de `core/tool`.

## Riscos

- Variação de saída do `git` entre versões/locale: usar flags de porcelain estáveis e formatos ISO (`%cI`).
- Upstream inexistente: tratar `ahead`/`behind` como ausentes, não erro.

## Próxima spec

- `spec-05-list-e-render.md`
