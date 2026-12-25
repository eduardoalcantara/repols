#!/usr/bin/env bash
# release.sh — esqueleto do release local. O repo preenche as regras.
set -euo pipefail

LOCAL_DEST=""
QUIET=0
HELP=0
UNKNOWN=""

usage() {
    cat <<'EOF'
Usage: release.sh --local-dest <folder> [--quiet] [--help]

Runs this repository's local release. The skeleton fails until the repository fills the rules.
--local-dest is the common folder saved by repols release --path. The script may ignore it when this product copies nothing there.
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

fail() {
    echo "FAIL: $1" >&2
    exit 1
}

if [[ "$HELP" -eq 1 ]]; then
    usage
    exit 0
fi

if [[ -n "$UNKNOWN" ]]; then
    fail "unknown argument: $UNKNOWN"
fi

if [[ -z "$LOCAL_DEST" ]]; then
    fail "--local-dest is required"
fi

if [[ "$QUIET" -eq 0 ]]; then
    echo "Release path: $LOCAL_DEST"
fi

fail "this repository has not filled core/scripts/release.sh"
