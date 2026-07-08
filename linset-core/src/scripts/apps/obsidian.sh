#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Obsidian"
if is_installed "obsidian"; then
    echo "○ already installed: Obsidian"
else
    install_pkg obsidian
    echo "✓ Obsidian installed"
fi
