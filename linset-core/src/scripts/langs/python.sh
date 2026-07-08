#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Python 3"

if command -v python3 &>/dev/null; then
    echo "○  Python already installed: $(python3 --version)"
else
    install_pkg python python-pip 2>/dev/null || install_pkg python3 python3-pip
    echo "✓ Python installed: $(python3 --version)"
fi
