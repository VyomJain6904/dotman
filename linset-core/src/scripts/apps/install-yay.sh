#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Install Yay"
if is_installed "install-yay"; then
    echo "○ already installed: Install Yay"
else
    install_pkg install-yay
    echo "✓ Install Yay installed"
fi
