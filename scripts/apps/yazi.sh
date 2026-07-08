#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> yazi — terminal file manager"

if command -v yazi &>/dev/null; then
    echo "○  already installed: $(yazi --version 2>/dev/null | head -1)"
else
    echo "==> Installing yazi"
    if command -v pacman &>/dev/null; then
        install_pkg yazi
    elif command -v cargo &>/dev/null; then
        cargo install yazi-fm yazi-cli
    else
        echo "⚠ Install Rust first, then retry (yazi needs cargo on non-Arch)"
        exit 1
    fi
    echo "✓ yazi installed"
fi

# Install optional deps for previews
echo "==> Installing yazi preview dependencies"
install_pkg ffmpegthumbnailer fd ripgrep fzf glow p7zip jq poppler 2>/dev/null || true

echo "==> Applying config"
apply_config_dir "$LINSET_REPO/yazi" "$HOME/.config/yazi"

echo "==> Installing yazi plugins (ya pack -i)"
ya pack -i 2>/dev/null || echo "⚠ ya pack -i had warnings (normal)"

echo "✓ yazi ready"
