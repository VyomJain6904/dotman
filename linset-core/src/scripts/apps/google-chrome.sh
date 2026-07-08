#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Google Chrome"
if is_installed "google-chrome"; then
    echo "○ already installed: Google Chrome"
else
    install_pkg google-chrome
    echo "✓ Google Chrome installed"
fi
