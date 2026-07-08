#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Hyprland — Dynamic Tiling Wayland Compositor"

if command -v Hyprland &>/dev/null; then
    echo "○  already installed: $(Hyprland --version 2>/dev/null | head -1)"
else
    echo "==> Installing Hyprland"
    if command -v pacman &>/dev/null; then
        install_pkg hyprland hypridle hyprlock hyprpaper
    elif command -v dnf &>/dev/null; then
        install_pkg hyprland
    else
        echo "⚠ Hyprland on Debian: see System Setup → DE Setup for build-from-source instructions"
    fi
    echo "✓ Hyprland installed"
fi

echo "==> Applying configs"
apply_config_dir "$LINSET_REPO/hypr"    "$HOME/.config/hypr"
apply_config_dir "$LINSET_REPO/waybar"  "$HOME/.config/waybar"
apply_config_dir "$LINSET_REPO/rofi"    "$HOME/.config/rofi"

echo "✓ Hyprland config applied (waybar + rofi included)"
