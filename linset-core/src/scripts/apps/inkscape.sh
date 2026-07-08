#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Inkscape"
if is_installed "inkscape"; then
    echo "○ already installed: Inkscape"
else
    install_pkg inkscape
    echo "✓ Inkscape installed"
fi
