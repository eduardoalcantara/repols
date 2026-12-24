# Spec 14 — Copiar o release para uma pasta do PATH

## Objetivo

`repols cli-release <repo>` copia o arquivo de release de um repositório gerenciado para uma pasta comum e, se essa pasta ainda não estiver no PATH do usuário, acrescenta. No Windows o release costuma ser um `.exe`. No Linux costuma ser o binário sem extensão.

## Dependências

- Relação com `spec-root.md`: o `repols` passa a publicar o release local de um repo gerenciado numa pasta que o terminal já encontra.
- Specs anteriores: `spec-07` (`view` e resolução do alvo), `spec-01` (config).
- Norma de comando: `rules.md`, modos passivo e ativo.
- Pré-requisitos técnicos: o destino é uma pasta local. O PATH alterado é o do usuário.

## Decisões confirmadas (2026-12-24)

- Comando: `repols cli-release <repo>`.
- Só repo gerenciado. O alvo resolve como no `view`.
- A origem não é fixa. Cada stack grava o release num lugar diferente. O comando procura no repo, sugere o que achar e pergunta.
- A pasta de destino é uma só, comum a todos os repositórios. O usuário escolhe. O `repols` grava no `repols.json`.
- Se o arquivo já existe no destino, substitui.
- Se a pasta ainda não está no PATH do usuário, o comando acrescenta. Vale no Windows e no Linux.
- A implementação espera a spec. Esta escrita não implementa.

## Escopo

### Comando

- `repols cli-release <repo>` copia o release daquele repo para a pasta comum.
- Sem pasta gravada, no terminal e sem `--quiet`, pergunta o caminho, cria a pasta se faltar e grava.
- `repols cli-release --path <pasta>` grava ou troca a pasta comum e não copia.
- O alvo resolve como no `view`: nome, caminho ou pedaço final. Mais de um resultado lista os caminhos e para.
- Repo fora do registro para com a mesma frase do `view`.

### Origem

- O comando procura arquivos de release no repositório. Pastas candidatas, quando existem: `release/`, `build/`, `dist/`, `target/release/`, `core/target/release/`.
- No Windows, candidato é arquivo `.exe`. No Linux, candidato é arquivo com permissão de execução, fora de pasta oculta.
- `.git`, `node_modules`, `target/debug` e `core/target/debug` ficam de fora.
- Um candidato: a pergunta já vem com esse caminho. Enter aceita. Outro caminho digitado vale.
- Vários candidatos: lista numerada. `0` cancela.
- Nenhum candidato: pede o caminho do arquivo.
- O caminho escolhido precisa ser um arquivo dentro do repositório. Fora disso, para.
- `--from <arquivo>` usa esse arquivo e não pergunta a origem.

### Destino e PATH

- O nome no destino é o nome do arquivo de origem.
- Arquivo já existente no destino é substituído.
- Depois da cópia, se a pasta comum não está no PATH do usuário, o comando acrescenta.
- No Windows, o PATH alterado é o do usuário, como na instalação do próprio `repols`.
- No Linux, a pasta entra no `~/.profile`, no mesmo feitio da instalação do próprio `repols`.
- Se o PATH não puder ser alterado, a cópia fica e a tela diz que o PATH não mudou.
- Um terminal já aberto não vê a alteração do PATH.

### Modos

- Passivo: pergunta a pasta, quando ainda não há, e pergunta o arquivo, com a sugestão ou a lista.
- Ativo: `--from` e `--path` gravam ou copiam sem pergunta.
- `--quiet` nunca pergunta. Sem pasta gravada, para e pede `--path`. Sem `--from`, e com zero ou vários candidatos, para e pede `--from`. Com um candidato só, copia esse arquivo.
- Sem terminal, vale o mesmo que `--quiet`.
- Confirmação numerada: `0` cancela. Enter aceita a sugestão quando há uma só.

## Textos propostos

Inglês:

- Pasta: `CLI release path: `
- Pasta gravada: `CLI release path saved.`
- Sem pasta no quiet: `No CLI release path. Use --path.`
- Sugestão: `Release file [{caminho}]: `
- Lista: `{n} {caminho}`
- Escolha: `Release file number: `
- Sem arquivo: `Release file: `
- Arquivo fora do repo: `{caminho} is not inside the repository.`
- Arquivo ausente: `{caminho} was not found.`
- Copiado: `{origem} copied to {destino}.`
- PATH acrescentado: `{pasta} was added to the user PATH. Open a new terminal to use it.`
- PATH já tinha: `{pasta} is already on the user PATH.`
- PATH recusado: `{pasta} was not added to the user PATH.`

`pt-br`:

- Pasta: `Caminho do cli-release: `
- Pasta gravada: `Caminho do cli-release gravado.`
- Sem pasta no quiet: `Não há caminho de cli-release. Use --path.`
- Sugestão: `Arquivo de release [{caminho}]: `
- Lista: `{n} {caminho}`
- Escolha: `Número do arquivo de release: `
- Sem arquivo: `Arquivo de release: `
- Arquivo fora do repo: `{caminho} não está dentro do repositório.`
- Arquivo ausente: `{caminho} não foi encontrado.`
- Copiado: `{origem} copiado para {destino}.`
- PATH acrescentado: `{pasta} entrou no PATH do usuário. Abra um terminal novo para usar.`
- PATH já tinha: `{pasta} já está no PATH do usuário.`
- PATH recusado: `{pasta} não entrou no PATH do usuário.`

## Fora de escopo

- Compilar o release.
- Copiar pasta inteira, DLL ou arquivo que não seja o release escolhido.
- Alterar o PATH da máquina.
- Publicar no GitHub ou em outro remoto.
- Implementar nesta escrita da spec.
- Desfazer a cópia. O arquivo no destino fica.

## Requisitos

1. `repols cli-release <repo>` resolve o alvo como o `view` e recusa repo não gerenciado.
2. Sem pasta gravada, o terminal pergunta e grava uma pasta comum no `repols.json`.
3. A origem é perguntada, com sugestão tirada do que o repo tiver em pastas de release.
4. `--from` copia o arquivo indicado, se ele estiver dentro do repo.
5. Arquivo já existente no destino é substituído.
6. Pasta comum ausente do PATH do usuário é acrescentada, no Windows e no Linux.
7. `--quiet` não pergunta. Sem pasta, pede `--path`. Sem origem única e sem `--from`, pede `--from`.

## Resultado esperado

`repols cli-release table-cli` pergunta o arquivo, sugere o release encontrado, copia para a pasta comum e deixa essa pasta no PATH do usuário. O terminal novo encontra o comando pelo nome do arquivo.

## Critérios de aceite

- [ ] O alvo resolve como o `view` e repo não gerenciado é recusado.
- [ ] A pasta comum é perguntada uma vez e reusada nos outros repos.
- [ ] Um candidato vira sugestão. Vários viram lista. Nenhum pede o caminho.
- [ ] `--from` aceita arquivo dentro do repo e recusa arquivo de fora.
- [ ] Arquivo já existente no destino é substituído.
- [ ] Pasta fora do PATH do usuário é acrescentada. Terminal novo vê o comando.
- [ ] `--quiet` não pergunta.
- [ ] Testes do crate passam em pasta temporária.
- [ ] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: um comando para deixar o release de um repo no PATH.
- Arquitetura: comando novo, campo novo no `repols.json`, reuso da alteração de PATH do usuário.
- Documentação: fluxo novo e a linha do comando em `usuario.md`.

## Arquivos afetados

- `specs/to-do/spec-14-cli-release.md`
- `specs/to-do/readme.md`
- `status.md`
- `timeline.md`
- Na implementação: `core/src/cli/mod.rs`, `core/src/config/mod.rs`, `core/src/text/en.rs`, `core/src/text/pt_br.rs`, `core/src/text/mod.rs`, `docs/`

## Validações

- [ ] `cargo test` com pastas temporárias para sugestão, lista, `--from`, substituição e quiet.
- [ ] Ensaio manual da cópia e do PATH, com terminal novo.

## Riscos

- A busca pode sugerir o arquivo errado quando o repo tem vários binários. Mitigação: lista numerada e `--from`.
- Substituir o destino apaga o release anterior daquele nome. Mitigação aceita: a decisão foi substituir sempre.
- O PATH do usuário só vale em terminal novo.

## Próxima spec

- Spec 11 de backup, em `specs/to-do/spec-11-backup.md`.
- Spec 12 do volume, em `specs/to-do/spec-12-volume-refs.md`.
