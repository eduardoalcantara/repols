# Spec 18 — Instalar o git na autoinstalação

## Objetivo

Na hora em que o `repols.exe` se autoinstala, se o git não está no PATH, ele pede permissão para instalar o git e avisa que o git é requisito para baixar o template. O sim instala o git e baixa o template. O não deixa o git e o template de fora, para quem não usa o template.

## Dependências

- Relação com `spec-root.md`: a visão global dos repositórios locais depende do git para ler os repositórios e para trazer o template.
- Specs anteriores: `spec-08` (template), `spec-16` (instalação da primeira execução).
- Norma de comando: `rules.md`, modos passivo e ativo.
- Pré-requisitos técnicos: rede para baixar o git. No Windows, `winget` quando existir. Chocolatey só quando o comando `choco` já estiver no PATH.

## Decisões confirmadas (2026-12-26)

- A pergunta abre na autoinstalação do `repols.exe`, depois de copiar o executável e gravar o `repols.json`.
- A pergunta avisa que o git é requisito para baixar o template.
- O sim instala o git e, em seguida, baixa o template.
- O não significa que a pessoa não usa o template. Não instala o git e não baixa o template.
- Sem a pergunta, o repols não instala o git.
- No Windows, com `winget`, o comando é `winget install --id Git.Git -e --source winget`.
- Sem `winget`, e com `choco` já instalado, o comando é `choco install git`.
- Sem `winget` e sem `choco`, o Windows usa a edição portátil do Git for Windows. Ela evita a elevação. O instalador oficial para todos os usuários fica fora desta spec.
- No Linux, o gerenciador da distribuição instala o git. A ausência do `winget` não muda esse caminho.
- Sem terminal, ou com `--quiet` sem a flag ativa, a pergunta não abre. Não instala o git. O aviso de hoje permanece.
- `Exit` e Esc valem o não: não instalam o git e não baixam o template.
- Sem rede, ou com falha do instalador, o aviso de hoje permanece. A instalação do repols não é desfeita.
- Depois da instalação, o download do template usa o `git` novo mesmo quando o PATH do processo atual ainda não o enxerga.
- `repols template`, depois da instalação, não reabre essa pergunta. Se o git já estiver disponível, clona. Se não estiver, avisa como hoje.

## Escopo

### Quando pergunta

- A autoinstalação acontece quando ainda não há `repols.json` ao lado do executável nem config anterior da plataforma.
- Depois de copiar o executável e gravar a config, se o git não está no PATH, a pergunta abre.
- O git já no PATH não pergunta. A autoinstalação segue para o download do template, como hoje.
- Se a pasta do template já existe ao lado da config, não pergunta e não instala o git.

### Texto da pergunta

- `pt-br`: `O git é necessário para baixar o template. Instalar o git?`
- `en`: `Git is required to download the template. Install git?`
- O menu é `Exit`, `No`, `Yes`.

### Modos

- Passivo: no terminal, a pergunta abre na autoinstalação.
- Ativo: `--install-git`, junto da autoinstalação, instala o git sem perguntar quando o git não está no PATH.
- `--quiet` sem `--install-git` não instala o git e não pergunta.
- Fora do terminal, sem `--install-git`, não instala o git e não pergunta.
- `--install-path` continua escolhendo a pasta. `--install-git` só acrescenta a instalação do git.

### Windows

- Com `winget` no PATH: `winget install --id Git.Git -e --source winget`.
- Sem `winget`, com `choco` no PATH: `choco install git`.
- Sem os dois: baixa a edição portátil publicada em `https://git-scm.com/install/windows`, extrai para `%LOCALAPPDATA%\repols\git` e usa o `git.exe` dessa pasta.
- A pasta portátil já completa, com `git.exe`, não é baixada de novo.

### Linux

- Procura, nesta ordem, `apt-get`, `dnf` e `pacman`.
- O comando de instalação é o da distribuição encontrada e pede a senha do sistema quando o gerenciador pedir.
- Sem nenhum dos três, vale o aviso de hoje.

### Depois do sim

- O download do template usa o `git` recém-instalado.
- Se o PATH do processo não mudou, o repols procura o `git.exe` ou o `git` no lugar em que o instalador o colocou, inclusive na pasta portátil.
- A chave `template` continua sendo gravada só quando a pasta do template fica pronta.

### Depois do não

- O git não é instalado.
- O template não é baixado nessa autoinstalação.
- O repols permanece instalado.
- Mais tarde, `repols template` tenta de novo com o git que existir no sistema. Não pergunta de novo se instala o git.

## Fora de escopo

- Reabrir a pergunta de instalar o git em `repols template`, `list`, `init`, `scan` ou `backup`.
- O instalador oficial do Git for Windows para todos os usuários.
- Instalar o `winget` ou o Chocolatey.
- Copiar a pasta `template` ou extrair `template.zip` que esteja ao lado do `repols.exe`.
- Subir a versão do `.managed-repo`.

## Requisitos

1. Na autoinstalação, com git no PATH, o template é baixado sem pergunta de instalação do git.
2. Na autoinstalação, sem git, no terminal, a pergunta avisa que o git é necessário para baixar o template.
3. `Yes` instala o git pelo caminho da plataforma e baixa o template com esse git.
4. `No`, `Exit` e Esc não instalam o git e não baixam o template nessa autoinstalação.
5. `--install-git` instala o git sem pergunta na autoinstalação, quando o git não está no PATH.
6. `--quiet` sem `--install-git`, e a falta de terminal, não instalam o git.
7. Sem `winget`, o Windows não chama `winget`. Usa `choco` se ele já existir; senão, a edição portátil.
8. Falha de rede ou do instalador imprime o aviso atual e segue. O repols permanece instalado.
9. `repols template` não reabre a pergunta de instalar o git.
10. Textos da tela entram em `en` e `pt-br`.

## Resultado esperado

Num Windows sem git e com `winget`, a autoinstalação pergunta se instala o git, avisando que ele é necessário para baixar o template. O sim instala o Git e baixa o template. O não deixa o repols instalado, sem git e sem template. Sem `winget` e sem Chocolatey, o sim baixa a edição portátil para `%LOCALAPPDATA%\repols\git` e baixa o template com esse `git.exe`.

## Critérios de aceite

- [x] A pergunta abre na autoinstalação quando o git não está no PATH.
- [x] O texto da pergunta diz que o git é necessário para baixar o template.
- [x] `Yes` e `--install-git` instalam o git e baixam o template.
- [x] `No` não instala o git e não baixa o template.
- [x] `--quiet` sem `--install-git` não instala o git.
- [x] Windows sem `winget` usa `choco` só quando ele já está no PATH, e a portátil nos outros casos.
- [x] O download do template acha o git novo mesmo com o PATH do processo antigo.
- [x] `repols template` não reabre a pergunta.
- [x] Testes do crate passam com git, instalador e rede substituídos por dobras de teste.
- [x] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: a autoinstalação pode instalar o git, com pergunta, para baixar o template.
- Arquitetura: a primeira execução passa a poder instalar o git antes do download do template.
- Documentação: `usuario.md`, `bootstrap_flow.md` e `template_flow.md`.

## Arquivos afetados

- `specs/done/spec-18-instalar-git.md`
- `specs/to-do/readme.md`
- `status.md`
- `timeline.md`
- Na implementação: `core/src/bootstrap.rs`, `core/src/template/mod.rs`, `core/src/cli/mod.rs`, `core/src/text/en.rs`, `core/src/text/pt_br.rs`, `docs/`

## Validações

- [x] `cargo test --offline` com dobras: git presente, sim, não, `--quiet`, `--install-git`, `winget`, `choco` e portátil.
- [x] Ensaio manual num Windows sem git não entra nesta spec até haver uma máquina assim.

## Riscos

- O `winget` pode pedir elevação ou aceitar termos. Mitigação: a falha cai no aviso atual e o repols continua instalado.
- O PATH do processo não muda depois do instalador. Mitigação: procurar o executável no destino conhecido.
- A edição portátil muda de nome entre versões. Mitigação: partir do link publicado em `https://git-scm.com/install/windows`, não de um nome de arquivo fixo no código.
- Quem disse não na autoinstalação e depois quiser o template precisa ter o git no sistema. Mitigação: `repols template` continua tentando o clone quando o git já existe.

## Próxima spec

- a definir
