#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Full X11 Stack — i3 + Polybar + Picom + Rofi + Dunst"

# Install i3, polybar, picom, rofi, dunst, thunar, nm-applet, pipewire, feh
install_pkg i3-wm polybar picom rofi dunst thunar network-manager-applet pipewire pipewire-pulse wireplumber feh

# Apply configs if LINSET_REPO is set
if [ -n "$LINSET_REPO" ]; then
    echo "==> Applying i3 config"
    apply_config_dir "$LINSET_REPO/i3" "$HOME/.config/i3"
    echo "==> Applying polybar config"
    apply_config_dir "$LINSET_REPO/polybar" "$HOME/.config/polybar"
    echo "==> Applying picom config"
    apply_config_dir "$LINSET_REPO/picom" "$HOME/.config/picom"
    echo "==> Applying rofi config"
    apply_config_dir "$LINSET_REPO/rofi" "$HOME/.config/rofi"
fi

echo "✓ Full X11 stack installed"
