# TEMPLATE_FLOW — template governado

## Relação

| Documento | Papel |
|---|---|
| [`view_flow.md`](view_flow.md) | A ficha mostra a linha e faz a pergunta |
| [`list_flow.md`](list_flow.md) | A sigla, sem pergunta |
| [`managed_repo_flow.md`](managed_repo_flow.md) | O campo `template_version` e a regra da IA |

## Onde está o template

`template::locate` usa a chave `template` do `repols.json` quando ela existe. Sem a chave, usa `template` ao lado do `repols.json` quando essa pasta existe. Sem as duas, a instalação antiga ainda acha `%LOCALAPPDATA%\repols\template` no Windows e `~/.local/share/repols/template` no Linux (`dirs::data_local_dir`). Pasta ausente: o `list` não desenha a coluna, o `view` mostra `template not found` e `repols template` imprime essa frase. Na primeira execução, a instalação grava a chave `template` ao lado da config e baixa o mini-repo para essa pasta.

A versão em uso é a primeira linha de `.template-version`.

## Estados

`template::detect` compara `template_version` do `.managed-repo` com a versão em uso e, se o campo estiver vazio, olha só a presença de nove arquivos e das pastas `core/`, `docs/`, `specs/` e `scripts/`.

| Estado | Sigla | Linha no `view` |
|---|---|---|
| em dia | `T` | a versão |
| entregue | `T*` amarelo | sem `template_version`: `{versão} (not implemented)`, com o parêntese em amarelo. Com versão antiga: `{antiga} ({versão} delivered in .repols/template)` |
| atrasado | `T^` amarelo | `{repo} (update to {versão} available)` |
| sem versão | `T?` amarelo | `not versioned (looks like the template)` |
| não usa | `T!` | `not used` |

## Comando

`repols template` mostra caminho, versão, commit curto e remoto. `git ls-remote` só entra aqui. Aviso amarelo quando o remoto difere do HEAD, quando o HEAD não é o commit de `.template-version`, ou quando a árvore está suja.

Sem `--pull`, e com terminal, a diferença do remoto pergunta `Exit`, `Skip`, `Pull`. `--pull` faz `git pull --ff-only` sem perguntar. `--quiet` não pergunta; com `--pull`, traz. Sem terminal vale `--quiet`. Depois de mostrar, `template::remember_head` grava o HEAD em `template_seen_head`.

Na raiz do mini-repo, `LICENSE`, `LICENSE.md`, `_LICENSE` e `_LICENSE.md` são apagados quando o repols usa essa pasta. A cópia para `.repols/template/` não leva esses quatro nomes. Um `LICENSE.md` dentro de uma subpasta permanece. A entrega já apaga a pasta de destino antes de copiar.

`repols init <pasta> --template` registra a pasta e entrega o template. Sem versão, a entrega é a do `install`. Atrasado, a entrega é a do `update`. Em dia, ou com a versão em uso já em `.repols/template/`, não entrega. `--no-template` não entrega. Sem as duas flags, o terminal pergunta instalar ou atualizar, conforme o estado; fora do terminal, a pergunta aparece e o template não entra. `report_delivery` imprime uma linha em branco antes da frase de entrega.

`repols template install <repo>` entrega para quem não tem `template_version`. `repols template update <repo>` entrega para quem está atrasado ou já tem a versão em uso em `.repols/template/`. Sem repo e sem `--all`, dentro da pasta registrada, os dois usam esse repo. `.` e `..` resolvem como no `view`. Fora dessa pasta, `install` pede o repo e `update` pede o repo ou `--all`. O estado errado para e indica o outro comando. Os dois apagam a recusa.

`update --all` percorre só os atrasados. Recusa da versão em uso vira `SKIP` e não entra na conta. Com terminal, o menu é `Exit`, `Skip`, `Update`, `All (x)`. `x` é quantos atrasados ainda faltam perguntar, contando o atual. `All (x)` entrega o template a esses e não pergunta de novo. `--quiet` exige `--force`.

Depois que ao menos um repo recebeu o template, no fim da execução, o repols imprime o prompt uma vez. A frase começa com `Copy this prompt into the AI of each repository that received the template:`. Em seguida o prompt traz as instruções de leitura e mescla do template, preservação do conteúdo fim em `core/`, tratamento autônomo dos repositórios filhos, pergunta ao usuário se a regra local vence em conflito, commit junto com `template_version`, pergunta se o usuário quer ativar ou desativar o CCIA, validação de estrutura, e conclui informando que isso é necessário para que o repols gerencie o repositório e traga benefícios como centralização, ações em conjunto, backup, status de trabalho e as outras funções do repols. Vale para `install`, `update`, `update --all` e para `Update` ou `All` no `view`. `Exit` no meio do `--all` ainda mostra esse prompt se algum já recebeu. Sem entrega, não há prompt. Na entrega, o repols grava essa regra na seção 1 do `.managed-repo`, se ela ainda não estiver lá. A versão e a seção 2 permanecem. O prompt e a seção `1.1.0` de `template-changes.md` apontam para essa regra. O `AGENTS.md` do repositório é mesclado com `_AGENTS.md`: o texto do usuário permanece e recebe a regra do repols e as regras do template. A versão em uso do mini-repo é `1.8.0`. A entrega gera o arquivo flag `.repols/template-update-pending`, que ativa o gatilho `Gatilho — Atualização de template` no `AGENTS.md` para que a IA pause o turno e pergunte imediatamente ao usuário se deseja aplicar a atualização. Na implantação ou atualização do template, a IA pergunta qual o sistema operacional alvo (`target_os`), salvando `"windows"`, `"linux"`, `"both"` ou outro no `.managed-repo` e descartando scripts e documentações da plataforma não utilizada. O mini-repo entrega o esqueleto de `core/scripts/release.ps1` e `release.sh`. A seção `Sempre` manda gravar o CCIA ao fim de cada turno, com o prompt e a resposta literais, quando o gatilho do CCIA já não existe. A resposta no chat sai uma vez, depois dessa gravação. Quando o turno inclui commit, o CCIA atual é gravado antes do commit e entra no mesmo commit. A IA do repo diz se o repo é novo ou se já tem conteúdo fim. Se já tem, ela define o que vai para `core/` e atualiza as referências de pastas e arquivos nos objetos movidos e nos que ficam, sem tocar nem alterar repositórios filhos (pastas com `.git` próprio) a menos que o usuário peça explicitamente. Ela mostra esse plano e só aplica depois de um sim.

No `view`, a pergunta de atualização de template usa `Exit`, `Don't ask again`, `Update`, `All (1)`. A pergunta é sobre esse repo, então `All (1)` entrega só a ele. A pergunta de quem não usa o template continua `Exit`, `Don't ask again`, `Implement`.

`repols template path <dir>` grava a chave `template`. A origem da cópia é a pasta que `locate` acha antes de gravar. Pasta ausente é copiada com `.git`. Pasta com a mesma estrutura, por presença dos caminhos, só muda a referência, mesmo com `--copy`. O interior de `.git` não entra na comparação. Sem origem, a pasta corresponde quando tem `.git`, `.template-version` e `template-changes.md`.

Pasta fora da estrutura pergunta `{path} does not match the template. Do you want to: ` com `Exit` e `Replace`. `Replace` troca o conteúdo, com `.git`, e grava a chave. `Exit` não grava. `--copy` faz essa troca sem perguntar. `--reference` só grava quando a estrutura confere: pasta ausente imprime `{path} was not found.` e pasta fora da estrutura imprime `{path} does not match the template.` `--quiet`, ou sem terminal, não pergunta; se a pergunta seria necessária, imprime `template path with --quiet requires --copy`.

`repols template path --default` apaga a chave e deixa a pasta customizada no disco. Sem a chave, `locate` usa `template` ao lado do `repols.json` quando essa pasta existe; senão, a pasta antiga da instalação. Em seguida vale o mesmo `repols template`: `git ls-remote` e, se o remoto for mais novo, o menu `Exit`, `Skip`, `Pull`. `--pull` não se soma a `path`.

## Entrega e recusa

`template::deliver` recusa `.repols/template/` sem `.template-version`. Apaga e recria essa pasta com o mini-repo, sem `.git`. Cria o arquivo flag `.repols/template-update-pending`. Não escreve outro arquivo do repo.

No `view`, `Don't ask again` grava o caminho e a versão em `template_declined`. A pergunta volta quando a versão em uso sobe. `Exit` não grava. `install` e `update` apagam a recusa.

## Pacote

`core/scripts/package.ps1` e `package.sh` exigem o binário release e `core/template/` com `.git`. Árvore suja termina em `FAIL`, salvo `--force`. O zip de distribuição fica em `core/dist/` e contém o executável, `template.zip` (com `.git`) e o instalador do sistema. Pacote já existente só é trocado com `--force`.

Um executável sem `repols.json` ao lado clona o template para a pasta ao lado da config escolhida. Sem git no PATH, a autoinstalação pode instalar o git, com pergunta, e então clonar. O fluxo está em [`bootstrap_flow.md`](bootstrap_flow.md). O comando `repols template`, quando a pasta em uso não existe e a config não aponta outra, clona para essa mesma pasta, ou para a pasta antiga da instalação quando essa pasta antiga já existe. O remoto é `https://github.com/eduardoalcantara/repols-template.git`. O clone usa o git do PATH ou o executável já instalado, inclusive a edição portátil. `repols template` não pergunta se instala o git. Sem git, o aviso diz que a instalação do template nos repositórios espera uma próxima tentativa.

`install.ps1` e `install.sh` extraem `template.zip` quando ele está ao lado do script. Depois, se o git estiver disponível, comparam o commit local com `git ls-remote origin HEAD`. Se o remoto estiver à frente, fazem `git pull --ff-only`. Sem git, sem histórico, sem rede ou sem fast-forward possível, a cópia extraída fica e a instalação segue. Sem o zip, e com git, clonam `https://github.com/eduardoalcantara/repols-template.git`. Esse clone que falha encerra a instalação. Sem zip e sem git, o template é pulado. Pasta de destino que o script não criou faz a instalação parar, salvo `--force`. O caminho entra no manifesto. `--uninstall` remove só esse caminho.
