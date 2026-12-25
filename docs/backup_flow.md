# BACKUP_FLOW — cópia de repositório gerenciado

## Relação

| Documento | Papel |
|---|---|
| [`list_flow.md`](list_flow.md) | Sigla `BK` e legenda |
| [`view_flow.md`](view_flow.md) | Linha `backup` da ficha |
| [`lang_flow.md`](lang_flow.md) | Textos `en` e `pt-br` |

O alvo resolve como no `view`.

## Visão geral

1. `Command::Backup` entrega o pedido a `backup::run`. Sem alvo, sem `--all` e sem `schedule`, dentro da pasta de um repo registrado, usa esse repo. `.` e `..` resolvem como no `view`. `schedule on` e `schedule off` não recebem repo nem outra flag de backup. `--all` e `schedule` sem alvo ficam de fora da pasta atual.
2. Sem configuração, no terminal e sem `--quiet`, `configure` pede o destino, cria `.bkpignore` se faltar, pergunta se apaga sumidos e varre filhos. A linha de `.bkpignore` criado sai em azul (`94`). Cada pergunta começa com linha em branco. O menu vem na linha seguinte à pergunta. A config é gravada em seguida. No primeiro backup do `repols.json`, pergunta se agenda o bloqueio do Windows. No fim pergunta se executa agora.
3. `--path`, `--delete-missing`, `--no-delete-missing`, `--include-children` e `--no-include-children` gravam a escolha e não copiam.
4. `repols backup <repo>` já configurado copia. `--all` copia cada backup configurado e não pausado.
5. A cópia leva só arquivo elegível que mudou. `.git` e `node_modules` nunca entram. Pasta com `.git` próprio abaixo da raiz fica de fora do pai. `.gitignore` não exclui. `.bkpignore` segue as regras do `.gitignore`.
6. Arquivo sumido da fonte aparece em amarelo. Sem `delete_missing`, a linha diz que foi mantido. Com `delete_missing`, diz que foi excluído. Arquivo gravado no destino sai em verde, com a pasta imediata e o nome, sem `WARN`. Falha de cópia sai em vermelho com o erro. O fim traz totais em azul claro. No terminal, mais de um segundo sem linha abre uma linha nova e imprime um ponto por segundo.
7. Filho gerenciado novo, no quiet sem `--force`, gera `WARN` e não entra. `--quiet --force` registra com o destino do pai mais o caminho relativo.
8. Depois da cópia concluída, `last_ok` grava o instante em segundos. O atraso compara esse valor com o arquivo elegível mais recente da fonte, pulando `.managed-repo`.
9. `--pause` tira o repo do `--all` e da agenda. `--continue` devolve. `--unregister` tira a configuração e deixa a pasta de destino.
10. No Windows, `schedule on` cria a tarefa `repols-backup` com gatilho `SessionLock`, que roda `backup --all --quiet`. `schedule off` remove a tarefa. Fora do Windows, `schedule` para. Se o Agendador recusar com acesso negado, a falha diz para abrir o terminal como administrador e executar `repols backup schedule on`. A config do backup já está gravada.

## `list` e `view`

`BK` fica ao lado do timestamp. Cinza escuro (`90`) sem backup, verde (`32`) em dia, vermelho (`31`) atrasado, amarelo (`93`) pausado. Linha `NOT FOUND` não mostra `BK`. A legenda ganha `BK backup`.

Na ficha, a linha `backup` mostra `none`, `active {destino}`, `outdated {destino}` ou `paused {destino}`. Em `pt-br`: `nenhum`, `ativo`, `atrasado`, `pausado`.

## Textos

- Sem destino no quiet: `{caminho} has no backup path. Use --path.`
- Destino gravado: `{caminho}: backup path saved.`
- Cópia feita: `{caminho}: backup updated.`
- Filho quiet: `WARN {caminho}: child repository has no backup configuration.`
- Atualizado: `...{pasta-imediata}/{arquivo} updated at the destination.`
- Zumbi ou excluído: `...{pasta}/{arquivo} is no longer in the source and was kept at the destination.` ou `deleted at the destination`.
- Falha: `...{pasta}/{arquivo} could not be copied to the destination: {erro}`
- Totais: `totals: {x} files checked, {y} files updated, {z} files {deleted|zombies}, {e} files with transfer error.`
