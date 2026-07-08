#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Virt-Manager"
if is_installed "virt-manager"; then
    echo "○ already installed: Virt-Manager"
else
    install_pkg virt-manager
    echo "✓ Virt-Manager installed"
fi
