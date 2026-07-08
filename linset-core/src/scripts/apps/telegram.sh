#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Telegram"
if is_installed "telegram-desktop"; then
    echo "○ already installed: Telegram"
else
    install_pkg telegram-desktop
    echo "✓ Telegram installed"
fi
