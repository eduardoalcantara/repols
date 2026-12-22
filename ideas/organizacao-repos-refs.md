# Organização dos repositórios e espelho ReFS

Nota de 2026-12-22. Conteúdo desta pasta **não é normativo**. Quando aprovada, vira spec em `specs/to-do/`.

O `repols` fica responsável por formatar os dois discos, ativar o Dev Drive, criar o espelhamento e criar o modelo de pastas. A spec 11 de backup continua à parte: ela copia repositório gerenciado para um destino. Esta nota trata do volume onde os repositórios vivos ficam.

## Objetivo

Os repositórios de trabalho voltam a ficar fora do Google Drive, na unidade `R:`, em ReFS, com espelho dos dois discos de repositório. O Google Drive guarda só backup. O Git remoto guarda o histórico.

No host HP Z2 Tower G9, o Windows passa para o Kingston de 2 TB. Os dois discos de repositório ficam no host e formam o volume `R:`.

## Papéis

| Camada | Função |
|---|---|
| Unidade de repositórios | Trabalho vivo: clone, edição, build |
| Remoto Git | Histórico commitado |
| Pasta de backup no Google Drive | Cópia local sincronizada, inclusive o que o `.gitignore` deixa de fora |
| Espelho dos dois discos | Sobrevive à falha de um dos dois discos |

O espelho não substitui o backup. Apagar pasta, formatar ou corromper arquivo se repete nos dois lados.

No Storage Spaces de duas vias, os dois discos têm o mesmo papel. Não há disco principal. A leitura pode sair de qualquer membro. A escrita vai para os dois. O volume acompanha o membro mais lento. A degradação aparece quando uma cópia fica indisponível. O Windows aponta o disco pelo serial.

## Discos deste host

Medido em 2026-12-22 às 13:33, com o Windows ainda no Samsung HP.

| Peça | Modelo | Serial visto pelo Windows | Capacidade | Papel previsto |
|---|---|---|---|---|
| Samsung HP, hoje `C:` | `MZVL2512HCJQ-00BH1` | `0025_38BA_41B0_DE6A` | 512.110.190.592 bytes | A confirmar |
| Kingston | `SNV3SM32T0` | `0000_0000_0000_0000_0026_B728_3B2D_B015` | 2.000.398.934.016 bytes | Windows, depois do clone Macrium |
| WDC no USB, hoje disco 2 | `WD50 00LPLX-66ZNT` | `000000123AD9` | 500.107.862.016 bytes | A confirmar |

O pedido desta nota fala em dois HDs de 500 GB a instalar. A conversa anterior previa dois SSD Samsung de 512 GB: o HP `MZVL2512HCJQ-00BH1`, serial NVMe `S63ZNX0XA27571`, e o Lenovo `MZAMX512HCLV-00BL2`, serial NVMe `S7H3NF0YA02861`. Nesta medição o Samsung Lenovo não aparece. O disco USB presente é o WDC de 500 GB.

O par do espelho fica em aberto até essa identificação. O `repols` só formata depois que os dois membros estiverem nomeados por modelo e serial, com a mesma capacidade.

Na medição anterior, o Samsung Lenovo, lido pelo gabinete Realtek, identificou-se como OEM Lenovo, firmware `6L1QLXE7`, saúde `PASSED`, praticamente sem uso. Anúncios desse modelo descrevem M.2 2242. A HP Z2 G9 documenta os slots de armazenamento como M.2 2280. O comprimento físico ainda não foi conferido na etiqueta.

A numeração `disco 0`, `disco 1`, `disco 2` muda depois do clone e da troca de slots. O `repols` identifica cada peça por modelo e serial.

## Ordem no host

1. Copiar e conferir o que ainda está no Kingston: `D:`, `M:` e o volume `Windows` sem letra.
2. Clonar o Windows do Samsung para o Kingston com o Macrium.
3. Confirmar o boot pelo Kingston.
4. Instalar os dois discos de repositório no host.
5. Medir de novo modelo, serial, firmware, capacidade, saúde e, se for M.2, o comprimento.
6. Só então o `repols` formata, espelha, ativa o Dev Drive, atribui `R:` e cria as pastas.

O disco que hoje é `C:` só entra no pool depois que o Windows estiver estável no Kingston, e só se ele for um dos dois membros confirmados.

## Categorias

Nomes em inglês e no singular.

| Pasta | Critério |
|---|---|
| `os` | Configuração de sistema: `windows-workstation`, `linux-workstation`, `linux-server` |
| `software` | Startup, tools, personal |
| `device` | Hardware: consoles, rede, IoT, criação e configuração |
| `object` | Modelos 3D para impressão |
| `document` | Currículo, teses, artigos, livros |
| `tre-pa` | Sistemas do trabalho no TRE-PA |
| `other` | Residual: o que não cabe nas outras, como o laboratório de saúde e os cards de Magic |
| `infra-local` | Categoria especial: governança e sub-repos da infra residencial |

`infra-local` fica na raiz da unidade, com status de categoria. Dentro dele, a taxonomia atual continua: `os`, `tool`, `app`, `device`, `config`. Cada sub-repo tem o próprio `.git`. A casa canônica desses sub-repos é dentro do `infra-local`. A categoria solta da unidade guarda os repositórios que ainda não são sub-repos do `infra-local`.

Cada repositório tem uma casa só. `tre-pa` fica separado de `software`.

## Árvore proposta

A letra da unidade é `R:`. O `spec-root.md` do `infra-local` ainda diz `D:\proj\infra-local`. Esta nota não troca esse caminho normativo.

```text
R:\
  os\
  software\
  device\
  object\
  document\
  tre-pa\
  other\
  infra-local\
    core\
      os\
      tool\
      app\
      device\
      config\
```

`infra-local` fica em `R:\infra-local`.

Pastas auxiliares, ainda só proposta: `_scratch` para clone temporário, `_archive` para repositório inativo, `_cache` para cache global de ferramenta. Caches, `node_modules`, `target`, `.venv` e builds ficam no volume de trabalho e saem do backup.

## O que o `repols` faria

Ainda não há comando. A proposta é o `repols` executar, com confirmação explícita, porque a ação apaga disco:

1. Localizar os dois discos pelo serial, não pelo número do disco.
2. Recusar a operação se um deles ainda for o disco de boot ou de sistema.
3. Recusar se a capacidade dos dois não for a mesma, ou se a saúde não estiver `Healthy`.
4. Criar o pool e o espelho de duas vias.
5. Formatar o volume em ReFS, designá-lo Dev Drive e atribuir a letra `R:`.
6. Criar a árvore de categorias em `R:\`.
7. Relatar letra, rótulo, sistema de arquivos, estado do pool e pastas criadas.

Ação destrutiva pede confirmação. `--quiet` não formata disco sem flag ativa e `--force`, no mesmo espírito das regras de script.

O comando, os nomes das flags e o texto da tela ficam para a spec.

## Backup

O backup continua na spec 11. Destino típico: pasta local que o InSync ou o Google Drive enviam à nuvem. A pasta viva dos repositórios fica fora da sincronização contínua.

`.git` e `node_modules` não entram no backup, como a spec 11 já diz. O ganho do backup é guardar o que o Git ignora: log, binário, recurso, instalador, modelo 3D, PDF. O `.bkpignore` decide o que é lixo reconstruível.

O InSync, com a licença perpétua, é o cliente preferido para essa pasta de backup. O app original do Google Drive também envia arquivo. Os dois não sincronizam a mesma pasta ao mesmo tempo.

## Em aberto

- Quais são os dois discos do espelho: o par Samsung de 512 GB da conversa anterior, ou os dois HDs de 500 GB deste pedido.
- Rótulo da unidade `R:`.
- Se o `spec-root.md` do `infra-local` passa de `D:\proj\infra-local` para `R:\infra-local`.
- Comprimento físico do `MZAMX512HCLV-00BL2` e necessidade de extensor, se esse disco entrar no par.
- Integrity streams do ReFS: ligados ou desligados neste volume.
- Se `_scratch`, `_archive` e `_cache` entram na árvore.
- Nome do comando no `repols` e texto da confirmação.
- Destino padrão do backup depois que `R:` existir.
- Linux: esta nota descreve o host Windows. O espelho ReFS e o Dev Drive são deste sistema.

## Fora desta nota

- Implementar o comando.
- Clonar o Windows.
- Mover os repositórios.
- Alterar `spec-root.md` do `infra-local` ou do `repols`.
- Fechar a spec 11.
