# Organização dos repositórios e espelho ReFS

Nota de 2026-12-22. Conteúdo desta pasta **não é normativo**. A spec do volume está em `specs/to-do/spec-12-volume-refs.md`. A spec do `archive` está em `specs/to-do/spec-13-archive.md`. A spec manda.

Três scripts em `scripts/infra/repo-disks/` formatam os dois discos, criam a árvore e apontam o store e o cache do pnpm. Não há comando `repols volume`. A spec 11 de backup continua à parte: ela copia repositório gerenciado para um destino. Esta nota trata do volume onde os repositórios vivos ficam.

## Objetivo

Os repositórios de trabalho voltam a ficar fora do Google Drive, na unidade `R:`, em ReFS, com espelho dos dois discos de repositório. O Google Drive guarda só backup. O Git remoto guarda o histórico.

No host HP Z2 Tower G9, o Windows já está no Kingston de 2 TB. Os dois discos de repositório formam o volume `R:`.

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

Medido em 2026-12-22 às 21:37, depois da reinicialização, com os dois Samsung na placa-mãe.

| Disco | Peça | Modelo | Serial NVMe | Serial visto pelo Windows | Capacidade | Estado | Papel |
|---|---|---|---|---|---|---|---|
| 0 | Kingston, NVMe interno, boot e sistema | `SNV3SM32T0` | `50026B7283B2DB01` | `0000_0000_0000_0000_0026_B728_3B2D_B015` | 2.000.398.934.016 bytes | GPT, `Healthy`. Firmware `SDX01100`. PCI Slot 6 | Windows |
| 1 | Samsung Lenovo, NVMe interno | `MZAMX512HCLV-00BL2` | `S7H3NF0YA02861` | `0025_387A_51B0_544E` | 512.110.190.592 bytes | RAW, sem partição, `Healthy`. Firmware `6L1QLXE7`. PCI Slot 7 | Membro do espelho |
| 2 | Samsung HP, NVMe interno | `MZVL2512HCJQ-00BH1` | `S63ZNX0XA27571` | `0025_38BA_41B0_DE6A` | 512.110.190.592 bytes | RAW, sem partição, `Healthy`. Firmware `HPS4NGXH`. PCI Slot 8 | Membro do espelho |

Os dois membros do espelho são os SSD Samsung de 512 GB. Os dois estão na placa-mãe, limpos e não inicializados. A capacidade medida é a mesma.

O Windows chama os dois de 512 GB. A capacidade medida é 512.110.190.592 bytes, cerca de 477 GiB. Na conversa, a capacidade útil aparece como cerca de 475 GB, e os discos foram chamados de HD de 500 GB. Vale a capacidade medida. O espelho de duas vias entrega cerca dessa mesma capacidade útil, não a soma dos dois.

O serial NVMe do disco 2 veio da medição anterior, quando o disco ainda estava no USB. Nesta medição o Windows já mostra o modelo Samsung e o serial `0025_38BA_41B0_DE6A`.

Anúncios do `MZAMX512HCLV-00BL2` descrevem M.2 2242. A HP Z2 G9 documenta os slots de armazenamento como M.2 2280. O comprimento físico ainda não foi conferido na etiqueta. O disco já está instalado e o Windows o vê.

A numeração `disco 0`, `disco 1`, `disco 2` e o PCI Slot mudam com a troca de slots. O script de disco identifica cada peça por modelo e serial.

No Kingston ainda estão `D:` (`Content`, NTFS), `M:` (`Music`, exFAT) e volumes sem letra. As partições do Kingston ficam como estão por enquanto. Os repositórios que hoje estão em `D:` ficam de fora desta tarefa.

## Ordem no host

1. Copiar e conferir o que ainda está no Kingston: `D:`, `M:` e os volumes sem letra. Ainda pendente: `D:` e `M:` continuam no Kingston. As partições do Kingston não mudam por enquanto.
2. Clonar o Windows do Samsung para o Kingston com o Macrium. Feito: o boot e o sistema já estão no Kingston.
3. Confirmar o boot pelo Kingston. Feito nesta medição.
4. Instalar os dois discos de repositório no host. Feito: os dois Samsung estão na placa-mãe.
5. Medir de novo modelo, serial, firmware, capacidade, saúde e, se for M.2, o comprimento. Feito em 2026-12-22 às 21:37, salvo o comprimento físico na etiqueta.
6. Só então os scripts formatam, espelham, ativam o Dev Drive, atribuem `R:`, criam as pastas e apontam o store e o cache do pnpm.

O Kingston não entra no pool.

## Categorias

Nomes em inglês. Em 2026-12-23, `devices`, `documents`, `objects` e `others` passaram ao plural. `os`, `software`, `tre-pa` e `infra-local` ficaram como estavam. A taxonomia interna de `infra-local` fica para decisão posterior.

| Pasta | Critério |
|---|---|
| `os` | Configuração de sistema: `windows-workstation`, `linux-workstation`, `linux-server` |
| `software` | Startup, tools, personal |
| `devices` | Hardware: consoles, rede, IoT, criação e configuração |
| `objects` | Modelos 3D para impressão |
| `documents` | Currículo, teses, artigos, livros |
| `tre-pa` | Sistemas do trabalho no TRE-PA |
| `others` | Residual: o que não cabe nas outras, como o laboratório de saúde e os cards de Magic |
| `infra-local` | Categoria especial: governança e sub-repos da infra residencial |

`infra-local` fica em `R:\repos\infra-local`, com status de categoria. Dentro dele, a taxonomia atual continua: `os`, `tool`, `app`, `device`, `config`. Cada sub-repo tem o próprio `.git`. A casa canônica desses sub-repos é dentro do `infra-local`. A categoria solta da unidade guarda os repositórios que ainda não são sub-repos do `infra-local`.

Cada repositório tem uma casa só. `tre-pa` fica separado de `software`.

## Árvore proposta

A letra da unidade é `R:`. O rótulo é `Repository`. Integrity streams ficam desligados, no padrão do Dev Drive. O `spec-root.md` do `infra-local` ainda diz `D:\proj\infra-local`. Esta nota não troca esse caminho normativo.

As categorias ficam dentro de `R:\repos\`. Um atalho dessa pasta no acesso rápido do Windows abre todas as categorias. Sem essa pasta, cada categoria principal pediria o próprio atalho.

```text
R:\
  repos\
    os\
    software\
    devices\
    objects\
    documents\
    tre-pa\
    others\
    infra-local\
      core\
        os\
        tool\
        app\
        device\
        config\
  resources\
    active-directory\
    cache\
```

As subpastas de `cache` nascem no script: `pnpm-store` e `pnpm-cache`. O manifesto está em `scripts/infra/repo-disks/cache-manifest.md`. O npm e as outras ferramentas ficam no caminho de origem.

`infra-local` fica em `R:\repos\infra-local`.

A pasta das libs de ferramenta chama-se `cache`. Nesta spec ela guarda o store e o cache do pnpm. O npm fica no caminho padrão; o operador escolhe npm ou pnpm em cada repo. nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as outras ferramentas ficam no caminho de origem. Caches, `node_modules`, `target`, `.venv` e builds de projeto ficam no volume de trabalho e saem do backup.

`R:\resources\active-directory` guarda a VM do Windows Server que roda o AD usado por alguns projetos. Hoje essa VM está em `D:\vm\wins19` e ocupa cerca de 43 GiB. `D:\ad` é outra coisa: CSV e script de levantamento.

O comando `archive` do `repols` está na spec 13. Ele move o repositório para a pasta de arquivados, mantém o gerenciamento, tira o repo de `list` e o coloca na lista de arquivados. Um repo arquivado pode ser desarquivado com `--unarchive`. `archive --path <path>` define essa pasta. Esta nota não fixa o caminho dos arquivados.

`_scratch` sai da árvore.

## O que os scripts fariam

Não há comando de volume no `repols`. Três scripts em `scripts/infra/repo-disks/`:

1. `create-disks.ps1` localiza os dois discos pelo serial, recusa boot ou sistema, cria o espelho e formata `R:`.
2. `create-disk-folders.ps1` cria `R:\repos\`, `R:\resources\` e a árvore confirmada.
3. `configure-cache-folders.ps1` lê o manifesto e, se o pnpm existir, aponta store e cache para `R:\resources\cache\`.

Ação destrutiva pede confirmação. `--quiet` não formata disco sem `--force`. `--uninstall` só existe no script de cache.

## Backup

O backup continua na spec 11. Destino típico: pasta local que o InSync ou o Google Drive enviam à nuvem. A pasta viva dos repositórios fica fora da sincronização contínua.

`.git` e `node_modules` não entram no backup, como a spec 11 já diz. O ganho do backup é guardar o que o Git ignora: log, binário, recurso, instalador, modelo 3D, PDF. O `.bkpignore` decide o que é lixo reconstruível.

O InSync, com a licença perpétua, é o cliente preferido para essa pasta de backup. O app original do Google Drive também envia arquivo. Os dois não sincronizam a mesma pasta ao mesmo tempo.

## Em aberto

- Comprimento físico do `MZAMX512HCLV-00BL2` na etiqueta, se ainda importar depois da instalação.
- Se o `spec-root.md` do `infra-local` passa de `D:\proj\infra-local` para `R:\repos\infra-local`.
- Destino padrão do backup depois que `R:` existir.
- Linux: esta nota descreve o host Windows. O espelho ReFS e o Dev Drive são deste sistema.

## Fora desta nota

- Implementar os scripts.
- Clonar o Windows.
- Mover os repositórios.
- Tratar os repositórios que hoje estão em `D:`.
- Alterar as partições do Kingston.
- Implementar `archive`.
- Alterar `spec-root.md` do `infra-local` ou do `repols`.
- Fechar a spec 11.
