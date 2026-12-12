# Spec macro — repols

## Objetivo

Entregar o `repols` (repository ls): uma CLI que dá uma visão global dos repositórios git locais assistidos por IA. Ela gerencia um conjunto de repositórios marcados por um arquivo `.managed-repo`, lê o estado de cada um (git, tasks, última atualização) e mostra tudo numa lista alinhada ao terminal.

Esta é a spec de índice. O escopo detalhado vive nas specs filhas. Em conflito, `spec-root.md` prevalece.

## Dependências

- Relação com `spec-root.md`: concretiza o propósito do projeto em `/core`, sem alterar a governança da raiz.
- Notas de desenho (não normativas, mas fonte do escopo): `ideas/contrato-managed-repo.md`, `ideas/visual-terminal.md`, `ideas/pesquisa-arquivos-de-agente.md`.
- Specs anteriores: nenhuma.

## Stack (decisão)

- Linguagem: **Rust**, como nos irmãos `table-cli` e `repo2md`.
- Crates: `clap` (CLI), `crossterm` (tamanho do terminal e cores), `unicode-width` (alinhamento de nomes), `serde` + `serde_json` (config), `toml` (`.managed-repo`), `dirs` (pasta de config).
- Leitura do git: chamando o binário `git` via `std::process` (porcelain estável). Não usar libgit2 nesta versão.
- Essas escolhas são o padrão adotado; mudança exige nota explícita antes de implementar.

## Escopo (visão geral)

- Modelo de domínio e configuração do repols, com o esqueleto da CLI e a ajuda (spec 01).
- Formato, leitura e escrita-única do `.managed-repo`, com versão e detecção de atualização (spec 02).
- `init`, tabela de compatibilidade, registro no config, procura recursiva e `update` (spec 03).
- Coleta de git, contagem de tasks e cálculo de status (spec 04).
- Comando `list` e renderização alinhada ao terminal (spec 05).
- Scripts de produto (build, teste, instalação) e validação (spec 06).

## Fora de escopo

- Escrita da seção 2 do `.managed-repo` depois da criação. O `update` troca só a seção 1. A seção 2 fica com o usuário do repo ou a IA dele.
- `pull`, `commit`, ou escrita de conteúdo em repositórios gerenciados.
- Status subjetivo calculado pela ferramenta (fica para versão futura; ver spec 04).

## Ordem de implementação

1. spec 01 — núcleo, domínio, config e esqueleto da CLI.
2. spec 02 — `.managed-repo`.
3. spec 04 — coleta de git, tasks e status (não depende de `init`).
4. spec 05 — `list` e render.
5. spec 03 — `init`, compatibilidade, procura e `update`.
6. spec 06 — scripts e validação.

A spec 03 vem depois de `list` porque os irmãos já existentes servem de teste: dá para listar antes de inicializar.

## Resultado esperado

Um binário `repols` que:

- sem parâmetros, mostra a ajuda;
- com `list`, mostra os repositórios gerenciados, alinhados e coloridos, conforme `ideas/visual-terminal.md`;
- com `init` e a procura, marca repositórios novos sem destruir regras existentes;
- com `update`, atualiza as regras do `.managed-repo` quando a versão diverge.

## Critérios de aceite

- [x] As seis specs filhas foram implementadas e movidas para `specs/done/`.
- [x] `cargo test` verde em `/core`.
- [x] Documentação atualizada (`status.md`, `timeline.md`).

## Impacto

- Usuários / operadores: uma visão única do parque de repositórios locais.
- Arquitetura: CLI Rust em `/core`, domínio separado de IO (git, FS, terminal) pelas bordas.
- Documentação: specs filhas, manuais em `docs/` quando a implementação fechar.

## Arquivos afetados

- `core/` (projeto Rust, criado na spec 01).
- `specs/to-do/` → `specs/done/` conforme concluir.

## Validações

- [x] Cada spec filha tem seus próprios critérios de aceite validados. O que não deu para executar está no relatório em `reports/`.

## Riscos

- Escrever em `AGENTS.md`/arquivos de agente de terceiros é sensível: mitigado por "só acrescentar, nunca apagar" (spec 03).
- Diferenças de terminal (largura, suporte a cor): mitigado por medir a largura e degradar as barras (spec 05).

## Próxima spec

- Nenhuma. O ciclo inicial está em `specs/done/`.
