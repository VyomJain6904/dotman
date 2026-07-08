#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Stylua"
if is_installed "stylua"; then
    echo "○ already installed: Stylua"
else
    install_pkg stylua
    echo "✓ Stylua installed"
fi
