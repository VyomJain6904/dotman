#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing fd"
if is_installed "fd"; then
    echo "○ already installed: fd"
else
    install_pkg fd
    echo "✓ fd installed"
fi
