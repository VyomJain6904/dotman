#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing User Account Manager"
if is_installed "user-account-manager"; then
    echo "○ already installed: User Account Manager"
else
    install_pkg user-account-manager
    echo "✓ User Account Manager installed"
fi
