#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Install Paru"
if is_installed "install-paru"; then
    echo "○ already installed: Install Paru"
else
    install_pkg install-paru
    echo "✓ Install Paru installed"
fi
