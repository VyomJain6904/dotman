#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> ZSH + Oh-My-Zsh"

# Install ZSH
if command -v zsh &>/dev/null; then
    echo "○  zsh already installed: $(zsh --version 2>/dev/null | head -1)"
else
    echo "==> Installing zsh"
    install_pkg zsh
    echo "✓ zsh installed"
fi

# Install oh-my-zsh if not present
if [ ! -d "$HOME/.oh-my-zsh" ]; then
    echo "==> Installing Oh-My-Zsh"
    RUNZSH=no KEEP_ZSHRC=yes \
    sh -c "$(curl -fsSL https://raw.githubusercontent.com/ohmyzsh/ohmyzsh/master/tools/install.sh)"
    echo "✓ Oh-My-Zsh installed"
else
    echo "○  Oh-My-Zsh already installed"
fi

# Clone/update plugins
clone_plugin() {
    local repo="$1"
    local dir="$HOME/.oh-my-zsh/custom/plugins/$(basename "$repo")"
    if [ -d "$dir" ]; then
        git -C "$dir" pull --quiet 2>/dev/null || true
    else
        git clone --depth=1 "$repo" "$dir" --quiet
    fi
    echo "    ✓ $(basename "$repo")"
}

echo "==> Installing ZSH plugins"
clone_plugin https://github.com/zsh-users/zsh-autosuggestions
clone_plugin https://github.com/zsh-users/zsh-syntax-highlighting
clone_plugin https://github.com/zsh-users/zsh-completions
clone_plugin https://github.com/zsh-users/zsh-history-substring-search
clone_plugin https://github.com/romkatv/zsh-defer

# Install starship prompt
if ! command -v starship &>/dev/null; then
    echo "==> Installing Starship prompt"
    curl -fsSL https://starship.rs/install.sh | sh -s -- -y
    echo "✓ Starship installed"
fi

# Apply OS-specific .zshrc
if   [ -f /etc/arch-release   ]; then ZRC="arch.zshrc"
elif [ -f /etc/fedora-release ]; then ZRC="fedora.zshrc"
else                                  ZRC=".zshrc"; fi

echo "==> Applying $ZRC"
apply_config_file "$LINSET_REPO/zsh/$ZRC" "$HOME/.zshrc"

# Change default shell
if [ "$SHELL" != "$(which zsh 2>/dev/null)" ]; then
    echo "==> Setting zsh as default shell"
    chsh -s "$(which zsh)" && echo "    ✓ default shell → zsh"
fi

echo "✓ ZSH ready (restart terminal or: exec zsh)"
