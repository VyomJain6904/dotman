#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Node.js"
if is_installed "node.js"; then
    echo "○ already installed: Node.js"
else
    install_pkg node.js
    echo "✓ Node.js installed"
fi
