#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Install Chaotic-AUR"
if is_installed "install-chaotic-aur"; then
    echo "○ already installed: Install Chaotic-AUR"
else
    install_pkg install-chaotic-aur
    echo "✓ Install Chaotic-AUR installed"
fi
