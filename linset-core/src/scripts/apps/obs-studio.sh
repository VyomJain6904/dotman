#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing OBS Studio"
if is_installed "obs-studio"; then
    echo "○ already installed: OBS Studio"
else
    install_pkg obs-studio
    echo "✓ OBS Studio installed"
fi
