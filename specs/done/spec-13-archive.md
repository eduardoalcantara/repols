# Spec 13 — Arquivo de repositórios

## Objetivo

Tirar um repositório gerenciado da lista viva sem perder o gerenciamento. `repols archive` mostra os arquivados, `repols archive <repo>` move o repo para a pasta de arquivados e `repols archive <repo> --unarchive` devolve o repo.

## Dependências

- Relação com `spec-root.md`: a visão global passa a separar repositório vivo e repositório arquivado.
- Specs anteriores: `spec-01` (config), `spec-05` (`list`), `spec-07` (`view` e resolução do alvo).
- Ideia de origem: `ideas/organizacao-repos-refs.md`. A spec manda.
- Regra "Modos ativo e passivo do CLI" em `rules.md`.
- Pré-requisitos técnicos: a pasta de arquivados é um caminho local. Esta spec não fixa esse caminho.

## Decisões confirmadas (2026-12-22)

- Comando: `repols archive`.
- Sem argumento, lista os arquivados com as mesmas colunas de `repols list`.
- `repols archive <repo>` arquiva. `repols archive <repo> --unarchive` desarquiva.
- A flag de volta é `--unarchive`. `--no-archive` neste CLI já significaria "não arquivar", no mesmo feitio de `--no-color` e `--no-git`. `--unarchive` nomeia a ação inversa e evita essa leitura.
- `archive --path <pasta>` grava a pasta. Sem `<pasta>`, o terminal pede o caminho.
- Sem pasta gravada, arquivar chama a mesma função de `--path`.
- Confirmação: `Do you confirm to send {repo} to the archive folder?`
- No `list`, depois dos repos vivos: `there are more {n} repo{s} archived not shown in this list.`
- Só repo gerenciado. O gerenciamento permanece. O repo sai de `list` e entra na lista de arquivados.
- Textos desta spec são proposta. O usuário corrige o que não estiver certo.

## Escopo

### Comando

- `repols archive` lista os repositórios arquivados, com as mesmas colunas de `repols list`.
- `repols archive <repo>` move o repo para a pasta de arquivados, mantém o gerenciamento e tira o repo de `list`.
- `repols archive <repo> --unarchive` devolve o repo ao caminho de origem, se esse caminho estiver livre. Se estiver ocupado, para e diz o motivo.
- `repols archive --path <pasta>` grava ou troca a pasta de arquivados.
- `repols archive --path` sem pasta, no terminal, pede o caminho.
- Sem pasta gravada, `repols archive <repo>` chama essa mesma pergunta de `--path` e só então segue.
- O alvo resolve como no `view`: nome, caminho ou pedaço final. Mais de um resultado lista os caminhos e para.
- Repo fora do registro para com a mesma frase do `view`.
- Repo já arquivado não arquiva de novo.
- `--unarchive` em repo que não está arquivado para.
- `--unarchive` com `--path` é erro.
- A pasta de arquivados, se não existir, é criada quando o sistema permite.
- O `repols.json` guarda a pasta de arquivados e, em cada repo arquivado, o caminho de origem.

### `list`

- `repols list` continua mostrando só os não arquivados.
- Se houver arquivado, a linha depois da lista é `there are more {n} repo{s} archived not shown in this list.`
- `{n}` é a quantidade. `{s}` entra quando `{n}` é diferente de 1. Com 1, a frase fica `there are more 1 repo archived not shown in this list.`
- Sem arquivado, a linha não aparece.

### Modos

- Passivo: arquivar pergunta `Do you confirm to send {repo} to the archive folder?` com menu `Exit`, `No`, `Yes`, destaque inicial em `Exit`.
- Sem pasta, o passivo pede o caminho antes da confirmação.
- Ativo: `--force` arquiva sem a pergunta de confirmação. Sem pasta e sem `--path`, `--force` não inventa caminho.
- `--quiet` nunca pergunta. Sem pasta, `--quiet` para e pede `--path`. Sem `--force`, `--quiet` não arquiva.
- Sem terminal, vale o mesmo que `--quiet`.
- `--quiet --force` arquiva sem pergunta, se a pasta já estiver gravada.
- Desarquivar no terminal pergunta `Restore {repo} from the archive?` com o mesmo menu. `--force` desarquiva sem pergunta.

### Flags

- `--unarchive`
- `--path <pasta>`
- `--force`
- `--quiet`
- `--no-color`, global, como nos outros comandos.
- Valor com espaço: `--path R:\archive`. `--path=R:\archive` também vale.

## Textos propostos

Inglês:

- Confirmação: `Do you confirm to send {repo} to the archive folder?`
- Pasta: `Archive path: `
- Sem pasta no quiet: `archive path is not set. Use --path.`
- Pasta gravada: `Archive path saved.`
- Arquivado: `{repo} archived.`
- Já arquivado: `{repo} is already archived.`
- Confirmação de volta: `Restore {repo} from the archive?`
- Desarquivado: `{repo} restored.`
- Não arquivado: `{repo} is not archived.`
- Origem ocupada: `{caminho} already exists.`
- Lista de arquivados vazia: `No archived repositories.`
- Linha do `list`: `there are more {n} repo{s} archived not shown in this list.`
- Quiet sem force: `--quiet requires --force.`

`pt-br`:

- Confirmação: `Confirma enviar {repo} para a pasta de arquivados?`
- Pasta: `Pasta de arquivados: `
- Sem pasta no quiet: `a pasta de arquivados não está definida. Use --path.`
- Pasta gravada: `Pasta de arquivados gravada.`
- Arquivado: `{repo} arquivado.`
- Já arquivado: `{repo} já está arquivado.`
- Confirmação de volta: `Restaurar {repo} do arquivo?`
- Desarquivado: `{repo} restaurado.`
- Não arquivado: `{repo} não está arquivado.`
- Origem ocupada: `{caminho} já existe.`
- Lista de arquivados vazia: `Nenhum repositório arquivado.`
- Linha do `list`: `há mais {n} repo{s} arquivado{s} fora desta lista.`
- Quiet sem force: `--quiet exige --force.`

No `pt-br`, `{s}` de `repo{s}` e de `arquivado{s}` entra quando `{n}` é diferente de 1.

## Fora de escopo

- Implementar nesta escrita da spec.
- Fixar o caminho da pasta de arquivados.
- Spec 12, discos, pastas de `R:` e cache.
- Spec 11 de backup.
- Apagar o repositório.
- Tirar o `.managed-repo`.
- Fechar a spec 11 ou a spec 12.

## Requisitos

1. `repols archive` lista os arquivados com as mesmas colunas de `repols list`.
2. `repols archive <repo>` move o repo, mantém o gerenciamento e tira o repo de `list`.
3. Sem pasta gravada, o comando pede o caminho pela função de `--path`.
4. `--path` sem pasta, no terminal, pede o caminho. Com pasta, grava.
5. `--unarchive` devolve o repo ao caminho de origem quando esse caminho está livre.
6. `list` mostra a linha dos arquivados só quando houver ao menos um.
7. `--quiet` sem `--force` não arquiva e não desarquiva.
8. Sem confirmação, o repo permanece onde está.

## Resultado esperado

`repols archive infra-local` pede a pasta se ainda não houver, confirma e move o repo. `repols list` deixa de mostrá-lo e informa quantos arquivados ficaram de fora. `repols archive` mostra o repo arquivado. `repols archive infra-local --unarchive` devolve o repo ao caminho de origem.

## Critérios de aceite

- [x] `repols archive` lista só arquivados, com as colunas de `list`.
- [x] `repols archive <repo>` resolve o alvo como o `view` e recusa repo não gerenciado.
- [x] Sem pasta, o terminal pede o caminho. `--quiet` sem pasta para e pede `--path`.
- [x] Sem confirmação, ou com `--quiet` sem `--force`, o repo não se move.
- [x] Com confirmação, ou com `--force`, o repo vai para a pasta de arquivados e some de `list`.
- [x] `list` mostra a linha dos arquivados com a quantidade certa.
- [x] `--unarchive` devolve o repo. Caminho de origem ocupado interrompe.
- [x] `--quiet` e a falta de terminal não abrem menu.
- [x] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: um comando para guardar repo fora da lista viva, com volta.
- Arquitetura: o `repols` ganha `archive`, campos no `repols.json` e uma linha no `list`.
- Documentação: na implementação, `docs/usuario.md`, `docs/tecnica.md`, `docs/ia.md`, `docs/list_flow.md` e o fluxo desta área.

## Arquivos afetados

- `specs/to-do/spec-13-archive.md`
- `ideas/organizacao-repos-refs.md`
- `specs/to-do/readme.md`
- `status.md`
- `timeline.md`
- Na implementação: `core/src/cli/`, `core/src/config/`, `core/src/text/`, `docs/usuario.md`, `docs/tecnica.md`, `docs/ia.md`, `docs/list_flow.md`

## Validações

- [x] Testes em pasta temporária para listar, arquivar, desarquivar, `--path`, quiet e origem ocupada.
- [x] Ensaio manual de `repols archive` num repo gerenciado, com pasta temporária.
- [x] Conferir que `list` omite o arquivado e mostra a linha da quantidade.

## Riscos

- Mover repo com arquivo aberto no Windows pode falhar. A falha aparece e o registro só muda se a pasta chegou ao destino.
- Caminho de origem ocupado no desarquivar. Mitigação: parar e não sobrescrever.
- Pasta de arquivados ainda sem caminho fixo. Mitigação: `--path` e a pergunta no primeiro uso.

## Próxima spec

- Spec 11 de backup, já em `specs/to-do/spec-11-backup.md`.
- Spec 12 do volume, já em `specs/to-do/spec-12-volume-refs.md`.
