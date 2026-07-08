#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Build Prerequisites"
if is_installed "build-prerequisites"; then
    echo "○ already installed: Build Prerequisites"
else
    install_pkg build-prerequisites
    echo "✓ Build Prerequisites installed"
fi
