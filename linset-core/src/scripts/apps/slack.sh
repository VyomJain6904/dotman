#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Slack"
if is_installed "slack"; then
    echo "○ already installed: Slack"
else
    install_pkg slack
    echo "✓ Slack installed"
fi
