# Prompt — IA do template monta o mini-repo

Cola para um chat aberto em `G:\Meu Drive\02_projects\template`. A spec está em `prompts/spec-montagem-minirepo-para-o-template.md` neste repo do repols. Copie essa spec para `specs/to-do/` do template, ou leia-a no caminho do repols citado abaixo.

---

Você está no repositório template, em `G:\Meu Drive\02_projects\template`. Ele continua sendo a fonte da governança dos repositórios assistidos por IA. Não é o repols, e não passa a ser dono do repols.

## O que é o repols

O repols fica em `D:\proj\infra-local\core\tool\repols`. É um programa de linha de comando, em Rust, que dá uma visão global dos repositórios git locais assistidos por IA. O remoto é `https://github.com/eduardoalcantara/repols.git`. A versão do programa hoje é `0.4.0`. Essa versão não é a versão do template.

O repols registra repositórios, lista o estado deles e mostra a ficha de um repo (`repols view`, também `show` e `repo`). A governança de cada repo continua no próprio repo.

## Relação entre os dois

A mudança de governança nasce neste template. Um script deste repo monta um mini-repo: a mesma árvore, com um `_` no início do nome de cada arquivo, pastas com o mesmo nome, e um git próprio do mini-repo. O `.git` deste template não vai para o mini-repo.

O repols não acrescenta nem retira `_`. Ele copia o mini-repo como está.

- A cópia que o repols guarda para si (`core/template/` no fonte, ou a pasta da instalação) inclui o `.git`, para o repols perceber commit novo.
- A cópia que o repols entrega num repo gerenciado fica em `<repo>/.repols/template/` e vai sem `.git`.
- A IA desse repo gerenciado tira exatamente um `_` do início do nome ao levar um arquivo para o lugar dele. Em conflito, vale a norma local daquele repo. O repols não reescreve `rules.md`, `AGENTS.md` nem os outros arquivos de governança do repo alvo.
- Dois arquivos do mini-repo não levam `_`: `.template-version` (uma linha com a versão) e `template-changes.md` (uma seção por versão, a mais nova no topo). Eles não são conteúdo do template. Quem muda o template sobe a versão e a seção no mesmo commit do mini-repo. O script de montagem não altera esses dois arquivos quando eles já existem.

O repols só detecta se um repo parece ter nascido do template. Essa detecção olha a presença de nove arquivos (`flow.md`, `rules.md`, `rules-scripts.md`, `spec-root.md`, `spec-template.md`, `status.md`, `timeline.md`, `scripts/validation/validate-structure.ps1`, `scripts/validation/validate-structure.sh`) e de quatro pastas (`core/`, `docs/`, `specs/`, `scripts/`). A montagem copia a árvore inteira, exceto o `.git` deste template e o `LICENSE` da raiz. A detecção não é a lista do que copiar.

`tools-windows.md` e `tools-linux.md` descrevem as ferramentas do repo em que estão. A IA do repo alvo não troca o conteúdo deles pelo do template.

## Regras a gravar neste template

Grave estas três regras nos arquivos permanentes deste repo. A saída do modo template não apaga nenhuma delas. Não copie para cá a seção "Modos ativo e passivo do CLI" do `rules.md` do repols: ela é do programa repols. Um repo derivado pode ser um CLI, um aplicativo ou não ter nada a ver com programação.

- Validação da árvore. `scripts/validation/validate-structure.ps1` e `validate-structure.sh` não rodam ao abrir um chat, ao seguir uma spec ou numa tarefa intermediária. Rodam sozinhos depois de implementar o template neste repo e depois de cada atualização de template. A lista continua em `scripts/validation/min-tree.txt`.
- Cabeçalho dos scripts. No início do projeto derivado, pergunte uma vez se os scripts usam o `table-cli`. Ofereça `https://github.com/eduardoalcantara/table-cli.git`. Sim: o `rules-scripts.md` passa a exigir a tabela com o cabeçalho `Script` e o nome do arquivo, e a linha `Função` abaixo (`--format md --style single --no-color --align left --width auto`); sem o binário, o script termina em `FAIL`. Não: o cabeçalho continua em texto puro. Não pergunte de novo.
- Modos ativo e passivo dos scripts, em `rules-scripts.md`. Toda ação de script que muda algo tem os dois. Passivo: o script percebe a situação e pergunta. Ativo: uma flag faz a ação sem pergunta. `--quiet` não pergunta, salvo junto da flag ativa. Sem terminal, vale `--quiet`. Ação em lote sem pergunta exige `--force`.

## O que fazer agora

Implemente a spec de montagem do mini-repo. O texto está em `D:\proj\infra-local\core\tool\repols\prompts\spec-montagem-minirepo-para-o-template.md`. Se já houver cópia em `specs/to-do/` deste template, essa cópia manda.

Siga as regras deste template: `AGENTS.md` se existir, `spec-root.md`, `rules.md`, `rules-scripts.md` e `spec-template.md`. O script é de repositório, em `scripts/automation/`, nas duas variantes `assemble-mini-repo.ps1` e `assemble-mini-repo.sh`.

Não edite o repositório do repols. Não crie o remoto do mini-repo. Não faça commit, salvo se este pedido for explícito. Neste trabalho, não execute `validate-structure.ps1` nem `validate-structure.sh`: a regra nova manda rodá-los só depois de implementar o template e depois de cada atualização dele.

Ao terminar, registre em `status.md` e `timeline.md` deste template, como a spec pede.
