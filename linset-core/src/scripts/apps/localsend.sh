#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing LocalSend"
if is_installed "localsend"; then
    echo "○ already installed: LocalSend"
else
    install_pkg localsend
    echo "✓ LocalSend installed"
fi
