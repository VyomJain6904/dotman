#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Brave Browser (with debloat)"

if command -v brave &>/dev/null || command -v brave-browser &>/dev/null; then
    echo "○  already installed"
else
    echo "==> Installing Brave"
    if command -v pacman &>/dev/null; then
        aur_pkg brave-bin
    elif command -v dnf &>/dev/null; then
        sudo dnf install dnf-plugins-core -y
        sudo dnf config-manager --add-repo https://brave-browser-rpm-release.s3.brave.com/brave-browser.repo
        sudo rpm --import https://brave-browser-rpm-release.s3.brave.com/brave-core.asc
        sudo dnf install brave-browser -y
    elif command -v apt &>/dev/null; then
        sudo curl -fsSLo /usr/share/keyrings/brave-browser-archive-keyring.gpg \
            https://brave-browser-apt-release.s3.brave.com/brave-browser-archive-keyring.gpg
        echo "deb [signed-by=/usr/share/keyrings/brave-browser-archive-keyring.gpg] https://brave-browser-apt-release.s3.brave.com/ stable main" \
            | sudo tee /etc/apt/sources.list.d/brave-browser-release.list > /dev/null
        sudo apt update && sudo apt install brave-browser -y
    fi
    echo "✓ Brave installed"
fi

echo "==> Applying debloat config"
apply_config_dir "$LINSET_REPO/brave-config" \
    "$HOME/.config/BraveSoftware/Brave-Browser/policies/managed"

echo "✓ Brave installed + debloated (restart Brave to apply policy)"
