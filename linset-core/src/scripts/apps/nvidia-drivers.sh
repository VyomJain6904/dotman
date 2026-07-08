#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Nvidia Drivers"
if is_installed "nvidia-drivers"; then
    echo "○ already installed: Nvidia Drivers"
else
    install_pkg nvidia-drivers
    echo "✓ Nvidia Drivers installed"
fi
