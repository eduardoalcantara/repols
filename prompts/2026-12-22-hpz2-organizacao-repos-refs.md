# CCIA — organização dos repositórios e espelho ReFS

## Turno 1 — 2026-12-22 13:33 (hpz2)

### Prompt
A letra da unidade será R:

### Resposta
A unidade de repositórios ficou `R:` na nota `D:\proj\infra-local\core\tool\repols\ideas\organizacao-repos-refs.md`.

A árvore proposta começa em `R:\`, com as categorias `os`, `software`, `device`, `object`, `document`, `tre-pa`, `other` e `infra-local`. O `infra-local` fica em `R:\infra-local`. O `spec-root.md` do `infra-local` continua dizendo `D:\proj\infra-local`; esta nota não altera esse caminho normativo.

O `repols` fica responsável por formatar os dois discos, criar o espelho, ativar o Dev Drive, atribuir `R:` e criar o modelo de pastas. A nota ainda não é spec. Nada foi formatado.

A letra `R:` está livre neste host agora. As letras em uso são `C:`, `D:`, `F:` e `M:`.

Há um ponto em aberto antes de qualquer formatação. O pedido fala em dois HDs de 500 GB. A conversa anterior previa dois SSD Samsung de 512 GB. Nesta medição de 13:33 o Windows vê:

- disco 0: Samsung `MZVL2512HCJQ-00BH1`, 512 GB, hoje `C:`
- disco 1: Kingston `SNV3SM32T0`, 2 TB
- disco 2: WDC `WD50 00LPLX-66ZNT`, 500 GB, USB

O Samsung Lenovo `MZAMX512HCLV-00BL2` não aparece nesta medição.

Quais são os dois discos do espelho de `R:`?

1. Os dois SSD Samsung de 512 GB da conversa anterior.
2. Dois HDs de 500 GB, um deles o WDC que está no USB.
3. Outro par, que você nomeia por modelo.

Arquivos alterados: `ideas/organizacao-repos-refs.md`, `status.md`, `timeline.md`.

Próximo passo: confirmar o par de discos. Depois disso a nota pode virar spec, quando você pedir.

## Turno 2 — 2026-12-22 15:33 (hpz2)

### Prompt
Antes de mais nada, como faço para registrar no git deste host os tokens para acesso ao github.com e ao git.tre-pa.jus.br? Já estou com os tokens, quero só registrar aqui para poder fazer push dos projetos com pendencia antes de fazer a transição dos discos.

### Resposta
Neste host o Git já está pronto para guardar os tokens. Falta só registrá-los no Gerenciador de Credenciais do Windows. Não cole os tokens neste chat.

O que conferi agora:

- Git `2.56.1.windows.2`
- Git Credential Manager `3.1.0`
- `credential.helper=manager`
- Não há `C:\Users\ed0\.gitconfig`
- Não há credencial Git gravada ainda
- Os remotos locais usam HTTPS: `github.com` na conta `eduardoalcantara`, e `git.tre-pa.jus.br`, que é GitLab

Registre cada token no PowerShell, um de cada vez. O Windows pede o token numa janela; o valor não entra no histórico do terminal.

GitHub:

```powershell
$c = Get-Credential -UserName 'eduardoalcantara' -Message 'Token do github.com'
@"
protocol=https
host=github.com
username=$($c.UserName)
password=$($c.GetNetworkCredential().Password)

"@ | git credential approve
```

Na janela, o usuário fica `eduardoalcantara` e a senha é o token do GitHub.

TRE-PA:

```powershell
$c = Get-Credential -Message 'Usuario e token do git.tre-pa.jus.br'
@"
protocol=https
host=git.tre-pa.jus.br
username=$($c.UserName)
password=$($c.GetNetworkCredential().Password)

"@ | git credential approve
```

No GitLab, o usuário é o seu login do `git.tre-pa.jus.br` e a senha é o token. O GitLab aceita qualquer usuário não vazio, mas o login real evita confusão.

Para conferir se gravou, sem mostrar o token:

```powershell
cmdkey /list | Select-String 'git:https://github.com|git:https://git.tre-pa.jus.br'
```

Depois disso o `git push` usa essas credenciais. Se algum repositório acusar `dubious ownership`, o Git ainda recusa o diretório mesmo com o token certo. Isso já aparece em `D:\proj\edit` e em `D:\proj\infra-local\core\tool\repols`. A correção é `safe.directory`, e eu não altero o `git config` daqui sem você pedir.

Quando os dois tokens estiverem gravados, avise. Aí eu testo o acesso aos remotos, sem ler o token.

## Turno 3 — 2026-12-22 15:41 (hpz2)

### Prompt
agora verifique em d:\proj todos os repos que tem commit pendente de push.

### Resposta
Em `D:\proj` há 33 repositórios Git. Depois de atualizar os remotos, 6 têm commit ainda não enviado.

Os tokens de `github.com` e `git.tre-pa.jus.br` já estão gravados neste host. O `fetch` HTTPS funcionou.

Com commit pendente de push:

1. `D:\proj\cci3d` — `main` está 4 commits à frente de `origin/main` (`https://github.com/eduardoalcantara/cci3d.git`):
   - `81df125` docs: hash commit SPEC 041/042
   - `4753d8d` feat: modo Local/Conta (SPEC 041) e catálogo público (SPEC 042)
   - `46b9035` docs: hash do commit SPEC 04 no relatório e timeline
   - `0e85930` feat(api): catálogo e CRUD de impressoras (SPEC 04)

2. `D:\proj\infra-local\core\os\windows-workstation` — `main` está 2 commits à frente de `origin/main`:
   - `0a4cef7` Move o payload para core/vendor e acrescenta overlay Design, tweaks e a pergunta da Game Bar.
   - `a4ebd01` Inclui Android SDK Platform-Tools no overlay Dev.

3. `D:\proj\infra-local\core\tool\repols` — `main` está 2 commits à frente de `origin/main`:
   - `0ad462e` As specs 08 e 09 vao para done, a spec 11 registra o backup ainda sem implementacao, e o CCIA deste chat fica no repo.
   - `222511f` A ficha separa a nota do agente da nota do usuário, e o comando note grava essa nota no repols.json.
   Há também alteração local ainda sem commit, inclusive esta conversa.

4. `D:\proj\ia` — `main` está em dia com `github/main`. O remoto `gitlab` (`https://git.tre-pa.jus.br/sdc/apps/ia/aiaiai.git`) está 36 commits atrás. O primeiro pendente é `66ae91f` Sobre Releases no GitHub; o último é `fb588b2` StackChan.

5. `D:\proj\pdf-cli` — `main` não tem commit pendente; depois do fetch ela ficou 16 commits atrás de `origin/main`. A branch local `backup-before-cleanup` tem 3 commits que não estão em nenhum remoto:
   - `e0d93e6` Sem binários
   - `c4c2b03` Correção de Símbolos e Emojis no comando md-to-pdf
   - `0205294` Release v0.10.0 BETA

6. `D:\proj\blur-android` — 3 commits em `master` e nenhum remoto:
   - `fe570c3` Registra o Blur jogável no GameHub Lite com System Driver após conferir o telefone.
   - `1228d79` Registra os downloads locais e o Blur jogável no host após o DirectX June 2010.
   - `b92ee7d` Aplica o template 1.2.0, registra a stack do Blur no POCO F8 Ultra e o acesso ADB.

Os outros 27 não têm commit local fora do remoto. Isso inclui os clones em `guia-backup`: antes do fetch pareciam à frente, e depois ficaram só atrás de `origin/main`.

`D:\proj\guia\repo\adx-service!` usa remoto SSH. O `fetch` falhou porque a porta 22 de `git.tre-pa.jus.br` não respondeu. Pelo último estado local, `main` está igual a `origin/main`.

`D:\proj\teams-rec` tem `.git`, mas ainda não tem commit.

Arquivo sujo sem commit não entra nesta lista.

Nada foi enviado. Próximo passo: dizer quais desses pushes você quer fazer agora.
