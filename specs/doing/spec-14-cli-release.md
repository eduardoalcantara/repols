# Spec 14 — Release local pelo script do repositório

## Objetivo

`repols release <repo>` dispara o release local de um repositório gerenciado que já aderiu ao template. O `repols` não escolhe arquivo. Ele garante a pasta comum, passa essa pasta ao script do repo como `--local-dest` e considera sucesso o código de saída `0`.

## Dependências

- Relação com `spec-root.md`: o `repols` passa a automatizar o release local de um repo gerenciado, no contrato do template.
- Specs anteriores: `spec-07` (`view` e resolução do alvo), `spec-01` (config), `spec-02` (`.managed-repo`), `spec-08` (template).
- Norma de comando: `rules.md`, modos passivo e ativo.
- Norma de script: `rules-scripts.md`. Script de produto vive em `core/scripts/`.
- Pré-requisitos técnicos: a pasta comum é local. O PATH alterado é o do usuário. No Windows o script é `core/scripts/release.ps1`. No Linux é `core/scripts/release.sh`.

## Decisões confirmadas (2026-12-24)

- Comando: `repols release <repo>`.
- Só repo gerenciado que aderiu ao template: `template_version` preenchido no `.managed-repo`.
- O trabalho de release é do repo. Os scripts obrigatórios são `core/scripts/release.ps1` e `core/scripts/release.sh`.
- O script pode compilar, gerar container, gravar branch, copiar arquivo, ou o que o produto pedir. Sucesso é código de saída `0`, mesmo quando nada vai para a pasta de executáveis.
- Cada repo decide se usa `--local-dest`.
- A pasta comum é uma só. `repols release --path <pasta>` grava no `repols.json`. A flag de configuração é `--path`, como em `archive` e `backup`.
- Cada `repols release <repo>` passa o `--path` gravado ao script como `--local-dest`.
- A regra entra na seção 1 do `.managed-repo`. A versão do arquivo e a do CLI sobem a partir de `0.4.0`. A versão do template sobe a partir de `1.2.0`, porque o mini-repo ganha os dois scripts.
- A implementação espera a spec. Esta escrita não implementa.
- `repols release` sem repositório e sem `--path`: dentro da pasta de um repo registrado, vale como `repols release <esse repo>`. Fora dessa pasta, mostra um `list` só com os repos que já tiveram o script de `repols release <repo>` executado. Se nenhum repo ainda teve esse script, configura o caminho. Se o caminho já estiver gravado, mostra a ajuda de `repols release`.

## Escopo

### Comando

- `repols release <repo>` resolve o alvo como o `view`, confere o registro, o template e os scripts, inicializa a pasta comum se ainda não houver, confere disco e PATH, e executa o script da plataforma.
- `repols release --path <pasta>` grava ou troca a pasta comum, cria a pasta se faltar, tenta colocá-la no PATH do usuário e não executa script.
- Sem pasta gravada, `repols release <repo>` chama a mesma função interna de `repols release --path` e só então executa o script.
- O alvo resolve como no `view`: nome, caminho ou pedaço final. Mais de um resultado lista os caminhos e para.
- Repo fora do registro para com a mesma frase do `view`.
- Repo gerenciado sem `template_version` para. O comando não roda em repo que não aderiu ao template.
- Sem `core/scripts/release.ps1` no Windows, ou sem `core/scripts/release.sh` no Linux, o comando para.
- O acréscimo de 2026-12-29 troca a exigência de `template_version` pela presença do script. Até esse acréscimo entrar no código, vale a recusa por `template_version` vazio.
- `repols release` sem repositório e sem `--path`, dentro da pasta de um repo registrado ou de uma subpasta dessa raiz, usa esse repo.
- `repols release` sem repositório e sem `--path`, fora dessa pasta: se algum repo já teve o script executado, mostra o `list` só com esses repos. Se nenhum teve, chama a mesma função de `--path`. Se nenhum teve e o caminho já está gravado, mostra a ajuda de `repols release`.
- O repo entra na lista depois que `repols release <repo>` executa o script, com código `0` ou outro.

### Configuração da pasta

- A pasta comum fica no `repols.json`. Neste host o usuário pode escolher `R:\cli\`. O comando não grava esse caminho fixo.
- Sem pasta gravada, no terminal e sem `--quiet`, a função interna pergunta o caminho, cria a pasta se faltar, grava e tenta acrescentar a pasta no fim do PATH do usuário.
- `--quiet` sem pasta gravada para e pede `--path`. Sem terminal, vale o mesmo.
- No Windows, o PATH alterado é o do usuário, como na instalação do próprio `repols`.
- No Linux, a pasta entra no `~/.profile`, no mesmo feitio da instalação do próprio `repols`.
- Um terminal já aberto não vê a alteração do PATH.

### Conferência a cada `repols release <repo>`

Com a pasta já gravada:

- Pasta no disco e no PATH: segue sem aviso de correção.
- Pasta no disco e fora do PATH: avisa o que vai tentar e acrescenta a pasta no fim do PATH do usuário.
- Pasta no PATH e ausente no disco: avisa o que vai tentar e cria a pasta da config.
- Pasta gravada, ausente no disco e fora do PATH: avisa, cria a pasta e tenta acrescentá-la no fim do PATH.
- Falha por falta de elevação: o release continua. No fim, a tela diz que `{path}` não está no PATH do sistema, que isso pede elevação, ou que o usuário pode colocar o caminho no PATH à mão.

### Script do repositório

- No Windows o `repols` executa `core/scripts/release.ps1`. No Linux executa `core/scripts/release.sh`.
- A chamada leva `--local-dest <pasta>`, com a pasta gravada pelo `--path`.
- `--quiet` do `repols` segue para o script.
- O diretório de trabalho é a raiz do repositório alvo.
- Código `0` é sucesso. Qualquer outro código é falha. A tela mostra o código.
- O script decide se copia para `--local-dest`. Produto sem executável pode ignorar a pasta e sair `0`.
- O template entrega um esqueleto dos dois scripts. O esqueleto termina em falha até o repo preencher as regras. Os dois arquivos entram na árvore mínima do template.
- A seção 1 do `.managed-repo` ensina que o `repols release` chama esse script com `--local-dest` para o release local do usuário.

### Modos

- Passivo: sem pasta gravada, pergunta o caminho. Nas correções de disco e PATH, avisa o que vai tentar e faz.
- Ativo: `--path` grava a pasta sem executar script.
- `--quiet` nunca pergunta. Sem pasta gravada, para e pede `--path`. Com pasta gravada, confere, executa o script e informa.
- Sem terminal, vale o mesmo que `--quiet`.
- `repols release` sem alvo, fora de um repo, sem nenhum script ainda executado e sem pasta gravada: no terminal pergunta o caminho. `--quiet` para e pede `--path`.

## Textos propostos

Inglês:

- Pasta: `Release path: `
- Pasta gravada: `Release path saved.`
- Sem pasta no quiet: `No release path. Use --path.`
- Sem template: `{repo} has not implemented the repols template.`
- Sem script: `{caminho} was not found.`
- Pasta fora do PATH: `{path} is not on the user PATH. Adding it.`
- Pasta ausente no disco: `{path} was not found. Creating it.`
- PATH acrescentado: `{path} was added to the user PATH. Open a new terminal to use it.`
- PATH já tinha: `{path} is already on the user PATH.`
- PATH recusado: `{path} is not on the system PATH. Adding it requires elevation, or you can add the path to PATH yourself.`
- Script ok: `Release of {repo} finished.`
- Script falhou: `Release of {repo} failed with exit code {n}.`

`pt-br`:

- Pasta: `Caminho do release: `
- Pasta gravada: `Caminho do release gravado.`
- Sem pasta no quiet: `Não há caminho de release. Use --path.`
- Sem template: `{repo} ainda não implementou o template do repols.`
- Sem script: `{caminho} não foi encontrado.`
- Pasta fora do PATH: `{path} não está no PATH do usuário. Acrescentando.`
- Pasta ausente no disco: `{path} não foi encontrado. Criando.`
- PATH acrescentado: `{path} entrou no PATH do usuário. Abra um terminal novo para usar.`
- PATH já tinha: `{path} já está no PATH do usuário.`
- PATH recusado: `{path} não está no PATH do sistema. Colocá-lo pede elevação, ou você pode acrescentar o caminho no PATH à mão.`
- Script ok: `Release de {repo} concluído.`
- Script falhou: `Release de {repo} falhou com código {n}.`

## Fora de escopo

- O `repols` escolher, copiar ou substituir o arquivo de release.
- A busca em `release/`, `build/`, `dist/` ou `target/release/`.
- `--from` e `--add-file`.
- Alterar o PATH da máquina.
- Publicar no GitHub ou em outro remoto, salvo o que o script do repo fizer por conta própria.
- Implementar nesta escrita da spec.
- Desfazer o que o script gravou.

## Acréscimo — o script basta (2026-12-29)

- `repols release <repo>` roda quando o repo é gerenciado e o script da plataforma existe em `core/scripts/`.
- `template_version` preenchido deixa de ser exigência. Repo gerenciado sem `template_version`, com o script presente, executa o script.
- Sem o script da plataforma, o comando continua parando.
- Repo fora do registro continua parando com a frase do `view`.
- A frase `{repo} ainda não implementou o template do repols.` deixa de sair só porque `template_version` está vazio.

## Acréscimo — prompt para a IA na ausência ou esqueleto do script (2026-12-31)

- Quando `repols release <repo>|.` não encontra `core/scripts/release.ps1` (no Windows) ou `core/scripts/release.sh` (no Linux), ou quando o script executado falha e ainda é o esqueleto original não preenchido do template:
  - O terminal emite a mensagem de falha e, em seguida, imprime o prompt para que o usuário copie e cole na IA do repositório alvo.
  - Cabeçalho: `Copie este prompt para a IA de {repo}:` (ou `Copy this prompt into the AI of {repo}:`).
  - Corpo:
    `- Crie core/scripts/release.ps1 (no Windows) ou core/scripts/release.sh (no Linux). O script deve receber o parâmetro --local-dest com o caminho de destino do release. Pergunte ao usuário o que deve ser compilado e quais arquivos devem ser movidos para a pasta de destino. O script deve terminar com código 0 em caso de sucesso. Mostre o que vai mudar e aplique só depois de um sim.`
  - Em inglês:
    `- Create core/scripts/release.ps1 (on Windows) or core/scripts/release.sh (on Linux). The script must accept the --local-dest parameter with the release destination folder. Ask the user what should be compiled and which files should be moved to the destination folder. The script must exit with code 0 on success. Show what will change and apply only after a yes.`

## Requisitos

1. `repols release <repo>` resolve o alvo como o `view` e recusa repo não gerenciado. O acréscimo de 2026-12-29 deixa de recusar repo sem `template_version` quando o script da plataforma existe. Até esse acréscimo entrar no código, a recusa por `template_version` vazio permanece.
2. Sem os scripts da plataforma em `core/scripts/`, o comando para.
3. `repols release --path <pasta>` grava a pasta comum no `repols.json` e não executa script.
4. Sem pasta gravada, `repols release <repo>` inicializa pela mesma função de `--path` e depois executa o script.
5. Cada execução confere disco e PATH da pasta gravada, avisa a correção e segue o release mesmo se o PATH pedir elevação.
6. O script recebe `--local-dest` com a pasta gravada. Código `0` é sucesso.
7. `--quiet` não pergunta. Sem pasta, pede `--path`.
8. A seção 1 do `.managed-repo` ganha a regra do release. A versão do arquivo, a do CLI e a do template sobem. O template entrega o esqueleto dos dois scripts.
9. `repols release` sem alvo, dentro da pasta de um repo registrado, usa esse repo. Fora dela, lista os repos que já tiveram o script executado; se nenhum teve, configura o caminho; se o caminho já está gravado, mostra a ajuda de `repols release`.

## Resultado esperado

`repols release --path R:\cli\` grava a pasta e a coloca no PATH do usuário. `repols release table-cli` confere essa pasta, chama `core/scripts/release.ps1 --local-dest R:\cli\` e termina com o código do script. Um repo sem template, ou sem o script, para com a frase correspondente.

## Critérios de aceite

- [ ] O alvo resolve como o `view`. Repo não gerenciado é recusado. Com o acréscimo de 2026-12-29, repo gerenciado com o script da plataforma segue mesmo sem `template_version`.
- [ ] Sem o script da plataforma, o comando para.
- [ ] `--path` grava a pasta comum e não executa script.
- [ ] Sem pasta gravada, o terminal inicializa e depois executa o script. `--quiet` pede `--path`.
- [ ] Pasta no disco e fora do PATH é acrescentada no fim do PATH do usuário, com aviso.
- [ ] Pasta no PATH e ausente no disco é criada, com aviso.
- [ ] Falha de elevação não impede o script. O fim avisa que `{path}` não está no PATH.
- [ ] O script recebe `--local-dest`. Código `0` é sucesso, mesmo sem cópia para essa pasta.
- [ ] `.managed-repo`, CLI e template sobem de versão. O mini-repo traz o esqueleto dos dois scripts.
- [ ] `--quiet` não pergunta.
- [ ] `repols release` sem alvo, dentro da pasta registrada, executa o script desse repo. Fora dela, lista os repos que já tiveram o script; sem nenhum, configura o caminho; com caminho já gravado, mostra a ajuda.
- [ ] Testes do crate passam em pasta temporária.
- [ ] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: um comando para o release local de cada repo que aderiu ao template.
- Arquitetura: comando novo, campo novo no `repols.json`, regra nova no `.managed-repo`, scripts novos no template, reuso da alteração de PATH do usuário.
- Documentação: fluxo novo e a linha do comando em `usuario.md`.

## Arquivos afetados

- `specs/doing/spec-14-cli-release.md`
- `specs/doing/readme.md`
- `status.md`
- `timeline.md`
- Na implementação: `core/src/cli/mod.rs`, `core/src/config/mod.rs`, `core/src/managed/mod.rs`, `core/src/text/en.rs`, `core/src/text/pt_br.rs`, `core/src/text/mod.rs`, `core/Cargo.toml`, `core/template/`, `docs/`

## Validações

- [ ] `cargo test` com pastas temporárias para `--path`, primeira inicialização, recusa sem template, recusa sem script, conferência de disco e PATH, `--local-dest`, código de saída e quiet.
- [ ] Ensaio manual de `--path`, de um release com script de prova e do PATH, com terminal novo.

## Riscos

- O script do repo pode fazer mais do que copiar arquivo. Mitigação: só repo gerenciado com template; o `repols` só dispara e lê o código de saída.
- O esqueleto do template falha até o repo preencher o release. Mitigação aceita: o comando para com o código do script.
- Recolocar a pasta no PATH pode pedir elevação. Mitigação: o release continua e o fim avisa.
- O PATH do usuário só vale em terminal novo.

## Próxima spec

- Spec 15 do repositório da pasta atual, em `specs/doing/spec-15-repo-da-pasta-atual.md`.
- Spec 11 de backup, em `specs/doing/spec-11-backup.md`.
- Spec 12 do volume, em `specs/doing/spec-12-volume-refs.md`.
