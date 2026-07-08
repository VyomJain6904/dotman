#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing adb"
if is_installed "adb"; then
    echo "○ already installed: adb"
else
    install_pkg adb
    echo "✓ adb installed"
fi
