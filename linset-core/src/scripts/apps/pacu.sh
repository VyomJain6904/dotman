#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing pacu"
if is_installed "pacu"; then
    echo "○ already installed: pacu"
else
    install_pkg pacu
    echo "✓ pacu installed"
fi
