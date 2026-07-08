#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Git"
if is_installed "git"; then
    echo "○ already installed: Git"
else
    install_pkg git
    echo "✓ Git installed"
fi
