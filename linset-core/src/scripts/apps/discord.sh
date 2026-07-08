#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Discord"
if is_installed "discord"; then
    echo "○ already installed: Discord"
else
    install_pkg discord
    echo "✓ Discord installed"
fi
