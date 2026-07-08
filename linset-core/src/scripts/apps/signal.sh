#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Signal"
if is_installed "signal"; then
    echo "○ already installed: Signal"
else
    install_pkg signal
    echo "✓ Signal installed"
fi
