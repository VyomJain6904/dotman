#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Lazygit"
if is_installed "lazygit"; then
    echo "○ already installed: Lazygit"
else
    install_pkg lazygit
    echo "✓ Lazygit installed"
fi
