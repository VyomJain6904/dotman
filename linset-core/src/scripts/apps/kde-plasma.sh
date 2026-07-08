#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing KDE Plasma"
if is_installed "kde-plasma"; then
    echo "○ already installed: KDE Plasma"
else
    install_pkg kde-plasma
    echo "✓ KDE Plasma installed"
fi
