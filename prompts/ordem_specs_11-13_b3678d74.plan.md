---
name: Ordem specs 11-13
overview: "Implementar as três specs nesta ordem: 11 (backup), 13 (archive), 12 (volume R:). Backup e archive são produto e compartilham list/config; o volume fica por último porque apaga disco e não bloqueia os comandos."
todos:
  - id: impl-spec-11
    content: "Implementar spec 11: repols backup, .bkpignore, list BK, view, schedule Windows, testes e docs"
    status: completed
  - id: impl-spec-13
    content: "Implementar spec 13: repols archive, --unarchive, --path, linha no list, testes e docs"
    status: completed
  - id: impl-spec-12-scripts
    content: "Implementar spec 12: tres scripts repo-disks, ensaio sem formatar; formatar R: so com confirmacao nova"
    status: completed
isProject: false
---

# Implementação das specs 11, 13 e 12

## Ordem escolhida: 11, depois 13, depois 12

A numeração 11 → 12 → 13 não é a melhor ordem de execução.

1. **Spec 11 primeiro.** É o maior comando de produto. Acrescenta campos no [`core/src/config/mod.rs`](core/src/config/mod.rs), coluna `BK` no `list` e linha `backup` no `view`. A spec 12 cita o backup como mitigação; ter a cópia pronta antes de qualquer mudança de disco reduz risco. O destino do backup é pasta local escolhida pelo usuário; não depende de `R:`.
2. **Spec 13 em seguida.** Também é produto e mexe nos mesmos pontos: CLI, `repols.json`, `list`. A lista de arquivados usa as mesmas colunas de `repols list`. Se o `BK` da spec 11 já existir, o `archive` reutiliza o render atual. Fazer 13 antes de 11 obrigaria a voltar no `list` para incluir `BK`. A pasta de arquivados não tem caminho fixo; `--path` resolve isso sem esperar o volume.
3. **Spec 12 por último.** Não entra comando no `repols`. São três scripts deste host em [`scripts/infra/repo-disks/`](scripts/infra/repo-disks/). Não move repositório de `D:`. A criação de `R:` apaga os dois Samsung e só roda com confirmação explícita na hora. Os comandos 11 e 13 funcionam sem `R:`.

```mermaid
flowchart LR
  spec11[Spec11_backup]
  spec13[Spec13_archive]
  spec12[Spec12_volume]
  spec11 --> spec13 --> spec12
```

Specs 11 e 13 não se bloqueiam com 12. Spec 12 declara 11 e 13 fora de escopo. Não misturar as três numa entrega só: cada spec fecha testes, docs, `status.md` e `timeline.md` antes da seguinte.

## Spec 11 — `repols backup`

Escopo: [`specs/to-do/spec-11-backup.md`](specs/to-do/spec-11-backup.md).

- Módulo novo `core/src/backup/`, comando em [`core/src/cli/mod.rs`](core/src/cli/mod.rs), textos em `core/src/text/en.rs` e `pt_br.rs`.
- Config no `repols.json`; no repo só `.bkpignore`. `.git` e `node_modules` nunca entram.
- `list` ganha `BK`; `view` ganha a linha `backup`.
- No Windows: `schedule on` / `schedule off` no bloqueio.
- Testes em pasta temporária. Docs: `docs/backup_flow.md`, `list_flow.md`, `view_flow.md`, `usuario.md`, `tecnica.md`, `ia.md`.
- Seguir [`software-development-rules.md`](software-development-rules.md): domínio separado de IO, testes no crate.
- Fora desta entrega: API do Google Drive, Linux schedule, implementar archive ou volume.

## Spec 13 — `repols archive`

Escopo: [`specs/to-do/spec-13-archive.md`](specs/to-do/spec-13-archive.md).

- `repols archive` lista arquivados com as colunas do `list` já com `BK`.
- `repols archive <repo>` move e mantém o gerenciamento. `--unarchive` devolve. `--path` grava a pasta.
- `list` omite arquivado e, se houver, mostra a linha da quantidade.
- Não fixar o caminho da pasta de arquivados. Não mover disco. Não alterar backup além do que o `list` compartilhado exigir.
- Testes em pasta temporária. Docs: fluxo da área, `usuario.md`, `tecnica.md`, `ia.md`, `list_flow.md`.

## Spec 12 — volume `R:` e pnpm

Escopo: [`specs/to-do/spec-12-volume-refs.md`](specs/to-do/spec-12-volume-refs.md).

- Criar `create-disks.ps1`, `create-disk-folders.ps1`, `configure-cache-folders.ps1` em [`scripts/infra/repo-disks/`](scripts/infra/repo-disks/), lendo [`cache-manifest.md`](scripts/infra/repo-disks/cache-manifest.md).
- Seguir [`rules-scripts.md`](rules-scripts.md) na medida do possível. `--uninstall` só no script de cache.
- Só o pnpm muda: `R:\resources\cache\pnpm-store` e `pnpm-cache`. npm e as outras ferramentas ficam na origem.
- Identificar os Samsung por modelo e serial. Recusar boot, sistema, capacidade diferente, saúde ruim, membro ausente, `R:` ocupado.
- Ensaio: listar discos, `--quiet` sem `--force` não formata, script de cache sem `R:` para.
- **Não formatar** os dois Samsung nesta implementação até você confirmar de novo na hora, porque a ação apaga os discos.
- Não mover repos de `D:`, não mover a VM, não criar pasta de arquivados.

## O que cada entrega atualiza

- Código ou scripts da spec em curso.
- Docs da área, `status.md`, `timeline.md`.
- Spec permanece em `specs/to-do/` até os critérios de aceite fecharem; só então vai para `specs/done/`.

## Fora deste planejamento

- Commit e push, salvo pedido.
- `scripts/validation/validate-structure.ps1`.
- Formatar disco sem confirmação nova.
