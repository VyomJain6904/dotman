#!/usr/bin/env bash
# linset common helpers — sourced by all scripts
# Provides: install_pkg, aur_pkg, is_installed, apply_config_dir, apply_config_file, restore_backup

# ── Package manager detection ─────────────────────────────────────────────
if command -v pacman &>/dev/null; then
    install_pkg()  { sudo pacman -S --noconfirm "$@"; }
    aur_pkg()      { yay -S --noconfirm "$@" 2>/dev/null || paru -S --noconfirm "$@"; }
    is_installed() { pacman -Qi "$1" &>/dev/null; }
elif command -v dnf &>/dev/null; then
    install_pkg()  { sudo dnf install -y "$@"; }
    aur_pkg()      { echo "⚠ AUR not available on Fedora — skipping: $*"; }
    is_installed() { dnf list installed "$1" &>/dev/null 2>&1; }
elif command -v apt &>/dev/null; then
    install_pkg()  { sudo apt install -y "$@"; }
    aur_pkg()      { echo "⚠ AUR not available on Debian — skipping: $*"; }
    is_installed() { dpkg -l "$1" 2>/dev/null | grep -q '^ii'; }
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
