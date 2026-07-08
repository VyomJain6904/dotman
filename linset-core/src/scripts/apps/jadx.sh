#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing jadx"
if is_installed "jadx"; then
    echo "○ already installed: jadx"
else
    install_pkg jadx
    echo "✓ jadx installed"
fi
