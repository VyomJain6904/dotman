#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Firefox"
if is_installed "firefox"; then
    echo "○ already installed: Firefox"
else
    install_pkg firefox
    echo "✓ Firefox installed"
fi
