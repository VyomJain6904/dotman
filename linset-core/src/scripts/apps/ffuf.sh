#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing ffuf"
if is_installed "ffuf"; then
    echo "○ already installed: ffuf"
else
    install_pkg ffuf
    echo "✓ ffuf installed"
fi
