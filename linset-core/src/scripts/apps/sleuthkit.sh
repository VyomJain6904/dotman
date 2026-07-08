#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing sleuthkit"
if is_installed "sleuthkit"; then
    echo "○ already installed: sleuthkit"
else
    install_pkg sleuthkit
    echo "✓ sleuthkit installed"
fi
