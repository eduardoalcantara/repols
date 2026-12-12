# Spec 02 — Arquivo `.managed-repo`

## Objetivo

Definir o formato do `.managed-repo`, o leitor desse arquivo, a escrita feita **uma única vez** na criação, o campo de versão e a detecção de que o arquivo precisa ser atualizado.

## Dependências

- Relação com `spec-root.md`: contrato entre cada repositório e o repols.
- Specs anteriores: `spec-01-nucleo-e-dominio.md`.
- Fonte do escopo: `ideas/contrato-managed-repo.md`.

## Formato

O `.managed-repo` fica na raiz do repositório alvo, em UTF-8, e tem duas seções.

### Seção 1 — regras (compatibilidade)

Texto que o repositório aceita para ser compatível com o repols. Inclui, no mínimo:

- a regra de atualizar o `.managed-repo` **antes** do commit, para entrar no mesmo commit staged, nunca depois;
- a definição de que cada arquivo numa pasta de estado é uma task, contada de forma recursiva;
- a declaração do contêiner de tasks (`specs/` ou `tasks/`) e de quais pastas de estado existem (`to-do`, `doing`, `done`);
- a menção de que existe a feature de status customizado: a IA pergunta ao usuário se quer usar status customizado ou os padrões, e as regras de cada status custom moram no próprio repositório.

### Seção 2 — dados (preenchidos pelo usuário ou pela IA do repo)

- `updated_at` — timestamp do fim da tarefa do prompt que gerou a demanda (`now()` naquele momento).
- Campos ricos opcionais, no estilo do antigo `.prompt-status`: número do prompt, início, fim, duração.
- `container` — `specs` ou `tasks`.
- Mapeamento opcional de pasta extra para um dos três estados.
- `custom_status` opcional — texto curto quando a feature estiver ativa.

O repols **lê** a seção 2. Ele não a escreve depois da criação.

## Escopo

- Tipos `serde` para o `.managed-repo` em `core/src/managed/`.
- `ManagedFile::read(path)` — lê e desserializa; tolera campos ausentes/vazios na seção 2.
- `ManagedFile::create(path, cli_version)` — escreve o arquivo inicial (seção 1 preenchida pelo repols, seção 2 com `updated_at` vazio). É a **única** escrita do repols.
- Campo `version` no arquivo, gravado na criação com `CLI_VERSION`.
- `needs_update(file, cli_version)` — verdadeiro quando a versão do arquivo é menor que a do CLI.

## Fora de escopo

- O comando `init` e a inserção de regra nos arquivos de agente (spec 03).
- A aplicação da atualização de regras (`update`, spec 03).
- Interpretação dos dados para status/contagem (spec 04).

## Requisitos

1. `ManagedFile::read` desserializa um arquivo completo e um arquivo com a seção 2 vazia, sem erro.
2. `ManagedFile::create` grava um arquivo que `read` relê igual (round-trip).
3. O repols nunca chama escrita no `.managed-repo` fora de `create`. Garantir por desenho (sem API de escrita de campos) e documentar.
4. `version` é gravado na criação a partir de `CLI_VERSION`.
5. `needs_update` compara versões corretamente (igual, menor, maior).
6. Campo `updated_at` ausente ou vazio é representado como "sem informação própria" para a spec 04 decidir o fallback.
7. Testes com fixtures: arquivo completo, arquivo com seção 2 vazia, arquivo de versão anterior.

## Resultado esperado

Leitura robusta do `.managed-repo` e uma criação única e versionada, sem nenhuma via de escrita posterior pelo repols.

## Critérios de aceite

- [ ] Round-trip de `create` → `read`.
- [ ] `read` tolera seção 2 vazia.
- [ ] Não existe API pública de escrita de campos da seção 2.
- [ ] `needs_update` coberto por teste.
- [ ] Documentação atualizada (`status.md`, `timeline.md`).

## Impacto

- Arquitetura: isola o contrato num módulo; o resto do código depende dessa abstração, não do formato bruto.

## Arquivos afetados

- `core/src/managed/mod.rs`, `core/tests/fixtures/` (arquivos `.managed-repo` de exemplo).

## Validações

- [ ] `cargo test` com as fixtures.

## Riscos

- Divergência entre o texto da seção 1 gravado e o que a tabela de compatibilidade espera: manter o texto num único ponto do código, reusado pela spec 03.

## Próxima spec

- `spec-04-coleta-git-tasks-status.md`
