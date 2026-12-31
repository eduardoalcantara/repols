# template-changes.md

## 1.8.1 — 2026-12-31

- **Versão:** 1.8.1
- **Data:** 2026-12-31
- **O que mudou:** inclusão de regra para que a IA sempre forneça o caminho completo (absoluto) ao sugerir comandos ou scripts para o usuário executar no terminal.
- **Por quê:** evitar erros no terminal causados por divergência entre o diretório de trabalho corrente e o local do script, ou ausência do caminho no PATH.
- **Arquivos afetados:** `AGENTS.md`, `rules.md`, `rules-scripts.md`.
- **O que a IA do repo alvo deve fazer:** mesclar as regras em `AGENTS.md`, `rules.md` e `rules-scripts.md` para sempre fornecer o caminho absoluto em comandos sugeridos ao usuário. Atualizar `template_version` para `1.8.1`.

## 1.8.0 — 2026-12-31

- **Versão:** 1.8.0
- **Data:** 2026-12-31
- **O que mudou:** inclusão do `Gatilho — Atualização de template` no `AGENTS.md` e do arquivo flag `.repols/template-update-pending`, obrigando a IA a perguntar sobre a atualização assim que o template é entregue. Inclusão da pergunta sobre o SO alvo (`target_os`: só windows, só linux, ambos, ou outro) no primeiro setup/implantação, preservando apenas os scripts (`.ps1` ou `.sh`) e guias (`tools-windows.md` ou `tools-linux.md`) pertinentes.
- **Por quê:** evitar que agentes deixem atualizações de template em espera sem perguntar ao usuário, e evitar scripts e regras desnecessárias de plataformas não utilizadas pelo repositório.
- **Arquivos afetados:** `AGENTS.md`, `.managed-repo`, `min-tree.txt`, `tools-windows.md`, `tools-linux.md`, `core/scripts/release.*`, `scripts/validation/validate-structure.*`.
- **O que a IA do repo alvo deve fazer:** 
  1. No início do turno, se `.repols/template-update-pending` existir ou se `.template-version` for mais recente que `template_version` em `.managed-repo`, pause e pergunte ao usuário se quer aplicar as mudanças do template agora.
  2. Ao aplicar, se `target_os` não estiver definido em `.managed-repo`, pergunte ao usuário qual SO será usado (só Windows, só Linux, ambos, outro), registre o campo `target_os` no `.managed-repo` e remova scripts/arquivos da plataforma não utilizada, ajustando `min-tree.txt` e `AGENTS.md`.
  3. Atualize `template_version` no `.managed-repo`, apague `.repols/template-update-pending` e comite tudo junto com `.repols/template/`. Mostre o que vai mudar e aplique só depois de um sim.

## 1.7.0 — 2026-12-25

- **Versão:** 1.7.0
- **Data:** 2026-12-25
- **O que mudou:** o mini-repo deixa de levar `scripts/automation/assemble-mini-repo.ps1` e `assemble-mini-repo.sh`. O `readme` dessa pasta e os `tools-windows.md` e `tools-linux.md` deixam de citar a montagem.
- **Por quê:** esses scripts montam o mini-repo a partir do template original. O repo derivado não monta o mini-repo.
- **Arquivos afetados:** `scripts/automation/assemble-mini-repo.ps1`, `scripts/automation/assemble-mini-repo.sh`, `scripts/automation/readme.md`, `tools-windows.md`, `tools-linux.md`.
- **O que a IA do repo alvo deve fazer:** se esses scripts ou essas citações existirem neste repositório, retire-os. Mostre o que vai mudar e aplique só depois de um sim.

## 1.6.0 — 2026-12-25

- **Versão:** 1.6.0
- **Data:** 2026-12-25
- **O que mudou:** quando o turno inclui commit, o CCIA atual é gravado antes do commit e entra no mesmo commit. O CCIA não é gravado de novo depois do commit.
- **Por quê:** gravar o CCIA depois do commit deixava o arquivo do CCIA sujo no repositório.
- **Arquivos afetados:** `AGENTS.md`, `rules.md`, `flow.md`, `prompts/readme.md`, `spec-root.md`, `setup.md`.
- **O que a IA do repo alvo deve fazer:** se o CCIA está ativo, atualizar esses arquivos com a ordem de gravar o CCIA antes do commit. Não apagar a gravação literal do CCIA. Mostrar o que vai mudar e aplicar só depois de um sim.

## 1.5.0 — 2026-12-25

- **Versão:** 1.5.0
- **Data:** 2026-12-25
- **O que mudou:** a resposta no chat sai uma vez. O CCIA é gravado antes dessa única resposta. Gravar o CCIA não é uma nova resposta: depois do append, o texto não se repete no chat.
- **Por quê:** a ordem antiga mandava gravar o CCIA e depois `Responder`. Depois da gravação, a mesma resposta voltava a sair no chat.
- **Arquivos afetados:** `AGENTS.md`, `rules.md`, `flow.md`, `prompts/readme.md`, `spec-root.md`, `setup.md`.
- **O que a IA do repo alvo deve fazer:** se o CCIA está ativo, atualizar esses arquivos com a regra da resposta única. Não apagar a gravação literal do CCIA. Mostrar o que vai mudar e aplicar só depois de um sim.

## 1.4.0 — 2026-12-24

- **Versão:** 1.4.0
- **Data:** 2026-12-24
- **O que mudou:** o cabeçalho da tabela dos scripts passa a ser `Script` e o nome do arquivo. As colunas `Campo` e `Valor` saem. A linha `Função` continua abaixo.
- **Por quê:** `Script` e o nome do arquivo já eram a primeira linha do corpo. O `table-cli` trata a primeira linha do Markdown como cabeçalho da tabela.
- **Arquivos afetados:** `rules-scripts.md`, `AGENTS.md`.
- **O que a IA do repo alvo deve fazer:** em `rules-scripts.md`, trocar a identificação para o cabeçalho `Script` e o nome do arquivo, com a linha `Função` abaixo. Nos scripts que desenham a tabela, a primeira linha do Markdown passa a ser `| Script | <nome do arquivo> |`. Mostrar o que vai mudar e aplicar só depois de um sim.

## 1.3.0 — 2026-12-24

- **Versão:** 1.3.0
- **Data:** 2026-12-24
- **O que mudou:** o template entrega `core/scripts/release.ps1` e `core/scripts/release.sh`. `repols release` chama o script da plataforma com `--local-dest`.
- **Por quê:** cada repo define o próprio release. O esqueleto falha até o repo preencher as regras.
- **Arquivos afetados:** `core/scripts/release.ps1`, `core/scripts/release.sh`, `core/scripts/readme.md`, `scripts/validation/min-tree.txt`.
- **O que a IA do repo alvo deve fazer:** copiar os dois scripts, tirando o `_` do nome. Preencher as regras de release deste produto. O script aceita `--local-dest` e `--quiet`. Pode ignorar `--local-dest` quando o produto não copia nada para essa pasta. Sai 0 no sucesso. Mostrar o que vai mudar e aplicar só depois de um sim.

## 1.2.0 — 2026-12-15

- **Versão:** 1.2.0
- **Data:** 2026-12-15
- **O que mudou:** a gravação do CCIA fica na seção `Sempre` do `AGENTS.md`. Cada turno grava o prompt literal e a resposta final literal. Relatório pedido pelo usuário vai para `reports/`.
- **Por quê:** a ordem de gravar estava fora do texto que a IA vê em todo turno, e a frase "se relevante" deixava a transcrição para depois.
- **Arquivos afetados:** `AGENTS.md`, `rules.md`, `flow.md`, `prompts/readme.md`, `spec-root.md`, `setup.md`, `reports/readme.md`.
- **O que a IA do repo alvo deve fazer:** se o CCIA está ativo, deixar na seção `Sempre` o item que manda gravar ao fim do turno, sem resumir, sem inventar e sem reconstituir. Não apagar esse item. Atualizar as frases que ainda digam "se relevante". Um relatório pedido pelo usuário é arquivo em `reports/`. Mostrar o que vai mudar e aplicar só depois de um sim.

## 1.1.0 — 2026-12-13

- **Versão:** 1.1.0
- **Data:** 2026-12-13
- **O que mudou:** ao entregar o template, o repols grava no `.managed-repo` a regra de conteúdo fim.
- **Por quê:** a IA já lê esse arquivo. A regra fica no lugar que ela segue.
- **Arquivos afetados:** a seção `rules` do `.managed-repo`.
- **O que a IA do repo alvo deve fazer:** seguir a regra que o repols gravou no `.managed-repo`. No `AGENTS.md`, mescle o arquivo que o repositório já tem com `_AGENTS.md`. Não substitua o arquivo do usuário. Conserve o texto que ele já escreveu e complemente com a regra do repols e com as regras do template. Um repositório usado há tempos conserva o `AGENTS.md` que já tinha. Você é quem melhor sabe se este repositório é novo ou se já tem conteúdo fim criado por você. Se for novo, o produto nasce em `/core` e não há o que mover. Se já existe conteúdo fim, defina, do que já está no repositório, o que deve ir para `core/`. Não mova nem altere repositórios filhos (pastas com `.git` próprio): eles são autônomos e têm seu próprio ciclo de vida; se julgar que um repositório filho deve ir para `core/`, não o mova por conta própria e pergunte explicitamente ao usuário antes. Ao mover o conteúdo fim do próprio repositório, atualize as referências de pastas e arquivos que esses movimentos exigem, nos objetos que você move e nos objetos que você não move. Mostre essa lista e essas referências, e só aplique depois de um sim.

## 1.0.0 — 2026-12-13

- **Versão:** 1.0.0
- **Data:** 2026-12-13
- **O que mudou:** primeira montagem do mini-repo a partir do template.
- **Por quê:** o mini-repo passa a ter git próprio e um `_` no início do nome de cada arquivo.
- **Arquivos afetados:** a árvore do template, exceto `.git`.
- **O que a IA do repo alvo deve fazer:** tirar exatamente um `_` do início do nome ao levar um arquivo para o lugar dele. Em conflito, vale a norma local daquele repo.
