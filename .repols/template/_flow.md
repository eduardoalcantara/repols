# flow.md — fluxo operacional do agente

## Leitura condicional

Não ler a raiz inteira em todo prompt.

| Situação | Ler |
|---|---|
| Sempre | `AGENTS.md` (índice já injetado). Abrir os outros documentos só na linha que couber |
| Usuário pediu atualizar via CCIA/handoff | O(s) arquivo(s) `@` indicados em `prompts/` |
| Implementar / documentar | `spec-root.md`, `rules.md`, e trechos necessários de `flow.md` |
| Repo/entrega de software/sistemas | `software-development-rules.md` (SOLID, DI, padrões); **ignorar** se o domínio não for software |
| Scripts | `rules-scripts.md` |
| Entrega material | `status.md`, `timeline.md` |
| Spec ativa em `specs/to-do/` | A spec ativa (escopo mandatório) |

## Modos de tarefa

Um prompt → um modo: `explorar` | `implementar` | `corrigir` | `documentar` | `commit+push`.

## Fluxo de execução

Se `AGENTS.md` tiver o gatilho "Gatilho — Atualização de template" ativo (arquivo flag `.repols/template-update-pending` presente ou versão superior em `.repols/template/.template-version`), pause e pergunte ao usuário se deseja atualizar o template agora. Se ainda tiver a seção "Gatilho — sair do modo template", execute esse gatilho antes dos passos abaixo. Se essa seção já não existir e existir "Gatilho — CCIA", siga essa seção antes de gravar CCIA. Se existir "Gatilho — table-cli", siga essa seção sem bloquear o pedido.

1. Identificar modo e escopo.
2. Ler só o necessário (tabela acima).
3. Executar só o escopo confirmado (sem refactor espontâneo).
4. Validar ou declarar limitação. `validate-structure.ps1` e `validate-structure.sh` ficam de fora deste passo: não rodam ao abrir um chat, ao seguir uma spec ou numa tarefa intermediária. Rodam sozinhos depois de implementar o template neste repo e depois de cada atualização de template.
5. No projeto derivado, atualizar `status.md` / `timeline.md` se material. No repo-fonte do template, não preencher esses arquivos com o histórico do template. Se o usuário pediu um relatório, grave o arquivo em `reports/` antes da resposta. O chat informa o caminho. A resposta no chat não substitui o arquivo.
6. Ao fim do turno, gravar no CCIA deste chat o prompt literal e a resposta final literal. Gravar o CCIA não é uma nova resposta no chat. Não resumir, não inventar e não reconstituir o diálogo depois. Não gravar no repo-fonte do template, nem enquanto `AGENTS.md` tiver a seção `Gatilho — CCIA`, nem em Commit+Push exclusivo. Quando o turno incluir commit, gravar o CCIA atual antes do commit e incluir esse arquivo no mesmo commit. Não gravar o CCIA de novo depois do commit.
7. Responder uma vez no chat, com dados mínimos + DoD. Depois do append do CCIA, não repetir o texto.

`.prompt-status` está desativado. Não criar nem atualizar.

## CCIA / handoff

- **Gravar/append** (projetos derivados): 1 arquivo por chat; ao fim de cada turno, o prompt literal e a resposta final literal. Gravar o CCIA antes da única resposta no chat. Quando o turno incluir commit, gravar o CCIA atual antes do commit e incluir esse arquivo no mesmo commit. Não gravar o CCIA de novo depois do commit. Depois do append, não repetir o texto. Não resumir, não inventar e não reconstituir depois.
- CCIA **não** é resumo de entrega — isso é `timeline.md` / `status.md`.
- Repo-fonte deste template: **não** gravar CCIA de conversa.
- Handoff diário (resumo de sessão) se pedido.
- **Ler** somente sob pedido explícito do usuário (troca de máquina + `@arquivo`).
- Detalhes: `prompts/readme.md`.

## Checklist (DoD)

- [ ] Modo e escopo claros
- [ ] Leitura condicional feita
- [ ] Sem refactor fora do pedido
- [ ] Validação ou limitação declarada
- [ ] Docs atualizados se material
- [ ] CCIA deste turno gravado, literal (derivados; não no repo-fonte do template; salvo Commit+Push exclusivo)
- [ ] Próximo passo explícito

## Limite de exploração

Sem progresso após ~8 buscas/leituras → pause com opções numeradas.
