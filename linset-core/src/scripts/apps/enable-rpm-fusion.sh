#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Enable RPM Fusion"
if is_installed "enable-rpm-fusion"; then
    echo "○ already installed: Enable RPM Fusion"
else
    install_pkg enable-rpm-fusion
    echo "✓ Enable RPM Fusion installed"
fi
