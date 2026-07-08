#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing PipeWire"
if is_installed "pipewire"; then
    echo "○ already installed: PipeWire"
else
    install_pkg pipewire
    echo "✓ PipeWire installed"
fi
