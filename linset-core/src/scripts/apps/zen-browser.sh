#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Zen Browser"
if is_installed "zen-browser"; then
    echo "○ already installed: Zen Browser"
else
    install_pkg zen-browser
    echo "✓ Zen Browser installed"
fi
