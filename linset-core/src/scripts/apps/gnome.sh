#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing GNOME"
if is_installed "gnome"; then
    echo "○ already installed: GNOME"
else
    install_pkg gnome
    echo "✓ GNOME installed"
fi
