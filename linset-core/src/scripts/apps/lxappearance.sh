#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing lxappearance"
if is_installed "lxappearance"; then
    echo "○ already installed: lxappearance"
else
    install_pkg lxappearance
    echo "✓ lxappearance installed"
fi
