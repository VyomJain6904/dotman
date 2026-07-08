#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Running full system cleanup"

if is_arch; then
    sudo pacman -Sc --noconfirm
    sudo pacman -Rns $(pacman -Qdtq) --noconfirm 2>/dev/null || true
elif is_debian; then
    sudo apt autoremove -y
    sudo apt clean
elif is_fedora; then
    sudo dnf autoremove -y
    sudo dnf clean all
fi

echo "✓ System cleaned"
