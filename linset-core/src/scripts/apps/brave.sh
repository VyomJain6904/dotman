#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Brave"
if is_installed "brave"; then
    echo "○ already installed: Brave"
else
    install_pkg brave
    echo "✓ Brave installed"
fi
