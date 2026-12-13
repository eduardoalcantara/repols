#!/usr/bin/env bash
# install.sh — instala ou remove o binário release do repols
set -euo pipefail

QUIET=0
FORCE=0
HELP=0
SSH=0
UNINSTALL=0
LOG=""

usage() {
    cat <<'EOF'
Usage: install.sh [--uninstall] [--quiet|-q] [--force|-f] [--log <path>] [--ssh] [--help|-h]

Copies the release binary to ~/.local/bin and, when that folder is not on PATH, appends a marked block to ~/.profile.
When template.zip sits next to this script, it is extracted to ~/.local/share/repols/template. After that, if git can reach the remote and the copy is behind, it is fast-forwarded. Without the zip, git clones https://github.com/eduardoalcantara/repols-template.git there.
--uninstall removes only the binary, the template folder this script created, the manifest, and the PATH block created by this script.

Options:
  --uninstall     Undoes the install recorded by this script
  --quiet, -q     Hides the identification and the progress
  --force, -f     Allows replacing a foreign file, or uninstalling without asking
  --log <path>    Copies the output to the given file
  --ssh           Does not clear the screen and does not ask questions
  --help, -h      Shows this help

Uninstall with --quiet or --ssh requires --force.
At the uninstall question: 1 = yes, 0 = no, Enter = 0.
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -q|--quiet) QUIET=1 ;;
        -f|--force) FORCE=1 ;;
        -h|--help) HELP=1 ;;
        --ssh) SSH=1 ;;
        --uninstall) UNINSTALL=1 ;;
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

confirm_uninstall() {
    local answer
    while true; do
        printf '%s\n' 'Uninstall the repols installed by this script?'
        printf '%s\n' '1 = yes, 0 = no. Enter = 0.'
        IFS= read -r answer || answer=''
        if [[ -n "$LOG" ]]; then
            printf '%s\n' "Option: $answer" >> "$LOG"
        fi
        case "$answer" in
            ''|0) return 1 ;;
            1) return 0 ;;
            *) printf '%s\n' 'Invalid option. Type 1 or 0.' ;;
        esac
    done
}

update_installed_template() {
    local dest="$1"
    local remote="$2"
    if ! command -v git >/dev/null 2>&1; then
        info 'SKIP: git was not found, so the template was not checked against the remote'
        return 0
    fi
    if [[ ! -d "$dest/.git" ]]; then
        info 'SKIP: the template has no git history, so it was not checked against the remote'
        return 0
    fi
    if ! git -C "$dest" remote get-url origin >/dev/null 2>&1; then
        if ! git -C "$dest" remote add origin "$remote"; then
            info 'SKIP: the template remote could not be set, so the installed copy stayed'
            return 0
        fi
    fi
    local remote_line remote_head local_head after
    if ! remote_line="$(git -C "$dest" ls-remote origin HEAD 2>/dev/null)"; then
        info 'SKIP: the template remote could not be checked, so the installed copy stayed'
        return 0
    fi
    remote_head="${remote_line%%[[:space:]]*}"
    if [[ -z "$remote_head" ]]; then
        info 'SKIP: the template remote could not be checked, so the installed copy stayed'
        return 0
    fi
    if ! local_head="$(git -C "$dest" rev-parse HEAD 2>/dev/null)"; then
        info 'SKIP: the template commit could not be read, so the installed copy stayed'
        return 0
    fi
    if [[ "$local_head" == "$remote_head" ]]; then
        info 'OK   template matches the remote'
        return 0
    fi
    if ! git -C "$dest" pull --ff-only >/dev/null 2>&1; then
        info 'SKIP: the template could not be fast-forwarded, so the installed copy stayed'
        return 0
    fi
    after="$(git -C "$dest" rev-parse HEAD 2>/dev/null || true)"
    if [[ "$after" == "$remote_head" ]]; then
        info 'OK   template updated from the remote'
    elif [[ "$after" == "$local_head" ]]; then
        info 'OK   template is ahead of the remote; the installed copy stayed'
    else
        info 'OK   template updated from the remote'
    fi
}

remove_profile_block() {
    local profile="$HOME/.profile"
    local start='# repols install start'
    local end='# repols install end'
    [[ -f "$profile" ]] || return 0
    local tmp
    tmp="$(mktemp)"
    awk -v start="$start" -v end="$end" '
        $0 == start { skip = 1; next }
        $0 == end { skip = 0; next }
        skip != 1 { print }
    ' "$profile" > "$tmp"
    mv "$tmp" "$profile"
}

if [[ "$QUIET" -eq 0 && "$SSH" -eq 0 && -t 1 ]]; then
    clear
fi

if ! ROOT="$(find_product_root)"; then
    fail 'FAIL: product root not found (marker: repols Cargo.toml in /core)'
    exit 1
fi

DEST_DIR="$HOME/.local/bin"
DEST_BIN="$DEST_DIR/repols"
MANIFEST="$HOME/.local/share/repols/install-manifest.txt"
SOURCE=""
if [[ -d "$ROOT/target" ]]; then
    SOURCE="$(find "$ROOT/target" -type f \( -path '*/release/repols' -o -path '*/release/repols.exe' \) -printf '%T@ %p\n' | sort -nr | head -n 1 | cut -d' ' -f2- || true)"
fi

show_header 'install.sh' 'Installs or removes the repols release binary' "$ROOT"
info "Raiz do produto: $ROOT"
info "Destino: $DEST_BIN"

if [[ "$UNINSTALL" -eq 1 ]]; then
    if [[ ( "$QUIET" -eq 1 || "$SSH" -eq 1 ) && "$FORCE" -eq 0 ]]; then
        fail 'FAIL: uninstall with --quiet or --ssh requires --force'
        exit 1
    fi
    if [[ "$FORCE" -eq 0 ]]; then
        if ! confirm_uninstall; then
            info 'SKIP: uninstall cancelled'
            exit 0
        fi
    fi
    if [[ ! -f "$MANIFEST" ]]; then
        fail 'FAIL: this script has no recorded install'
        exit 1
    fi
    INSTALLED="$(sed -n 's/^binary=//p' "$MANIFEST" | head -n 1)"
    PATH_ADDED="$(sed -n 's/^path_added=//p' "$MANIFEST" | head -n 1)"
    if [[ -n "$INSTALLED" && -f "$INSTALLED" ]]; then
        rm -f "$INSTALLED"
        info "OK   removed: $INSTALLED"
    fi
    if [[ "$PATH_ADDED" == "1" ]]; then
        remove_profile_block
        info 'OK   PATH block removed from ~/.profile'
    fi
    TEMPLATE_INSTALLED="$(sed -n 's/^template=//p' "$MANIFEST" | head -n 1)"
    if [[ -n "$TEMPLATE_INSTALLED" && -d "$TEMPLATE_INSTALLED" ]]; then
        rm -rf "$TEMPLATE_INSTALLED"
        info "OK   removed: $TEMPLATE_INSTALLED"
    fi
    rm -f "$MANIFEST"
    rmdir "$HOME/.local/share/repols" 2>/dev/null || true
    info 'Summary: uninstall finished'
    exit 0
fi

if [[ ! -f "$SOURCE" ]]; then
    fail "FAIL: release binary is missing. Run build.sh. Expected: $SOURCE"
    exit 1
fi

if [[ -e "$DEST_BIN" && ! -f "$MANIFEST" && "$FORCE" -eq 0 ]]; then
    fail "FAIL: $DEST_BIN already exists and was not created by this script. Use --force to replace it."
    exit 1
fi

KEPT=0
if [[ -f "$MANIFEST" ]]; then
    previous="$(sed -n 's/^path_added=//p' "$MANIFEST" | head -n 1)"
    if [[ "$previous" == "1" ]]; then
        KEPT=1
    fi
fi

mkdir -p "$DEST_DIR"
cp -f "$SOURCE" "$DEST_BIN"
chmod +x "$DEST_BIN"
info "OK   copied: $DEST_BIN"

case ":$PATH:" in
    *":$DEST_DIR:"*)
        info "SKIP: PATH já contém $DEST_DIR"
        ;;
    *)
        marker_start='# repols install start'
        marker_end='# repols install end'
        if [[ ! -f "$HOME/.profile" ]] || ! grep -qxF "$marker_start" "$HOME/.profile"; then
            {
                printf '\n%s\n' "$marker_start"
                printf '%s\n' 'export PATH="$HOME/.local/bin:$PATH"'
                printf '%s\n' "$marker_end"
            } >> "$HOME/.profile"
        fi
        KEPT=1
        info "OK   PATH registrado em ~/.profile para $DEST_DIR"
        ;;
esac

TEMPLATE_REMOTE="https://github.com/eduardoalcantara/repols-template.git"
TEMPLATE_DEST="$HOME/.local/share/repols/template"
TEMPLATE_RECORDED=""
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ -f "$SCRIPT_DIR/template.zip" ]] || command -v git >/dev/null 2>&1; then
    OWNED=0
    if [[ -f "$MANIFEST" ]]; then
        previous_template="$(sed -n 's/^template=//p' "$MANIFEST" | head -n 1)"
        if [[ "$previous_template" == "$TEMPLATE_DEST" ]]; then
            OWNED=1
        fi
    fi
    if [[ -e "$TEMPLATE_DEST" && "$OWNED" -eq 0 && "$FORCE" -eq 0 ]]; then
        fail "FAIL: $TEMPLATE_DEST already exists and was not created by this script. Use --force to replace it."
        exit 1
    fi
    rm -rf "$TEMPLATE_DEST"
    if [[ -f "$SCRIPT_DIR/template.zip" ]]; then
        if ! command -v unzip >/dev/null 2>&1; then
            fail 'FAIL: unzip was not found'
            exit 1
        fi
        mkdir -p "$TEMPLATE_DEST"
        unzip -q "$SCRIPT_DIR/template.zip" -d "$TEMPLATE_DEST"
        info "OK   template: $TEMPLATE_DEST"
        update_installed_template "$TEMPLATE_DEST" "$TEMPLATE_REMOTE"
    else
        mkdir -p "$(dirname "$TEMPLATE_DEST")"
        if ! git clone "$TEMPLATE_REMOTE" "$TEMPLATE_DEST"; then
            fail 'FAIL: git clone of the template remote failed'
            exit 1
        fi
        info "OK   template cloned: $TEMPLATE_DEST"
    fi
    TEMPLATE_RECORDED="$TEMPLATE_DEST"
else
    info 'SKIP: no template.zip and git was not found'
fi

mkdir -p "$(dirname "$MANIFEST")"
printf 'binary=%s\npath_added=%s\ntemplate=%s\n' "$DEST_BIN" "$KEPT" "$TEMPLATE_RECORDED" > "$MANIFEST"
info "OK   manifesto: $MANIFEST"
info 'Summary: install finished'
exit 0
