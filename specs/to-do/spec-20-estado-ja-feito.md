# Spec 20 — Estado já feito não é falha

## Objetivo

Quando o pedido já está cumprido, o `repols` informa isso e sai 0. `FALHA` e código 1 ficam para o que não pôde ser feito.

## Dependências

- Relação com `spec-root.md`: quem chama o `repols` por baixo dos panos lê o código de saída.
- Specs anteriores: `spec-03` (`init` e `update`), `spec-08` (template), `spec-11` (`backup`), `spec-13` (`archive`), `spec-17` (`category`).
- Tela: `rules-ui-ux.md`. `FALHA` / `FAIL` é a linha de erro.
- Pré-requisitos técnicos: nenhum.

## Decisões confirmadas (2026-12-29)

- Estado já feito é sucesso. Não haver arquivo para atualizar também é sucesso.
- `FALHA` e código 1 ficam para o pedido que não pôde ser cumprido.
- A lista desta spec cobre as mensagens que hoje saem `FALHA` só porque o estado já estava feito.
- Os textos são proposta. O usuário corrige o que não estiver certo.
- A implementação espera o sim.

## Escopo

### Regra

- Pedido cujo resultado já vale: imprime a frase, sem `FALHA`, e sai 0.
- A frase pode ser aviso. Não usa a linha `FALHA` / `FAIL`.
- Pedido que não pode ser cumprido continua `FALHA` e código 1. Isso inclui pasta ausente, repo fora do registro, conflito de flags, falha de cópia e script com código diferente de 0.

### Mensagens que deixam de ser falha

Hoje estas frases saem com `FALHA` e código 1:

- `repols template update`: `o template neste repositório já está em dia.` / `the template in this repository is already current.`
- `repols template install`: `este repositório já tem uma versão de template. Use \`repols template update\`.` / `this repository already has a template version. Use \`repols template update\`.`
- `repols archive`: `{repo} já está arquivado.` / `{repo} is already archived.`
- `repols init`: `.managed-repo already exists: {path}` e o texto em português do mesmo caso.
- `repols category add`: `{name} já está registrada. Use \`repols category {name} --path\`.` / `{name} is already registered. Use \`repols category {name} --path\`.`

Nesses casos o comando informa e sai 0. `init` deixa o arquivo e o registro como estão. `category add` deixa a categoria como está. `archive` deixa o repo arquivado.

### Backup

- `repols backup` com 0 arquivos atualizados já sai 0 e diz que o backup foi atualizado. Isso permanece.
- Backup sem caminho, falha de cópia e destino que não pôde ser criado continuam falha.

### Fora desta lista

- `repols template update` em repo sem versão de template continua falha e pede `install`.
- `repols archive --unarchive` em repo que não está arquivado continua falha.
- Categoria não registrada continua falha.
- As outras recusas atuais continuam como estão, salvo spec nova.

## Fora de escopo

- Mudar o texto de `FALHA` dos erros verdadeiros.
- Tratar falta de terminal ou `--quiet` sem `--force` como sucesso.
- Implementar nesta escrita da spec.
- A pasta atual da spec 15.
- O `repols release` da spec 14.

## Requisitos

1. Cada mensagem da lista sai sem `FALHA` e o processo sai 0.
2. `repols backup` com 0 arquivos atualizados continua saindo 0.
3. Falha de cópia, alvo ausente e conflito de flags continuam `FALHA` e código 1.
4. Testes do crate passam.
5. `docs/usuario.md`, os `docs/*_flow.md` das áreas tocadas, `docs/saida_flow.md`, `status.md` e `timeline.md` atualizados na implementação.

## Resultado esperado

`repols template update` num repo em dia informa que o template já está em dia e sai 0. Uma ferramenta que chama o `repols` não trata esse caso como falha de cópia.

## Critérios de aceite

- [ ] As cinco mensagens da lista saem sem `FALHA` e o processo sai 0.
- [ ] `repols backup` com 0 arquivos atualizados sai 0.
- [ ] Falha de cópia continua `FALHA` e código 1.
- [ ] Testes do crate passam.
- [ ] Documentação da implementação atualizada.

## Impacto

- Usuários / operadores: estado já feito deixa de parecer erro.
- Arquitetura: o comando distingue sucesso já cumprido de falha.
- Documentação: frases de saída e código.

## Arquivos afetados

- `core/src/cli/mod.rs`
- `core/src/main.rs`
- `core/src/text/en.rs`
- `core/src/text/pt_br.rs`
- `docs/usuario.md`
- `docs/saida_flow.md`
- `docs/template_flow.md`
- `docs/archive_flow.md`
- `docs/init_flow.md`
- `docs/category_flow.md`
- `status.md`
- `timeline.md`

## Validações

- [ ] `cargo test --offline` cobre cada mensagem da lista e um erro verdadeiro.
- [ ] Ensaio manual de `repols template update` num repo em dia e de `repols backup` sem arquivo novo.

## Riscos

- `init` e `category add` com nome já usado podem esconder um pedido de troca. A spec deixa o estado e aponta `--path` só na frase da categoria.
- Textos desta spec são proposta.

## Próxima spec

- a definir
