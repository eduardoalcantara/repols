#!/usr/bin/env bash
# assemble-mini-repo.sh — monta o mini-repo com _ no nome de cada arquivo
set -euo pipefail

DEST=""
HELP=0
QUIET=0
FORCE=0
SSH=0
LOG=""
UNKNOWN=""

usage() {
  cat <<'EOF'
Uso: assemble-mini-repo.sh --dest <pasta> [--quiet] [--force] [--ssh] [--log <arquivo>] [--help]

Monta o mini-repo: copia a arvore do template, poe _ no inicio do nome de cada arquivo e preserva o git do destino.

Opcoes:
  --dest <pasta>   Obrigatorio. Unico lugar em que o script escreve
  --quiet, -q      Nao pergunta
  --force, -f      Permite destino que ja existe e nao tem .git
  --ssh            Sem terminal. Exige --log
  --log <arquivo>  Copia stdout e stderr para o arquivo
  --help, -h       Mostra esta ajuda
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --help|-h) HELP=1; shift ;;
    --quiet|-q) QUIET=1; shift ;;
    --force|-f) FORCE=1; shift ;;
    --ssh) SSH=1; shift ;;
    --dest)
      if [[ $# -lt 2 ]]; then
        UNKNOWN="--dest"
        shift
      else
        DEST="$2"
        shift 2
      fi
      ;;
    --log)
      if [[ $# -lt 2 ]]; then
        UNKNOWN="--log"
        shift
      else
        LOG="$2"
        shift 2
      fi
      ;;
    *)
      UNKNOWN="$1"
      shift
      ;;
  esac
done

write_out() {
  printf '%s\n' "$1"
  if [[ -n "$LOG" ]]; then
    printf '%s\n' "$1" >> "$LOG"
  fi
}

write_err() {
  printf '%s\n' "$1" >&2
  if [[ -n "$LOG" ]]; then
    printf '%s\n' "$1" >> "$LOG"
  fi
}

fail() {
  write_err "FAIL: $1"
  exit 1
}

if [[ "$HELP" -eq 1 ]]; then
  usage
  exit 0
fi

if [[ -n "$UNKNOWN" ]]; then
  fail "argumento desconhecido: $UNKNOWN"
fi

if [[ "$SSH" -eq 1 && -z "$LOG" ]]; then
  fail "--ssh exige --log"
fi

if [[ -z "$DEST" ]]; then
  fail "--dest e obrigatorio"
fi

find_repo_root() {
  local dir
  dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  while [[ "$dir" != "/" ]]; do
    if [[ -f "$dir/spec-root.md" && -f "$dir/rules.md" ]]; then
      printf '%s\n' "$dir"
      return 0
    fi
    dir="$(dirname "$dir")"
  done
  return 1
}

ROOT="$(find_repo_root || true)"
if [[ -z "$ROOT" ]]; then
  fail "raiz do repositorio nao encontrada (marcadores: spec-root.md + rules.md)"
fi

ROOT="$(cd "$ROOT" && pwd)"

if [[ -n "$LOG" ]]; then
  log_dir="$(dirname "$LOG")"
  if [[ "$log_dir" != "." && ! -d "$log_dir" ]]; then
    fail "pasta do --log nao existe: $log_dir"
  fi
  [[ -f "$LOG" ]] || : > "$LOG"
fi

if [[ -d "$DEST" ]]; then
  DEST_ABS="$(cd "$DEST" && pwd)"
elif [[ -e "$DEST" ]]; then
  fail "--dest existe e nao e pasta: $DEST"
else
  DEST_PARENT="$(dirname "$DEST")"
  if [[ "$DEST_PARENT" == "." ]]; then
    DEST_PARENT="$(pwd)"
  else
    mkdir -p -- "$DEST_PARENT"
    DEST_PARENT="$(cd "$DEST_PARENT" && pwd)"
  fi
  DEST_ABS="$DEST_PARENT/$(basename "$DEST")"
fi

if [[ "$DEST_ABS" == "$ROOT" ]]; then
  fail "--dest nao pode ser a raiz do template"
fi

write_out "assemble-mini-repo.sh — montar o mini-repo com _ no nome de cada arquivo"
if [[ "$QUIET" -eq 1 ]]; then
  write_out "OK modo: quiet"
fi

under_git() {
  [[ "$1" == ".git" || "$1" == .git/* ]]
}

under_dest() {
  local path="$1"
  [[ "$path" == "$DEST_ABS" || "$path" == "$DEST_ABS"/* ]]
}

dest_rel() {
  local rel="$1"
  local dir name
  dir="$(dirname "$rel")"
  name="$(basename "$rel")"
  if [[ "$dir" == "." ]]; then
    printf '_%s\n' "$name"
  else
    printf '%s/_%s\n' "$dir" "$name"
  fi
}

LIST="$(mktemp)"
trap 'rm -f "$LIST"' EXIT

find "$ROOT" -mindepth 1 \
  \( -type d -name .git -prune \) -o \
  \( -path "$DEST_ABS" -prune \) -o \
  \( -path "$DEST_ABS/*" -prune \) -o \
  -print0 > "$LIST.0"

while IFS= read -r -d '' path; do
  rel="${path#"$ROOT"/}"
  under_git "$rel" && continue
  if [[ -L "$path" ]]; then
    write_out "WARN: symlink ignorado: $rel"
    continue
  fi
  if [[ -d "$path" ]]; then
    printf 'D %s\n' "$rel" >> "$LIST"
  elif [[ -f "$path" ]]; then
    printf 'F %s\n' "$rel" >> "$LIST"
  fi
done < "$LIST.0"
rm -f "$LIST.0"

EXISTED=0
HAS_GIT=0
if [[ -d "$DEST_ABS" ]]; then
  EXISTED=1
  [[ -d "$DEST_ABS/.git" ]] && HAS_GIT=1
fi

if [[ "$EXISTED" -eq 1 && "$HAS_GIT" -eq 0 && "$FORCE" -eq 0 ]]; then
  fail "destino existe e nao tem .git; use --force"
fi

if [[ "$EXISTED" -eq 0 ]]; then
  mkdir -p -- "$DEST_ABS"
  write_out "OK pasta: $DEST_ABS"
fi

if [[ "$HAS_GIT" -eq 0 ]]; then
  git init "$DEST_ABS"
  write_out "OK git: iniciado"
else
  write_out "OK git: preservado"
fi

FILE_COUNT=0
while IFS= read -r line || [[ -n "$line" ]]; do
  kind="${line%% *}"
  rel="${line#* }"
  if [[ "$kind" == "D" ]]; then
    mkdir -p -- "$DEST_ABS/$rel"
  elif [[ "$kind" == "F" ]]; then
    target="$(dest_rel "$rel")"
    mkdir -p -- "$DEST_ABS/$(dirname "$target")"
    cp -f -- "$ROOT/$rel" "$DEST_ABS/$target"
    FILE_COUNT=$((FILE_COUNT + 1))
  fi
done < "$LIST"

# Remove arquivo montado sem par na origem. Nao mexe em .git nem nos dois controles.
declare -A EXPECTED=()
while IFS= read -r line || [[ -n "$line" ]]; do
  kind="${line%% *}"
  rel="${line#* }"
  [[ "$kind" == "F" ]] || continue
  EXPECTED["$(dest_rel "$rel")"]=1
done < "$LIST"

while IFS= read -r -d '' path; do
  rel="${path#"$DEST_ABS"/}"
  under_git "$rel" && continue
  [[ "$rel" == ".template-version" || "$rel" == "template-changes.md" ]] && continue
  if [[ -n "$LOG" ]]; then
    log_abs="$(cd "$(dirname "$LOG")" && pwd)/$(basename "$LOG")"
    [[ "$path" == "$log_abs" ]] && continue
  fi
  base="$(basename "$rel")"
  if [[ "$base" == _* && -z "${EXPECTED[$rel]+x}" ]]; then
    rm -f -- "$path"
    write_out "OK removido: $rel"
  fi
done < <(find "$DEST_ABS" \( -type d -name .git -prune \) -o -type f -print0)

declare -A SOURCE_DIRS=()
while IFS= read -r line || [[ -n "$line" ]]; do
  kind="${line%% *}"
  rel="${line#* }"
  [[ "$kind" == "D" ]] || continue
  SOURCE_DIRS["$rel"]=1
done < "$LIST"

find "$DEST_ABS" -mindepth 1 -depth -type d \
  ! -name .git ! -path "$DEST_ABS/.git" ! -path "$DEST_ABS/.git/*" \
  -print0 |
while IFS= read -r -d '' dir; do
  rel="${dir#"$DEST_ABS"/}"
  under_git "$rel" && continue
  [[ -n "${SOURCE_DIRS[$rel]+x}" ]] && continue
  if [[ -z "$(find "$dir" -mindepth 1 -maxdepth 1 -print -quit)" ]]; then
    rmdir -- "$dir"
    write_out "OK pasta removida: $rel"
  fi
done

if [[ -f "$DEST_ABS/.template-version" ]]; then
  write_out "OK .template-version: mantido"
else
  printf '%s\n' '1.0.0' > "$DEST_ABS/.template-version"
  write_out "OK .template-version: criado"
fi

if [[ -f "$DEST_ABS/template-changes.md" ]]; then
  write_out "OK template-changes.md: mantido"
else
  today="$(date +%Y-%m-%d)"
  cat > "$DEST_ABS/template-changes.md" <<EOF
# template-changes.md

## 1.0.0 — $today

- **Versão:** 1.0.0
- **Data:** $today
- **O que mudou:** primeira montagem do mini-repo a partir do template.
- **Por quê:** o mini-repo passa a ter git próprio e um \`_\` no início do nome de cada arquivo.
- **Arquivos afetados:** a árvore do template, exceto \`.git\`.
- **O que a IA do repo alvo deve fazer:** tirar exatamente um \`_\` do início do nome ao levar um arquivo para o lugar dele. Em conflito, vale a norma local daquele repo.
EOF
  write_out "OK template-changes.md: criado"
fi

write_out "OK arquivos: $FILE_COUNT"
exit 0
