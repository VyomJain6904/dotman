#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing ALL configs from: ${LINSET_REPO}"
echo ""

# ── Directory configs ─────────────────────────────────────────────────────
for name in alacritty bat fastfetch ghostty hypr i3 nvim opencode picom polybar rofi waybar yazi; do
    src="$LINSET_REPO/$name"
    dst="$HOME/.config/$name"
    if [ -d "$src" ]; then
        echo "── $name"
        apply_config_dir "$src" "$dst"
    else
        echo "── $name (not in repo — skipping)"
    fi
done

echo ""

# ── File configs ──────────────────────────────────────────────────────────
echo "── kitty"
apply_config_file "$LINSET_REPO/kitty/kitty.conf" "$HOME/.config/kitty/kitty.conf"

echo "── btop"
apply_config_file "$LINSET_REPO/btop/btop.conf" "$HOME/.config/btop/btop.conf"

echo "── eza"
apply_config_file "$LINSET_REPO/eza/theme.yml" "$HOME/.config/eza/theme.yml"

echo "── terminator"
apply_config_file "$LINSET_REPO/terminator/config" "$HOME/.config/terminator/config"

echo ""
echo "── brave-config"
apply_config_dir "$LINSET_REPO/brave-config" \
    "$HOME/.config/BraveSoftware/Brave-Browser/policies/managed"

echo ""
echo "── zsh"
if   [ -f /etc/arch-release   ]; then ZRC="arch.zshrc"
elif [ -f /etc/fedora-release ]; then ZRC="fedora.zshrc"
else                                  ZRC=".zshrc"; fi
apply_config_file "$LINSET_REPO/zsh/$ZRC" "$HOME/.zshrc"

echo ""
echo "✓ All configs applied"
