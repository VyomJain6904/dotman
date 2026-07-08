#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Shotcut"
if is_installed "shotcut"; then
    echo "○ already installed: Shotcut"
else
    install_pkg shotcut
    echo "✓ Shotcut installed"
fi
