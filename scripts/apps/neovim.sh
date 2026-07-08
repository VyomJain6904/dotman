#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Neovim — IDE-grade Editor"

if command -v nvim &>/dev/null; then
    echo "○  already installed: $(nvim --version 2>/dev/null | head -1)"
else
    echo "==> Installing neovim"
    install_pkg neovim
    echo "✓ neovim installed"
fi

echo "==> Applying config"
apply_config_dir "$LINSET_REPO/nvim" "$HOME/.config/nvim"

echo "==> Running :Lazy! sync (headless — may take 30-60s)"
nvim --headless '+Lazy! sync' +qa 2>&1 | tail -5 || echo "⚠ Lazy sync warnings are normal on first run"

echo "✓ Neovim ready"
