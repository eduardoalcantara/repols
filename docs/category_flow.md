# CATEGORY_FLOW — categorias dos repositórios

## Relação

O campo está em [`managed_repo_flow.md`](managed_repo_flow.md). O `init` grava o campo em [`init_flow.md`](init_flow.md). A lista agrupa em [`list_flow.md`](list_flow.md).

## Registro

As categorias moram no mapa `categories` do `repols.json`. A chave é o nome. O valor é a pasta.

`repols category add <cat> <path>` grava o nome e a pasta. A pasta precisa existir. Nome repetido para e aponta `repols category <cat> --path`.

`repols category <cat> --path <novo>` troca só o caminho gravado. Não move pasta e não altera o `category` dos repositórios. Categoria não registrada para.

`repols category` sem argumento lista o nome e o caminho, em ordem alfabética do nome. Sem categoria registrada, diz `No category is registered.`

Só vale a categoria registrada, em qualquer nível de pasta. O caminho registrado não infere o campo do repositório.

## Init

`repols init --category <cat>` grava essa categoria. A categoria precisa estar registrada.

Sem `--category`, no terminal, depois da pergunta do git e antes do registro, pergunta `Which category does this repository belong to?`. O menu traz as categorias registradas, `Skip` e `Exit`. `Skip` deixa `category` vazio. `Exit` e Esc param antes de registrar.

Sem categoria registrada, o `init` não pergunta e o campo nasce vazio.

Fora do terminal, sem `--category`, a pergunta aparece, o campo nasce vazio e o registro segue.

O `scan` e o `init` dos filhos chamam `init_with` e o campo nasce vazio.

Arquivo que já existe não tem o `category` reescrito.
