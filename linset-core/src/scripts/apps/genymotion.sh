#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing genymotion"
if is_installed "genymotion"; then
    echo "○ already installed: genymotion"
else
    install_pkg genymotion
    echo "✓ genymotion installed"
fi
