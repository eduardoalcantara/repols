# To-do — melhorar o repo com boas práticas

Nota de 2026-12-12, ampliada em 2026-12-13. A parte do template virou `specs/to-do/spec-08-template-governado.md`. A spec manda; esta nota guarda o histórico da conversa.

O repols, no futuro, poderá melhorar o repo aplicando boas práticas. A primeira forma discutida é o repols governar o template de onde os repos nascem.

## Template governado pelo repols

Hoje o template mora em `G:\Meu Drive\02_projects\template`, com histórico git próprio. Atualizar o template e repassar a cada repo, ou trazer a melhoria de um repo para o template, é trabalho manual.

A proposta: o repols mantém um mini-repo do template e entrega a atualização para a IA de cada repo decidir como aplicar na estrutura atual dele.

### Decidido

- O mini-repo fica numa pasta `template/` no repo do repols, só com os seeds e as regras `.md` necessários. Tem remoto próprio no GitHub, separado do remoto do repols.
- Mesmo modelo do `infra-local` com os gits de `core/`: o repo do repols ignora `template/` no `.gitignore`, e o remoto do mini-repo fica registrado.
- O template não é embutido no binário. Fica numa pasta, para o usuário atualizar quando precisar, sem recompilar o repols. A versão do repols e a do template andam separadas.
- O repols copia o mini-repo completo, sem `.git`, para `.repols/template/` no repo alvo. A cópia sobrescreve só essa pasta. O repols não reescreve arquivos de governança do repo alvo (`rules.md`, `AGENTS.md` etc.).

### Proposto, a confirmar

- Um só arquivo de mudanças no mini-repo, com uma seção por versão, a mais nova no topo. Cada seção: versão, data, o que mudou, por quê, arquivos afetados e o que a IA do repo deve fazer.
- `.repols/template/` versionado no repo alvo. Depois da cópia, o diff do git nessa pasta é exatamente o que o template mudou desde a última atualização. Isso dispensa mandar a versão base separada, e `.repols/update/` deixa de ser necessário.
- Os arquivos que os agentes carregam sozinhos (`AGENTS.md`, `CLAUDE.md`, `.gemini/settings.json`, regras em `.cursor/rules/`) vão para `.repols/template/` com outro nome, para nenhum agente tomar a cópia como regra do repo. A pesquisa em `ideas/pesquisa-arquivos-de-agente.md` registra que o Cursor lê `AGENTS.md` também em subpastas.
- O `.managed-repo` ganha um campo com a versão do template aplicada.
- Repo antigo, sem versão: o repols compara a presença de um subconjunto da árvore mínima (`AGENTS.md`, `spec-root.md`, `flow.md`, `rules.md`, `spec-template.md`, `scripts/validation/min-tree.txt`, `specs/to-do/`) e sugere a atualização. O usuário decide. A IA verifica se o template já é o mesmo e, nesse caso, só registra a versão.
- O mini-repo tem um arquivo de versão. O repols compara essa versão com a registrada no config, e compara o commit HEAD do mini-repo com o último que registrou: commit novo sem versão nova vira aviso. Data de commit não serve para isso.
- Saber se o mini-repo precisa de `git pull`: `git ls-remote` no remoto, comparado com o HEAD local. Usa as credenciais que o git já tem, funciona com repo privado e com qualquer host. Rede só em `repols template`; o `list` continua sem rede por padrão.

### Em aberto

- Onde o repols instalado encontra o template. O instalador copia só o `.exe` para `%LOCALAPPDATA%\repols\bin` (Windows) ou `~/.local/bin` (Linux). Caminhos possíveis: o instalador clona o remoto do template ao lado do binário, ou o `repols.json` guarda o caminho de uma pasta `template/`.
- Nome e verbos de `repols template` (por exemplo status, pull).
- Nome do campo de versão do template no `.managed-repo`, do arquivo de versão e do arquivo de mudanças no mini-repo.
- Se a referência passa a ser `template/` e o `G:` fica só como histórico.
