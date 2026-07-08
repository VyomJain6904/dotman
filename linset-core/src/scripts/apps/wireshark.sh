#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing wireshark"
if is_installed "wireshark"; then
    echo "○ already installed: wireshark"
else
    install_pkg wireshark
    echo "✓ wireshark installed"
fi
