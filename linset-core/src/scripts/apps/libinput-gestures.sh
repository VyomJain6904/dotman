#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing libinput-gestures"
if is_installed "libinput-gestures"; then
    echo "○ already installed: libinput-gestures"
else
    install_pkg libinput-gestures
    echo "✓ libinput-gestures installed"
fi
