#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing ripgrep"
if is_installed "ripgrep"; then
    echo "○ already installed: ripgrep"
else
    install_pkg ripgrep
    echo "✓ ripgrep installed"
fi
