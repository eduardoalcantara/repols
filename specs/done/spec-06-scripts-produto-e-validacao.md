# Spec 06 — Scripts de produto e validação

## Objetivo

Entregar os scripts de produto (build, teste, instalação) em PowerShell e Bash, com a UX de `rules-scripts.md`, e as fixtures e a validação final do `repols`.

## Dependências

- Relação com `spec-root.md`: o essencial para compilar, testar e instalar o produto vive em `/core`.
- Specs anteriores: `spec-01` a `spec-05` (a 03 inclusa).
- Norma: `rules-scripts.md`.

## Escopo

- `core/scripts/build.ps1` / `build.sh` — compila o `repols` em release.
- `core/scripts/test.ps1` / `test.sh` — roda `cargo test`.
- `core/scripts/install.ps1` / `install.sh` — instala o binário na pasta do usuário (`%LOCALAPPDATA%\repols\bin` ou `~/.local/bin`), com `--uninstall` reversível.
- Fixtures em `core/tests/fixtures/` usadas pelas specs 02 e 04 (arquivos `.managed-repo` e um repositório git de exemplo quando viável).
- Relatório de validação em `reports/`.

## UX obrigatória (de `rules-scripts.md`)

- Cabeçalho via `table-cli` (não desenhar borda no próprio script); se o binário faltar, terminar com `FAIL`.
- Flags de automação: `--quiet`, `--force`, `--ssh`, `--log`.
- Convenção numérica para input (0 = não, 1 = sim, Enter = default).
- `install` oferece `--uninstall` que desfaz só o que instalou.
- Equivalência de contrato entre `.ps1` e `.sh`.
- Autodetecção da raiz do produto por marcador em `/core` (ex.: `Cargo.toml`), não por `spec-root.md`.

## Fora de escopo

- Publicação em repositórios de pacotes.
- CI em nuvem.

## Requisitos

1. `build`, `test` e `install` existem nas duas plataformas, com as flags de automação.
2. `install --uninstall` remove só o que instalou.
3. O cabeçalho usa `table-cli` e falha com `FAIL` se o binário não existir.
4. As fixtures sustentam os testes das specs 02 e 04.
5. Um relatório de validação em `reports/` registra a execução dos scripts e dos testes, com o que foi e o que não foi validado.

## Resultado esperado

O `repols` compila, testa e instala pelos scripts, nas duas plataformas, com reversão previsível.

## Critérios de aceite

- [x] `build`, `test`, `install` (+ `--uninstall`) nas duas plataformas, com as flags. Nesta máquina rodou o `.ps1`. O `.sh` está escrito e não foi executado: não há bash utilizável.
- [x] Cabeçalho via `table-cli` com `FAIL` na ausência do binário. O cabeçalho apareceu. O ramo sem `table-cli` não foi simulado, porque o binário está instalado. `--ssh` sem `--force` no uninstall terminou com `FAIL`, como a regra pede.
- [x] Relatório em `reports/`.
- [x] Documentação atualizada (`status.md`, `timeline.md`, `setup.md`/`tools-*.md` quando o uso mudar).

## Impacto

- Operadores: instalação e reversão previsíveis.
- Documentação: `setup.md` e `tools-*.md` com os comandos.

## Arquivos afetados

- `core/scripts/*.ps1`, `core/scripts/*.sh`, `core/tests/fixtures/`, `reports/`.

## Validações

- [x] Executar `build`, `test`, `install` e `install --uninstall` numa das plataformas e registrar no relatório.

## Riscos

- Dependência do `table-cli` instalado para o cabeçalho: documentar o pré-requisito em `setup.md`.

## Próxima spec

- Nenhuma. Fim do ciclo inicial do `repols`.
