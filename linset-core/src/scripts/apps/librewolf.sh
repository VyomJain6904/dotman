#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing LibreWolf Browser"

if is_debian; then
    sudo apt update
    install_pkg extrepo
    sudo extrepo enable librewolf
    sudo extrepo update librewolf
    sudo apt update
    install_pkg librewolf
elif is_fedora; then
    sudo dnf config-manager addrepo --from-repofile=https://repo.librewolf.net/librewolf.repo
    install_pkg librewolf
elif is_arch; then
    aur_pkg librewolf-bin || aur_pkg librewolf
else
    echo "Unsupported OS."
fi
