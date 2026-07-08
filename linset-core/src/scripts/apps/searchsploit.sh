#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing searchsploit"
if is_installed "searchsploit"; then
    echo "○ already installed: searchsploit"
else
    install_pkg searchsploit
    echo "✓ searchsploit installed"
fi
