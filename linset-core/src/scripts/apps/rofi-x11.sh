#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Rofi (X11)"
if is_installed "rofi"; then
    echo "○ already installed: Rofi (X11)"
else
    install_pkg rofi
    echo "✓ Rofi (X11) installed"
fi
