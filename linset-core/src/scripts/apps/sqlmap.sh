#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing sqlmap"
if is_installed "sqlmap"; then
    echo "○ already installed: sqlmap"
else
    install_pkg sqlmap
    echo "✓ sqlmap installed"
fi
