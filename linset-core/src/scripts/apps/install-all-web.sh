#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing all Web VAPT tools"

is_arch && aur_pkg burpsuite || install_pkg burpsuite
install_pkg ffuf
install_pkg sqlmap
install_pkg nikto
install_pkg gobuster

echo "✓ All Web VAPT tools processed"
