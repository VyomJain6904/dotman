#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing pavucontrol"
if is_installed "pavucontrol"; then
    echo "○ already installed: pavucontrol"
else
    install_pkg pavucontrol
    echo "✓ pavucontrol installed"
fi
