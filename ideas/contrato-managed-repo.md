# Contrato em formação — `.managed-repo`

Nota de trabalho, 2026-12-11. Não é spec. Não é norma. A tela do terminal está em `ideas/visual-terminal.md`. Já entram aqui a coluna GH/GL, a sigla `G!`, a tabela de compatibilidade e a pergunta no fim da procura.

## Contexto

As diferenças de estrutura entre os irmãos em `core/tool` vêm de momentos diferentes de criação. Os repos mais recentes seguem a estrutura desta pasta `repols`. Os irmãos servirão de teste: todos serão inicializados com o repols.

## `init`

O `repols` tem um comando para passar a agir sobre um repo alvo.

A ação `init`:

1. Cria `.managed-repo` na raiz do repo alvo.
2. Pela tabela de compatibilidade abaixo, acrescenta a regra de usar também o `.managed-repo` como arquivo de regras. Não apaga nem move regra que já existe.
3. Inclui esse repo na lista de repos gerenciados, num arquivo de configuração do repols.

## Compatibilidade

A tabela inclui todos os arquivos da pesquisa em `ideas/pesquisa-arquivos-de-agente.md`. O critério é não destruir o repositório.

- Ao achar um ou mais desses arquivos, o CLI acrescenta em cada um a regra de usar também o `.managed-repo` como arquivo de regras.
- O texto que já está no arquivo permanece.
- Quando o alvo é uma pasta de regras, o acréscimo é um arquivo novo dentro dela. Os arquivos que já estão na pasta não são editados.
- Se nenhum desses arquivos existir, o CLI cria um `AGENTS.md` só com essa regra.

## `.managed-repo`

Duas seções:

1. Regras que tornam o repositório compatível com o repols.
2. Informações que o agente de IA atualiza para o repols usar.

A IA preenche a segunda seção. Ela faz verificações mais subjetivas do que uma CLI teria de fazer em repos de estruturas diferentes.

O que a IA grava:

- Timestamp de atualização. Ver "Timestamp".
- Onde ficam as pastas de estado. Ver "Tasks".
- Dados objetivos e subjetivos do estado do repo. Exemplos citados: poucas palavras, ou de 0% a 100% de implementação; se segue uma estrutura rígida e validada; qual a stack.

## Tasks (decidido no turno 9)

- Cada arquivo dentro de uma pasta de estado é uma task. A contagem é recursiva: o usuário organiza em subpastas e o repols conta tudo.
- Os três estados são `to-do`, `doing` e `done`. São as três barras, com cor fixa: laranja, azul, verde.
- O contêiner pode ser `specs/` ou `tasks/`. O `.managed-repo` declara qual. O repols aceita a falta de uma ou mais pastas de estado.
- O rótulo na barra usa a palavra `tasks`, não `specs`.

Em aberto: a ideia de uma barra extra para outra pasta sob `specs/`. As três barras têm cor e sentido presos aos três estados. Proposta minha, a confirmar: uma pasta extra só conta se o usuário mapear ela para um dos três estados no `.managed-repo`, para a cor continuar significando o mesmo em todo repo.

## Timestamp (decidido no turno 9)

- `now()` no momento em que a tarefa do prompt que gerou a demanda termina.
- Guardar também, no estilo do antigo `.prompt-status`: número do prompt, início, fim e duração. O repols usa só o fim para o status por dias; o resto é histórico.
- Campo vazio ou ausente: usar a data do último commit como data de atualização. Proposta minha, a confirmar.
- `NO INFO` só quando não há timestamp nem git (ex.: repo `G!` com campo vazio). A subjetividade do preenchimento fica para a próxima versão.

## Fronteira com o git (decidido no turno 9)

- Regra: atualizar o `.managed-repo` antes do commit, para entrar no mesmo commit staged. Nunca depois.
- Consequência: o arquivo é versionado, não entra no `.gitignore`.
- O `list` do repols não escreve no `.managed-repo`. Se escrevesse, sujaria a árvore fora de um commit.

## Status customizado (decidido no turno 9)

- O `.managed-repo` apenas cita que a feature existe.
- A IA, ao ver essa citação, pergunta ao usuário se quer status customizado ou os padrões.
- As regras de cada status customizado moram no próprio repo, não no repols.

## Remoto (decidido no turno 9, fechado no turno 11)

- O repols lê `git remote` ao vivo e daí tira `GH` ou `GL`. Não guarda a URL no arquivo.
- Não há dois donos do campo: o repols escreve o `.managed-repo` só na criação; depois só lê.
- Sem `.git`: só `G!`. Com git e sem remoto configurado: o campo do remoto vira `R:!`.

A lista mostra o host do remoto em duas letras: `GH` para GitHub, `GL` para GitLab.

## Escrita única (fechado no turno 11)

O repols escreve o `.managed-repo` uma só vez, na criação pelo `init`. Depois disso, só lê. A escrita passa a ser do usuário do repositório ou da IA dele.

## Pontos fechados no turno 11

- Fallback do campo vazio para a data do último commit: confirmado.
- Barra extra só conta se mapeada a um dos três estados: confirmado.
- URL do remoto não é guardada; lida ao vivo do git.

As decisões estão nas specs em `specs/to-do/` (`spec-repols.md` + `spec-01` a `spec-06`). Ainda em aberto lá: nome do subcomando de procura e host fora de GitHub/GitLab.

Repositório sem git inicializado fica com a sigla `G!`.

O `.managed-repo` tem um número de versão que combina com a versão do CLI. Há uma função de atualização: quando for o caso, ela atualiza as regras no arquivo de gerenciamento.

## Procura

Um comando procura repositórios git no disco inteiro ou numa pasta indicada, de forma recursiva.

- Quem já tem `.managed-repo` é absorvido na lista de gerenciados.
- Quem não tem é mostrado.
- No final, a pergunta é: terminar aí, inicializar todos os que estão de fora, ou ticar na lista os que serão inicializados.

O nome desse comando ainda não foi dado.

Em aberto: host que não é GitHub nem GitLab, e repo com os dois. Nenhuma sigla extra foi definida.

## Git, para a lista

O repols lê isto com git, em qualquer pasta, sem o Cursor ou o VS Code abertos naquele repo:

- árvore de trabalho suja;
- quantos commits locais estão à frente do remoto que o clone já conhece;
- quantos commits esse remoto conhecido está à frente do local.

`git fetch` atualiza essa foto em relação ao servidor. `git pull` não é necessário para contar. O IDE calcula o mesmo só para a pasta que está aberta.

Ainda sem decisão: se a listagem do repols executa `fetch` ou mostra só o que o clone já buscou.
