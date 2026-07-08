#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Kitty — GPU-based Terminal"

if command -v kitty &>/dev/null; then
    echo "○  already installed: $(kitty --version 2>/dev/null | head -1)"
else
    echo "==> Installing kitty"
    install_pkg kitty
    echo "✓ kitty installed"
fi

echo "==> Applying config"
apply_config_file "$LINSET_REPO/kitty/kitty.conf" "$HOME/.config/kitty/kitty.conf"

echo "✓ Kitty ready"
