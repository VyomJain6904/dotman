#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Refresh Font Cache"
if is_installed "refresh-font-cache"; then
    echo "○ already installed: Refresh Font Cache"
else
    install_pkg refresh-font-cache
    echo "✓ Refresh Font Cache installed"
fi
