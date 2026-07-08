#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Tmux"
if is_installed "tmux"; then
    echo "○ already installed: Tmux"
else
    install_pkg tmux
    echo "✓ Tmux installed"
fi
