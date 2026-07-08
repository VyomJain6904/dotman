#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Enable Services"
if is_installed "enable-services"; then
    echo "○ already installed: Enable Services"
else
    install_pkg enable-services
    echo "✓ Enable Services installed"
fi
