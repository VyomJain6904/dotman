#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Aider"
if is_installed "aider"; then
    echo "○ already installed: Aider"
else
    install_pkg aider
    echo "✓ Aider installed"
fi
