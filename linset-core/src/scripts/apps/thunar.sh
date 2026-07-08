#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Thunar"
if is_installed "thunar"; then
    echo "○ already installed: Thunar"
else
    install_pkg thunar
    echo "✓ Thunar installed"
fi
