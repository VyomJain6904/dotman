#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Removing all linset-applied configs"
echo ""

for target in \
    "$HOME/.config/alacritty"  "$HOME/.config/bat"  "$HOME/.config/fastfetch" \
    "$HOME/.config/ghostty"    "$HOME/.config/hypr"  "$HOME/.config/i3" \
    "$HOME/.config/nvim"       "$HOME/.config/opencode" "$HOME/.config/picom" \
    "$HOME/.config/polybar"    "$HOME/.config/rofi"  "$HOME/.config/waybar" \
    "$HOME/.config/yazi"       \
    "$HOME/.config/kitty/kitty.conf" "$HOME/.config/btop/btop.conf" \
    "$HOME/.config/eza/theme.yml" "$HOME/.config/terminator/config" \
    "$HOME/.zshrc" \
    "$HOME/.config/BraveSoftware/Brave-Browser/policies/managed"
do
    restore_backup "$target"
done

echo ""
echo "✓ All linset configs removed / backups restored"
