# Spec 07 — Comando `view` (ficha detalhada de repositório)

## Objetivo

Implementar o comando `repols view <alvo>` para exibir a ficha completa de um repositório gerenciado em tabela chave/valor de duas colunas desenhada nativamente, seguida pela listagem em duas colunas da raiz do projeto (`ROOT`), mantendo a consistência de UI/UX, cores e perguntas interativas (caminho ausente, `.managed-repo` desatualizado e template).

## Dependências

- Relação com `spec-root.md`: visão detalhada de um repositório individual assistido por IA.
- Specs anteriores: `spec-01` (núcleo, domínio e config), `spec-02` (leitura do `.managed-repo`), `spec-03` (atualização e compatibilidade), `spec-04` (git, tasks e status), `spec-05` (renderização e cálculo de largura).
- A linha `template` e a pergunta de template dependem da `spec-08` (template governado). Sem a `spec-08` implementada, essas duas partes ficam de fora e o resto do `view` pode ser entregue.
- Histórico de design no CCIA (`prompts/2026-12-11-ed-z2-inicializar-repols-com-ccia.md`).

## Decisões confirmadas (2026-12-13)

- Aliases `show` e `repo`.
- `--fetch`, igual ao do `list`.
- Limite de 70 colunas para o bloco `ROOT` cair para uma coluna.
- Textos em inglês das perguntas e da linha `template`, como estão nesta spec.
- Modos ativo e passivo conforme `rules.md`: o `view` pergunta (passivo); `repols update <path> --quiet --force` e `repols template install|update <repo>` fazem o mesmo sem pergunta (ativo). A remoção de um repo `NOT FOUND` continua só com menu, porque `repols remove` hoje não recebe repo; dar um modo ativo a ele fica para outra spec.

## Escopo

### Comando CLI

- `repols view <alvo>`, com os aliases `repols show <alvo>` e `repols repo <alvo>`.
- `<alvo>`: nome do repositório ou caminho parcial/completo.
- Resolução de ambiguidade: se mais de um repositório registrado corresponder ao nome, desempata pelo caminho exato ou informa os caminhos correspondentes.
- Flags:
  - `--no-color`: desativa cores ANSI (herdado globalmente ou passado ao comando).
  - `--wrap`: liga a quebra de linha dentro da célula.
  - `--max-col-width <n>`: limita a largura da coluna de valor e também liga a quebra.
  - Sem `--wrap` nem `--max-col-width`, cada célula fica numa linha e a coluna cresce com o texto.
  - `--fetch`: consulta o remoto via git antes de exibir os dados de sincronização, igual ao `list --fetch`.
  - `--quiet`: mostra a ficha e as frases das perguntas, sem abrir menu.

### Cabeçalho padrão

- Abre com a linha padrão do repols: `MANAGED REPOSITORIES by Eduardo Alcântara`.
- Cores do título: `MANAGED REPOSITORIES` em branco brilhante (`97`), `by` em cinza escuro (`90`), `Eduardo Alcântara` em verde escuro (`32`).
- Uma linha em branco separa o cabeçalho da tabela.

### Tabela de Detalhes (2 colunas)

- Desenho nativo em Rust usando caracteres de moldura simples: `┌ ─ ┬ ┐ │ └ ┴ ┘`.
- Sem dependência ou invocação do binário externo `table-cli`.
- Coluna 1: chave (alinhada à esquerda com espaçamento uniforme).
- Coluna 2: valor.

#### Campos da tabela

1. `name`: nome do repositório. Se o arquivo `.managed-repo` precisar de atualização, o nome é pintado em amarelo claro (`93`). Se o caminho não existir no disco (`NOT FOUND`), a linha inteira fica em vermelho (`31`).
2. `path`: caminho absoluto normalizado (`plain_path`, sem prefixo verbatim `\\?\`).
3. `description`: texto do campo `description` do `.managed-repo` (seção 2).
4. `stack`: texto do campo `stack` do `.managed-repo` (seção 2).
5. `updated`: data e hora `YYYY-MM-DD HH:MM` unificada com a fonte: `(from last commit)` ou `(from updated_at)`.
6. `status`: rótulo de status com a mesma cor da lista (`ACTIVE` 94, `LATE` 93, `INACTIVE` 31, `FORGOTTEN` 37, `NO INFO` 90, `NO TASKS`/Custom 97, `NOT FOUND` 31).
7. `tasks`: contagem de tarefas por extenso (`X to-do, Y doing, Z done`). Cada trecho usa as cores das barras do `list`: `X to-do` preto sobre amarelo (`30;43`), `Y doing` branco claro sobre azul (`97;44`), `Z done` preto sobre verde (`30;42`). Estado com zero não aparece. O cálculo do padding considera apenas a largura visível dos caracteres (`UnicodeWidthStr`), evitando distorção das bordas.
8. `container`: contêiner de tarefas (`specs` ou `tasks`).
9. `extra`: mapeamento de pastas extras (se houver no `.managed-repo`).
10. `git`: informações completas por extenso, sem siglas crípticas:
    - Host: `GitHub`, `GitLab`, `GitHub and GitLab`, `other remote git`, ou `no git repository`.
    - Árvore: `clean` ou `dirty (*)`.
    - Sincronização: `remote ahead X, local ahead Y`, `no remote configured` ou `no upstream branch`.
11. `branch`: nome do branch atual do git.
12. `commit`: hash curto e primeira linha da mensagem do último commit.
13. `remote`: URL do repositório remoto configurado.
14. `repols ver`: versão do `.managed-repo`. Se a versão for menor que a do CLI (`0.2.0`), adiciona aviso amarelo `(needs update to 0.2.0)`.
15. `template` (depende da `spec-08`): o estado do template no repo, com a versão em uso pelo repols como referência.
    - em dia: `1.2.0`
    - entregue: `1.1.0 (1.2.0 delivered in .repols/template)`
    - atrasado, em amarelo: `1.1.0 (update to 1.2.0 available)`
    - sem versão, em amarelo: `not versioned (looks like the template)`
    - não usa: `not used`
    - template do repols não encontrado: `template not found`
16. `observacao`: anotações de evolução do modelo gravadas pelo repols.
17. Seção 2 da IA (se preenchidos no arquivo): `prompt`, `started`, `finished`, `duration`. Campo vazio fica com a célula em branco.

### Bloco ROOT (listagem da raiz em 2 colunas)

- Exibido abaixo da tabela, separado por uma linha em branco.
- Título: `ROOT ({N} folders, {M} files)`.
- Listagem apenas do **primeiro nível** do diretório do repositório (não recursivo).
- Oculta pastas internas de ferramentas (`.git`).
- Estrutura em duas colunas paralelas:
  - Coluna 1: `FOLDERS` (nome com `/` no final e data de modificação `YYYY-MM-DD HH:MM`).
  - Coluna 2: `FILES` (nome e data de modificação `YYYY-MM-DD HH:MM`).
- Ordenação alfabética dentro de cada coluna.
- Regras de adaptação:
  - Se não houver pastas na raiz, os arquivos ocupam a primeira coluna.
  - Se a largura do terminal for menor que 70 colunas, a exibição cai para coluna única sequencial.

### Perguntas interativas ao final (consistência com `list` e `scan`)

1. **Repositório não encontrado (`NOT FOUND`)**:
   - Se o caminho registrado não existir mais como diretório, a tabela exibe `NOT FOUND` em vermelho e, após a exibição, faz a pergunta:
     `{path} was not found. Do you want to: ` em vermelho.
   - Menu interativo: `Exit`, `Remove`, `Maintain` (destaque inicial em `Exit`).
   - Se escolher `Remove`, remove do registro `repols.json`.
2. **Repositório desatualizado (`needs update`)**:
   - Se o `.managed-repo` estiver com versão anterior à do CLI (`< 0.2.0`), faz a pergunta em amarelo:
     `{path} needs an update from {from} to {to}. Do you want to: `.
   - Menu interativo: `Exit`, `Skip`, `Update` (destaque inicial em `Exit`).
   - Se escolher `Update`, substitui as regras mantendo a seção 2, grava `observacao` com a data atual e confirma o sucesso em verde.
3. **Template (depende da `spec-08`)**, depois das duas perguntas acima e só se elas não terminaram em `Exit`:
   - atrasado, em amarelo: `{path} needs a template update from {from} to {to}. Do you want to: `. Menu `Exit`, `Don't ask again`, `Update`.
   - sem versão, em amarelo: `{path} seems to use the template without a version. Do you want to: `. Menu `Exit`, `Don't ask again`, `Update`.
   - não usa: `{path} does not use the template. Do you want to: `. Menu `Exit`, `Don't ask again`, `Implement`.
   - em dia, entregue, `template not found`, ou repo com recusa registrada para a versão do template em uso: sem pergunta.
   - Destaque inicial em `Exit`. A ação que grava no repo fica por último.
   - `Exit` só sai. A pergunta volta no próximo `view`.
   - `Don't ask again` grava a recusa no `repols.json`, com o caminho do repo e a versão do template em uso. Enquanto essa versão for a mesma, o `view` não pergunta sobre template nesse repo, mas a linha `template` continua mostrando o estado. Quando o template em uso subir de versão, a pergunta volta. Para mudar de ideia antes disso, o usuário usa `repols template install <repo>` ou `repols template update <repo>` (`spec-08`), que apagam a recusa.
   - `Update` e `Implement` fazem a mesma entrega da `spec-08`: recriam só `.repols/template/`. Sucesso em verde: `{path} received the template {version} in .repols/template.` Falha em vermelho: `{path} could not receive the template because:` e `[motivo]`.
   - `NOT FOUND` não chega a esta pergunta.
4. **Ambiente sem terminal (pipe/redirecionamento) ou `--quiet`**:
   - As perguntas imprimem apenas a frase informativa, sem abrir menu interativo. Sem terminal, também sem cores.

### Regra de fechamento da saída

- Aplica `cli::trailing_blank`: imprime quebra em branco adicional apenas fora de terminal, mantendo exatamente uma linha em branco visível antes do prompt do terminal.

## Fora de escopo

- Edição manual dos campos do `.managed-repo` dentro da tela `view`.
- Navegação interativa com cursor entre os campos da tabela.
- Leitura recursiva de subpastas no bloco `ROOT`.
- Execução de comandos git arbitrários a partir da ficha.

## Critérios de aceite

- [x] `repols view <alvo>`, `repols show <alvo>` e `repols repo <alvo>` localizam o repositório por nome ou caminho.
- [x] `--fetch` consulta o remoto antes da ficha; `--quiet` não abre menu.
- [x] Quebra de linha só com `--wrap` ou `--max-col-width`.
- [x] Tabela de 2 colunas desenhada nativamente com `┌ ─ ┬ ┐ │ └ ┴ ┘` sem dependência de processos externos.
- [x] As cores de `status` e `tasks` coincidem com a paleta do `list`.
- [x] A presença de códigos ANSI em `tasks` e `status` não causa deslocamento nem quebra das bordas verticais da tabela.
- [x] Campos `updated` e sua origem aparecem unificados em uma única linha.
- [x] Campo de versão é rotulado como `repols ver`.
- [x] Bloco `ROOT` apresenta pastas e arquivos em 2 colunas paralelas ordenadas, ocultando `.git`.
- [x] Fallback do bloco `ROOT` para 1 coluna quando faltar um dos tipos ou em telas estreitas.
- [x] Pergunta de remoção para caminho `NOT FOUND` e pergunta amarela de atualização de versão funcionam identicamente ao `list`.
- [x] Com a `spec-08` implementada: linha `template` com os seis estados, e pergunta de template com `Update` ou `Implement` por último.
- [x] `Don't ask again` grava a recusa; o próximo `view` do mesmo repo não pergunta e continua mostrando o estado, até o template em uso subir de versão.
- [x] Flag `--no-color` remove sequências ANSI mantendo alinhamento do texto.
- [x] Suíte de testes unitários cobre renderização, medição de largura com cores, formatação de dois blocos de `ROOT` e resolução de alvo.
- [x] Documentação de fluxo interno (`docs/view_flow.md`), mapas (`docs/tecnica.md`), guias (`docs/usuario.md`, `docs/ia.md`), `status.md` e `timeline.md` atualizados.
