#!/bin/bash
source "$(dirname "$0")/../common.sh"
if is_debian; then
    sudo curl -fsSLo /usr/share/keyrings/claude-desktop-archive-keyring.asc https://downloads.claude.ai/claude-desktop/key.asc
    echo "deb [arch=amd64,arm64 signed-by=/usr/share/keyrings/claude-desktop-archive-keyring.asc] https://downloads.claude.ai/claude-desktop/apt/stable stable main" | sudo tee /etc/apt/sources.list.d/claude-desktop.list
    sudo apt-get update
    install_pkg claude-desktop
elif is_arch; then
    aur_pkg claude-desktop-official-bin
else
    echo "Claude Desktop is currently officially supported on Debian/Ubuntu and Arch (AUR)."
fi
