#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Podman"
if is_installed "podman"; then
    echo "○ already installed: Podman"
else
    install_pkg podman
    echo "✓ Podman installed"
fi
