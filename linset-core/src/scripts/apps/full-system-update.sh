#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Running full system update"

if is_arch; then
    sudo pacman -Syu --noconfirm
elif is_debian; then
    sudo apt update && sudo apt upgrade -y
elif is_fedora; then
    sudo dnf upgrade -y
fi

echo "✓ System updated"
