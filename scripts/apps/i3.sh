#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> i3 Window Manager + X11 Stack"

echo "==> Installing i3 and X11 components"
install_pkg i3-wm i3status i3lock 2>/dev/null || install_pkg i3 2>/dev/null || true

echo "==> Applying configs"
apply_config_dir "$LINSET_REPO/i3"      "$HOME/.config/i3"
apply_config_dir "$LINSET_REPO/polybar" "$HOME/.config/polybar"
apply_config_dir "$LINSET_REPO/picom"   "$HOME/.config/picom"
apply_config_dir "$LINSET_REPO/rofi"    "$HOME/.config/rofi"

echo "✓ i3 config applied (polybar + picom + rofi included)"
