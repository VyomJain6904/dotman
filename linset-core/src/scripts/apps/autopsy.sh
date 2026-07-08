#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing autopsy"
if is_installed "autopsy"; then
    echo "○ already installed: autopsy"
else
    install_pkg autopsy
    echo "✓ autopsy installed"
fi
