#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing awscli"
if is_installed "awscli"; then
    echo "○ already installed: awscli"
else
    install_pkg awscli
    echo "✓ awscli installed"
fi
