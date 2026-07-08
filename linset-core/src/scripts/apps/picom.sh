#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Picom"
if is_installed "picom"; then
    echo "○ already installed: Picom"
else
    install_pkg picom
    echo "✓ Picom installed"
fi
