#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Noto Fonts"
if is_installed "noto-fonts"; then
    echo "○ already installed: Noto Fonts"
else
    install_pkg noto-fonts
    echo "✓ Noto Fonts installed"
fi
