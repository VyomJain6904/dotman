#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing NM Applet"
if is_installed "nm-applet"; then
    echo "○ already installed: NM Applet"
else
    install_pkg nm-applet
    echo "✓ NM Applet installed"
fi
