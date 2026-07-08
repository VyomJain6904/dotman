#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing evil-winrm"
if is_installed "evil-winrm"; then
    echo "○ already installed: evil-winrm"
else
    install_pkg evil-winrm
    echo "✓ evil-winrm installed"
fi
