#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Polybar"
if is_installed "polybar"; then
    echo "○ already installed: Polybar"
else
    install_pkg polybar
    echo "✓ Polybar installed"
fi
