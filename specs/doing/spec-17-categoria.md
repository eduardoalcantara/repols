# Spec 17 — Categoria

## Objetivo

O repols passa a conhecer a categoria de cada repositório. A categoria mora no campo `category` do `.managed-repo`. As pastas de categoria, como `objects`, `devices` e `software`, entram no config com `repols category add`. A lista ordena e filtra por essa categoria.

## Dependências

- Relação com `spec-root.md`: a visão global dos repositórios locais passa a respeitar as categorias do disco.
- Specs anteriores: `spec-02` (`.managed-repo`), `spec-03` (`init`), `spec-05` (`list`).
- Norma de comando: `rules.md`, modos passivo e ativo.
- Pré-requisitos técnicos: `repols.json`. Campo novo na seção 2 do `.managed-repo`.

## Decisões confirmadas (2026-12-26)

- Spec primeiro. A implementação espera o sim desta spec.
- O campo no `.managed-repo` se chama `category`.
- A ordenação usa a flag que a lista já tem: `--sort category`.
- Com `--sort category`, a lista mostra um cabeçalho de grupo por categoria e as linhas abaixo.
- `repols category add <cat> <path>` registra a categoria e a pasta dela no `repols.json`.
- Para mudar o caminho depois: `repols category <cat> --path <novo>`.
- Repo sem `category` aparece no fim, num grupo sem categoria.
- Só vale a categoria que o usuário registrou com `category add`, em qualquer nível de pasta.
- No `init`, `--category <cat>` grava o campo. Sem o parâmetro, o terminal pergunta. A pessoa pode ignorar a pergunta. Depois a IA ou a pessoa preenche o campo.
- Os grupos de `--sort category` seguem a ordem alfabética do nome. O grupo sem categoria fica por último, com o cabeçalho `no category` / `sem categoria`.

## Escopo

### Campo

- A seção 2 do `.managed-repo` ganha `category`. Vazio significa sem categoria.
- Arquivo antigo sem o campo continua legível. O campo ausente vale vazio.
- A leitura tolera o campo vazio. A lista usa o texto gravado.
- O `init` grava `category` na criação quando a pessoa passou `--category` ou respondeu a pergunta.
- Depois da criação, o repols não reescreve `category`. A IA ou a pessoa edita o arquivo.

### Registro de categorias

- `repols category add <cat> <path>` grava o nome e a pasta no `repols.json`.
- `<path>` precisa existir e ser pasta. Nome repetido para e aponta `repols category <cat> --path`.
- `repols category <cat> --path <novo>` troca só o caminho gravado. Não move pasta e não altera o `category` dos repositórios.
- `repols category` sem argumento lista as categorias registradas e os caminhos.
- Categoria não registrada não entra no menu do `init` e não serve para `--category` nem para `--category` do `init`.

### Init

- `repols init --category <cat>` grava essa categoria. A categoria precisa estar registrada.
- Sem `--category`, no terminal, depois das perguntas que o `init` já faz e antes do registro, pergunta a categoria. O menu traz as categorias registradas, `Skip` e `Exit`.
- `Skip` deixa `category` vazio e segue. `Exit` e Esc param antes de registrar.
- Sem categoria registrada, o `init` não pergunta e o campo nasce vazio.
- Fora do terminal, sem `--category`, a pergunta aparece, o campo nasce vazio e o registro segue.
- `--quiet` vale o mesmo que a falta de terminal.
- O `scan` e o `init` dos filhos continuam sem essa pergunta. O campo nasce vazio.

### Lista

- `repols list --sort category` ordena pelos grupos de categoria. Dentro do grupo, vale a ordem padrão `updated`.
- Cada grupo começa com o nome da categoria. O grupo sem categoria vem por último.
- `repols list --category <cat>` mostra só os repositórios cujo `category` é esse nome.
- `--category` e `--sort` combinam. `--sort category` com `--category` mostra um grupo só.
- Categoria desconhecida em `--category` para e diz que ela não está registrada.
- Sem `--sort category`, a lista continua como hoje, sem cabeçalho de grupo.
- `--sort` continua aceitando `updated`, `name` e `status`, e agora também `category`. Vários campos seguem separados por vírgula.

## Fora de escopo

- Inferir a categoria pelo caminho da pasta.
- Mover repositório quando o caminho da categoria muda.
- Preencher `category` nos repositórios que já estão gerenciados.
- Mostrar a categoria na ficha do `view`.
- Categoria no `scan`, no `backup --all` e no `archive`.
- A flag `--order`.

## Requisitos

1. `.managed-repo` novo aceita `category`. Arquivo sem o campo lê como vazio.
2. `repols category add <cat> <path>` registra nome e pasta. Pasta ausente para.
3. `repols category <cat> --path <novo>` troca o caminho gravado.
4. `repols category` lista o que está registrado.
5. `repols init --category <cat>` grava o campo. Categoria não registrada para.
6. Sem `--category`, o `init` no terminal pergunta, e `Skip` deixa o campo vazio.
7. `repols list --sort category` agrupa com cabeçalho. Sem categoria fica no último grupo.
8. `repols list --category <cat>` filtra por esse nome.
9. `--quiet` e a falta de terminal não inventam categoria.
10. Textos da tela entram em `en` e `pt-br`.

## Resultado esperado

`repols category add software R:\repos\software` registra a pasta. `repols init --category software` grava `category = "software"`. `repols list --sort category` mostra o cabeçalho `software` e as linhas desse grupo. `repols list --category software` mostra só esses repositórios. Repo sem categoria aparece no grupo final.

## Critérios de aceite

- [x] Campo `category` lido e gravado no `.managed-repo`.
- [x] `category add`, `category` e `category <cat> --path` gravam e listam o config.
- [x] `init --category` e a pergunta com `Skip` cobertos por teste.
- [x] `list --sort category` mostra cabeçalho e o grupo sem categoria no fim.
- [x] `list --category <cat>` filtra.
- [x] Testes do crate passam em pasta temporária.
- [x] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: a lista passa a respeitar as pastas de categoria do disco.
- Arquitetura: config ganha o mapa de categorias. A lista ganha filtro e agrupamento. O `init` ganha parâmetro e pergunta.
- Documentação: `usuario.md`, `list_flow.md`, `init_flow.md`, `managed_repo_flow.md` e um fluxo novo de categoria.

## Arquivos afetados

- `specs/doing/spec-17-categoria.md`
- `specs/to-do/readme.md`
- `status.md`
- `timeline.md`
- Na implementação: `core/src/managed/mod.rs`, `core/src/config/mod.rs`, `core/src/cli/mod.rs`, `core/src/text/en.rs`, `core/src/text/pt_br.rs`, `core/src/render/mod.rs`, `docs/`

## Validações

- [x] `cargo test --offline` com pasta temporária: campo ausente, `add`, `--path`, `init --category`, `Skip`, `--sort category` e `--category`.
- [ ] Ensaio manual de `category add`, `init` e `list`.

## Riscos

- Categoria no arquivo e pasta no config podem divergir. Mitigação: a lista agrupa pelo campo `category`. O caminho registrado serve ao `init` e à troca de pasta, sem inferir o campo.
- `scan` inicia vários repos sem pergunta. Mitigação: o campo nasce vazio e a pessoa ou a IA preenche depois.
- Nome de categoria com espaço ou maiúscula. Mitigação: o nome gravado é o que a pessoa passou; a comparação da lista é exatamente esse texto.

## Próxima spec

- a definir
