#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing volatility3"
if is_installed "volatility3"; then
    echo "○ already installed: volatility3"
else
    install_pkg volatility3
    echo "✓ volatility3 installed"
fi
