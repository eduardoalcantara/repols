# Spec 08 — Template governado pelo repols

## Objetivo

O repols mantém um mini-repo do template de repositório, montado a partir do template original. Um script de produto monta o pacote de instalação com o executável e o mini-repo zipado. O repols instalado guarda o mini-repo descompactado, com git, para perceber commits novos. Em cada repo gerenciado, o repols detecta a versão do template, mostra uma sigla no `list` e entrega o template em `.repols/template/` para a IA do repo aplicar.

## Dependências

- Relação com `spec-root.md`: visão global dos repos assistidos por IA, agora também com a governança comum a eles.
- Specs anteriores: `spec-02` (`.managed-repo`), `spec-03` (`update`), `spec-05` (`list`), `spec-06` (scripts de produto e instalação).
- Ideia de origem: `ideas/melhorar-repo.md`.
- Template original: `G:\Meu Drive\02_projects\template`. Continua sendo a fonte. Um script de montagem, pedido no repo do template e fora desta spec, gera o mini-repo.
- A `spec-07` (comando `view`) usa a detecção desta spec para a linha e a pergunta de template.

## Princípio de uso

Segue a regra "Modos ativo e passivo do CLI" de `rules.md`. Cada ação de template tem um modo passivo, em que o repols percebe a situação e pergunta, e um ativo, em que um comando ou flag faz a ação sem pergunta.

Todas as propostas desta spec foram confirmadas em 2026-12-13.

## Escopo

### Mini-repo do template

- Fica em `core/template/`, com git e remoto próprios. O remoto no GitHub é criado pelo usuário.
- O repo do repols ignora `core/template/` no `.gitignore`, no mesmo modelo dos gits de `core/` no `infra-local`. O remoto do mini-repo fica registrado em `core/readme.md`.
- O conteúdo vem do script de montagem do template original. Esse script copia os arquivos com um `_` no início do nome e mantém o `.git` do mini-repo. Ninguém edita `core/template/` à mão: a mudança nasce no template original e o script monta de novo.
- O repols não acrescenta nem retira `_`. Ele copia o mini-repo como está.
- Dois arquivos de controle na raiz do mini-repo, sem `_`, porque não são conteúdo do template:
  - `.template-version`: uma linha com a versão (`1.0.0` na primeira entrega).
  - `template-changes.md`: um arquivo só, com uma seção por versão, a mais nova no topo. Cada seção traz versão, data, o que mudou, por quê, arquivos afetados e o que a IA do repo alvo deve fazer.
- Quem altera o template sobe `.template-version` e acrescenta a seção em `template-changes.md` no mesmo commit do mini-repo.

### Prefixo `_`

- Todo arquivo de conteúdo do mini-repo tem um `_` no início do nome. Pastas mantêm o nome. Exemplos: `_AGENTS.md`, `_.gitignore`, `.gemini/_settings.json`, `specs/to-do/_readme.md`.
- O prefixo impede que um agente tome os arquivos de `.repols/template/` como regra do repo. A pesquisa em `ideas/pesquisa-arquivos-de-agente.md` registra que o Cursor lê `AGENTS.md` também em subpastas.
- Regra para a IA do repo alvo: ao levar um arquivo para o lugar dele no repo, retirar exatamente um `_` do início do nome.

### Pacote de instalação

- Script de produto `core/scripts/package.ps1` e `core/scripts/package.sh`, com o mesmo contrato, seguindo `rules-scripts.md`: cabeçalho pelo `table-cli`, `--help`, `--quiet`, `--force`, `--ssh`, `--log`, mensagens `OK`, `FAIL`, `SKIP`, `WARN`.
- Passos:
  1. Usa o binário release (ou chama o build de produto que já existe).
  2. Confere o mini-repo. Árvore suja termina em `FAIL`, salvo com `--force`, porque o pacote levaria um commit que não corresponde ao conteúdo.
  3. Gera `template.zip` com o mini-repo inteiro, **incluindo o `.git`**, para a cópia instalada continuar sendo um repo git.
  4. Monta `core/dist/repols-<versão-do-cli>-<sistema>-x64.zip` com o executável, `template.zip` e o script de instalação do sistema.
- Pacote com o mesmo nome já existente só é trocado com `--force`.
- O `.ps1` monta o pacote Windows. O `.sh` monta o pacote Linux.

### Instalação

- `install.ps1` e `install.sh` extraem `template.zip` quando ele está ao lado do script:
  - Windows: `%LOCALAPPDATA%\repols\template\`.
  - Linux: `~/.local/share/repols/template/`.
- A pasta extraída é um repo git com o remoto do mini-repo. O repols compara commits nela.
- Rodando a partir do código-fonte, sem pacote, a instalação continua funcionando como hoje. Se `core/template/` existir, a instalação clona essa pasta para o destino acima.
- Se a pasta de destino já existir e não tiver sido criada pelo script, a instalação para, salvo com `--force`.
- O manifest registra a pasta do template. `--uninstall` remove só o que o script criou.

### Onde o repols encontra o template

- Pasta da instalação, acima.
- O `repols.json` pode guardar outro caminho (chave `template`), para quem desenvolve usar `core/template/` direto. O comando que grava e apaga essa chave é a spec 09.
- Sem template encontrado, a sigla do `list` não aparece, o `view` mostra `template not found`, e ninguém pergunta.

### Comando `repols template`

#### Estado do template (`repols template`)

- Mostra o caminho, a versão, o commit e o remoto do template em uso.
- Consulta o remoto com `git ls-remote` e compara com o HEAD local: `up to date` ou aviso amarelo de que há template novo no remoto. Só os comandos `template` usam rede. O `list` continua sem rede por padrão.
- Compara o HEAD com o último commit registrado no `repols.json`. Commit novo com `.template-version` igual vira aviso amarelo: o template mudou e a versão não subiu. Depois de mostrar, registra o HEAD visto.
- Árvore suja na pasta do template vira aviso amarelo.
- Não usa a API do GitHub. As credenciais são as que o git já tem.

#### Trazer o template novo

| Modo | Uso | Efeito |
|---|---|---|
| passivo | `repols template` | Se o remoto tem template novo, pergunta em amarelo `The template has a new version on the remote. Do you want to: `. Menu `Exit`, `Skip`, `Pull`. |
| ativo | `repols template --pull` | Traz sem perguntar. |
| sem pergunta | `repols template --quiet` | Só informa. Com `--pull`, traz. |

- Trazer é `git pull --ff-only` na pasta do template. Se não for fast-forward, para e diz por quê, sem mexer em nada.
- Sem terminal, vale o mesmo que `--quiet`.

#### Entregar o template a um repo

| Modo | Uso | Quando |
|---|---|---|
| passivo | pergunta no fim do `view` (`spec-07`) | estados atrasado, sem versão e não usa, se o repo não recusou antes |
| ativo | `repols template install <repo>` | repo sem `template_version` (sem versão ou não usa) |
| ativo | `repols template update <repo>` | repo com `template_version` menor que a versão em uso |

- `<repo>` aceita nome ou caminho, com a mesma resolução do `view`.
- `install` num repo que já tem `template_version` para e indica `update`. `update` num repo sem o campo para e indica `install`.
- Os dois fazem a entrega descrita abaixo e apagam a recusa registrada para aquele repo.
- `repols template update --all` passa pelos repos registrados em estado atrasado, um por vez, e pergunta em cada um com o menu `Exit`, `Skip`, `Update`. Repo com recusa gravada para a versão em uso fica de fora e aparece como `SKIP`; para entregar a ele, usa-se `update <repo>`. `--quiet` exige `--force`, e com os dois entrega sem perguntar.
- `<repo>` e `--all` não vão juntos.

#### Recusa registrada

- Na pergunta do `view`, `Don't ask again` grava a recusa no `repols.json`: o caminho do repo e a versão do template em uso naquele momento. `Exit` só sai e a pergunta volta no próximo `view`.
- Com a recusa gravada, o `view` não pergunta mais sobre template naquele repo enquanto a versão do template em uso for a mesma da recusa. Quando o template em uso ganhar uma versão maior, a pergunta volta, porque a novidade pode valer a pena. Um novo `Don't ask again` grava a versão nova.
- A linha `template` do `view` e a sigla do `list` continuam mostrando o estado, com ou sem recusa.
- `install` e `update` apagam a recusa do repo.
- O repols só escreve a recusa no próprio config. Não escreve nada no repo.

### Campo no `.managed-repo`

- O modelo do `.managed-repo` é `0.3.0`.
- A seção 2 ganha `template_version`. Quem escreve é a IA do repo, depois de aplicar o template. O repols só lê.
- O repols lê esse campo para a sigla do `list`, a linha do `view` e a pergunta de template. A IA do repo usa o mesmo campo para saber de qual versão partir em `template-changes.md`.

### Detecção em cada repo

| Estado | Condição |
|---|---|
| em dia | `template_version` igual à versão do template em uso |
| entregue | `.repols/template/.template-version` igual à versão em uso e maior que `template_version`: a IA ainda não aplicou |
| atrasado | `template_version` menor que a versão em uso, e nenhuma entrega da versão em uso |
| sem versão | campo vazio, e o repo tem todos os arquivos e todas as pastas da lista de comparação |
| não usa | campo vazio, e falta algum arquivo ou pasta da lista |

Lista de comparação:

- Arquivos: `scripts/validation/validate-structure.ps1`, `scripts/validation/validate-structure.sh`, `flow.md`, `rules.md`, `rules-scripts.md`, `spec-root.md`, `spec-template.md`, `status.md` e `timeline.md`.
- Pastas: `core/`, `docs/`, `specs/` e `scripts/`. É o mínimo; outras pastas do template não entram na detecção.

A detecção olha a presença, não o conteúdo: a saída do modo template já edita esses arquivos.

`tools-windows.md` e `tools-linux.md` ficam fora da comparação. Cada repo descreve neles as ferramentas e specs que usa, e a IA atualiza esse conteúdo. Na aplicação do template, a IA não troca o conteúdo deles pelo do template.

### Sigla no `list`

Uma sigla de template depois da coluna de git, antes das barras:

| Sigla | Estado | Cor |
|---|---|---|
| `T` | em dia | sem cor |
| `T^` | atrasado ou entregue | amarelo `93` |
| `T?` | sem versão | amarelo `93` |
| `T!` | não usa | sem cor |

- O custo é baixo: a versão do template em uso é lida uma vez, e cada repo acrescenta a leitura de um campo que o `list` já carrega e, no caso de campo vazio, a verificação de nove arquivos e quatro pastas.
- Sem cor, `T^` e `T?` se distinguem de `T` pelo texto.
- Linha `NOT FOUND` não tem sigla.
- A legenda do fim do `list` ganha as quatro siglas.
- Sem template encontrado, a coluna não aparece.
- O `list` não pergunta sobre template. A pergunta fica no `view`.

### Entrega no repo alvo

- O repols apaga e recria só `<repo>/.repols/template/`, com o mini-repo completo, sem `.git`.
- Na raiz do mini-repo, `LICENSE`, `LICENSE.md`, `_LICENSE` e `_LICENSE.md` são apagados quando o repols usa essa pasta, e não entram na cópia. A licença de cada repo derivado fica com ele.
- Se `.repols/template/` existir sem `.template-version`, o repols recusa e diz por quê: a pasta não foi criada por ele.
- O repols não escreve em nenhum outro arquivo do repo alvo.
- `.repols/template/` é versionada no repo alvo. Depois de uma nova entrega, o diff do git nessa pasta mostra o que o template mudou. Na primeira entrega não há diff, e a IA compara o template inteiro com o repo.
- Um repo por vez. Sem um comando ativo, sempre com pergunta.

### Regra para a IA do repo (seção 1 do `.managed-repo`, em inglês)

- Ler as seções de `.repols/template/template-changes.md` acima de `template_version`.
- Comparar com a estrutura atual do repo, mostrar ao usuário o que pretende mudar e aplicar só depois do sim.
- Arquivo que o repo não tem pode ser trazido inteiro. Arquivo que o repo tem é fundido, não sobrescrito.
- Ao trazer um arquivo, retirar um `_` do início do nome.
- `tools-windows.md` e `tools-linux.md` continuam descrevendo as ferramentas e specs deste repo.
- Em conflito, vale a norma local do repo, e a IA pergunta.
- Ao terminar, gravar `template_version` e fazer commit junto com `.repols/template/`.
- Não executar scripts que vieram no template sem pedido do usuário, exceto `scripts/validation/validate-structure.ps1` e `validate-structure.sh`: rodar esses dois depois de implementar o template e depois de cada atualização de template.

## Fora de escopo

- O script de montagem do mini-repo, que fica no repo do template original.
- O repols editar arquivos de governança do repo alvo. Aplicar o template é trabalho da IA do repo.
- Comando para promover uma melhoria de um repo para o template.
- API do GitHub.
- Executar qualquer arquivo do template.

## Critérios de aceite

- [x] `core/template/` ignorado pelo repo do repols e com o remoto registrado em `core/readme.md`.
- [ ] `package.ps1` e `package.sh` geram o pacote com executável, `template.zip` (com `.git`) e instalador, seguindo `rules-scripts.md`. O `package.ps1` já gerou o pacote Windows com um mini-repo de ensaio. O `package.sh` ainda não rodou.
- [x] Árvore suja no mini-repo impede o pacote sem `--force`.
- [ ] A instalação a partir do pacote deixa o template descompactado, como repo git. `--uninstall` remove só o que criou. Os scripts existem. A instalação real a partir do pacote ainda não rodou nesta máquina.
- [x] `repols template` mostra versão, commit e remoto, e avisa template novo no remoto, versão que não subiu e árvore suja.
- [x] `repols template` pergunta se traz o template novo; `--pull` traz sem perguntar; `--quiet` só informa.
- [x] `repols template install <repo>` e `repols template update <repo>` entregam o template, recusam o estado errado e apagam a recusa registrada.
- [x] `Don't ask again` no `view` grava a recusa e a versão no `repols.json`; o `view` deixa de perguntar, continua mostrando o estado e volta a perguntar quando o template em uso sobe de versão.
- [x] `repols template update --all` pergunta repo a repo, pula os recusados e, com `--quiet`, exige `--force`.
- [x] Os cinco estados de detecção são cobertos por teste.
- [x] O `list` mostra a sigla de template com amarelo em `T^` e `T?`, e a legenda inclui as siglas.
- [x] A entrega recria só `.repols/template/`, sem `.git`, e recusa uma pasta que não é do repols.
- [x] A regra da seção 1 do `.managed-repo` descreve o que a IA faz com `.repols/template/`.
- [x] `docs/template_flow.md`, `docs/list_flow.md`, `docs/usuario.md`, `docs/tecnica.md`, `docs/ia.md`, `setup.md`, `status.md` e `timeline.md` atualizados.

## Fechamento

O código do template, a detecção, a entrega, o `list` e o `view` estão feitos. O mini-repo real está em `core/template`, com remoto. O CCIA de 2026-12-13 registra o ensaio no `mayte`: a ficha mostrou `1.0.0 delivered in .repols/template`, e a IA desse repo aplicou o template. O `auditoria` aparece no CCIA noutro assunto: a regra do CCIA e o `repols browse`. Ficam pendentes só `package.sh` e a instalação real a partir do pacote.

## Riscos

- Um agente ainda ler regra dentro de `.repols/template/` apesar do prefixo. Validar com os agentes usados antes de entregar a muitos repos.
- Alguém editar `core/template/` à mão, e a próxima montagem apagar a mudança.
