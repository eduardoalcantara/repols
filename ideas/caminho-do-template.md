# Caminho customizado do mini-repo

Nota de 2026-12-13. Virou `specs/to-do/spec-09-caminho-do-template.md`. A spec manda. Esta nota guarda a conversa.

## Decidido

- Definir outro lugar para o mini-repo tem modo passivo e ativo.
- Passivo, sem `--copy` e sem `--reference`: pasta ausente copia, porque a referência não tem o que apontar; pasta com a mesma estrutura só muda a referência; pasta com outra estrutura pergunta.
- Ativo: `--copy` copia ou substitui sem perguntar. `--reference` só muda a referência quando a pasta tem a estrutura do mini-repo. Sem essa estrutura, `--reference` para e não grava a chave: outro modelo quebraria a comparação de versões. Os dois, numa pasta que já tem a estrutura, só mudam a referência.
- Voltar à pasta padrão é outro parâmetro. No Windows essa pasta é `%LOCALAPPDATA%\repols\template`. No Linux, `~/.local/share/repols/template`.
- A cópia inclui o `.git`.
- Ao voltar à pasta padrão, o repols procura atualização nela. Essa pasta pode ter ficado para trás por falta de uso. A procura é a mesma de `repols template`: `git ls-remote` contra o HEAD. Remoto mais novo segue o menu que já existe (`Exit`, `Skip`, `Pull`). `--pull` traz com `git pull --ff-only`. `--quiet`, ou sem terminal, só informa.
- Os parâmetros são `repols template path <dir>`, `--copy`, `--reference` e `--default`.
- Se a pasta indicada já existe e tem a mesma estrutura do mini-repo em uso, o repols só muda a referência. A comparação é de presença dos caminhos, como na detecção do template. O conteúdo dos arquivos não entra.
- Se a pasta indicada já existe e não tem essa estrutura, o repols pergunta. `Replace` substitui o conteúdo com a mesma cópia, com `.git`. `Exit` cancela a troca de referência. Não há opção de apontar para essa pasta: outro modelo quebraria a comparação de versões.
- `--reference` numa pasta que não existe para. O texto é `{path} was not found.`
- `--reference` numa pasta fora da estrutura para. O texto é `{path} does not match the template.`
- `--default` apaga a chave `template` e deixa a pasta customizada no disco. Em seguida procura atualização na pasta padrão.
- `--quiet`, ou a falta de terminal, não pergunta. Se a pergunta seria necessária, o comando para com `template path with --quiet requires --copy`.

## Textos

`{path} does not match the template. Do you want to: `

Menu: `Exit`, `Replace`.
