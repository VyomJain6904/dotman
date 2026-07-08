#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing SSH Hardening"
if is_installed "ssh-hardening"; then
    echo "○ already installed: SSH Hardening"
else
    install_pkg ssh-hardening
    echo "✓ SSH Hardening installed"
fi
