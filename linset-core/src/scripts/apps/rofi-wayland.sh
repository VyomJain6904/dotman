#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Rofi (Wayland)"
if is_installed "rofi-wayland"; then
    echo "○ already installed: Rofi (Wayland)"
else
    install_pkg rofi-wayland
    echo "✓ Rofi (Wayland) installed"
fi
