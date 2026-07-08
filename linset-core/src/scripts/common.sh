#!/usr/bin/env bash
# linset common helpers — sourced by all scripts
# Provides: install_pkg, aur_pkg, is_installed, apply_config_dir, apply_config_file, restore_backup

# ── Package manager detection ─────────────────────────────────────────────
if command -v pacman &>/dev/null; then
    install_pkg()  { sudo pacman -S --noconfirm --noprogressbar "$@"; }
    aur_pkg()      { yay -S --noconfirm --noprogressbar "$@" 2>/dev/null || paru -S --noconfirm "$@"; }
    is_installed() { pacman -Qi "$1" &>/dev/null; }
    is_arch()      { return 0; }
    is_fedora()    { return 1; }
    is_debian()    { return 1; }
elif command -v dnf &>/dev/null; then
    install_pkg()  { sudo dnf install -y "$@"; }
    aur_pkg()      { echo "⚠ AUR not available on Fedora — skipping: $*"; }
    is_installed() { dnf list installed "$1" &>/dev/null 2>&1; }
    is_arch()      { return 1; }
    is_fedora()    { return 0; }
    is_debian()    { return 1; }
elif command -v apt &>/dev/null; then
    install_pkg()  { sudo apt install -y "$@"; }
    aur_pkg()      { echo "⚠ AUR not available on Debian — skipping: $*"; }
    is_installed() { dpkg -l "$1" 2>/dev/null | grep -q '^ii'; }
    is_arch()      { return 1; }
    is_fedora()    { return 1; }
    is_debian()    { return 0; }
else
    echo "ERROR: unsupported package manager" >&2; exit 1
fi

# ── Config application helpers ────────────────────────────────────────────
# Backs up real files/dirs to .linset-bak, then copies from LINSET_REPO.
# Uses COPY (not symlink) because the source repo is a temp clone.

apply_config_dir() {
    local src="$1"   # e.g. $LINSET_REPO/alacritty
    local dst="$2"   # e.g. ~/.config/alacritty

    [ -d "$src" ] || { echo "⚠  source not found: $src"; return 1; }

    mkdir -p "$(dirname "$dst")"

    if [ -e "$dst" ] && [ ! -L "$dst" ]; then
        rm -rf "${dst}.linset-bak"
        mv "$dst" "${dst}.linset-bak"
        echo "    backed up: ${dst}.linset-bak"
    fi
    [ -L "$dst" ] && rm -f "$dst"

    cp -r "$src" "$dst"
    echo "    ● $dst"
}

apply_config_file() {
    local src="$1"   # e.g. $LINSET_REPO/btop/btop.conf
    local dst="$2"   # e.g. ~/.config/btop/btop.conf

    [ -f "$src" ] || { echo "⚠  source not found: $src"; return 1; }

    mkdir -p "$(dirname "$dst")"
    if [ -e "$dst" ] && [ ! -L "$dst" ]; then
        rm -rf "${dst}.linset-bak"
        cp "$dst" "${dst}.linset-bak"
        echo "    backed up: ${dst}.linset-bak"
    fi
    [ -L "$dst" ] && rm -f "$dst"

    cp "$src" "$dst"
    echo "    ● $dst"
}

# Restore a .linset-bak backup
restore_backup() {
    local target="$1"
    local bak="${target}.linset-bak"
    if [ -e "$bak" ]; then
        rm -rf "$target"
        mv "$bak" "$target"
        echo "    ↩ restored: $target"
    elif [ -e "$target" ]; then
        rm -rf "$target"
        echo "    ✕ removed: $target (no backup found)"
    else
        echo "    ○ not present: $target"
    fi
}

# Download and install a Nerd Font from GitHub releases
install_nerd_font() {
    local font_name="$1"
    local font_zip="${font_name}.zip"
    local font_url="https://github.com/ryanoasis/nerd-fonts/releases/latest/download/${font_zip}"
    local font_dir="$HOME/.local/share/fonts"
    
    echo "Installing Nerd Font: $font_name"
    mkdir -p "$font_dir"
    
    local tmp_dir=$(mktemp -d)
    if curl -fsSLo "$tmp_dir/$font_zip" "$font_url"; then
        unzip -q "$tmp_dir/$font_zip" -d "$tmp_dir"
        find "$tmp_dir" -name "*.ttf" -o -name "*.otf" | xargs -I {} cp {} "$font_dir/"
        echo "✓ $font_name installed"
    else
        echo "✗ Failed to download $font_name"
    fi
    rm -rf "$tmp_dir"
    fc-cache -f
}
