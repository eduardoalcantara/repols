# Spec — Montagem do mini-repo

Este arquivo não é spec do repols. Copiar para `specs/to-do/` do repositório template (`G:\Meu Drive\02_projects\template`). A IA desse repo implementa. O repols não implementa este arquivo.

O contrato abaixo é o que a spec 08 do repols já fixou. O molde é o `spec-template.md` do template.

## Objetivo

Um script do repositório template monta o mini-repo que o repols distribui. A mudança nasce na árvore do template. O script copia essa árvore para o mini-repo, com um `_` no início de cada arquivo, e preserva o git do mini-repo.

## Dependências

- Relação com `spec-root.md`: o template continua sendo a fonte da governança. O mini-repo é uma cópia montada, com git próprio.
- Specs anteriores: nenhuma neste repo. No repols, a spec 08 descreve o que o mini-repo precisa ser.
- Pré-requisitos: `rules-scripts.md` deste repo. Git disponível no `PATH`.

## Escopo

- Dois scripts de repositório, com o mesmo efeito: `scripts/automation/assemble-mini-repo.ps1` e `scripts/automation/assemble-mini-repo.sh`.
- A raiz é a pasta que contém `spec-root.md` e `rules.md`. Sem essa raiz, o script termina em `FAIL`.
- `--dest <pasta>` é obrigatório. É o único lugar em que o script escreve. Sem `--dest`, termina em `FAIL` e não cria pasta.
- A árvore de origem é a raiz do template, exceto `.git` e o arquivo `LICENSE` da raiz. O `LICENSE` fica no template. Cada repo derivado escolhe a própria licença.
- Cada arquivo copiado ganha um `_` no início do nome. As pastas mantêm o nome. Exemplos: `AGENTS.md` vira `_AGENTS.md`, `.gitignore` vira `_.gitignore`, `.gemini/settings.json` vira `.gemini/_settings.json`, `specs/to-do/readme.md` vira `specs/to-do/_readme.md`.
- O script não tira `_` de um nome que já começa com `_`. Acrescenta um.
- O `.git` do template não é copiado.
- Se `--dest` ainda não existe, o script cria a pasta e roda `git init` nela.
- Se `--dest` já tem `.git`, esse `.git` permanece. O script troca o restante do conteúdo montado.
- Se `--dest` existe e não tem `.git`, o script para, salvo com `--force`.
- Dois arquivos na raiz do destino ficam sem `_`, porque não são conteúdo do template:
  - `.template-version`: uma linha com a versão. Se o arquivo não existe, o script cria com `1.0.0`. Se existe, o script não altera.
  - `template-changes.md`: um arquivo só, seção mais nova no topo. Cada seção tem versão, data, o que mudou, por quê, arquivos afetados e o que a IA do repo alvo deve fazer. Se o arquivo não existe, o script cria a seção `1.0.0`. Se existe, o script não altera.
- Arquivo montado que não tem mais par na origem é apagado do destino. `.git`, `.template-version` e `template-changes.md` não entram nessa limpeza.
- O script não faz commit e não cria remoto.
- Contrato de `rules-scripts.md`: `--help`, `--quiet`, `--force`, `--ssh`, `--log`, mensagens `OK`, `FAIL`, `SKIP` e `WARN`. `--ssh` exige `--log`. `--quiet` não pergunta. Não há menu neste script: o destino vem em `--dest`.
- Identificação inicial conforme o `rules-scripts.md` deste repo. O `table-cli` não é obrigatório: o projeto pergunta uma vez, no início, e oferece `https://github.com/eduardoalcantara/table-cli.git`. Sem o sim, o cabeçalho fica em texto puro.

## Fora de escopo

- Empacotar o repols, instalar em `%LOCALAPPDATA%` e publicar o remoto do mini-repo.
- Alterar `.template-version` ou `template-changes.md` quando eles já existem.
- Editar `core/template/` do repols à mão. Quem for usar o mini-repo no repols passa `--dest` para essa pasta.
- Executar `validate-structure.ps1` ou `validate-structure.sh`.

## Requisitos

1. Os dois scripts, a partir da mesma árvore, produzem os mesmos caminhos relativos no destino.
2. Um arquivo da origem nunca aparece no destino com o nome original.
3. Uma pasta da origem aparece no destino com o mesmo nome.
4. O `.git` do destino sobrevive a uma segunda execução.
5. `.template-version` e `template-changes.md` sobrevivem a uma segunda execução, com o mesmo conteúdo.
6. Sem `--dest`, o script não escreve em lugar nenhum.

## Resultado esperado

O destino é um repositório git. O conteúdo é a árvore do template com `_` no nome de cada arquivo, mais os dois arquivos de controle sem `_`. O repols copia essa pasta como está.

## Critérios de aceite

- [ ] `assemble-mini-repo.ps1` e `assemble-mini-repo.sh` existem em `scripts/automation/` e aceitam `--help`, `--dest`, `--quiet`, `--force`, `--ssh` e `--log`.
- [ ] A primeira execução com `--dest` numa pasta nova cria a pasta, o `.git`, `.template-version` com `1.0.0` e `template-changes.md` com a seção `1.0.0`.
- [ ] `AGENTS.md`, `.gitignore`, `.gemini/settings.json` e `specs/to-do/readme.md` saem com exatamente um `_` acrescentado ao nome do arquivo, se esses caminhos existirem na origem.
- [ ] Uma segunda execução não apaga o `.git` nem reescreve `.template-version` e `template-changes.md`.
- [ ] Destino existente sem `.git` termina em `FAIL` sem `--force`.
- [ ] Sem `--dest`, termina em `FAIL` e não cria pasta.
- [ ] `status.md` e `timeline.md` deste repo registram o script.

## Impacto

- Usuários / operadores: um comando monta o mini-repo a partir do template.
- Arquitetura: o template permanece a fonte. O mini-repo tem git próprio e não é commit deste repo.
- Documentação: `status.md`, `timeline.md` e, se o repo tiver `tools-windows.md` e `tools-linux.md`, o comando de uso neles.

## Arquivos afetados

- `scripts/automation/assemble-mini-repo.ps1`
- `scripts/automation/assemble-mini-repo.sh`
- `status.md`
- `timeline.md`

## Validações

- [ ] Rodar os dois scripts contra uma pasta temporária e comparar os caminhos relativos.
- [ ] Rodar de novo e conferir que `.git` e os dois arquivos de controle permanecem.

## Riscos

- `--dest` apontado para a pasta errada troca o conteúdo dela. O script exige `--dest` explícito e recusa pasta sem `.git` sem `--force`.
- Um arquivo da origem que já começa com `_` ganha outro `_`. A IA do repo alvo tira exatamente um.

## Próxima spec

- A definir. No repols, fechar a spec 08 ainda depende do mini-repo montado, do remoto e do pacote.
