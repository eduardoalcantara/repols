# RELEASE_FLOW — release local

## Relação

| Documento | Papel |
|---|---|
| [`view_flow.md`](view_flow.md) | Resolução do alvo |
| [`archive_flow.md`](archive_flow.md) | `--path` grava uma pasta comum |
| [`bootstrap_flow.md`](bootstrap_flow.md) | PATH do usuário |
| [`managed_repo_flow.md`](managed_repo_flow.md) | A regra do script e de `--local-dest` |
| [`template_flow.md`](template_flow.md) | O esqueleto `release.ps1` e `release.sh` |

## Visão geral

1. `repols release --path <pasta>` cria a pasta se faltar, grava `release_path` no `repols.json`, tenta acrescentar a pasta no fim do PATH do usuário e não executa script.
2. `repols release` sem repositório e sem `--path` olha a pasta de trabalho. Se ela é a raiz de um repo registrado, ou uma subpasta dessa raiz, o alvo é esse repo. Fora dessa pasta: se `released` no `repols.json` tem repo ainda registrado, o CLI mostra o `list` só com esses repos. Se nenhum script ainda foi executado e não há pasta gravada, chama a mesma função de `--path`. Se nenhum script ainda foi executado e a pasta já está gravada, imprime a ajuda de `repols release`.
3. `repols release <repo>` resolve o alvo como o `view`. `.` e `..` viram a pasta atual ou a pasta acima. Repo fora do registro para com a mesma frase. O comando exige que o repositório seja gerenciado e que o script da plataforma exista em `core/scripts/` (a ausência de `template_version` não impede a execução se o script existir). Se o script não for encontrado, ou se o script executado falhar sendo o esqueleto original não preenchido, o repols exibe a falha e imprime o prompt para que o usuário copie e cole na IA do repositório alvo.
4. Sem pasta gravada, chama a mesma função de `--path`. `--quiet`, ou a falta de terminal, para e pede `--path`.
5. Com pasta gravada, confere o disco e o PATH do usuário. Pasta ausente no disco: avisa e cria. Pasta fora do PATH: avisa e acrescenta. Falha de elevação não impede o script. O fim avisa que `{path}` não está no PATH do sistema.
6. Executa o script da plataforma com cwd na raiz do repo, `--local-dest` igual à pasta gravada, e `--quiet` quando o comando veio com `--quiet`. O script deste repo compila o `repols`, copia o executável para `--local-dest` e copia `core/template` para `--local-dest/template`, com o `.git`. Depois que o script rodou, o repo entra em `released`. Código `0` é sucesso.

## Textos

Os textos da spec 14. Em `pt-br`, as mesmas frases saem de `core/src/text/pt_br.rs`.
