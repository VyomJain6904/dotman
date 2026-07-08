#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing nikto"
if is_installed "nikto"; then
    echo "○ already installed: nikto"
else
    install_pkg nikto
    echo "✓ nikto installed"
fi
