#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing trivy"
if is_installed "trivy"; then
    echo "○ already installed: trivy"
else
    install_pkg trivy
    echo "✓ trivy installed"
fi
