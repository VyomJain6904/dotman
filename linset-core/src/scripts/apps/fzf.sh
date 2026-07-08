#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing fzf"
if is_installed "fzf"; then
    echo "○ already installed: fzf"
else
    install_pkg fzf
    echo "✓ fzf installed"
fi
