# LIST_FLOW — lista dos repositórios

## Relação

| Documento | Papel |
|---|---|
| [`saida_flow.md`](saida_flow.md) | Título e linha em branco |
| [`missing_flow.md`](missing_flow.md) | Linha `NOT FOUND` e a pergunta seguinte |
| [`update_flow.md`](update_flow.md) | Pergunta amarela depois da lista |
| [`git_status_flow.md`](git_status_flow.md) | Data, status e siglas |

## Visão geral

1. `Command::List` abre `render::Dots` enquanto carrega. O primeiro ponto sai depois de 1 segundo. Sem terminal, não há pontos. Se algum ponto saiu, o `Drop` fecha a linha antes da tabela.
2. `Config::load` lê o registro. `missing()` são os caminhos em que `is_dir()` é falso. Os outros vão para `collect::load_all`.
3. Cada pasta ausente vira `collect::not_found`: nome pelo último componente, status `NOT FOUND`, sem data, tasks zeradas. O git interno fica `NoGit`, e o render não imprime sigla.
4. `render::sort_repos` ordena. O padrão é `updated`: data mais recente primeiro, sem data por último, nome no empate.
5. `render::render_marked` desenha as linhas. O nome de um repo em `updates` sai amarelo (`93`). O resto da linha mantém a cor de cada campo. Sem cor, o nome fica sem escape. Se houver repo, a legenda `GIT_LEGEND` fecha a lista.
6. `review_missing`. Se devolve verdadeiro, `review_updates`. `Exit` na pergunta de caminho ausente devolve falso e a de versão não abre.

## A linha

Ordem: data `YYYY-MM-DD HH:MM`, disco no Windows (`D:`), nome, status, git, barras. O nome não é cortado. As barras encolhem.

Dois espaços entre o bloco data+disco+nome e o status. Dois espaços entre o status e o git. Um espaço entre o git e as barras. Barras coladas.

`NOT FOUND` pinta a linha inteira de vermelho (`31`) e não desenha git nem barras. Sem cor, o texto `NOT FOUND` permanece e a linha não leva escape.

A legenda é uma linha, sem padding até a largura do terminal:

`GH GitHub, GL GitLab, G2 both, GX other remote git, G! no git, R:! no remote, R: remote ahead, L: local ahead, - no upstream, * dirty`

Quando o template em uso existe e tem `.template-version`, a sigla entra depois do git e antes das barras. `T^` e `T?` saem amarelos (`93`). A legenda ganha `T template up to date, T^ outdated, T? no version, T! not used`. Linha `NOT FOUND` não tem sigla. Sem template, a coluna e o acréscimo da legenda não aparecem. O `list` não pergunta sobre template e não consulta a rede por causa dele. `attach_template` preenche `ManagedRepo.template` antes do render.

## Fetch

`list` não roda `git fetch`. `--fetch` passa `fetch: true` até `git::inspect`.
