#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing i3 WM"
if is_installed "i3-wm"; then
    echo "○ already installed: i3 WM"
else
    install_pkg i3-wm
    echo "✓ i3 WM installed"
fi
