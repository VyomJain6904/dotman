#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Ollama"
if is_installed "ollama"; then
    echo "○ already installed: Ollama"
else
    install_pkg ollama
    echo "✓ Ollama installed"
fi
