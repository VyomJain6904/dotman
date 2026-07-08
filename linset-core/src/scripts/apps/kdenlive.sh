#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Kdenlive"
if is_installed "kdenlive"; then
    echo "○ already installed: Kdenlive"
else
    install_pkg kdenlive
    echo "✓ Kdenlive installed"
fi
