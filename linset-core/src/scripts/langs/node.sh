#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Node.js (Current)"

if command -v node &>/dev/null; then
    echo "○  Node.js already installed: $(node --version)"
else
    if command -v pacman &>/dev/null; then
        install_pkg nodejs npm
    elif command -v dnf &>/dev/null; then
        curl -fsSL https://rpm.nodesource.com/setup_current.x | sudo bash -
        install_pkg nodejs
    else
        curl -fsSL https://deb.nodesource.com/setup_current.x | sudo -E bash -
        install_pkg nodejs
    fi
    echo "✓ Node.js installed: $(node --version)"
fi
