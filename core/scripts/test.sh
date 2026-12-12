#!/usr/bin/env bash
# test.sh — roda cargo test e a fumaça do binário repols
set -euo pipefail

QUIET=0
FORCE=0
HELP=0
SSH=0
LOG=""
CHECKS=0
FAILED=0

usage() {
    cat <<'EOF'
Uso: test.sh [--quiet|-q] [--force|-f] [--log <caminho>] [--ssh] [--help|-h]

Executa cargo test e confere a ajuda sem parâmetros e o list.

Opções:
  --quiet, -q     Silencia a identificação e o progresso
  --force, -f     Aceito para o mesmo contrato dos outros scripts; os testes rodam do mesmo jeito
  --log <caminho> Copia a saída para o arquivo indicado
  --ssh           Não limpa a tela e não faz perguntas
  --help, -h      Mostra esta ajuda
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -q|--quiet) QUIET=1 ;;
        -f|--force) FORCE=1 ;;
        -h|--help) HELP=1 ;;
        --ssh) SSH=1 ;;
        --log)
            shift
            LOG="${1:-}"
            if [[ -z "$LOG" ]]; then
                printf '%s\n' 'FAIL: --log exige um caminho' >&2
                exit 1
            fi
            ;;
        *)
            printf '%s\n' "FAIL: opção desconhecida: $1" >&2
            exit 1
            ;;
    esac
    shift
done

if [[ "$HELP" -eq 1 ]]; then
    usage
    exit 0
fi

if [[ -n "$LOG" ]]; then
    mkdir -p "$(dirname "$LOG")"
    : > "$LOG"
fi

info() {
    if [[ -n "$LOG" ]]; then
        printf '%s\n' "$*" >> "$LOG"
    fi
    if [[ "$QUIET" -eq 0 ]]; then
        printf '%s\n' "$*"
    fi
}

fail() {
    if [[ -n "$LOG" ]]; then
        printf '%s\n' "$*" >> "$LOG"
    fi
    printf '%s\n' "$*" >&2
}

check() {
    local name="$1" ok="$2" detail="$3"
    CHECKS=$((CHECKS + 1))
    if [[ "$ok" -eq 1 ]]; then
        info "OK   $name"
    else
        FAILED=$((FAILED + 1))
        fail "FAIL $name — $detail"
    fi
}

find_table_cli() {
    local product_root="${1:-}" candidate
    if command -v table-cli >/dev/null 2>&1; then
        command -v table-cli
        return 0
    fi
    if command -v table-cli.exe >/dev/null 2>&1; then
        command -v table-cli.exe
        return 0
    fi
    if [[ -x "${HOME}/.local/bin/table-cli" ]]; then
        printf '%s\n' "${HOME}/.local/bin/table-cli"
        return 0
    fi
    if [[ -n "${LOCALAPPDATA:-}" && -f "${LOCALAPPDATA}/table-cli/bin/table-cli.exe" ]]; then
        printf '%s\n' "${LOCALAPPDATA}/table-cli/bin/table-cli.exe"
        return 0
    fi
    if [[ -n "$product_root" && -d "$product_root/target" ]]; then
        candidate="$(find "$product_root/target" -type f \( -name table-cli -o -name table-cli.exe \) ! -path '*/deps/*' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2-)"
        if [[ -n "$candidate" ]]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    fi
    return 1
}

show_header() {
    local name="$1" purpose="$2" product_root="${3:-}" exe payload rendered line
    if ! exe="$(find_table_cli "$product_root")"; then
        fail 'FAIL: table-cli não encontrado para desenhar o cabeçalho'
        exit 1
    fi
    payload="$(printf '| Campo | Valor |\n| --- | --- |\n| Script | %s |\n| Função | %s |' "$name" "$purpose")"
    if ! rendered="$(env -u NO_COLOR "$exe" -i "$payload" --format md --style single --no-color --align left --width auto)"; then
        fail 'FAIL: table-cli não desenhou o cabeçalho'
        exit 1
    fi
    while IFS= read -r line; do
        info "$line"
    done <<< "$rendered"
}

find_product_root() {
    local dir parent
    dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    while true; do
        if [[ -f "$dir/Cargo.toml" ]] && grep -Eq 'name[[:space:]]*=[[:space:]]*"repols"' "$dir/Cargo.toml"; then
            printf '%s\n' "$dir"
            return 0
        fi
        parent="$(dirname "$dir")"
        if [[ "$parent" == "$dir" ]]; then
            return 1
        fi
        dir="$parent"
    done
}

if [[ "$QUIET" -eq 0 && "$SSH" -eq 0 && -t 1 ]]; then
    clear
fi

if ! ROOT="$(find_product_root)"; then
    fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do repols em /core)'
    exit 1
fi

show_header 'test.sh' 'Executa os testes do repols' "$ROOT"
info "Raiz do produto: $ROOT"
if [[ "$FORCE" -eq 1 ]]; then
    info 'OK   --force aceito; os testes rodam do mesmo jeito'
fi

if [[ "$QUIET" -eq 1 ]]; then
    if ! (cd "$ROOT" && cargo test --quiet); then
        fail 'FAIL: cargo test'
        exit 1
    fi
else
    if ! (cd "$ROOT" && cargo test); then
        fail 'FAIL: cargo test'
        exit 1
    fi
fi
check 'cargo test' 1 ''

BINARY=""
if ! cargo_json="$(cd "$ROOT" && cargo build --message-format=json)"; then
    fail 'FAIL: cargo build'
    exit 1
fi
while IFS= read -r line; do
    case "$line" in
        *'"executable":null'*) continue ;;
        *'"reason":"compiler-artifact"'*)
            found="$(printf '%s\n' "$line" | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p')"
            if [[ -n "$found" ]]; then
                BINARY="$found"
            fi
            ;;
    esac
done <<< "$cargo_json"

if [[ ! -f "$BINARY" ]]; then
    fail "FAIL: binário de teste ausente: $BINARY"
    exit 1
fi

set +e
help_out="$("$BINARY" 2>&1)"
help_code=$?
set -e
if [[ "$help_code" -eq 0 ]] && printf '%s\n' "$help_out" | grep -q 'list' && printf '%s\n' "$help_out" | grep -q 'scan'; then
    check 'ajuda sem parâmetros' 1 ''
else
    check 'ajuda sem parâmetros' 0 "código $help_code"
fi

set +e
list_out="$("$BINARY" list 2>&1)"
list_code=$?
set -e
if [[ "$list_code" -eq 0 ]] && printf '%s\n' "$list_out" | grep -q 'MANAGED REPOSITORIES'; then
    check 'list sem fetch' 1 ''
else
    check 'list sem fetch' 0 "código $list_code"
fi

info "Resumo: $CHECKS verificações, $FAILED falhas"
if [[ "$FAILED" -gt 0 ]]; then
    exit 1
fi
exit 0
