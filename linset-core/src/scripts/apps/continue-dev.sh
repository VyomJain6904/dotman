#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Continue.dev"
if is_installed "continue.dev"; then
    echo "○ already installed: Continue.dev"
else
    install_pkg continue.dev
    echo "✓ Continue.dev installed"
fi
