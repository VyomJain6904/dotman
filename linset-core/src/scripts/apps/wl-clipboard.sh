#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing wl-clipboard"
if is_installed "wl-clipboard"; then
    echo "○ already installed: wl-clipboard"
else
    install_pkg wl-clipboard
    echo "✓ wl-clipboard installed"
fi
