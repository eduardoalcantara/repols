# Spec 11 — Backup de repositórios

## Objetivo

Copiar um repositório gerenciado para um destino escolhido pelo usuário, em geral outra unidade ou uma pasta do Google Drive, inclusive o que o `.gitignore` deixa fora do remoto. O comando registra a configuração, copia o que mudou e mostra no `list` e no `view` se o backup está em dia.

## Dependências

- Relação com `spec-root.md`: a visão global dos repositórios locais passa a incluir o estado do backup de cada repo gerenciado.
- Specs anteriores: `spec-01` (config), `spec-05` (`list`), `spec-07` (`view` e resolução do alvo).
- Ideia de origem: `ideas/backup-de-repositorios.md`. A spec manda.
- Regra "Modos ativo e passivo do CLI" em `rules.md`.
- Pré-requisitos técnicos: o destino é uma pasta local. A sincronização com a nuvem fica a cargo do Google Drive ou de outro programa. No Windows, o Agendador de Tarefas cria o gatilho de bloqueio.

## Decisões confirmadas (2026-12-19)

- Comando: `repols backup`. Sem alias `sync`.
- Só repo gerenciado.
- Configuração no `repols.json`. No repo, só `.bkpignore`.
- `.git` e `node_modules` nunca entram. `.bkpignore` nasce com `.venv/`, `target/`, `dist/` e `build/`.
- Filho pede configuração própria. A varredura aceita `.git` como pasta, ou como arquivo com `gitdir` válido.
- Arquivo sumido da fonte fica no destino, salvo escolha do repo.
- Parâmetros no padrão GNU. Flag com valor usa espaço; o clap também aceita `=`.
- Agendamento só no bloqueio do Windows: `repols backup schedule on` e `repols backup schedule off`.
- Textos desta spec são proposta. O usuário corrige o que não estiver certo.

## Escopo

### Comando

- `repols backup <repo>` atualiza o backup daquele repo.
- Sem configuração, no terminal e sem `--quiet`, começa a configuração e depois pergunta se executa agora.
- `repols backup --all` atualiza todos os repos com backup configurado e não pausado.
- `repols backup <repo> --path <pasta>` grava ou troca o destino.
- `repols backup <repo> --unregister` tira a configuração de backup. Não apaga a pasta de destino.
- `repols backup <repo> --pause` pausa. O repo sai do `--all` e do agendamento.
- `repols backup <repo> --continue` tira a pausa.
- `repols backup schedule on` cria a tarefa no bloqueio do Windows.
- `repols backup schedule off` remove essa tarefa.
- O alvo resolve como no `view`: nome, caminho ou pedaço final. Mais de um resultado lista os caminhos e para.
- Repo fora do registro para com a mesma frase do `view`.
- `--all` com um repo é erro.
- `--pause` e `--continue` juntos são erro.
- `--unregister` com `--path`, `--pause` ou `--continue` é erro.
- `schedule` com um repo, `--all` ou outra flag de backup é erro.
- Fora do Windows, `schedule` para e diz que o agendamento desta versão é do Windows.

### Flags

- `--include-children` e `--no-include-children`
- `--delete-missing` e `--no-delete-missing`
- `--force`
- `--quiet`
- `--path <pasta>`
- `--unregister`
- `--pause`
- `--continue`
- `--all`
- `--no-color`, global, como nos outros comandos.
- Valor com espaço: `--path G:\backup`. `--path=G:\backup` também vale.

### Configuração

1. Pede o destino. Se a pasta não existe, tenta criá-la.
2. Cria `.bkpignore` na raiz do repo, se ainda não existe, com:

```text
.venv/
target/
dist/
build/
```

3. Avisa que o usuário pode editar o arquivo com as mesmas regras do `.gitignore`.
4. Pergunta se apaga no destino o arquivo que não encontra mais na fonte. O padrão é não apagar.
5. Varre o repo atrás de outro `.git`, pasta ou arquivo com `gitdir` válido, em qualquer profundidade, inclusive neto. Pula `.git`, `node_modules` e o que o `.bkpignore` exclui, salvo a própria busca de `.git` dentro dessas pastas de pacote: `.git` e `node_modules` continuam fora.
6. Se achou filho, pergunta se configura o backup dos filhos. Só depois do sim aparecem os inputs. Cada input já vem com o destino do pai mais o caminho relativo do filho. O usuário confirma ou corrige.
7. Input de filho em branco é erro de preenchimento. O comando acusa e sai da configuração. Filho ainda não confirmado não fica registrado.
8. Filho que não está no registro do repols não entra. O aviso diz que o backup só vale para repo gerenciado.
9. No primeiro registro de qualquer backup, quando o `repols.json` ainda não tem configuração de backup, pergunta se agenda `repols backup --all` no bloqueio do Windows.
10. No fim da configuração, pergunta se executa agora.

`--path` grava o destino sem perguntar o caminho. `--include-children` configura os filhos com o caminho já preenchido. `--no-include-children` pula os filhos. `--delete-missing` e `--no-delete-missing` gravam essa escolha. `--force` no quiet registra filho novo com o caminho já preenchido.

### Cópia

- Copia só arquivo elegível que mudou na fonte.
- A comparação segue o git: primeiro data, tamanho e os outros dados do sistema de arquivos; quando isso não basta, confere o conteúdo.
- Arquivo novo na fonte entra no destino.
- Arquivo que só mudou no destino é sobrescrito. A linha é verde e não usa `WARN`. O backup não é de mão dupla.
- Arquivo que sumiu da fonte aparece em amarelo. Se o repo pediu para apagar, a linha diz que foi excluído no destino; se não, diz que foi mantido.
- Arquivo que não pôde ser copiado aparece em vermelho, com o erro.
- No fim, uma linha em azul claro traz os totais: verificados, atualizados, apagados ou zumbis, e erros de transferência.
- Sem terminal, não há pontos. No terminal, depois de mais de um segundo sem linha, a próxima espera abre uma linha nova e imprime um ponto a cada segundo. A mensagem seguinte fecha essa linha e sai numa linha nova.
- `.git` e `node_modules` não são copiados, em qualquer nível, mesmo que alguém os escreva no `.bkpignore`.
- Pasta com `.git` próprio, abaixo da raiz, não entra no backup do pai.
- O `.gitignore` do repo não exclui arquivo do backup. O ganho é guardar o que o remoto não leva.
- `.bkpignore` usa as regras do `.gitignore`.
- Se a pasta de destino não existe, tenta criá-la. Se não puder, para e diz o motivo.
- Depois de uma cópia concluída, grava o timestamp no `repols.json`.
- Um índice gravado pode existir para a comparação. Não é obrigatório.

### Filho novo no backup

- Ao copiar o pai, se aparece filho gerenciado ainda sem backup, pergunta se registra.
- O input segue o destino do pai mais o caminho relativo.
- Na primeira vez, pergunta se executa o backup desse filho agora.
- `--quiet` sem `--force` não registra. Mostra `WARN` amarelo.
- `--quiet --force` registra com o caminho já preenchido.
- `--all` aplica a mesma regra em cada pai.

### `list` e `view`

- Depois de cada backup, o atraso compara o timestamp gravado com o arquivo mais atual da fonte.
- A caminhada pula os arquivos do repols no repo, como o `init` já pula `.managed-repo`, e pula o que a cópia também pula: `.git`, `node_modules`, `.bkpignore` quando exclui, e a árvore do filho.
- `list`: a sigla `BK` fica ao lado do timestamp.
  - cinza escuro (`90`): sem backup
  - verde (`32`): em dia
  - vermelho (`31`): atrasado
  - amarelo (`93`): pausado
- A legenda do `list` ganha `BK backup`.
- Linha `NOT FOUND` não mostra `BK`.
- `view`: linha `backup` com `none`, `active`, `outdated` ou `paused`, e o destino quando houver.
- Em `pt-br` a linha se chama `backup` e os valores são `nenhum`, `ativo`, `atrasado` e `pausado`.

### Agendamento

- No Windows, `schedule on` cria uma tarefa do usuário com o gatilho de bloqueio da estação, que roda `repols backup --all`.
- Sem terminal, essa execução vale como `--quiet`: copia o que já está configurado, não pergunta, e avisa filho novo com `WARN`.
- `schedule off` remove a tarefa.
- A pergunta do primeiro registro só aparece no Windows.
- Linux fica fora desta spec.

### Modos

- Passivo: pergunta no terminal, com menu `Exit`, `No`, `Yes`, destaque inicial em `Exit`.
- Ativo: as flags e os subcomandos acima fazem a mesma gravação sem pergunta.
- `--quiet` nunca pergunta. Sem terminal, vale o mesmo.
- `--all --quiet` copia os já configurados. Filho novo sem `--force` não entra e gera `WARN`.
- Configuração sem destino e sem `--path`, no quiet, para e pede `--path`.

## Textos propostos

Inglês:

- Destino: `Backup path: `
- Criou `.bkpignore`: `Created .bkpignore. You can edit it with the same rules as .gitignore.`
- Apagar sumidos: `Delete backup files that are no longer in the repository?`
- Incluir filhos: `Configure backup for child repositories?`
- Destino do filho: `Backup path for {caminho}: `
- Filho em branco: `Child backup path cannot be empty.`
- Filho fora do registro: `{caminho} is not managed. Backup only applies to managed repositories.`
- Executar agora: `Run backup now?`
- Backup do filho agora: `Run backup for {caminho} now?`
- Agendar: `Schedule backup --all when Windows locks?`
- Sem backup: `{caminho} has no backup path. Use --path.`
- Destino gravado: `{caminho}: backup path saved.`
- Cópia feita: `{caminho}: backup updated.`
- Pausado: `{caminho}: backup paused.`
- Continuado: `{caminho}: backup continued.`
- Removido: `{caminho}: backup unregistered.`
- Atualizado: `...{pasta-imediata}/{arquivo} updated at the destination.`
- Zumbi ou excluído: `...{pasta}/{arquivo} is no longer in the source and was {kept at the destination|deleted at the destination}.`
- Falha: `...{pasta}/{arquivo} could not be copied to the destination: {erro}`
- Totais: `totals: {x} files checked, {y} files updated, {z} files {deleted|zombies}, {e} files with transfer error.`
- Filho quiet: `WARN {caminho}: child repository has no backup configuration.`
- Agenda ligada: `Backup schedule on Windows lock is on.`
- Agenda desligada: `Backup schedule on Windows lock is off.`
- Fora do Windows: `Backup schedule is available on Windows.`
- `list`: `BK backup: none, current, outdated, paused`
- `view`: `none`, `active {destino}`, `outdated {destino}`, `paused {destino}`

`pt-br`:

- Destino: `Caminho do backup: `
- Criou `.bkpignore`: `.bkpignore criado. Você pode editá-lo com as mesmas regras do .gitignore.`
- Apagar sumidos: `Apagar no backup os arquivos que não estão mais no repositório?`
- Incluir filhos: `Configurar o backup dos repositórios filhos?`
- Destino do filho: `Caminho do backup de {caminho}: `
- Filho em branco: `O caminho de backup do filho não pode ficar em branco.`
- Filho fora do registro: `{caminho} não é gerenciado. O backup só vale para repositório gerenciado.`
- Executar agora: `Executar o backup agora?`
- Backup do filho agora: `Executar o backup de {caminho} agora?`
- Agendar: `Agendar backup --all quando o Windows bloquear?`
- Sem backup: `{caminho} não tem caminho de backup. Use --path.`
- Destino gravado: `{caminho}: caminho de backup gravado.`
- Cópia feita: `{caminho}: backup atualizado.`
- Pausado: `{caminho}: backup pausado.`
- Continuado: `{caminho}: backup retomado.`
- Removido: `{caminho}: backup removido do registro.`
- Atualizado: `...{pasta-imediata}/{arquivo} atualizado no destino.`
- Zumbi ou excluído: `...{pasta}/{arquivo} não existe mais na origem e foi {mantido no destino|excluído no destino}.`
- Falha: `...{pasta}/{arquivo} não pôde ser copiado para o destino: {erro}`
- Totais: `totais: {x} arquivos verificados, {y} arquivos atualizados, {z} arquivos {apagados|zumbis}, {e} arquivos com erro de transferência.`
- Filho quiet: `WARN {caminho}: repositório filho sem configuração de backup.`
- Agenda ligada: `O agendamento de backup no bloqueio do Windows está ligado.`
- Agenda desligada: `O agendamento de backup no bloqueio do Windows está desligado.`
- Fora do Windows: `O agendamento de backup está disponível no Windows.`
- `list`: `BK backup: nenhum, em dia, atrasado, pausado`
- `view`: `nenhum`, `ativo {destino}`, `atrasado {destino}`, `pausado {destino}`

## Fora de escopo

- Alias `sync`.
- Backup de pasta que o repols não gerencia.
- Agendamento no Linux, no logoff ou no desligamento.
- Envio pela API do Google Drive. A cópia é local.
- Cópia de `.git` ou de `node_modules`.
- Backup de mão dupla.
- Índice obrigatório.
- Implementar nesta escrita da spec.

## Requisitos

1. `repols backup <repo>` copia um repo gerenciado já configurado e grava o timestamp.
2. Sem configuração, o terminal pergunta o destino, o `.bkpignore`, a exclusão de sumidos, os filhos e se executa agora.
3. `.git` e `node_modules` não aparecem no destino, em qualquer nível.
4. O pai não copia a árvore do filho. O neto entra na varredura do avô.
5. `.git` arquivo só conta com `gitdir` válido.
6. Input de filho em branco para a configuração.
7. `--quiet` sem `--force` não registra filho novo e mostra `WARN`.
8. `--pause` tira o repo do `--all`. `--continue` devolve.
9. `--unregister` tira a configuração e deixa a pasta de destino.
10. Arquivo sumido da fonte permanece no destino quando a escolha é não apagar.
11. Arquivo alterado só no destino é sobrescrito. A linha é verde, sem `WARN`.
12. `list` mostra `BK` nas quatro cores. `view` mostra a linha `backup`.
13. No Windows, `schedule on` e `schedule off` ligam e desligam a tarefa de bloqueio.
14. `--quiet` não pergunta. Sem terminal, vale o mesmo.

## Resultado esperado

`repols backup infra-local` com destino `G:\Meu Drive\backup\infra-local` copia o pai, pula os filhos e, se o usuário aceitar, registra cada filho no destino do pai mais o caminho relativo. O `list` mostra `BK` verde depois da cópia e vermelho quando a fonte muda. No bloqueio do Windows, se a agenda estiver ligada, roda `repols backup --all`.

## Critérios de aceite

- [ ] `repols backup <repo>` resolve o alvo como o `view` e recusa repo não gerenciado.
- [ ] Sem configuração, o terminal faz as perguntas desta spec e só então oferece executar.
- [ ] `.bkpignore` nasce com `.venv/`, `target/`, `dist/` e `build/` quando ainda não existe.
- [ ] Destino inexistente é criado quando o sistema permite.
- [ ] A cópia seguinte só leva arquivo elegível que mudou.
- [ ] `.git` e `node_modules` não entram no destino, inclusive em subpasta.
- [ ] Filho, inclusive neto com `.git` pasta ou arquivo de `gitdir` válido, fica fora da cópia do pai.
- [ ] `--include-children` registra os filhos com o caminho preenchido. Input em branco para.
- [ ] `--quiet` sem `--force` não registra filho novo e imprime `WARN`.
- [ ] `--delete-missing` apaga no destino o que sumiu da fonte. Sem essa escolha, o arquivo fica.
- [ ] Arquivo mudado só no destino é sobrescrito e a linha é verde, sem `WARN`.
- [ ] Arquivo sem gêmeo na origem aparece em amarelo, como zumbi ou como excluído.
- [ ] Falha de cópia aparece em vermelho com o erro. Os totais saem em azul claro.
- [ ] `--pause`, `--continue`, `--path` e `--unregister` alteram só a configuração, salvo a cópia pedida à parte.
- [ ] `list` e `view` distinguem sem backup, em dia, atrasado e pausado.
- [ ] No Windows, `repols backup schedule on` e `off` criam e removem a tarefa de bloqueio.
- [ ] `--quiet` e a falta de terminal não abrem menu.
- [ ] Testes do crate passam em pasta temporária.
- [ ] `docs/backup_flow.md`, `docs/usuario.md`, `docs/tecnica.md`, `docs/ia.md`, `docs/list_flow.md`, `docs/view_flow.md`, `status.md` e `timeline.md` atualizados na implementação.

## Impacto

- Usuários / operadores: um comando para guardar o repo, inclusive o que não vai ao remoto.
- Arquitetura: módulo `backup`, campos novos no `repols.json`, `.bkpignore` no repo, sigla no `list` e linha no `view`.
- Documentação: fluxo novo e as linhas do `list` e do `view`.

## Arquivos afetados

- `core/src/backup/mod.rs`
- `core/src/cli/mod.rs`
- `core/src/config/mod.rs`
- `core/src/text/en.rs`
- `core/src/text/pt_br.rs`
- `core/src/text/mod.rs`
- `core/src/render/mod.rs`
- `core/src/view/mod.rs`
- `core/src/lib.rs`
- `docs/backup_flow.md`
- `docs/list_flow.md`
- `docs/view_flow.md`
- `docs/usuario.md`
- `docs/tecnica.md`
- `docs/ia.md`
- `docs/readme.md`

## Validações

- [ ] `cargo test` com pastas temporárias para configuração, cópia, exclusão, filho, quiet, pausa e atraso.
- [ ] Ensaio manual de `repols backup` num repo gerenciado, com destino temporário.
- [ ] No Windows, ensaio manual de `schedule on` e `schedule off`.
- [ ] A tarefa agendada em si, no bloqueio real, fica declarada se o ensaio não puder bloquear a estação nesta entrega.

## Riscos

- Destino no Google Drive pode ainda não ter subido à nuvem quando a cópia local termina. A spec cobre a cópia local.
- Arquivo em uso no Windows pode falhar a cópia. A falha aparece e o timestamp só grava se a cópia daquele repo concluiu.
- Comparar conteúdo de árvore grande custa tempo. A primeira passagem pelos dados do sistema de arquivos reduz essa conta.
- Filho gerenciado depois do pai exige a pergunta no backup seguinte.

## Próxima spec

- a definir
