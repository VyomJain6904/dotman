#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing subfinder"
if is_installed "subfinder"; then
    echo "○ already installed: subfinder"
else
    install_pkg subfinder
    echo "✓ subfinder installed"
fi
