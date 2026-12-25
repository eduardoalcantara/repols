# Backup de repositórios

Nota de 2026-12-19. A spec está em `specs/doing/spec-11-backup.md`. O desenho começou na pendência de 2026-12-16.

O caso de uso é copiar o repositório para outra unidade, em geral uma pasta do Google Drive com sincronização na nuvem. O ganho é guardar também o que não vai para o remoto porque está no `.gitignore`.

## Decidido

- O comando recomendado é `repols backup`. `sync` fica de fora: no próprio repols, sincronizar já lembra o remoto do git.
- Os textos da tela, em inglês e em `pt-br`, podem ser propostos na spec. O usuário corrige o que não estiver certo.
- O backup vale só para repositório já gerenciado. Cada serviço do repols só vale para repos que ele gerencia.
- A configuração do backup fica no `repols.json`. No repo fica só o `.bkpignore`.
- `repols backup <repo>` atualiza o backup. Se ainda não existe configuração daquele repo, o repols pergunta a configuração e depois pergunta se executa agora.
- Registrar o caminho faz parte de criar a configuração de backup.
- `--all` faz o backup de todos os repositórios já configurados para isso. Repo pausado fica de fora.
- Depois de cada backup, um timestamp vai para o `repols.json`.
- No `list` e no `view`, o atraso do backup compara esse timestamp com o arquivo mais atual do repo fonte, com exceção dos arquivos do repols dentro do repo. O `init` já caminha o disco assim quando precisa da data do arquivo mais recente, e pula `.managed-repo`.
- O `list` mostra a sigla `BK` ao lado do timestamp: cinza escuro se não tem backup, verde se está em dia, vermelho se está atrasado, amarelo se está pausado.
- O `view` mostra se o backup está ativo e se está desatualizado.
- `.git/` e `node_modules/` nunca entram, em qualquer nível. Não precisam estar no `.bkpignore`.
- Na configuração, se o `.bkpignore` ainda não existe, o repols cria o arquivo com `.venv/`, `target/`, `dist/` e `build/`. O usuário pode tirar o que quiser. As regras aceitas são as do `.gitignore`.
- Repositório filho precisa de configuração de backup própria. O backup do pai não copia a árvore do filho.
- Ao registrar, o repols varre os subdiretórios e inclui todo `.git` encontrado, inclusive neto, como `core\tool\repols\core\template` ao registrar `infra-local`.
- `.git` vale como pasta, ou como arquivo com `gitdir` válido.
- O usuário decide, por botões ou parâmetros, se configura o backup dos filhos. Só depois do sim os inputs aparecem. Cada input já vem com o destino do pai mais o caminho relativo. Input em branco é erro de preenchimento: o repols acusa e sai da configuração.
- Sempre que o backup encontra um filho novo ainda sem configuração, pergunta se registra esse filho. Na primeira vez, pergunta se executa o backup desse filho agora.
- No modo quiet, o filho sem configuração só entra se um parâmetro extra permitir. Sem esse parâmetro, o repo não é registrado e um `WARN` amarelo diz o que aconteceu.
- Na configuração de cada repo, o repols pergunta se deve apagar no destino o arquivo que não encontra mais na fonte. O padrão seguro é manter, para um arquivo sumido por engano ou corrupção continuar no backup. A mesma escolha pode ir por parâmetro.
- Arquivo que só mudou no destino é sobrescrito na próxima cópia, com `WARN`. O backup não é de mão dupla.
- Trocar e apagar destino entram na spec, com `--path`, `--unregister`, `--pause` e `--continue`.
- `--pause` tira o repo do `--all` e do agendamento, que usa `--all`. `--continue` devolve.
- Se a pasta de destino ainda não existe, o repols tenta criá-la.
- No primeiro registro de qualquer backup, o repols vê que ainda não há configuração de backup no `repols.json` e pergunta se agenda o backup no bloqueio do Windows.
- O agendamento no Windows entra nesta spec. Liga e desliga com `repols backup schedule on` e `repols backup schedule off`.
- O critério de atualização da cópia tem de ser confiável, como o do git.
- Os parâmetros seguem o padrão GNU. Os nomes são `--include-children`, `--no-include-children`, `--delete-missing`, `--no-delete-missing`, `--force`, `--path`, `--unregister`, `--pause`, `--continue` e `--all`.
- Flag com valor aparece com espaço, como o resto do CLI. O clap deste programa também aceita `=`.

## Em aberto

- Os textos da tela estão propostos na spec 11. O usuário corrige o que não estiver certo.

## Sub-repo

Decidido em 2026-12-19, depois da recomendação.

O Git trata pasta com `.git` próprio como outro repositório. O pai não entra nela. Neste projeto, a regra de conteúdo fim já diz que repositório filho é autônomo. O backup do pai pula o filho inteiro. O filho só entra se tiver destino próprio.

`D:\proj\infra-local` não usa submodule do Git. Os filhos são repositórios aninhados, ignorados pelo `.gitignore` do pai. Nesta máquina, o `.git` de `repols`, de `core\template` e de `windows-workstation` é pasta. Se o destino do pai for `G:\Meu Drive\backup\infra-local`, o input de `core\tool\repols` já vem `G:\Meu Drive\backup\infra-local\core\tool\repols`.

O Git também aceita `.git` como arquivo de texto com `gitdir:`, nos submodules e nos worktrees. A detecção aceita esse arquivo quando o `gitdir` é válido.

O `.gitmodules` não entra nessa detecção: ele só descreve submodules do Git. Repositório aninhado, como os de `infra-local`, não tem esse arquivo.

## Índice

Para saber se um arquivo da fonte mudou, a cópia pode comparar a fonte com o destino, no estilo do git: primeiro os dados do sistema de arquivos, depois o conteúdo quando isso não basta.

Para saber se um arquivo sumiu da fonte, basta comparar o destino com a fonte. Um índice gravado ajuda a lembrar o que o último backup copiou e a perceber um sumiço grande de uma vez. A pergunta por repo, se apaga ou mantém o que não foi encontrado, é a proteção pedida contra exclusão por engano ou corrupção.

## Parâmetros

Confirmado em 2026-12-19. Os parâmetros seguem o padrão GNU.

- Flag longa começa com `--`. Palavras em inglês, minúsculas, separadas por hífen.
- A forma mostrada usa espaço: `--path <pasta>`, `--sort name`. O clap 4 deste programa também aceita `--path=<pasta>` e `--sort=name`. `require_equals` não está ligado. As duas formas foram conferidas em `repols list --sort name` e `repols list --sort=name`.
- Par booleano: `--include-children` e `--no-include-children`, `--delete-missing` e `--no-delete-missing`. O prefixo negativo é `--no-`, com hífen.
- `--force` no quiet registra filho ainda sem configuração. Sem `--force`, o quiet não registra e mostra `WARN` amarelo.
- `--quiet` já existe.
- `--path`, `--unregister`, `--pause`, `--continue`, `--all`.
- Agendamento: `repols backup schedule on` e `repols backup schedule off`.
- `--nome:on|off` não entra.

## Pergunta sobre tarefa agendada

Foi perguntado se o repols pode agendar `backup --all` ao bloquear, fazer logoff ou desligar o computador, e se o Windows interrompe a cópia.

- Bloquear a estação: o Agendador tem o gatilho `On workstation lock`. A sessão continua. O Windows não encerra a cópia só porque a tela bloqueou.
- Logoff: não há gatilho nativo `At log off` nas versões atuais. Dá para disparar por evento, por exemplo o 4647. Esse disparo não pausa o logoff. Uma cópia longa pode ser interrompida.
- Desligar: o evento 1074 pode iniciar uma tarefa, mas o Windows segue o desligamento. A cópia longa pode ser morta. Script de logoff ou shutdown por Diretiva de Grupo espera, por padrão, até 600 segundos pelo conjunto dos scripts; isso não é o mesmo que uma tarefa do Agendador.
- Mesmo com a cópia local terminada, o Google Drive ainda pode não ter enviado tudo para a nuvem antes do desligamento.

Por isso o bloqueio da estação é o único dos três em que a cópia pode correr sem o Windows cortar o processo para concluir a saída. Logoff e desligamento servem só para cópia curta, e mesmo assim sem garantia.

O agendamento combinado depois dessa resposta é só no bloqueio do Windows.

No Linux com systemd, o `logind` emite o sinal `Lock` quando pede o bloqueio da sessão. Não há um gatilho único, igual ao do Agendador do Windows, que rode um comando em qualquer ambiente gráfico. Esta spec fica só com o Windows.
