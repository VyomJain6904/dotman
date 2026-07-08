#!/usr/bin/env bash
# alacritty — install + apply config from $LINSET_REPO
set -e

source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Alacritty — Terminal Emulator"

# ── 1. Install ────────────────────────────────────────────────────────────
if command -v alacritty &>/dev/null; then
    echo "○  already installed: $(alacritty --version 2>/dev/null | head -1)"
else
    echo "==> Installing alacritty"
    install_pkg alacritty
    echo "✓ alacritty installed"
fi

# ── 2. Apply config from repo ─────────────────────────────────────────────
echo "==> Applying config"
apply_config_dir "$LINSET_REPO/alacritty" "$HOME/.config/alacritty"

echo "✓ Alacritty ready"
