#!/usr/bin/env bash
# release.sh — compila o repols em release e copia o executável e o template para --local-dest
set -euo pipefail

LOCAL_DEST=""
QUIET=0
HELP=0
UNKNOWN=""

usage() {
    cat <<'EOF'
Usage: release.sh --local-dest <folder> [--quiet] [--help]

Builds the repols release binary and copies it, with core/template, to the folder saved by repols release --path.

Options:
  --local-dest <folder>  Destination folder. Required
  --quiet, -q            Hides the identification and the progress
  --help, -h             Shows this help
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -h|--help) HELP=1; shift ;;
        -q|--quiet) QUIET=1; shift ;;
        --local-dest)
            if [[ $# -lt 2 ]]; then
                UNKNOWN="--local-dest"
                break
            fi
            LOCAL_DEST="$2"
            shift 2
            ;;
        *) UNKNOWN="$1"; break ;;
    esac
done

info() {
    if [[ "$QUIET" -eq 0 ]]; then
        printf '%s\n' "$*"
    fi
}

fail() {
    printf '%s\n' "FAIL: $1" >&2
    exit 1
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
        fail 'table-cli was not found to draw the header'
    fi
    payload="$(printf '| Script | %s |\n| --- | --- |\n| Função | %s |' "$name" "$purpose")"
    if ! rendered="$(env -u NO_COLOR "$exe" -i "$payload" --format md --style single --no-color --align left --width auto)"; then
        fail 'table-cli did not draw the header'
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

build_release_binary() {
    local root="$1" cargo_json line found binary=""
    if ! cargo_json="$(cd "$root" && cargo build --release --message-format=json)"; then
        fail 'cargo build --release'
    fi
    while IFS= read -r line; do
        case "$line" in
            *'"executable":null'*) continue ;;
            *'"reason":"compiler-artifact"'*)
                found="$(printf '%s\n' "$line" | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p')"
                if [[ -n "$found" ]]; then
                    binary="$found"
                fi
                ;;
        esac
    done <<< "$cargo_json"
    if [[ ! -f "$binary" ]]; then
        fail "binary was not produced: $binary"
    fi
    printf '%s\n' "$binary"
}

copy_template_folder() {
    local source="$1" dest="$2"
    if [[ ! -d "$source" ]]; then
        fail 'core/template is missing'
    fi
    if [[ ! -d "$source/.git" ]]; then
        fail 'core/template is not a git repository'
    fi
    if [[ ! -f "$source/.template-version" ]]; then
        fail 'core/template is missing .template-version'
    fi
    rm -rf "$dest"
    mkdir -p "$dest"
    cp -a "$source"/. "$dest"/
    if [[ ! -d "$dest/.git" ]]; then
        fail 'copied template is missing .git'
    fi
}

if [[ "$HELP" -eq 1 ]]; then
    usage
    exit 0
fi

if [[ -n "$UNKNOWN" ]]; then
    fail "unknown argument: $UNKNOWN"
fi

if [[ -z "$LOCAL_DEST" ]]; then
    fail '--local-dest is required'
fi

if ! ROOT="$(find_product_root)"; then
    fail 'product root not found (marker: repols Cargo.toml in /core)'
fi

if [[ "$QUIET" -eq 0 ]]; then
    show_header 'release.sh' 'Builds the repols release binary and copies it with the template to the local dest' "$ROOT"
fi

SOURCE="$(build_release_binary "$ROOT")"
info "OK   binary: $SOURCE"

mkdir -p "$LOCAL_DEST"
DEST_BIN="$LOCAL_DEST/repols"
cp -f "$SOURCE" "$DEST_BIN"
info "OK   copied: $SOURCE"
info "OK   dest: $DEST_BIN"

TEMPLATE_SOURCE="$ROOT/template"
TEMPLATE_DEST="$LOCAL_DEST/template"
copy_template_folder "$TEMPLATE_SOURCE" "$TEMPLATE_DEST"
info "OK   copied: $TEMPLATE_SOURCE"
info "OK   dest: $TEMPLATE_DEST"
info 'Summary: release build and copy finished'
exit 0
