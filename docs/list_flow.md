# LIST_FLOW — lista dos repositórios

## Relação

| Documento | Papel |
|---|---|
| [`saida_flow.md`](saida_flow.md) | Título e linha em branco |
| [`missing_flow.md`](missing_flow.md) | Linha `NOT FOUND` e a pergunta seguinte |
| [`update_flow.md`](update_flow.md) | Pergunta amarela depois da lista |
| [`git_status_flow.md`](git_status_flow.md) | Data, status e siglas |

## Visão geral

1. Depois do título, `Command::List` abre o corpo com `render::begin_body` e então abre `render::Dots` enquanto carrega. O primeiro ponto sai depois de 1 segundo. Sem terminal, não há pontos. Se algum ponto saiu, o `Drop` fecha a linha antes da tabela.
2. `Config::load` lê o registro. `live_repos()` deixa de fora o arquivado. Os caminhos vivos sem `.managed-repo` entram como ausentes. Os outros vão para `collect::load_all`.
3. Cada pasta ausente vira `collect::not_found`: nome pelo último componente, status `NOT FOUND`, sem data, tasks zeradas. O git interno fica `NoGit`, e o render não imprime sigla.
4. `render::sort_repos` ordena. O padrão é `updated`: data mais recente primeiro, sem data por último, nome no empate. `--sort category` agrupa pelo campo `category`, em ordem alfabética, e deixa o vazio por último. Dentro do grupo, vale `updated`. `--category <cat>` fica só com esse texto gravado. Categoria não registrada para.
5. Sem `--sort category`, `render::render_marked` desenha as linhas. Com `--sort category`, `render::render_grouped` imprime o nome da categoria, ou `no category` / `sem categoria`, antes das linhas do grupo. O nome de um repo em `updates` sai amarelo (`93`). O resto da linha mantém a cor de cada campo. Sem cor, o nome fica sem escape. Se houver repo, a legenda `GIT_LEGEND` fecha a lista. Quando há sigla de template ou de backup, a segunda linha da legenda começa em `T template` ou em `BK backup`.
6. Se houver arquivado, a linha depois da lista é `there are more {n} repo{s} archived not shown in this list.` Sem arquivado, a linha não aparece. O fluxo está em [`archive_flow.md`](archive_flow.md).
7. `review_missing`. Se devolve verdadeiro, `review_updates`. `Exit` na pergunta de caminho ausente devolve falso e a de versão não abre.

## A linha

Ordem: data `YYYY-MM-DD HH:MM`, sigla `BK`, disco no Windows (`D:`), nome, status, git, barras. O nome não é cortado. As barras encolhem. `BK` cinza escuro (`90`) é sem backup, verde (`32`) em dia, vermelho (`31`) atrasado, amarelo (`93`) pausado.

Dois espaços entre o bloco data+disco+nome e o status. Dois espaços entre o status e o git. Um espaço entre o git e as barras. Barras coladas.

`NOT FOUND` pinta a linha inteira de vermelho (`31`) e não desenha git, barras nem `BK`. Sem cor, o texto `NOT FOUND` permanece e a linha não leva escape.

A legenda do git é uma linha, sem padding até a largura do terminal:

`GH GitHub, GL GitLab, G2 both, GX other remote git, G! no git, R:! no remote, R: remote ahead, L: local ahead, - no upstream, * dirty`

A coluna de git tem a largura do git mais largo da lista. Linha com git mais curto, sem `*`, com `R:!` ou com `G!`, ganha espaços à direita. Quando o template em uso existe e tem `.template-version`, a sigla entra depois do git e antes das barras. A coluna da sigla tem a largura da sigla mais larga da lista: `T` ganha espaço à direita para as barras começarem na mesma coluna que `T^`, `T*`, `T?` e `T!`. `T^`, `T*` e `T?` saem amarelos (`93`). A segunda linha da legenda começa em `T template up to date, T^ outdated, T* not applied, T? no version, T! not used`. `T*` é o estado entregue: o repols já copiou a versão em uso para `.repols/template/` e o agente do repo ainda não gravou `template_version`. Linha `NOT FOUND` não tem sigla. Sem template, a coluna e o trecho `T` da legenda não aparecem. O `list` não pergunta sobre template e não consulta a rede por causa dele. `attach_template` preenche `ManagedRepo.template` antes do render.

A segunda linha também leva `BK backup: none, current, outdated, paused`. Se o template não aparece, essa linha começa em `BK backup`. `attach_backup` preenche `ManagedRepo.backup` antes do render. O atraso do backup está em [`backup_flow.md`](backup_flow.md).

## Fetch

`list` não roda `git fetch`. `--fetch` passa `fetch: true` até `git::inspect`.
