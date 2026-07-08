#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Inter"
if is_installed "inter"; then
    echo "○ already installed: Inter"
else
    install_pkg inter
    echo "✓ Inter installed"
fi
