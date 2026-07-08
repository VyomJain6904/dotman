#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing gobuster"
if is_installed "gobuster"; then
    echo "○ already installed: gobuster"
else
    install_pkg gobuster
    echo "✓ gobuster installed"
fi
