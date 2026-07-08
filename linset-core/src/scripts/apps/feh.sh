#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing feh"
if is_installed "feh"; then
    echo "○ already installed: feh"
else
    install_pkg feh
    echo "✓ feh installed"
fi
