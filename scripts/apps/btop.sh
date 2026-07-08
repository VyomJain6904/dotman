#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> btop — resource monitor"
is_installed btop || install_pkg btop
echo "==> Applying config"
apply_config_file "$LINSET_REPO/btop/btop.conf" "$HOME/.config/btop/btop.conf"
echo "✓ btop ready"
