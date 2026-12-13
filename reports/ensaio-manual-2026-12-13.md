# Ensaio manual — 2026-12-13

Specs 07 (`view`), 08 (template governado) e 09 (`template path`).

O release desta máquina está em `core\target\release\repols.exe`. Use um terminal de verdade. Sem terminal não há cor nem menu.

`install`, `update` e `Replace` escrevem em disco. Use uma cópia de repo e uma pasta temporária. Não aponte isso para um repo em uso.

## Spec 07 — `view`

Dá para fazer com os repos já registrados.

- `repols view cast`, `repols show cast` e `repols repo cast` abrem a mesma ficha. Uma linha por célula. `ROOT` em duas colunas, sem `.git`, com o título `ROOT (N folders, M files)`.
- `repols view cast --wrap` e `repols view cast --max-col-width 24` quebram a coluna de valor. Sem essas flags, a célula fica numa linha.
- `repols view cast --fetch` consulta o remoto antes da linha de sincronização.
- Com o terminal mais estreito que 70 colunas, `ROOT` cai para um bloco embaixo do outro.
- Um caminho que não existe fica vermelho, `NOT FOUND`, e pergunta `Exit`, `Remove`, `Maintain`. `Exit` não tira o repo da lista.
- Repo com `.managed-repo` antigo: pergunta amarela `Exit`, `Skip`, `Update`, dizendo de qual versão para qual. O nome fica amarelo.

## Spec 08 — template

Ainda não há `core/template/` nem remoto. Para o CLI, uma pasta temporária com git, `.template-version` na primeira linha e `template-changes.md` basta. `repols template path <essa-pasta> --reference` grava a chave.

- Sem template, `repols template` imprime `template not found` e o `list` não mostra sigla.
- `repols template` mostra caminho, versão, commit curto e remoto. Árvore suja, ou commit novo sem subir `.template-version`, avisa em amarelo.
- Remoto mais novo: menu `Exit`, `Skip`, `Pull`. `--pull` traz sem perguntar. `--quiet` só informa. `--quiet --pull` traz.
- `repols list`: sigla depois do git (`T`, `T^`, `T?`, `T!`). `T^` e `T?` amarelos. A legenda só aparece se algum repo tiver sigla.
- `repols view <repo>`: a linha de template e, no fim, a pergunta. `Don't ask again` guarda a recusa da versão atual. `Exit` não grava. `Implement` ou `Update` entrega em `.repols/template/`, sem `.git`.
- `repols template install <repo>` só para quem não tem versão. `update <repo>` só para quem está atrasado ou já tem a entrega. O estado errado aponta o outro comando.
- `update --all` percorre só os atrasados. Quem recusou a versão atual aparece como `SKIP`. `--quiet` nesse lote exige `--force`.
- Uma pasta `.repols/template` sem `.template-version` é recusada.
- Pacote e instalação real continuam fora: dependem do mini-repo em `core/template/`, do `package.sh` e de instalar em `%LOCALAPPDATA%`.

## Spec 09 — `path`

- Pasta que não existe: `repols template path <nova>` copia, com `.git`, e imprime `The template is at ...`.
- Pasta que já tem a estrutura: só muda a referência, mesmo com `--copy`. O conteúdo fica.
- Pasta com outra estrutura: pergunta `Exit` e `Replace`. `Exit` não grava. `Replace` troca o conteúdo, inclusive o `.git`. `--copy` troca sem perguntar.
- `--reference` numa pasta fora da estrutura para com `does not match the template` e não grava. Numa pasta que não existe, `was not found`.
- `--quiet`, quando a pergunta seria necessária, para com `template path with --quiet requires --copy`.
- `repols template path --default` apaga a chave, deixa a pasta customizada no disco e procura atualização na pasta padrão. Se ela não existir, `template not found`.
- `--copy` com `--reference`, `--default` com pasta, `path` sem pasta e `repols template --pull path` terminam em erro.
