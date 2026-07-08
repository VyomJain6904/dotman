#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Virtualization"
if is_installed "virtualization"; then
    echo "○ already installed: Virtualization"
else
    install_pkg virtualization
    echo "✓ Virtualization installed"
fi
