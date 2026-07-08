#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing ExcaliApp"
if is_installed "excaliapp"; then
    echo "○ already installed: ExcaliApp"
else
    install_pkg excaliapp
    echo "✓ ExcaliApp installed"
fi
