# status.md — snapshot do estado atual

Pendências e estado deste repositório.

## Última atualização

2026-12-11

## Resumo do estado atual

Repositório fora do modo template. CCIA ligado. Objetivo: visão global dos repositórios locais assistidos por IA. Irmão dos sub-repos de `core/tool`.

A validação de árvore (`validate-structure.ps1` / `.sh`) só roda quando o usuário pedir. A da inicialização já foi feita.

Contrato em formação em `ideas/contrato-managed-repo.md` (não é spec). Tela do terminal em `ideas/visual-terminal.md` (não é spec): largura calculada, `list`, status por dias, barras de spec, coluna git. Remoto: `https://github.com/eduardoalcantara/repols.git`. Também em aberto: `fetch` na listagem, host que não é GitHub nem GitLab, regras do status customizado, e o nome do parâmetro de ordem.

Não há spec em `specs/to-do/`. Não há implementação em `/core`.

## Tarefas concluídas

- Saída do modo template.
- CCIA ligado.
- Regra de validação da árvore registrada em `AGENTS.md`, `rules.md` e `flow.md`.
- Objetivo e público alinhados em `spec-root.md` e `readme.md`.

## Tarefas pendentes

- Elaborar as regras do status customizado no `.managed-repo`.
- Decidir se a listagem faz `fetch`.
- Abrir a primeira spec em `specs/to-do/` quando o escopo estiver fechado.

## Riscos

## Próximos passos

- Elaborar as regras do status customizado. O desenho do terminal já está anotado.

## Mudanças recentes

- 2026-12-11: tela do terminal anotada em `ideas/visual-terminal.md`. Remoto `https://github.com/eduardoalcantara/repols.git`.
- 2026-12-11: tabela de compatibilidade com todos os arquivos da pesquisa; a regra do `.managed-repo` é acréscimo, sem apagar regras existentes.
- 2026-12-11: pesquisa dos arquivos de regras dos agentes em `ideas/pesquisa-arquivos-de-agente.md`.
- 2026-12-11: tabela de compatibilidade do `AGENTS.md` e sigla `G!` anotadas no contrato em formação.
- 2026-12-11: procura recursiva, coluna GH/GL e versão do `.managed-repo` anotadas no contrato em formação.
- 2026-12-11: contrato em formação anotado em `ideas/contrato-managed-repo.md`. Parte visual ainda não discutida.
- 2026-12-11: validação de árvore só sob pedido; objetivo ajustado para visão global; brainstorm dos quatro assuntos em aberto.
- 2026-12-11: saiu do modo template; CCIA ligado; identidade inicial em `readme.md` e `spec-root.md`.
