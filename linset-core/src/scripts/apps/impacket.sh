#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing impacket"
if is_installed "impacket"; then
    echo "○ already installed: impacket"
else
    install_pkg impacket
    echo "✓ impacket installed"
fi
