#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing zoxide"
if is_installed "zoxide"; then
    echo "○ already installed: zoxide"
else
    install_pkg zoxide
    echo "✓ zoxide installed"
fi
