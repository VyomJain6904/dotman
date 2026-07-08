#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing nuclei"
if is_installed "nuclei"; then
    echo "○ already installed: nuclei"
else
    install_pkg nuclei
    echo "✓ nuclei installed"
fi
