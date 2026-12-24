# Spec 12 — Volume de repositórios em ReFS

## Objetivo

Preparar neste host Windows a unidade `R:` em ReFS, Dev Drive, com espelho de duas vias dos dois SSD Samsung de 512 GB, a árvore `R:\repos\` e `R:\resources\`, e o store e o cache do pnpm em `R:\resources\cache\`. O npm e as outras ferramentas ficam no caminho de origem. O trabalho é de três scripts em `scripts/infra/repo-disks/`. Não entra comando novo no `repols`.

## Dependências

- Relação com `spec-root.md`: o `repols` continua sendo a visão global dos repositórios locais. Esta spec prepara o volume onde esses repositórios vivos ficam neste host.
- Specs anteriores: nenhuma no `repols`. A spec 11 de backup e a spec 13 de `archive` permanecem à parte.
- Ideia de origem: `ideas/organizacao-repos-refs.md`. A spec manda.
- Norma de script: `rules-scripts.md`, na medida do possível. `--uninstall` só em `configure-cache-folders.ps1`.
- Pré-requisitos técnicos: Windows com Storage Spaces e Dev Drive. Os dois membros já estão na placa-mãe, limpos e não inicializados. A operação de disco pede elevação de administrador.

## Decisões confirmadas (2026-12-22)

Nomes das categorias de `R:\repos\` atualizados em 2026-12-23: `devices`, `documents`, `objects` e `others`. A taxonomia interna de `infra-local` fica para decisão posterior.

- Unidade `R:`, rótulo `Repository`, ReFS, Dev Drive, integrity streams desligados.
- Espelho de duas vias. Os dois membros têm o mesmo papel.
- Membros deste host:
  - Samsung Lenovo `MZAMX512HCLV-00BL2`, serial NVMe `S7H3NF0YA02861`, serial Windows `0025_387A_51B0_544E`, 512.110.190.592 bytes.
  - Samsung HP `MZVL2512HCJQ-00BH1`, serial NVMe `S63ZNX0XA27571`, serial Windows `0025_38BA_41B0_DE6A`, 512.110.190.592 bytes.
- O Kingston `SNV3SM32T0` fica com o Windows. As partições dele não mudam.
- Árvore:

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
  resources\
    active-directory\
    cache\
```

- As subpastas de `R:\resources\cache\` nascem com o nome da pasta no manifesto, e só para o pnpm: `pnpm-store` e `pnpm-cache`.
- O npm permanece no caminho padrão. O operador escolhe npm ou pnpm em cada repo.
- nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as demais ferramentas do manifesto antigo ficam no caminho de origem.
- Sem `_scratch`. A pasta de arquivados fica para a spec 13.
- Repositórios que hoje estão em `D:` ficam de fora.
- O `spec-root.md` do `infra-local` continua com `D:\proj\infra-local`.
- Scripts:
  - `scripts/infra/repo-disks/create-disks.ps1`
  - `scripts/infra/repo-disks/create-disk-folders.ps1`
  - `scripts/infra/repo-disks/configure-cache-folders.ps1`
  - `scripts/infra/repo-disks/cache-manifest.md`
- Só `.ps1`. Linux fica fora. Não há `.sh`.
- Textos dos scripts são proposta. O usuário corrige o que não estiver certo.

## Escopo

### Scripts

- `create-disks.ps1` localiza os dois Samsung pelo modelo e pelo serial, recusa disco de boot ou de sistema e só formata com confirmação.
- `create-disk-folders.ps1` cria a árvore confirmada em `R:`. Não cria subpasta de cache de ferramenta.
- `configure-cache-folders.ps1` lê `cache-manifest.md`. Se o pnpm existir, aponta o store e o cache de metadados para `R:\resources\cache\`. Sem pnpm, `SKIP`. Não altera npm nem as outras ferramentas.
- Sem `R:`, o script de pastas e o de cache param.
- Os três scripts seguem `rules-scripts.md` na medida do possível: raiz por `spec-root.md` e `rules.md`, cabeçalho `table-cli`, `--help`, `--quiet`, `--force`, `--log`, mensagens `OK` `FAIL` `SKIP` `WARN`.
- Confirmação numerada: `0` = não, `1` = sim, Enter = default seguro `0`.
- `--uninstall` só existe em `configure-cache-folders.ps1`.
- `create-disks.ps1` e `create-disk-folders.ps1` não oferecem `--uninstall`.

### Discos deste host

- Os dois seriais acima são os membros. Outro disco não entra.
- Recusa se um membro for disco de boot ou de sistema.
- Recusa se a capacidade dos dois não for a mesma.
- Recusa se a saúde de um membro não estiver `Healthy`.
- Recusa se um membro não estiver presente.
- Recusa se a letra `R:` já estiver em uso por outro volume.
- Recusa se o pool ou o volume já existirem. Nesse caso não formata de novo.

### Criação do volume

1. Localiza os dois membros.
2. Aplica as recusas.
3. Mostra modelo, serial, capacidade e o aviso de que a ação apaga os dois discos.
4. Pede confirmação.
5. Cria o pool e o espelho de duas vias.
6. Formata o volume em ReFS, designa Dev Drive, atribui `R:` e o rótulo `Repository`. Integrity streams ficam desligados.
7. Relata letra, rótulo, sistema de arquivos, Dev Drive, integrity streams e estado do pool.

### Pastas

- Categorias em inglês: `os`, `software`, `devices`, `objects`, `documents`, `tre-pa`, `others`, `infra-local`.
- `infra-local` fica em `R:\repos\infra-local`. A taxonomia interna atual `os`, `tool`, `app`, `device`, `config` não é criada por este script, salvo a pasta `infra-local`. Os nomes internos ficam para decisão posterior.
- `R:\resources\active-directory` fica vazia. Esta spec não move a VM.
- `R:\resources\cache\` nasce vazia. As subpastas ficam para o script de cache.

### Cache

- O manifesto lista o pnpm: detecção, leitura do caminho atual, forma de apontar, o que preservar e a fonte.
- O script trabalha só no pnpm encontrado.
- Lê o caminho atual pela ferramenta. Não assume o padrão da documentação.
- Copia o conteúdo atual para o destino quando a origem existir e o destino estiver vazio.
- Confere o caminho depois da troca. Se falhar, não apaga a origem.
- `--uninstall` devolve o caminho anterior gravado. Não apaga `R:\resources\cache`.
- Não move `node_modules`, `target`, `.venv` nem cache de projeto.
- npm e pnpm usam pastas diferentes. pnpm tem store e cache de metadados separados. Só o pnpm muda.
- Destino: `R:\resources\cache\pnpm-store` e `R:\resources\cache\pnpm-cache`.
- npm, nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as outras ferramentas ficam no caminho de origem.

### Modos dos scripts

- Interativo: mostra o plano e pergunta `0` ou `1`. Enter vale `0`.
- `--quiet` não pergunta. Ação destrutiva com `--quiet` exige `--force`.
- Sem terminal, vale o mesmo que `--quiet`.
- `--quiet --force` executa sem pergunta.

## Textos propostos

- Disco: `{modelo} {serial} {capacidade} {saude}`
- Aviso: `This will erase both repository disks and create R:.`
- Confirmação do volume: `Create the repository volume? 0 = no, 1 = yes`
- Recusa boot: `{serial} is the boot or system disk.`
- Recusa capacidade: `The two disks do not have the same capacity.`
- Recusa saúde: `{serial} is not Healthy.`
- Recusa ausente: `{serial} was not found.`
- Recusa letra: `Drive letter R: is already in use.`
- Quiet sem force: `--quiet requires --force.`
- Sem `R:`: `R: is not available.`
- Volume criado: `OK R: Repository created.`
- Pasta: `OK Created {caminho}`
- pnpm ausente: `SKIP pnpm not found.`
- Cache apontado: `OK pnpm -> {caminho}`
- Cache falhou: `FAIL pnpm: {motivo}`
- Uninstall: `OK pnpm restored to {caminho}`

## Fora de escopo

- Implementar nesta escrita da spec.
- Comando `repols volume`.
- Clonar o Windows.
- Alterar as partições do Kingston.
- Mover os repositórios, inclusive os de `D:`.
- Mover a VM de `D:\vm\wins19`.
- Backup da VM. A spec 11 cobre repositório gerenciado.
- Comando `archive`. A spec 13 cobre.
- Alterar `spec-root.md` do `infra-local` ou do `repols`.
- Linux e scripts `.sh`.
- Integrity streams ligados.
- Fechar a spec 11.
- Mover `GOCACHE`, `node_modules`, `target` e `.venv`.
- Mover o cache do npm.
- Mover nvm, Maven, Gradle, Go, Cargo, rustup, NuGet, pip e as outras ferramentas para `R:`.

## Requisitos

1. `create-disks.ps1` identifica os dois Samsung pelo modelo e pelo serial.
2. Disco de boot ou de sistema, capacidade diferente, saúde diferente de `Healthy`, membro ausente ou letra `R:` ocupada interrompem a criação.
3. A criação apaga os dois membros, cria o espelho de duas vias e formata `R:` em ReFS, Dev Drive, rótulo `Repository`, integrity streams desligados.
4. `create-disk-folders.ps1` cria a árvore confirmada. Não cria `_scratch` nem pasta de arquivados.
5. `configure-cache-folders.ps1` lê o manifesto, age só no pnpm encontrado e aponta store e cache de metadados para `R:\resources\cache\`. npm e as outras ferramentas ficam no caminho de origem.
6. O Kingston não entra no pool e as partições dele não mudam.
7. `--quiet` sem `--force` não formata e não troca cache.
8. `--uninstall` de `configure-cache-folders.ps1` devolve os caminhos anteriores.

## Resultado esperado

Depois dos três scripts, o Explorer mostra `R:` com rótulo `Repository`. `R:\repos\` contém as oito categorias. `R:\resources\active-directory` e `R:\resources\cache\` existem. O pnpm grava store e cache em `R:\resources\cache\`. O npm e as outras ferramentas continuam no caminho de origem. O pool está saudável, com os dois Samsung. `C:`, `D:` e `M:` continuam no Kingston.

## Critérios de aceite

- [ ] `create-disks.ps1` lista os dois membros pelo serial e recusa boot, sistema, capacidade diferente, saúde ruim, membro ausente e letra `R:` ocupada.
- [ ] Sem confirmação, ou com `--quiet` sem `--force`, nada é formatado.
- [ ] Com confirmação, ou com `--force`, o volume `R:` existe em ReFS, Dev Drive, rótulo `Repository`, integrity streams desligados.
- [ ] O pool é espelho de duas vias dos dois seriais desta spec.
- [ ] A árvore confirmada existe. `_scratch` e pasta de arquivados não existem.
- [ ] `C:`, `D:` e `M:` permanecem no Kingston.
- [ ] O script de cache ignora pnpm ausente e, se o pnpm existir, aponta store e cache pelo mecanismo do manifesto. npm e as outras ferramentas permanecem no caminho de origem.
- [ ] `--uninstall` do script de cache devolve o caminho anterior e não apaga `R:\resources\cache`.
- [ ] Documentação atualizada (`status.md`, `timeline.md` quando aplicável)

## Impacto

- Usuários / operadores: três scripts deste host. O de disco apaga os dois Samsung. A confirmação é obrigatória no terminal.
- Arquitetura: o `repols` não ganha comando de volume.
- Documentação: na implementação, `scripts/readme.md` e `scripts/infra/repo-disks/`.

## Arquivos afetados

- `specs/to-do/spec-12-volume-refs.md`
- `ideas/organizacao-repos-refs.md`
- `specs/to-do/readme.md`
- `status.md`
- `timeline.md`
- `scripts/infra/repo-disks/cache-manifest.md`
- Na implementação: `scripts/infra/repo-disks/create-disks.ps1`, `create-disk-folders.ps1`, `configure-cache-folders.ps1`, `scripts/readme.md`

## Validações

- [ ] `create-disks.ps1` no host atual lista os dois Samsung e o Kingston fica de fora.
- [ ] Ensaio de recusa com `--quiet` sem `--force` não formata.
- [ ] A criação real só roda quando o usuário pedir, porque apaga os dois discos.
- [ ] Depois da criação, conferir letra, rótulo, ReFS, Dev Drive, integrity streams, pool e árvore.
- [ ] O script de cache, em ensaio, lê o manifesto e relata `SKIP` ou o caminho atual do pnpm, sem gravar, até o usuário pedir a troca.

## Riscos

- A criação apaga os dois Samsung. Mitigação: confirmação, `--force` no quiet, recusa de boot e sistema.
- Número de disco e PCI Slot mudam. Mitigação: identificar por modelo e serial.
- Integrity streams desligados não detectam corrupção silenciosa no conteúdo. Mitigação aceita: Git, remoto e backup da spec 11. O espelho cobre falha de um disco quando a leitura falha.
- Espelho de duas vias entrega cerca de 477 GiB, não a soma. A VM de cerca de 43 GiB cabe e cresce junto com os repositórios.
- `pnpm store path` depende do disco do diretório corrente. Mitigação: ler o store a partir de `C:\` e gravar `store-dir` absoluto em `R:`.
- Store do pnpm em `C:` com repositório em `R:` faz o pnpm copiar em vez de hardlink. Mitigação: store e cache do pnpm em `R:\resources\cache\`.

## Próxima spec

- Spec 11 de backup, já em `specs/to-do/spec-11-backup.md`.
- Spec 13 de `archive`, em `specs/to-do/spec-13-archive.md`.
