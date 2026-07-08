#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Topgrade Update"
if is_installed "topgrade-update"; then
    echo "○ already installed: Topgrade Update"
else
    install_pkg topgrade-update
    echo "✓ Topgrade Update installed"
fi
