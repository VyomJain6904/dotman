#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing rustscan"
if is_installed "rustscan"; then
    echo "○ already installed: rustscan"
else
    install_pkg rustscan
    echo "✓ rustscan installed"
fi
