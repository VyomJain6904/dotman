#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing XFCE"
if is_installed "xfce"; then
    echo "○ already installed: XFCE"
else
    install_pkg xfce
    echo "✓ XFCE installed"
fi
