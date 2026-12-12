# Visual do terminal

Nota de trabalho, 2026-12-11. Não é spec. Os nomes de variável abaixo são ilustrativos.

O repols roda num terminal. A largura não é fixa em 80×25. O programa mede as colunas disponíveis.

O nome do repositório tem tamanho mínimo reservado e não é cortado. O que pode encolher com as colunas que sobram são as barras de porcentagem.

## Cabeçalho

Toda tela do `repols` abre com essa linha. Enquanto `list` ou `scan` montam a lista, a linha seguinte ganha um `.` a cada segundo. Quando a lista fica pronta, o ponto para e o conteúdo começa na linha de baixo.

A primeira linha é:

`MANAGED REPOSITORIES by Eduardo Alcântara`

- `MANAGED REPOSITORIES` em branco claro
- `by` em cinza escuro
- `Eduardo Alcântara` em verde escuro

## Comandos

- Sem parâmetros, mostra a ajuda.
- `list` mostra os repositórios já gerenciados.

## Lista

A ordem padrão é a data e hora de atualização. `--sort` pede outra ordem, ou outras, separadas por vírgula.

O repols já tem a lista, então calcula quantos caracteres alinham todos os nomes com espaços à direita. A coluna seguinte começa no mesmo ponto em todas as linhas.

### Coluna 1

` $DataHoraAtualizacao $Drive(SeWindows) $NomeAlinhado `

O drive só entra no Windows.

### Coluna 2 — status

Pela tabela de dias sem atividade:

| Status | Cor | Quando |
|---|---|---|
| `ACTIVE` | azul claro | atualizado até 7 dias |
| `LATE` | amarelo claro | atualizado entre 8 e 31 dias |
| `INACTIVE` | vermelho | não atualizado há mais de 31 dias, até 180 dias |
| `FORGOTTEN` | cinza | não atualizado a partir de 181 dias |
| `NO INFO` | cinza escuro | a data ainda não existe no arquivo do repo |

`NO INFO` só quando não há timestamp nem git. Campo vazio cai para a data do último commit (a confirmar). Ver `ideas/contrato-managed-repo.md`.

O status também pode ser um texto customizado no `.managed-repo`. A IA pergunta ao usuário se quer essa feature ou os padrões; as regras de cada status custom moram no próprio repo.

Se todas as tasks estiverem em `done/`, o repols pode considerar o status `NO TASKS`.

### Coluna 3 — barras

De 0 a 3 barras de porcentagem, separadas por um espaço. Uma para `to-do`, uma para `doing`, uma para `done`.

A barra é um retângulo emulado pela cor de fundo: laranja, azul e verde, nessa ordem.

Cada task é um arquivo dentro da pasta de estado, contado de forma recursiva. O contêiner é `specs/` ou `tasks/`, declarado no `.managed-repo`. Ver `ideas/contrato-managed-repo.md`.

O texto dentro da barra usa uma cor que contraste com o fundo. O texto completo é ` $total_type[x] tasks $type[x] `. Exemplo: ` 9 tasks to-do `. Se a barra estiver curta demais, fica só `  $total_type[x] `.

### Coluna 4 — git

` $GG R:$CR L:$CL xxx `

- `$GG` é `GH`, `GL` ou `G!`
- `$CR` são os commits remotos
- `$CL` são os commits locais
- `xxx` são outras informações. O `*` diz que a árvore local está suja

## Remoto deste repositório

`https://github.com/eduardoalcantara/repols.git`
