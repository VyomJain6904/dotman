#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Time Sync"
if is_installed "time-sync"; then
    echo "○ already installed: Time Sync"
else
    install_pkg time-sync
    echo "✓ Time Sync installed"
fi
