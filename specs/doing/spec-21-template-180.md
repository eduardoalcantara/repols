# Spec 21 — Template 1.8.0: Gatilho de Atualização e Seleção de SO

## Objetivo

Atualizar a governança do template para a versão 1.8.0, garantindo que agentes de IA perguntem imediatamente ao usuário sobre a aplicação de mudanças quando o template é atualizado, e introduzindo a escolha do Sistema Operacional (`target_os`) na inicialização do repositório para evitar scripts e regras desnecessárias.

## Dependências

- Relação com `spec-root.md`: governança de repositórios gerenciados e entrega do template unificado.
- Specs anteriores: `spec-02` (`.managed-repo`), `spec-03` (`init`), `spec-08` (template governado), `spec-09` (caminho do template).
- Pré-requisitos técnicos: `repols` gerenciando entrega e atualização de templates em `.repols/template/`.

## Decisões confirmadas (2026-12-31)

1. **Mecanismo de detecção de atualização**:
   - `repols template update` (e `init --template` quando atualiza versão entregue) gera o arquivo flag `.repols/template-update-pending`.
   - O template incorpora no `_AGENTS.md` a seção `## Gatilho — Atualização de template`.
   - O agente do repositório deve consultar esse gatilho no início de cada turno: se `.repols/template-update-pending` existir, ou se a versão em `.repols/template/.template-version` for mais recente que `template_version` no `.managed-repo`, o agente pausa imediatamente e pergunta ao usuário se deseja aplicar as mudanças do template antes de atender o pedido do usuário.
   - Concluída a aplicação e o commit das mudanças, o arquivo flag `.repols/template-update-pending` é apagado.
2. **Seleção de Sistema Operacional (`target_os`)**:
   - Na inicialização do template em repositório que ainda não tem `target_os` definido, o agente do repo pergunta ao usuário qual SO será utilizado: (1) só Windows, (2) só Linux, (3) ambos, ou (4) outro.
   - O campo `target_os` é registrado na seção `[data]` do `.managed-repo` com os valores `"windows"`, `"linux"`, `"both"` ou o valor customizado.
   - O agente remove do repositório os arquivos de script e documentação da plataforma não utilizada (`.ps1`/`tools-windows.md` ou `.sh`/`tools-linux.md`) e ajusta `min-tree.txt` e `AGENTS.md` correspondentes.
3. **Versão do Template**:
   - O template sobe para a versão `1.8.0`.
   - A spec foi aceita pelo usuário e está em implementação.

## Escopo

### 1. Gatilho de Atualização de Template

- O comando `repols template update` cria o arquivo vazio `.repols/template-update-pending` após entregar a pasta de template no repositório alvo.
- Em `core/template/_AGENTS.md` (e no template entregue), é adicionada a seção:
  ```markdown
  ## Gatilho — Atualização de template

  No início do turno, antes de atender ao pedido do usuário:
  1. Verifique se o arquivo `.repols/template-update-pending` existe, ou se `.repols/template/.template-version` contém versão superior a `template_version` em `.managed-repo`.
  2. Se uma dessas condições for verdadeira: pause o pedido do usuário e pergunte imediatamente:
     "Detectei que o template do repols foi atualizado para a versão {nova} (atual neste repositório: {atual}). Deseja aplicar as mudanças do template agora? Sim mostra o que vai mudar antes de aplicar. Não adia a atualização."
  3. Se o usuário responder Sim:
     - Leia as seções de `.repols/template/template-changes.md` acima da `template_version` atual deste repositório.
     - Mostre o que vai mudar e aplique somente após a confirmação.
     - Atualize `template_version` no `.managed-repo`.
     - Exclua o arquivo `.repols/template-update-pending`.
     - Faça o commit das alterações do template junto com `.repols/template/` e `.managed-repo`.
  ```
- O `.managed-repo` na seção de compatibilidade reforça a obrigação de priorizar a aplicação do template quando o gatilho estiver ativo.

### 2. Seleção de Sistema Operacional (`target_os`)

- O modelo do `.managed-repo` ganha o campo opcional `target_os` na seção `[data]`:
  ```toml
  target_os = "windows" # ou "linux", "both", etc.
  ```
- Durante a aplicação inicial do template (gatilho de inicialização ou prompt de entrega), o agente pergunta ao usuário:
  *"Qual sistema operacional será usado neste repositório? (1) Só Windows, (2) Só Linux, (3) Ambos, (4) Outro."*
- Conforme a escolha:
  - **Só Windows (`windows`)**:
    - Mantém: `core/scripts/release.ps1`, `scripts/validation/validate-structure.ps1`, `tools-windows.md`.
    - Remove: `core/scripts/release.sh`, `scripts/validation/validate-structure.sh`, `tools-linux.md`.
    - Remove referências aos scripts `.sh` e `tools-linux.md` em `min-tree.txt` e regras de validação.
  - **Só Linux (`linux`)**:
    - Mantém: `core/scripts/release.sh`, `scripts/validation/validate-structure.sh`, `tools-linux.md`.
    - Remove: `core/scripts/release.ps1`, `scripts/validation/validate-structure.ps1`, `tools-windows.md`.
    - Remove referências aos scripts `.ps1` e `tools-windows.md` em `min-tree.txt` e regras de validação.
  - **Ambos (`both`)**:
    - Mantém scripts e ferramentas de ambas as plataformas.
  - **Outro**:
    - Usuário define os scripts necessários; scripts não utilizados podem ser descartados.

### 3. Atualizações no Template 1.8.0

- Atualização de `.template-version` para `1.8.0`.
- Registro das alterações em `template-changes.md` sob a seção `## 1.8.0 — 2026-12-31`.
- Ajuste de `_AGENTS.md` com o novo gatilho e a instrução sobre `target_os`.
- Ajuste de `.managed-repo` com a regra de compatibilidade atualizada.

## Fora de escopo

- Forçar remoção retroativa de scripts em repositórios que já estejam com template 1.7.0 sem que o usuário confirme.
- `repols` alterar diretamente arquivos dentro de `core/scripts/` do repositório (quem altera é a IA do repo alvo).

## Requisitos

1. `repols template update` e entregas com atualização geram `.repols/template-update-pending`.
2. O template `1.8.0` entrega `_AGENTS.md` contendo `## Gatilho — Atualização de template`.
3. O template `1.8.0` documenta em `template-changes.md` a regra do gatilho e o campo `target_os`.
4. O parser de `.managed-repo` no `repols` suporta leitura e gravação de `target_os`.
5. Testes automatizados do crate cobrem a geração do flag e a preservação do campo `target_os`.

## Resultado esperado

Ao receber uma atualização de template via `repols template update`, o repositório ganha a flag e o agente de IA é forçado pelo `AGENTS.md` a abrir o próximo turno perguntando ao usuário se deseja atualizar o template, sem esperar uma ordem manual. Na criação ou primeiro setup, o agente pergunta o SO alvo e descarta os scripts da plataforma irrelevante.

## Critérios de aceite

- [x] Spec registrada e validada pelo usuário.
- [x] `repols template update` cria `.repols/template-update-pending` na entrega.
- [x] `core/template` e `.repols/template` sobem para versão `1.8.0`.
- [x] `template-changes.md` documenta a versão `1.8.0` e os passos para a IA do repo alvo.
- [x] `_AGENTS.md` do template inclui `## Gatilho — Atualização de template` e orientação sobre `target_os`.
- [x] `target_os` é lido e serializado no `ManagedData` do `repols`.
- [x] Testes do crate passam com `cargo test --offline`.
- [x] Documentação atualizada (`status.md`, `timeline.md`).

## Arquivos afetados

- `specs/doing/spec-21-template-180.md`
- `specs/doing/readme.md`
- `specs/to-do/readme.md`
- `status.md`
- `timeline.md`
- `core/template/.template-version`
- `core/template/template-changes.md`
- `core/template/_AGENTS.md`
- `.repols/template/*`
- `core/src/managed/mod.rs`
- `core/src/template/mod.rs`
