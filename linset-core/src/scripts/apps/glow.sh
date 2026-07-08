#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing glow"
if is_installed "glow"; then
    echo "○ already installed: glow"
else
    install_pkg glow
    echo "✓ glow installed"
fi
