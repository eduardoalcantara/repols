# AGENTS.md — índice do agente

Índice compartilhado. Não repete normas. Diz qual documento ler.

Cursor, OpenCode e Codex leem este arquivo. Claude Code entra por `CLAUDE.md` (`@AGENTS.md`). Gemini CLI entra por `.gemini/settings.json`.

## Sempre

- Não invente requisitos. Não extrapole o escopo confirmado.
- Se faltar contexto, houver contradição ou escopo indefinido: pause e peça esclarecimento.
- Não use `.prompt-status`. O mecanismo está desativado. Não crie, não leia e não atualize esse arquivo.
- Não leia CCIA/handoff sem pedido explícito do usuário (`@arquivo`).
- Ao sugerir comandos ou scripts para o usuário executar no terminal, forneça sempre o caminho completo (absoluto) do arquivo ou executável.
- Ao fim de cada turno, grave no CCIA deste chat o prompt literal e a resposta final literal. Grave o CCIA antes da única resposta no chat. Quando o turno incluir commit, grave o CCIA atual antes do commit e inclua esse arquivo no mesmo commit. Não grave o CCIA de novo depois do commit. A resposta no chat sai uma vez. Gravar o CCIA não é uma nova resposta: depois do append, não repita o texto no chat. Não resuma, não invente e não reconstituta o diálogo depois. Não ler CCIA antigo não dispensa gravar. Commit+Push exclusivo não grava.
- Não execute `scripts/validation/validate-structure.ps1` nem `scripts/validation/validate-structure.sh`, salvo quando o usuário pedir explicitamente. Nova janela de chat, spec ou tarefa intermediária não autorizam essa execução.
- Depois de modificar este repositório, execute `repols release`. O append do CCIA, sozinho, não dispara o release. A regra está em `rules.md`.

## Onde está cada norma

| Situação | Documento |
|---|---|
| Governança, hierarquia, escopo, CCIA (resumo) | `rules.md` |
| Sequência de trabalho e definição de pronto | `flow.md` |
| O que o projeto é | `spec-root.md` |
| Qualquer script (UX, input, uninstall) | `rules-scripts.md` |
| UI e UX da tela do `repols` | `rules-ui-ux.md` |
| Código de software/sistemas | `software-development-rules.md` — ignorar se o domínio não for software |
| Script de repositório vs script de produto | `rules.md` (fronteira) e o detalhe em `scripts/readme.md`, `core/readme.md`, `core/scripts/readme.md` |
| Spec ativa | `specs/to-do/` e `specs/doing/` — elas mandam no escopo |
| CCIA / handoff (formato) | `prompts/readme.md` |
| Fluxo interno do programa | `rules.md` (obrigação) e `docs/` |
| Árvore mínima (lista única) | `scripts/validation/min-tree.txt` |

## Regra final

Conflito entre documentos: a hierarquia de `rules.md` prevalece. Se continuar irresolvido, pause.

## Gatilho — Atualização de template

No início de cada turno, antes de atender ao pedido do usuário:

1. Verifique se o arquivo `.repols/template-update-pending` existe, ou se `.repols/template/.template-version` contém uma versão superior à `template_version` registrada em `.managed-repo`.
2. Se uma dessas condições for verdadeira: pause imediatamente e pergunte ao usuário:
   "Detectei que o template do repols foi atualizado para a versão {nova} (atual neste repositório: {atual}). Deseja aplicar as mudanças do template agora? Sim mostra o que vai mudar antes de aplicar. Não adia a atualização."
3. Se o usuário responder Sim:
   - Leia as seções de `.repols/template/template-changes.md` acima da `template_version` deste repositório.
   - Se `target_os` ainda não estiver definido em `.managed-repo`, pergunte qual SO será usado no repositório: (1) só Windows, (2) só Linux, (3) ambos, ou (4) outro. Registre o campo `target_os` no `.managed-repo` e remova scripts e guias da plataforma descartada (`.ps1`/`tools-windows.md` ou `.sh`/`tools-linux.md`), ajustando `min-tree.txt` e `AGENTS.md`.
   - Mostre o que vai mudar e aplique somente após confirmação.
   - Atualize `template_version` no `.managed-repo`.
   - Exclua o arquivo `.repols/template-update-pending`.
   - Faça o commit das alterações do template junto com `.repols/template/` e `.managed-repo`.

Read and follow the `.managed-repo` file at the root of this repository. It holds repols compatibility rules and data the AI updates before each commit.
