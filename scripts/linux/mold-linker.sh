#!/usr/bin/env bash
set -euo pipefail

if command -v mold >/dev/null 2>&1; then
    exec cc "$@" -fuse-ld=mold
fi

exec cc "$@"
