#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Ghostty — GPU-accelerated Terminal"

if command -v ghostty &>/dev/null; then
    echo "○  already installed: $(ghostty --version 2>/dev/null | head -1)"
else
    echo "==> Installing ghostty"
    aur_pkg ghostty-bin
    echo "✓ ghostty installed"
fi

echo "==> Applying config"
apply_config_dir "$LINSET_REPO/ghostty" "$HOME/.config/ghostty"

echo "✓ Ghostty ready"
