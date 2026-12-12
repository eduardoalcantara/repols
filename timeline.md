# timeline.md — histórico evolutivo (cronológico reverso)

Entrada nova no topo.

## 2026-12-11 — tela do terminal e remoto

Desenho da lista no terminal em `ideas/visual-terminal.md`. Remoto deste repositório: `https://github.com/eduardoalcantara/repols.git`. Nenhuma spec.

## 2026-12-11 — compatibilidade sem destruir o repo

A tabela usa todos os arquivos da pesquisa. Ao achar um ou mais, o CLI acrescenta a regra de usar também o `.managed-repo` como arquivo de regras. Não move nem apaga o que já está. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — pesquisa dos arquivos de agente

Catálogo do arquivo de regras dos agentes mais citados, com fonte. Detalhe em `ideas/pesquisa-arquivos-de-agente.md`. Não escolhe quais a tabela de compatibilidade migra. Nenhuma spec.

## 2026-12-11 — compatibilidade do AGENTS.md

Tabela de compatibilidade: sem `AGENTS.md`, procura `.cursorrules`, `CLAUDE.md` ou outro arquivo conhecido de agente; cria o `AGENTS.md`, move as regras e deixa no arquivo anterior só o ponteiro. No final do `AGENTS.md`, novo ou já existente, entra a regra de ler e obedecer o `.managed-repo`. Repo sem git inicializado usa a sigla `G!`. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — procura, host e versão

Coluna `GH`/`GL`. Comando de procura recursiva no disco ou numa pasta: absorve quem já tem `.managed-repo`, mostra quem não tem, e no final pergunta se termina, se inicializa todos os de fora ou se a escolha é ticada na lista. `.managed-repo` leva versão alinhada ao CLI, com função para atualizar as regras. Detalhe em `ideas/contrato-managed-repo.md`. Nenhuma spec.

## 2026-12-11 — contrato em formação anotado

`init` cria `.managed-repo`, uma regra no `AGENTS.md` do alvo e uma entrada no config do repols. O arquivo tem regras de compatibilidade e dados preenchidos pela IA. Detalhe em `ideas/contrato-managed-repo.md`. Parte visual ainda não discutida. Nenhuma spec.

## 2026-12-11 — visão global e brainstorm

Objetivo ajustado: visão global dos repositórios locais assistidos por IA, como irmão dos sub-repos de `core/tool`. Validação de árvore só quando o usuário pedir. Brainstorm aberto em quatro assuntos (contrato por repo, o que mostrar, como mostrar, ativo ou passivo). Nenhuma spec.

## 2026-12-11 — CCIA ligado e identidade inicial

A pedido, CCIA fica ligado neste repositório. Nome e propósito inicial registrados: repols (repository ls). Detalhes da CLI ficam para a conversa seguinte. Nenhuma spec e nenhuma implementação.

## 2026-12-11 — saiu do modo template

Saiu do modo template porque o nome da pasta raiz não contém `template`.
