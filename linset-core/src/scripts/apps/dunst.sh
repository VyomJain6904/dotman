#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Dunst"
if is_installed "dunst"; then
    echo "○ already installed: Dunst"
else
    install_pkg dunst
    echo "✓ Dunst installed"
fi
