#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing httpx"
if is_installed "httpx"; then
    echo "○ already installed: httpx"
else
    install_pkg httpx
    echo "✓ httpx installed"
fi
