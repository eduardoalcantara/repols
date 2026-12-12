#!/usr/bin/env bash
# build.sh — compila o repols em modo release
set -euo pipefail

QUIET=0
FORCE=0
HELP=0
SSH=0
LOG=""

usage() {
    cat <<'EOF'
Usage: build.sh [--quiet|-q] [--force|-f] [--log <path>] [--ssh] [--help|-h]

Builds the repols release binary.

Options:
  --quiet, -q     Hides the identification and the progress
  --force, -f     Removes the previous release binary before building
  --log <path>    Copies the output to the given file
  --ssh           Does not clear the screen and does not ask questions
  --help, -h      Shows this help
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
                printf '%s\n' 'FAIL: --log requires a path' >&2
                exit 1
            fi
            ;;
        *)
            printf '%s\n' "FAIL: unknown option: $1" >&2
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
        fail 'FAIL: table-cli was not found to draw the header'
        exit 1
    fi
    payload="$(printf '| Field | Value |\n| --- | --- |\n| Script | %s |\n| Purpose | %s |' "$name" "$purpose")"
    if ! rendered="$(env -u NO_COLOR "$exe" -i "$payload" --format md --style single --no-color --align left --width auto)"; then
        fail 'FAIL: table-cli did not draw the header'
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
    fail 'FAIL: product root not found (marker: repols Cargo.toml in /core)'
    exit 1
fi

show_header 'build.sh' 'Builds repols in release mode' "$ROOT"
info "Raiz do produto: $ROOT"

if [[ "$FORCE" -eq 1 && -d "$ROOT/target" ]]; then
    while IFS= read -r old; do
        [[ -n "$old" ]] || continue
        rm -f "$old"
        info "OK   removed previous binary: $old"
    done < <(find "$ROOT/target" -type f \( -path '*/release/repols' -o -path '*/release/repols.exe' \))
fi

BINARY=""
if ! cargo_json="$(cd "$ROOT" && cargo build --release --message-format=json)"; then
    fail 'FAIL: cargo build --release'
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
    fail "FAIL: binary was not produced: $BINARY"
    exit 1
fi

info "OK   binary: $BINARY"
info 'Summary: release build finished'
exit 0
