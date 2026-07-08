#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing nmap"
if is_installed "nmap"; then
    echo "○ already installed: nmap"
else
    install_pkg nmap
    echo "✓ nmap installed"
fi
