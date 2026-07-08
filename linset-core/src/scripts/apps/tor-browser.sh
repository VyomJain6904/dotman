#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Tor Browser"
if is_installed "torbrowser-launcher"; then
    echo "○ already installed: Tor Browser"
else
    install_pkg torbrowser-launcher
    echo "✓ Tor Browser installed"
fi
