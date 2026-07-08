#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing prowler"
if is_installed "prowler"; then
    echo "○ already installed: prowler"
else
    install_pkg prowler
    echo "✓ prowler installed"
fi
