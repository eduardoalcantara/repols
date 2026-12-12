# Spec 05 — Comando `list` e renderização

## Objetivo

Implementar o comando `list` e a renderização da visão global no terminal: cabeçalho, quatro colunas de informação, barras de porcentagem e ordenação, com largura calculada a partir do terminal.

## Dependências

- Relação com `spec-root.md`: a saída que o usuário vê.
- Specs anteriores: `spec-01`, `spec-02`, `spec-04`.
- Fonte do escopo: `ideas/visual-terminal.md`.

## Escopo

### Comando

- `repols list` mostra os repositórios gerenciados (lidos do config da spec 01, coletados pela spec 04).
- `--fetch` (opcional): liga o `fetch` na coleta da spec 04. Padrão: desligado.
- `--sort <campo>` (nome proposto): ordena por `updated` (padrão), `name` ou `status`. Aceitar mais de um campo é desejável; o padrão é `updated` (data e hora de atualização).

### Largura e alinhamento

- Medir as colunas do terminal via `crossterm`.
- Reservar tamanho mínimo para o que não pode ser cortado, em especial o **nome do repositório**.
- O repols já tem a lista inteira, então calcula o número de caracteres que alinha todos os nomes com espaços à direita, para a coluna seguinte começar no mesmo ponto em todas as linhas.
- As barras de porcentagem (coluna 3) encolhem conforme as colunas que sobram. O que falta de largura sai primeiro das barras, não do nome.
- Largura de caracteres medida com `unicode-width` (acentos e largura dupla).

### Cabeçalho

Primeira linha: `MANAGED REPOSITORIES by Eduardo Alcântara`.

- `MANAGED REPOSITORIES` em branco claro.
- `by` em cinza escuro.
- `Eduardo Alcântara` em verde escuro.

### Coluna 1 — identificação

` $DataHoraAtualizacao $Drive(SeWindows) $NomeAlinhado `

- Data e hora de atualização (ver spec 04). Formato `YYYY-MM-DD HH:MM`.
- Drive só no Windows (ex.: `D:`).
- Nome alinhado com espaços à direita.

### Coluna 2 — status

Texto e cor conforme a spec 04:

- `ACTIVE` azul claro, `LATE` amarelo claro, `INACTIVE` vermelho, `FORGOTTEN` cinza, `NO INFO` cinza escuro, `NO TASKS`, e status customizado quando houver.

### Coluna 3 — barras

- De 0 a 3 barras, separadas por um espaço, para `to-do`, `doing`, `done`.
- Retângulo emulado por cor de fundo: laranja, azul, verde, nessa ordem.
- Texto dentro da barra com cor que contraste o fundo. Completo: ` $total_type[x] tasks $type[x] ` (ex.: ` 9 tasks to-do `). Curto demais: só `  $total_type[x] `.
- Barra sem tasks naquele estado não aparece.

### Coluna 4 — git

` $GG R:$CR L:$CL xxx `

- `$GG`: `GH`, `GL`, `G2` (host fora desses dois, ou os dois no mesmo repo) ou `G!`.
- Sem `.git`: apenas `G!` (sem `R:`/`L:`).
- Com git e sem remoto: `R:!`.
- `$CR` commits do remoto à frente; `$CL` commits locais à frente.
- `xxx`: extras; `*` quando a árvore está suja.

## Fora de escopo

- `init`, procura e `update` (spec 03).
- Coleta de dados (spec 04) — aqui só se consome o resultado.

## Requisitos

1. `repols list` lista os repositórios do config, coletados pela spec 04.
2. Sem parâmetros (sem `list`), continua valendo a ajuda da spec 01.
3. Nomes alinhados: a coluna 1 termina no mesmo ponto em todas as linhas.
4. Em terminal estreito, as barras encolhem e o nome nunca é cortado.
5. Cabeçalho com as três cores pedidas.
6. Cores de status conforme a tabela.
7. Barras com as cores de fundo certas e o texto reduzido quando a barra é curta.
8. Coluna 4 cobre `GH`/`GL`/`G!`, `R:!`, `ahead`/`behind` e `*` sujo.
9. Ordenação padrão por data; `--sort` muda a ordem.
10. `--fetch` desligado por padrão.
11. Testes da lógica de layout (cálculo de larguras, truncamento de barra, alinhamento) com largura de terminal injetada, sem depender do terminal real.

## Resultado esperado

`repols list` imprime a visão global alinhada e colorida, adaptada à largura do terminal, conforme `ideas/visual-terminal.md`.

## Critérios de aceite

- [x] Alinhamento, encolhimento de barra e proteção do nome cobertos por teste com largura injetada.
- [x] Cabeçalho e cores conforme pedido.
- [x] Coluna 4 com `G!`, `R:!` e `*` corretos.
- [x] `--sort` e `--fetch` funcionam.
- [x] Documentação atualizada (`status.md`, `timeline.md`).

## Impacto

- Usuários: a entrega visível do produto.
- Arquitetura: render depende do domínio, não do git/FS; a largura entra como parâmetro para ser testável.

## Arquivos afetados

- `core/src/render/mod.rs`, `core/src/cli/mod.rs`, `core/tests/`.

## Validações

- [x] `cargo test` do layout.
- [ ] Execução manual em terminais de larguras diferentes. O `list` real rodou no terminal deste shell e só imprimiu o cabeçalho, porque o config ainda não tem repositórios. As larguras 12, 60, 100, 120, 140 e 160 foram injetadas no teste.

## Riscos

- Terminal sem suporte a cor/fundo: degradar para texto puro sem quebrar o alinhamento.
- Largura dupla de caracteres: tratada por `unicode-width`.

## Próxima spec

- `spec-03-init-compatibilidade-procura-update.md`
