#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing amass"
if is_installed "amass"; then
    echo "○ already installed: amass"
else
    install_pkg amass
    echo "✓ amass installed"
fi
