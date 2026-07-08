#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Bluetooth Setup"
if is_installed "bluetooth-setup"; then
    echo "○ already installed: Bluetooth Setup"
else
    install_pkg bluetooth-setup
    echo "✓ Bluetooth Setup installed"
fi
