#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Terminator — Tiling Terminal Emulator"

if command -v terminator &>/dev/null; then
    echo "○  already installed"
else
    echo "==> Installing terminator"
    install_pkg terminator
    echo "✓ terminator installed"
fi

echo "==> Applying config"
apply_config_file "$LINSET_REPO/terminator/config" "$HOME/.config/terminator/config"

echo "✓ Terminator ready"
