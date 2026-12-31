# rules.md — regras permanentes de governança

## Hierarquia normativa

1. `spec-root.md` — autoridade arquitetural máxima
2. `rules.md` — este arquivo (governança permanente)
3. `AGENTS.md` — comportamento do agente (canônico)
4. `flow.md` — sequência operacional
5. `rules-scripts.md` — governança de scripts
6. `rules-ui-ux.md` — UI e UX da tela do `repols`
7. `software-development-rules.md` — engenharia de software (SOLID, DI, padrões); **só** se o repo/entrega for software/sistemas
8. Specs em `specs/` — entregas formais
9. Docs, ideas e references — apoio (não normativo por padrão)

Em conflito: nível superior prevalece. Se irresolvido → pause e peça esclarecimento.

**Nota:** `AGENTS.md` é só o índice (não repete estas regras). Este repositório não depende de `.cursor/rules/`.

## Regras gerais permanentes

- Não inventar requisitos. Não extrapolar escopo.
- Ser honesto sobre limites, dúvidas e validações.
- Manter a raiz documental viva e coerente.
- Conteúdo específico do projeto vive em `/core` sempre que aplicável.
- Preferir mudanças pequenas; não reescrever o que o pedido não pediu.
- Ao sugerir comandos ou scripts para execução manual pelo usuário, use sempre o caminho completo (absoluto) do script ou executável, permitindo execução direta sem depender do PATH ou do diretório corrente.
- Depois de modificar este repositório, executar `repols release`. O append do CCIA, sozinho, não dispara o release.

## Regras de escopo

- Implementar somente o confirmado em `spec-root.md` ou em specs ativas em `specs/to-do/` ou `specs/doing/`.
- Spec ativa tem prioridade; não abrir escopo paralelo sem autorização.
- Não misturar grupos/temas sem autorização.

## Regras de qualidade e performance no Cursor

- Leitura **condicional** (ver `flow.md` / `AGENTS.md`).
- Orçamento de contexto: `@arquivo` pontual; evitar pastas grandes e CCIAs antigos.
- Um prompt = um modo de tarefa.
- Limite de exploração: pause com opções se não houver progresso.
- `.cursorignore` deve excluir binários, downloads, logs e segredos da indexação.
- Qualidade de **código de software**: quando aplicável, `software-development-rules.md` (referência de padrões: [Refactoring.Guru — Design Patterns](https://refactoring.guru/design-patterns/catalog)).

## Regras de documentação

- `status.md` e `timeline.md` registram pendências e alterações deste repositório.
- Entregas materiais geram relatório em `reports/`.
- Specs novas usam `spec-template.md`; concluídas vão para `specs/done/`.

## Fluxo interno do produto

`flow.md` é a sequência de trabalho do agente. O fluxo do programa é outro conjunto de documentos, em `docs/`.

| Arquivo | Quem lê | O que guarda |
|---|---|---|
| `*_flow.md` | Quem investiga uma área | O caminho que o código segue naquela área, com os nomes reais de função, comando e texto de tela |
| `usuario.md` | Quem usa o programa | O que o comando faz na tela |
| `tecnica.md` | Quem altera o código | Mapa dos módulos e qual fluxo cada um serve |
| `ia.md` | A IA que vai mexer no sistema | Por onde investigar e o que atualizar junto com o código |
| `readme.md` | Todos | Índice |

Ao mudar o comportamento de uma área, atualizar o `*_flow.md` dessa área no mesmo trabalho. Mudou o que a pessoa vê: `usuario.md`. Mudou a fronteira de um módulo: `tecnica.md`. O fluxo descreve o código. Se os dois divergirem, vale o código do escopo confirmado e o fluxo se corrige na mesma entrega. `status.md` e `timeline.md` registram que a alteração existiu. O CCIA registra a conversa. Nenhum dos dois substitui o fluxo.

## Modos ativo e passivo do CLI

Toda ação do repols que muda algo tem dois modos:

- Passivo: o repols percebe a situação durante um comando e pergunta, com menu.
- Ativo: um comando ou flag faz a ação sem pergunta. Serve a quem prefere comando explícito e a scripts.

`--quiet` nunca pergunta: só informa, salvo quando vem junto da flag ativa. Sem terminal, vale o mesmo que `--quiet`. Ação em lote sem pergunta exige `--force`. Spec nova de comando descreve os dois modos.

## Regras de validação

- Validar o possível; não afirmar sucesso sem evidência; registrar o não validado.
- **Validação estrutural do repositório:** não executar `scripts/validation/validate-structure.ps1` nem `scripts/validation/validate-structure.sh`, salvo quando o usuário pedir explicitamente. Abrir uma janela de chat, seguir uma spec ou cumprir uma tarefa intermediária não autoriza essa execução. A lista da árvore continua em `scripts/validation/min-tree.txt`.

## Regras de bloqueio

Pause quando: faltar contexto; houver contradição; escopo indefinido; ação destrutiva sem confirmação.

## Scripts de repositório e scripts de produto

São coisas diferentes. Não misturar.

| Tipo | Onde | O que é |
|---|---|---|
| Script de **repositório** | `scripts/` na raiz | Apoio ao repo (validar árvore, manutenção documental). Não entra em `/core`. |
| Script de **produto** | `core/scripts/` | Essencial para alterar, compilar, rodar ou instalar o produto. Não fica em `scripts/` da raiz. |

Detalhe: `scripts/readme.md`, `core/readme.md`, `core/scripts/readme.md`. UX comum (input, uninstall): `rules-scripts.md`.

## Regras de atualização e rastreio

- Alterar `spec-root.md` só com intenção explícita de mudar a arquitetura.
- `.prompt-status` está **desativado**. Não criar, não ler, não atualizar e não versionar.
- CCIA: **1 arquivo por chat**, transcrição **literal** prompt↔resposta (append); **não** é resumo de entrega (`timeline.md` / `status.md`). Formato em `prompts/readme.md`.
- CCIA: ao fim de cada turno, grave o prompt literal e a resposta final literal. Grave o CCIA antes da única resposta no chat. Quando o turno incluir commit, grave o CCIA atual antes do commit e inclua esse arquivo no mesmo commit. Não grave o CCIA de novo depois do commit. A resposta no chat sai uma vez. Gravar o CCIA não é uma nova resposta: depois do append, não repita o texto no chat. Não resuma, não invente e não reconstituta o diálogo depois. **Ler** só se o usuário pedir explicitamente. Não ler não dispensa gravar.
- Em Commit+Push exclusivo: não gravar/append CCIA.

## Regras de scripts (resumo)

Detalhes em `rules-scripts.md`:

- instalação com `--uninstall` reversível;
- identificação em texto puro, sem cor e sem bordas;
- menus numerados: `0` = não, `1` = sim, Enter = default;
- modos `--quiet`, `--ssh`, `--force`, `--log` quando aplicável.
