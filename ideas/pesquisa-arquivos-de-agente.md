# Pesquisa — arquivo de regras de cada agente

Nota de pesquisa, 2026-12-11. Não é spec. Não escolhe quais arquivos a tabela de compatibilidade do repols migra.

Fontes abertas neste dia. O site [agents.md](https://agents.md/) é o formato aberto, hoje sob a Linux Foundation. Ele lista agentes compatíveis. Gemini CLI e Aider aparecem nessa lista e, na mesma página, têm FAQ de configuração: não carregam o `AGENTS.md` sozinhos.

## Arquivo próprio e relação com `AGENTS.md`

| Agente | Arquivo no repositório | `AGENTS.md` | Fonte |
|---|---|---|---|
| Cursor | `.cursor/rules/*.mdc` | Sim, na raiz e em subpastas. Alternativa simples às rules. | [cursor.com/docs/rules](https://cursor.com/docs/rules) |
| Claude Code | `CLAUDE.md` ou `.claude/CLAUDE.md` | Só quando não há `CLAUDE.md` nem `CLAUDE.local.md` na pasta ou acima (v2.1.277+). | [code.claude.com/docs/en/memory](https://code.claude.com/docs/en/memory) |
| Codex | `AGENTS.md` | É o arquivo. | [agents.md](https://agents.md/), [AWS](https://docs.aws.amazon.com/agent-toolkit/latest/userguide/rules-files.html) |
| GitHub Copilot | `.github/copilot-instructions.md` e `.github/instructions/*.instructions.md` | Sim. Na raiz, também aceita um `CLAUDE.md` ou um `GEMINI.md`. | [docs.github.com](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions) |
| Gemini CLI | `GEMINI.md` | Se `context.fileName` em `.gemini/settings.json` incluir esse nome. O padrão da doc continua sendo `GEMINI.md`. | [geminicli.com](https://geminicli.com/docs/cli/gemini-md/) |
| OpenCode | `AGENTS.md` | Sim. Na pasta sem `AGENTS.md`, lê `CLAUDE.md`. | [opencode.ai/docs/instructions](https://opencode.ai/docs/instructions/) |
| Junie | `.junie/AGENTS.md`; senão `AGENTS.md` mais `.junie/rules/*.md`; legado `.junie/guidelines.md` | Sim. | [junie.jetbrains.com](https://junie.jetbrains.com/docs/guidelines-and-memory.html) |
| Zed | O primeiro que existir, nesta ordem: `.rules`, `.cursorrules`, `.windsurfrules`, `.clinerules`, `.github/copilot-instructions.md`, `AGENT.md`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md` | Só se nenhum arquivo anterior existir. | [zed.dev/docs/ai/instructions](https://zed.dev/docs/ai/instructions) |
| Cline | `.clinerules/` ou `.cline/rules/` | Sim. Também lê `.cursorrules` e `.windsurfrules`. | [docs.cline.bot](https://docs.cline.bot/customization/cline-rules) |
| Continue | `.continue/rules/*.md` | Não aparece na doc de rules. | [docs.continue.dev](https://docs.continue.dev/customize/deep-dives/rules) |
| Windsurf / Devin | `.windsurf/rules/` e o legado `.windsurfrules`. Devin prefere `.devin/rules/`. | Sim, segundo a doc do Devin Desktop. | [docs.devin.ai](https://docs.devin.ai/zh/desktop/devin-desktop-faq) |
| Amp | `AGENTS.md` | Sim. Sem ele, inclui `AGENT.md` ou `CLAUDE.md`. | [ampcode.com/docs](https://ampcode.com/docs/customize/agents-md) |
| Roo Code | `.roo/rules/`; senão `.roorules` | Sim, `AGENTS.md` ou `AGENT.md`. | [doc no GitHub do Roo](https://github.com/RooCodeInc/Roo-Code/blob/main/apps/docs/docs/features/custom-instructions.md) |
| Amazon Q | `.amazonq/rules/*.md` | Não consta na doc da AWS. | [docs.aws.amazon.com](https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/context-project-rules.html) |
| Kiro | `.kiro/steering/*.md` | Não confirmei. | [AWS Agent Toolkit](https://docs.aws.amazon.com/agent-toolkit/latest/userguide/rules-files.html) |
| Aider | Nenhum automático | A página do formato tem FAQ para configurar em `.aider.conf.yml`. O YAML não veio no texto lido. | [agents.md](https://agents.md/) |

`.cursorrules` não está na página de rules do Cursor que abri. A doc da AWS ainda o chama de legado do Cursor. Zed e Cline ainda leem esse nome.

## Citados em agents.md, sem doc própria aberta aqui

Factory, goose, Warp, Autopilot da UiPath, Kilo Code, Phoenix, Ona e Augment Code. A página diz que entram no formato. Não abri o manual de cada um.

## Decisão de 2026-12-11, depois desta pesquisa

Todos os arquivos desta nota entram na tabela de compatibilidade. O CLI não move nem apaga regras. Ao achar um ou mais, acrescenta a regra de usar também o `.managed-repo`. Detalhe em `ideas/contrato-managed-repo.md`.
