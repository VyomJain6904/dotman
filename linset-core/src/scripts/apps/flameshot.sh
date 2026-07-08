#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Flameshot"
if is_installed "flameshot"; then
    echo "○ already installed: Flameshot"
else
    install_pkg flameshot
    echo "✓ Flameshot installed"
fi
