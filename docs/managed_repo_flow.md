# MANAGED_REPO_FLOW — o arquivo

## Relação

Quem cria: [`init_flow.md`](init_flow.md). Quem troca a seção 1: [`update_flow.md`](update_flow.md). Quem lê na lista: [`list_flow.md`](list_flow.md) e [`git_status_flow.md`](git_status_flow.md).

## Forma

TOML, duas seções, `serde`. A versão do arquivo novo é `CLI_VERSION` (`0.6.0`).

A seção 1 é `rules`, o texto `COMPAT_RULES`, em inglês. A seção 2 é `[data]`. Campo vazio é ausência, não erro.

Campos: `updated_at`, `prompt`, `llm`, `started_at`, `finished_at`, `duration`, `container`, `custom_status`, `stack`, `description`, `observacao`, `extra`, `template_version`, `implemented`, `implemented_version`, `category`.

`category` vazio ou ausente vale sem categoria. O `init` grava o campo na criação. Depois disso o repols não reescreve `category`. `container` vazio vale `specs`. `custom_status` vazio não entra no status. `stack` e `description` a IA preenche em poucas palavras. `llm` a IA preenche com o modelo que respondeu o prompt do usuário. Se a escolha foi auto, grava o modelo que de fato respondeu, não a palavra auto. O repols só lê esse campo. `observacao` quem escreve é o repols. Na entrega do template, `ensure_product_rule` acrescenta à seção 1 a regra de conteúdo fim, se ela ainda não estiver lá. A versão e a seção 2 permanecem. A regra pede à IA que diga se o repo é novo ou se já tem conteúdo fim, defina o que vai para `core/` e atualize as referências nos objetos movidos e nos que ficam. A mesma seção manda mesclar o `AGENTS.md` do repositório com `_AGENTS.md`: o texto do usuário fica, e entram a regra do repols e as regras do template. `template_version` quem escreve é a IA, depois de aplicar `.repols/template/`. `implemented` nasce `false`. A IA grava `true` ao terminar e não volta. O repols também não volta. `implemented_version` é a versão que a IA terminou. Vazio, ou menor que `version`, significa que a implementação dessa versão ainda não acabou. O repols só lê esses dois. A seção 1 diz, em inglês, como a IA trata essa pasta e manda preencher os dois campos. Os scripts que vêm no template não rodam sem pedido, exceto `validate-structure.ps1` e `validate-structure.sh`, que rodam depois de implementar o template e depois de cada atualização. A seção 1 também diz que `repols release` chama `core/scripts/release.ps1` ou `release.sh` com `--local-dest`.

## Criar

`ManagedFile::create` falha se o arquivo existe. `create_with` pode gravar `updated_at` inicial. O resto nasce vazio, com `container = "specs"`.

## Atualizar

`replace_rules` relê o arquivo, troca `version` e `rules`, e faz:

`observacao = update_note(observacao, versão antiga, versão nova, data local yyyy-mm-dd)`

A frase é `o modelo foi atualizado de {antiga} para {nova} em {data}`. Texto anterior permanece, em outra linha. A mesma frase não se repete. Os outros campos da seção 2 não são apagados. `implemented` e `implemented_version` permanecem. `stack` e `description` vazios continuam vazios para a IA preencher.

`apply_version` é o caminho da atualização aceita. Sem `implemented_version`, o arquivo é trocado por um criado na versão do CLI: sem `observacao` e com a seção 2 nova. Com `implemented_version`, vale `replace_rules`.

A regra manda a IA ler `observacao`, não editá-la, e preencher os campos vazios.

`set_updated_at` só grava se `updated_at` está vazio.
