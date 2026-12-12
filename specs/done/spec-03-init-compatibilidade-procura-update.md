# Spec 03 — `init`, compatibilidade, procura e `update`

## Objetivo

Implementar a entrada de repositórios no gerenciamento: o comando `init`, a tabela de compatibilidade que acrescenta a regra do `.managed-repo` sem destruir o repositório, a procura recursiva por repositórios git, e o `update` das regras quando a versão diverge.

## Dependências

- Relação com `spec-root.md`: como o parque de repositórios passa a ser gerenciado.
- Specs anteriores: `spec-01`, `spec-02`; `spec-05` já disponível para listar os irmãos de teste.
- Fonte do escopo: `ideas/contrato-managed-repo.md`, `ideas/pesquisa-arquivos-de-agente.md`.

## Escopo

### `init`

`repols init <caminho>` sobre um repositório alvo:

1. Cria o `.managed-repo` na raiz (escrita única da spec 02).
2. Acrescenta a regra de compatibilidade pela tabela abaixo. Não apaga nem move regra existente.
3. Registra o caminho absoluto do repositório no config do repols (spec 01).

### Tabela de compatibilidade

Inclui todos os arquivos da pesquisa em `ideas/pesquisa-arquivos-de-agente.md`. O critério é não destruir o repositório.

- Ao achar um ou mais desses arquivos de agente, acrescenta em cada um a regra de usar também o `.managed-repo` como arquivo de regras. O texto que já está no arquivo permanece.
- Quando o alvo é uma pasta de regras (ex.: `.cursor/rules/`, `.clinerules/`), o acréscimo é um arquivo novo dentro da pasta. Os arquivos existentes não são editados.
- Se nenhum arquivo de agente existir, cria um `AGENTS.md` só com essa regra.
- A operação é idempotente: rodar de novo não duplica a regra já presente.

### Procura

`repols scan [pasta]` (nome confirmado):

- Procura repositórios git no disco inteiro ou numa pasta indicada, recursivamente.
- Quem já tem `.managed-repo` é absorvido na lista de gerenciados (registrado no config se ainda não estiver).
- Quem não tem é mostrado.
- No final, pergunta: terminar aí, inicializar todos os de fora, ou ticar na lista os que serão inicializados.
- A seleção interativa segue a convenção numérica de `rules-scripts.md` (0 = não, 1 = sim, Enter = default) e aceita `--quiet`/`--force` para rodar sem input.

### `update`

`repols update [caminho|--all]`:

- Para repositórios cujo `.managed-repo` tem versão anterior à do CLI (`needs_update`, spec 02), atualiza as regras da seção 1 para a versão corrente.
- Não toca na seção 2 (dados do usuário/IA).
- Mostra o que mudaria e só grava com confirmação (ou `--force`).

## Fora de escopo

- Qualquer edição da seção 2 do `.managed-repo`.
- Render da lista (spec 05).

## Requisitos

1. `init` cria o `.managed-repo`, acrescenta a regra e registra no config, sem apagar nada.
2. `init` é idempotente: segunda execução não duplica regra nem entrada no config.
3. A tabela cobre todos os arquivos da pesquisa; pasta de regras recebe arquivo novo, arquivo único recebe acréscimo.
4. Sem arquivo de agente, cria `AGENTS.md` com a regra.
5. A procura encontra repositórios git recursivamente, separa gerenciados de não gerenciados, e oferece as três opções do fim.
6. A seleção interativa respeita a convenção numérica e os modos `--quiet`/`--force`.
7. `update` atualiza só a seção 1 e só quando a versão é anterior; preserva a seção 2.
8. Testes em repositório temporário: `init` idempotente, acréscimo sem perda em cada tipo de arquivo, `update` preservando a seção 2.

## Resultado esperado

Repositórios novos entram no gerenciamento sem risco para suas regras, e as regras do `.managed-repo` podem ser atualizadas em bloco quando o CLI evolui.

## Critérios de aceite

- [x] `init` idempotente e não destrutivo, coberto por teste.
- [x] Acréscimo correto em arquivo único e em pasta de regras.
- [x] `AGENTS.md` criado quando não há arquivo de agente.
- [x] Procura separa gerenciados de não gerenciados e oferece as três opções.
- [x] `update` preserva a seção 2.
- [x] Documentação atualizada (`status.md`, `timeline.md`).

## Impacto

- Usuários: um caminho seguro para marcar muitos repositórios.
- Arquitetura: escrita em arquivos de terceiros isolada e idempotente, com testes em pasta temporária.

## Arquivos afetados

- `core/src/init/mod.rs`, `core/src/scan/mod.rs`, `core/src/update/mod.rs`, `core/src/compat/mod.rs`, `core/src/cli/mod.rs`, `core/tests/`.

## Validações

- [x] `cargo test` em repositório temporário.
- [ ] Execução manual: inicializar um repositório irmão de `core/tool` e conferir que as regras antigas continuam. Não foi feita nesta etapa: o `init` do binário grava no config real do usuário, e a spec manda testar em pasta temporária antes de tocar nos irmãos. Os testes usaram pasta temporária e um config temporário.

## Riscos

- Escrever em arquivos de agente de terceiros é a parte mais sensível: mitigado por só acrescentar, idempotência e teste em pasta temporária antes de rodar nos irmãos.
- Procura no disco inteiro é cara: permitir pasta-alvo e, quando viável, pular pastas pesadas (`node_modules`, `target`).

## Próxima spec

- `spec-06-scripts-produto-e-validacao.md`
