#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing VLC"
if is_installed "vlc"; then
    echo "○ already installed: VLC"
else
    install_pkg vlc
    echo "✓ VLC installed"
fi
