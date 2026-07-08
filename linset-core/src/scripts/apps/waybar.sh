#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Waybar"
if is_installed "waybar"; then
    echo "○ already installed: Waybar"
else
    install_pkg waybar
    echo "✓ Waybar installed"
fi
