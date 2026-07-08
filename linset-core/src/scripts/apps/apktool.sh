#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing apktool"
if is_installed "apktool"; then
    echo "○ already installed: apktool"
else
    install_pkg apktool
    echo "✓ apktool installed"
fi
