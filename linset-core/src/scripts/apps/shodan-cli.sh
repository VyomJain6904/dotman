#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing shodan-cli"
if is_installed "shodan-cli"; then
    echo "○ already installed: shodan-cli"
else
    install_pkg shodan-cli
    echo "✓ shodan-cli installed"
fi
