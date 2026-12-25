# VIEW_FLOW — ficha de um repositório

## Relação

| Documento | Papel |
|---|---|
| [`saida_flow.md`](saida_flow.md) | Título e linha em branco |
| [`missing_flow.md`](missing_flow.md) | Pergunta de caminho ausente |
| [`update_flow.md`](update_flow.md) | Pergunta amarela de versão |
| [`git_status_flow.md`](git_status_flow.md) | Status, tasks e o git que a lista resume |

A linha `template` e a pergunta de template estão em [`template_flow.md`](template_flow.md).

## Visão geral

1. `Command::View` aceita os aliases `show` e `repo`. Flags: `--fetch`, `--quiet`, `--wrap`, `--max-col-width`.
2. Sem alvo, `view::cwd_repo` usa a raiz registrada da pasta atual, ou a raiz registrada mais próxima acima dela. Fora dessa pasta, o comando pede o alvo. `view::resolve` procura o alvo no registro. `.` e `..` viram o caminho absoluto da pasta atual ou da pasta acima e seguem essa resolução: se o caminho está dentro de um repo registrado, vale a raiz registrada mais próxima. Vale o nome (último componente), o caminho completo ou um sufixo de caminho. No Windows a comparação não distingue maiúsculas. Mais de um resultado só desempatam se um caminho for exatamente o alvo. Sem isso, o erro lista os caminhos. Alvo explícito ignora a pasta atual.
3. `render::Dots` cobre a leitura. `view::render` lê o `.managed-repo`, chama `git::inspect` (com fetch só se `--fetch`) e `git::card` (branch, `%h %s`, URLs).
4. Uma linha em branco separa o título da tabela. `render::table::render` desenha `┌ ─ ┬ ┐ │ └ ┴ ┘`. A largura visível ignora ANSI. Sem `--wrap` e sem `--max-col-width`, cada célula fica numa linha. `--wrap` limita a coluna de valor à largura do terminal. `--max-col-width` limita a essa largura e também quebra.
5. Outra linha em branco, e `view::root_block`. Só o primeiro nível. `.git` não entra. Cada item leva `YYYY-MM-DD HH:MM` local. Ordem alfabética sem diferenciar maiúsculas. O grupo com mais itens fica na primeira coluna (`FILES` ou `FOLDERS`). Empate deixa as pastas primeiro. Se faltar um tipo, o outro ocupa a primeira coluna. Com os dois tipos e terminal menor que 70 colunas, os blocos saem um depois do outro, na mesma ordem.
6. Perguntas, só se couberem. Caminho ausente: `review_missing` com esse único caminho, e as outras não abrem. Pasta presente: `review_updates` se o `.managed-repo` for mais velho que o CLI. O menu inclui `All (1)`, porque a pergunta é sobre esse repo. Se essa pergunta não terminou em `Exit`, `review_template`. Na atualização de template o menu também tem `All (1)`. `--quiet` ou saída sem terminal imprime a frase e não abre menu. Se alguma gravação aconteceu, o prompt para a IA sai uma vez no fim.
7. No terminal, o `view` imprime mais uma quebra antes de voltar. A ficha termina na última linha de conteúdo, e essa quebra é a linha em branco antes do prompt. Fora do terminal, quem imprime essa linha é `trailing_blank`.

## Campos

`name`, `path`, `description`, `stack`, `updated`, `status`, `tasks`, `container`, `extra`, `git`, `branch`, `commit`, `remote`, `repols ver`, `template`, `agent-note`, `user-notes`, `backup`, `prompt`, `llm`, `started`, `finished`, `duration`.

Na ficha, `agent-note` é o campo `observacao` do arquivo. `user-notes` é a nota do usuário, gravada no `repols.json` por `repols note`. Em `pt-br` os dois rótulos são `nota do agente` e `nota do usuário`. `remote` vazio aparece como `none`. `llm` é o campo `llm`: o modelo que respondeu o prompt. Vazio fica em branco. `prompt` cabe na largura da linha. O que não cabe termina em `...`. `repols view <repo> --last-prompt` imprime o prompt inteiro e não desenha a ficha.

`backup` mostra `none`, `active {destino}`, `outdated {destino}` ou `paused {destino}`. Em `pt-br` os valores são `nenhum`, `ativo`, `atrasado` e `pausado`. O fluxo está em [`backup_flow.md`](backup_flow.md).

`updated` é `YYYY-MM-DD HH:MM (from updated_at)` ou `(from last commit)`. `git` sai por extenso: `GitHub, clean, remote ahead 0, local ahead 1`. `no git repository` sozinho quando não há git. `tasks` usa as cores das barras e omite contagem zero. Sem nenhuma task, o valor é `none`. `repols ver` acrescenta `(needs update to 0.5.0)` em amarelo quando `managed::needs_update`. Nome amarelo nesse caso. Com a versão do arquivo já igual à do CLI, `implementation_pending` acrescenta `(not implemented)` quando `implemented_version` está vazio, ou `(implemented {versão})` quando ela é menor que `version`. `NOT FOUND` pinta a chave e o valor de `name` de vermelho. `extra` junta `pasta=estado`.

## Textos

- Sem alvo e fora de um repo registrado: `Missing repository.`
- Sem correspondência: `No managed repository matches '{alvo}'.`
- Vários: `More than one repository matches '{alvo}':`
- Git sem remoto: `no remote configured`. Com remoto e sem upstream: `no upstream branch`.
