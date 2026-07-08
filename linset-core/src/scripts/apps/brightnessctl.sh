#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing brightnessctl"
if is_installed "brightnessctl"; then
    echo "○ already installed: brightnessctl"
else
    install_pkg brightnessctl
    echo "✓ brightnessctl installed"
fi
