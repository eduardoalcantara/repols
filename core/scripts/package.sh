#!/usr/bin/env bash
# package.sh — monta o pacote do repols com o template
set -euo pipefail

QUIET=0
FORCE=0
HELP=0
SSH=0
LOG=""

usage() {
    cat <<'EOF'
Usage: package.sh [--quiet|-q] [--force|-f] [--log <path>] [--ssh] [--help|-h]

Builds core/dist/repols-<version>-linux-x64.zip with the release binary, template.zip and install.sh.
template.zip includes the template .git. A dirty template tree fails unless --force.

Options:
  --quiet, -q     Hides the identification and the progress
  --force, -f     Allows a dirty template tree and replaces an existing package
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
    if [[ -x "${HOME}/.local/bin/table-cli" ]]; then
        printf '%s\n' "${HOME}/.local/bin/table-cli"
        return 0
    fi
    if [[ -n "$product_root" && -d "$product_root/target" ]]; then
        candidate="$(find "$product_root/target" -type f -name table-cli ! -path '*/deps/*' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2-)"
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

show_header 'package.sh' 'Packs the repols binary and the template' "$ROOT"
info "Product root: $ROOT"

VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
if [[ -z "$VERSION" ]]; then
    fail 'FAIL: package version was not found in Cargo.toml'
    exit 1
fi

BINARY=""
if [[ -d "$ROOT/target" ]]; then
    BINARY="$(find "$ROOT/target" -type f -path '*/release/repols' -printf '%T@ %p\n' | sort -nr | head -n 1 | cut -d' ' -f2- || true)"
fi
if [[ ! -f "$BINARY" ]]; then
    fail 'FAIL: release binary is missing. Run build.sh.'
    exit 1
fi

TEMPLATE="$ROOT/template"
if [[ ! -d "$TEMPLATE" ]]; then
    fail 'FAIL: core/template is missing'
    exit 1
fi
if [[ ! -d "$TEMPLATE/.git" ]]; then
    fail 'FAIL: core/template is not a git repository'
    exit 1
fi
if [[ -n "$(git -C "$TEMPLATE" status --porcelain)" && "$FORCE" -eq 0 ]]; then
    fail 'FAIL: core/template has a dirty tree. Use --force to pack it anyway.'
    exit 1
fi
if [[ -n "$(git -C "$TEMPLATE" status --porcelain)" ]]; then
    info 'WARN: core/template has a dirty tree and --force was set'
fi

if ! command -v zip >/dev/null 2>&1; then
    fail 'FAIL: zip was not found'
    exit 1
fi

DIST="$ROOT/dist"
PACKAGE="$DIST/repols-$VERSION-linux-x64.zip"
if [[ -f "$PACKAGE" && "$FORCE" -eq 0 ]]; then
    fail "FAIL: $PACKAGE already exists. Use --force to replace it."
    exit 1
fi

STAGE="$(mktemp -d)"
cleanup() { rm -rf "$STAGE"; }
trap cleanup EXIT
(
    cd "$TEMPLATE"
    zip -qr "$STAGE/template.zip" .
)
cp -f "$BINARY" "$STAGE/repols"
cp -f "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/install.sh" "$STAGE/install.sh"
mkdir -p "$DIST"
rm -f "$PACKAGE"
(
    cd "$STAGE"
    zip -qr "$PACKAGE" template.zip repols install.sh
)
info "OK   package: $PACKAGE"
info 'Summary: package finished'
exit 0
