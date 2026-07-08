#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing GIMP"
if is_installed "gimp"; then
    echo "○ already installed: GIMP"
else
    install_pkg gimp
    echo "✓ GIMP installed"
fi
