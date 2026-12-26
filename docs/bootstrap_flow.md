# BOOTSTRAP_FLOW — instalação do executável

## Relação

O idioma ainda não foi escolhido, então cada aviso sai nas duas línguas, como a pergunta de [`lang_flow.md`](lang_flow.md). O template baixado aqui é o de [`template_flow.md`](template_flow.md).

## Visão geral

1. `cli::run` chama `bootstrap::install_if_loose` antes do comando. `Config::path` lê `repols.json` ao lado do executável. Sem esse arquivo, usa `%APPDATA%\repols\repols.json` no Windows ou `~/.config/repols/repols.json` no Linux, quando o arquivo existe.
2. Se a config ao lado ou a config anterior da plataforma existir, a instalação já foi feita. O programa segue. `--quiet` ainda exige que a pasta do executável esteja no PATH do processo.
3. Sem as duas configs, o terminal pergunta `Where do you want to install repols? / Você deseja instalar o repols em qual local?`. O menu é `Exit / Sair`, `User folder / Pasta do usuário`, `Other folder / Outra pasta`. Esc sai.
4. Pasta cujo nome, sem caixa, contém `download` ou `document` não recebe instalação. `Downloads`, `My Documents` e `download-old` entram.
5. Windows, pasta do usuário: `%APPDATA%\repols\`, executável e config juntos. Linux, pasta do usuário: executável em `~/.local/bin`, config em `~/.config/repols/`. Outra pasta pede o caminho absoluto e instala junto.
6. `--install-path <pasta>` instala sem pergunta. No Linux, `~/.local/bin` instala separado. Qualquer outro caminho instala junto.
7. `--quiet` sem `--install-path`, sem instalação, para e pede `--install-path`. Sem terminal, vale o mesmo.
8. O binário compilado dentro deste repositório também se copia.
9. A pasta do executável entra no PATH do usuário se ainda não estiver. No Windows o script vai para um arquivo temporário e o PowerShell roda com `-File`. Falha na gravação pede para o usuário colocar a pasta no PATH e segue.
10. A pasta do template fica ao lado do `repols.json` escolhido: `template` na mesma pasta da config. No Windows, pasta do usuário: `%APPDATA%\repols\template`. No Linux, pasta do usuário: `~/.config/repols/template`. Outra pasta, como `R:\cli`, usa `R:\cli\template`. A chave `template` do `repols.json` grava esse caminho.
11. Se essa pasta já existe, não pergunta pelo git e segue o download de hoje.
12. Se o git estiver no PATH e essa pasta ainda não existir, clona `https://github.com/eduardoalcantara/repols-template.git` para ela.
13. Sem git no PATH, no terminal, pergunta `Git is required to download the template. Install git?` / `O git é necessário para baixar o template. Instalar o git?`. O menu é `Exit`, `No`, `Yes`, nas duas línguas. `Yes` instala o git e baixa o template. `No`, `Exit` e Esc não instalam o git e não baixam o template. O repols permanece instalado.
14. `--install-git` instala o git sem perguntar. `--quiet` sem `--install-git`, e a falta de terminal, não instalam o git e avisam como antes.
15. No Windows, o sim usa `winget install --id Git.Git -e --source winget`. Sem `winget`, e com `choco` no PATH, usa `choco install git`. Sem os dois, baixa a edição portátil ligada em `https://git-scm.com/install/windows` para `%LOCALAPPDATA%\repols\git`. Pasta portátil já com `git.exe` não baixa de novo. No Linux, procura `apt-get`, `dnf` e `pacman`.
16. Falha de rede ou do instalador imprime o aviso de hoje. A instalação do repols permanece.
17. O clone usa o git recém-instalado mesmo quando o PATH do processo ainda não o enxerga, inclusive o `git.exe` da pasta portátil.
18. `repols template`, quando não há pasta de template e a config não aponta outra, tenta o clone com o git disponível. Não reabre a pergunta de instalar o git. Instalação antiga sem a chave continua achando `%LOCALAPPDATA%\repols\template` ou `~/.local/share/repols/template` se essa pasta já existir.
