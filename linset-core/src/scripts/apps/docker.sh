#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Docker"
if is_installed "docker"; then
    echo "○ already installed: Docker"
else
    install_pkg docker
    echo "✓ Docker installed"
fi
