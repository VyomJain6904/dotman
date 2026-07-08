#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Brave Origin — Next-gen Brave browser"

if command -v brave-origin &>/dev/null; then
    echo "○  already installed: $(brave-origin --version 2>/dev/null | head -1)"
else
    echo "==> Installing Brave Origin"
    if command -v pacman &>/dev/null; then
        aur_pkg brave-origin-bin
    elif command -v dnf &>/dev/null; then
        sudo dnf install dnf-plugins-core -y
        sudo dnf config-manager addrepo --from-repofile=https://brave-browser-rpm-release.s3.brave.com/brave-browser.repo
        sudo dnf install brave-origin -y
    elif command -v apt &>/dev/null; then
        sudo apt install curl -y
        sudo curl -fsSLo /usr/share/keyrings/brave-browser-archive-keyring.gpg \
            https://brave-browser-apt-release.s3.brave.com/brave-browser-archive-keyring.gpg
        sudo curl -fsSLo /etc/apt/sources.list.d/brave-browser-release.sources \
            https://brave-browser-apt-release.s3.brave.com/brave-browser.sources
        sudo apt update
        sudo apt install brave-origin -y
    fi
    echo "✓ Brave Origin installed"
fi

echo "✓ Brave Origin ready"
