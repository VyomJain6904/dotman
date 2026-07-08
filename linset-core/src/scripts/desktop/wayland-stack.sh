#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Full Wayland Stack — Hyprland + Waybar + Rofi + Dunst"

# Install Hyprland, waybar, rofi-wayland, dunst, pipewire, grim+slurp, wl-clipboard, brightnessctl
if command -v pacman &>/dev/null; then
    install_pkg hyprland waybar rofi-wayland dunst pipewire pipewire-pulse wireplumber grim slurp wl-clipboard brightnessctl
elif command -v dnf &>/dev/null; then
    install_pkg hyprland waybar rofi dunst pipewire pipewire-pulse wireplumber grim slurp wl-clipboard brightnessctl
else
    install_pkg hyprland waybar rofi dunst pipewire pipewire-pulse wireplumber grim slurp wl-clipboard brightnessctl
fi

# Apply configs if LINSET_REPO is set
if [ -n "$LINSET_REPO" ]; then
    echo "==> Applying Hyprland config"
    apply_config_dir "$LINSET_REPO/hypr" "$HOME/.config/hypr"
    echo "==> Applying waybar config"
    apply_config_dir "$LINSET_REPO/waybar" "$HOME/.config/waybar"
    echo "==> Applying rofi config"
    apply_config_dir "$LINSET_REPO/rofi" "$HOME/.config/rofi"
fi

echo "✓ Full Wayland stack installed"
