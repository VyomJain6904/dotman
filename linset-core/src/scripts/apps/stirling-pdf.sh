#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Stirling PDF"
if is_installed "stirling-pdf"; then
    echo "○ already installed: Stirling PDF"
else
    install_pkg stirling-pdf
    echo "✓ Stirling PDF installed"
fi
