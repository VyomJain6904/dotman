#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> fastfetch — system info"
is_installed fastfetch || install_pkg fastfetch
echo "==> Applying config"
apply_config_dir "$LINSET_REPO/fastfetch" "$HOME/.config/fastfetch"
echo "✓ fastfetch ready"
