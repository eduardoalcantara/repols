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

- Ao terminar uma tarefa, um timestamp. Esse timestamp é a definição de última alteração.
- As pastas de specs to-do, doing e done. O repols aceita a falta de uma ou mais dessas pastas.
- Quantidade de specs em cada uma dessas pastas. A animação de porcentagem (por fazer, fazendo, feitas) entra na conversa visual.
- Dados objetivos e subjetivos do estado do repo. Exemplos citados: poucas palavras, ou de 0% a 100% de implementação; se segue uma estrutura rígida e validada; qual a stack.

Remoto git, duas formas citadas. A mais simples: o repols grava o endereço ou os endereços na primeira verificação e só muda quando o usuário pedir atualização. A outra: a IA grava esses endereços.

A lista mostra o host do remoto em duas letras: `GH` para GitHub, `GL` para GitLab.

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
