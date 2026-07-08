#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing all recon tools"

# Some of these might only be in Arch's AUR, so we handle them specifically
install_pkg nmap
is_arch && aur_pkg rustscan-bin || install_pkg rustscan
is_arch && aur_pkg subfinder-bin || install_pkg subfinder
is_arch && aur_pkg amass-bin || install_pkg amass
is_arch && aur_pkg httpx-bin || install_pkg httpx
is_arch && aur_pkg python-shodan || install_pkg shodan-cli

echo "✓ All recon tools processed"
