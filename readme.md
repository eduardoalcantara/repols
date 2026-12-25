# repols

> Visão global dos repositórios locais assistidos por IA.

## Resumo

repols (repository ls) é irmão dos sub-repos de `core/tool`. O objetivo é uma visão global dos repositórios locais assistidos por IA.

As notas de desenho estão em `ideas/contrato-managed-repo.md` e `ideas/visual-terminal.md`. As specs de implementação estão em `specs/to-do/` (`spec-repols.md` + `spec-01` a `spec-06`).

Remoto: `https://github.com/eduardoalcantara/repols.git`.

## Público e objetivo

- **Público:** quem mantém esses repositórios e quer essa visão.
- **Objetivo:** mostrar o estado desses repositórios num só lugar.

## Estrutura de alto nível

| Caminho | Função |
|---|---|
| `AGENTS.md` | Índice único do agente (não repete as regras) |
| `CLAUDE.md` | Claude Code: importa `AGENTS.md` |
| `.gemini/settings.json` | Gemini CLI: contexto = `AGENTS.md` |
| `spec-root.md` | Autoridade arquitetural do projeto |
| `rules.md` | Governança permanente, inclusive fronteira script de repo vs script de produto |
| `rules-scripts.md` | UX e governança de scripts |
| `rules-ui-ux.md` | UI e UX da tela do `repols` |
| `software-development-rules.md` | SOLID, DI e padrões (só se o repo for software/sistemas) |
| `flow.md` | Ordem de leitura e execução |
| `status.md` / `timeline.md` | Estado e histórico deste repositório |
| `setup.md` / `tools-*.md` | Ambiente e ferramentas |
| `specs/` | Especificações formais (`to-do/`, `done/`, `optional/`) |
| `scripts/validation/min-tree.txt` | Única lista da árvore mínima |
| `core/` | Essencial do produto, inclusive scripts de produto em `core/scripts/` |
| `scripts/` | Scripts do **repositório** (não entram em `/core`) |
| `docs/`, `ideas/`, `references/`, `reports/`, `prompts/`, `resources/` | Apoio documental e operacional |

## Agentes

`AGENTS.md` é o único texto de instrução. Cursor, OpenCode e Codex leem esse arquivo. Claude Code lê `CLAUDE.md`, que só importa `AGENTS.md`. Gemini CLI usa `.gemini/settings.json` para procurar `AGENTS.md` em vez de `GEMINI.md`.

## Como iniciar

1. Leia: `spec-root.md` → `rules.md` → `flow.md` → `setup.md` → `core/readme.md`.
2. Código e scripts de build/run/installer do produto vão para `/core` (`core/scripts/`). Scripts que só servem ao repositório ficam em `scripts/`.
3. Atualize `status.md` e `timeline.md` a cada entrega relevante.

Detalhes de ambiente: ver `setup.md`, `tools-linux.md` e `tools-windows.md`.

## Documentação relacionada

- Fluxo do agente: `flow.md`
- Regras permanentes: `rules.md`
- Regras de scripts: `rules-scripts.md`
- Molde de specs: `spec-template.md`

## Estado atual

Ver `status.md` e `timeline.md`.
