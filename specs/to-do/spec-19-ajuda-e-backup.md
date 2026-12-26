# Spec 19 — Ajuda do comando e escolha de backup

## Objetivo

`repols <comando> --help` passa a bastar para usar aquele comando. `repols list --backup` mostra os repositórios que já têm backup. `repols backup add` configura um repo, e `repols backup add --decide` pergunta, um a um, quais repos sem backup terão backup.

## Dependências

- Relação com `spec-root.md`: a visão global inclui o estado do backup; a ajuda de cada comando é a porta de quem usa o programa.
- Specs anteriores: `spec-05` (`list`), `spec-07` (`view`), `spec-11` (`backup`, `BK` e linha `backup`), `spec-15` (pasta atual).
- Norma de comando: `rules.md`, modos passivo e ativo. Tela: `rules-ui-ux.md`.
- Pré-requisitos técnicos: nenhum além do `backup` já implementado.

## Decisões confirmadas (2026-12-26)

- `repols <comando> --help` mostra as opções daquele comando e o necessário para usá-lo sozinho.
- A ajuda de todos os comandos e subcomandos entra nesta spec.
- `repols list --backup` mostra os repositórios que já têm backup.
- `repols backup add --decide` percorre os repos sem backup e pergunta, um a um, quais terão backup.
- No sim do `--decide`, abre a configuração atual daquele repo: destino, `.bkpignore`, sumidos, filhos e se executa agora.
- `repols backup add` sem `--decide` e sem repo para e mostra o uso. Com um repo, configura esse repo.
- A ajuda do `backup` mostra os comandos que já existem: configurar, `--path`, `--unregister` e `--pause`.
- A implementação espera o sim.

## Escopo

### Ajuda

- Vale para cada comando de `repols --help` e para cada subcomando, inclusive `category add`, `backup schedule`, `backup add`, `template install`, `template update` e `template path`.
- A ajuda do comando lista os argumentos, as flags e os subcomandos daquele comando, com texto no idioma da config.
- Argumento sem texto, ou ainda em inglês com a config em `pt-br`, ganha texto. Isso inclui `[PATH]` de `init`, `update` e `scan`, e `[TARGET]` de `backup` e `archive`.
- A ajuda traz exemplos suficientes para o uso principal daquele comando.
- `--no-color` continua na ajuda do comando. `--install-path` e `--install-git` continuam só em `repols --help`.
- `repols --help` continua a lista geral dos comandos.
- A ajuda do `list` cita `--backup`.
- A ajuda do `backup` cita:
  - `repols list` e o `BK`, e `repols list --backup`
  - `repols view <repo>` e a linha `backup`
  - `repols backup <repo>` para configurar ou copiar
  - `repols backup add <repo>` e `repols backup add --decide`
  - `--path`, `--unregister`, `--pause`, `--continue`, `--all` e `schedule`
- Os textos da ajuda são proposta. O usuário corrige o que não estiver certo.

### `list --backup`

- `repols list --backup` usa a mesma linha, a mesma ordem e a mesma legenda do `list`.
- Entram só os repositórios com backup configurado: em dia, atrasado ou pausado.
- Ficam de fora os que estão sem backup.
- `--backup` combina com `--sort`, `--category` e `--fetch`.
- Sem nenhum backup configurado, a lista não traz linha de repo e diz que nenhum repositório tem backup.

### `backup add`

- `repols backup add <repo>` configura o backup daquele repo com o mesmo fluxo de configuração da spec 11. Não copia, salvo a pergunta final de executar agora.
- Sem alvo, dentro da pasta registrada, `repols backup add` usa esse repo, como a spec 15.
- `repols backup add` sem `--decide` e sem repo, fora de uma pasta registrada, para e mostra o uso.
- Repo que já tem backup: `add` para e diz que o backup já existe. Trocar o destino continua em `--path`.
- O alvo resolve como no `view`.

### `backup add --decide`

- Percorre os repositórios gerenciados vivos que ainda não têm backup, na ordem padrão do `list`.
- Arquivado fica de fora.
- Para cada um, pergunta se aquele repo terá backup. O menu é `Exit`, `No`, `Yes`. O destaque começa em `Exit`.
- `Yes` abre a configuração atual daquele repo: destino, `.bkpignore`, sumidos, filhos e se executa agora.
- `No` pula esse repo e segue para o próximo.
- `Exit` e Esc param. O que já foi gravado permanece.
- Sem repo sem backup, diz que não há repositório sem backup e sai 0.
- `--decide` com um repo é erro.
- `--decide` exige terminal. `--quiet`, ou a falta de terminal, para e pede o terminal.
- No primeiro registro de backup, a pergunta de agenda da spec 11 continua valendo.

### Modos

- Passivo: `list --backup` só mostra. `backup add --decide` pergunta. `backup add <repo>` usa a configuração perguntada da spec 11.
- Ativo: as flags da spec 11 continuam gravando sem pergunta quando acompanham `backup add <repo>`.
- `--quiet` nunca pergunta.

## Fora de escopo

- Ação de ligar ou desligar backup em cada linha do `list`.
- Trocar a cor do `BK` por texto na lista.
- Mudar a cópia, o `.bkpignore`, o `--all` ou a agenda da spec 11.
- Implementar nesta escrita da spec.
- A combinação `--default` com `--path` da spec 10.

## Requisitos

1. `repols <comando> --help` descreve aquele comando, com argumentos preenchidos, flags, subcomandos e exemplos do uso principal.
2. Nenhum argumento da ajuda do comando fica sem texto. Com a config em `pt-br`, esse texto está em português.
3. A ajuda do `backup` diz como ver quem tem backup e como configurar, pausar e tirar a configuração.
4. `repols list --backup` mostra só quem já tem backup configurado.
5. `repols backup add <repo>` configura esse repo e não copia, salvo a pergunta de executar agora.
6. `repols backup add` sem `--decide` e sem repo, fora de pasta registrada, para e mostra o uso.
7. `repols backup add --decide` pergunta um a um pelos repos sem backup. O sim abre a configuração atual.
8. `--quiet` e a falta de terminal não abrem o `--decide`.
9. Testes do crate passam.
10. `docs/usuario.md`, `docs/list_flow.md`, `docs/backup_flow.md`, `docs/saida_flow.md`, `docs/tecnica.md`, `docs/ia.md`, `rules-ui-ux.md`, `status.md` e `timeline.md` atualizados na implementação.

## Resultado esperado

Quem abre `repols backup --help` vê como listar quem já tem backup, como configurar um repo e como pausar ou tirar a configuração. `repols list --backup` mostra só os que já têm backup. `repols backup add --decide` pergunta, um a um, pelos que ainda não têm.

## Critérios de aceite

- [ ] Cada `repols <comando> --help` e cada ajuda de subcomando cumprem os requisitos 1 e 2.
- [ ] `repols backup --help` cita `list`, `list --backup`, `view`, `backup add`, `--path`, `--unregister` e `--pause`.
- [ ] `repols list --backup` omite repo sem backup e inclui em dia, atrasado e pausado.
- [ ] `repols list --backup --category <cat>` combina os dois filtros.
- [ ] `repols backup add <repo>` configura e não copia antes da pergunta de executar agora.
- [ ] `repols backup add` sem alvo e sem `--decide`, fora de pasta registrada, para e mostra o uso.
- [ ] `repols backup add --decide` pergunta na ordem do `list`. `No` pula. `Yes` configura. `Exit` para.
- [ ] `--quiet` com `--decide` para sem perguntar.
- [ ] Testes do crate passam.
- [ ] Documentação da implementação atualizada.

## Impacto

- Usuários / operadores: a ajuda de cada comando basta para o uso; o backup ganha lista filtrada e escolha um a um.
- Arquitetura: textos de ajuda, filtro no `list` e subcomando `backup add`.
- Documentação: ajuda, `list` e `backup`.

## Arquivos afetados

- `core/src/cli/mod.rs`
- `core/src/text/en.rs`
- `core/src/text/pt_br.rs`
- `core/src/text/mod.rs`
- `core/src/backup/mod.rs`
- `docs/usuario.md`
- `docs/list_flow.md`
- `docs/backup_flow.md`
- `docs/saida_flow.md`
- `docs/tecnica.md`
- `docs/ia.md`
- `rules-ui-ux.md`
- `status.md`
- `timeline.md`

## Validações

- [ ] `cargo test --offline` cobre ajuda, `list --backup`, `backup add` e `--decide` com pastas temporárias.
- [ ] Ensaio manual de `repols backup --help`, `repols list --help`, `repols list --backup` e `repols backup add --decide`.

## Riscos

- Ajuda longa demais deixa de ser lida. Os exemplos ficam no uso principal de cada comando.
- `--decide` numa lista grande pergunta muito. `Exit` para e o que já foi gravado permanece.
- Textos desta spec são proposta.

## Próxima spec

- a definir
