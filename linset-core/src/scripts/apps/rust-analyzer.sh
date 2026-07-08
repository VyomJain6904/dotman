#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Rust Analyzer"
if is_installed "rust-analyzer"; then
    echo "○ already installed: Rust Analyzer"
else
    install_pkg rust-analyzer
    echo "✓ Rust Analyzer installed"
fi
