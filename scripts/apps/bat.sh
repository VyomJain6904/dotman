#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> bat — cat with syntax highlighting"
is_installed bat || install_pkg bat
echo "==> Applying config"
apply_config_dir "$LINSET_REPO/bat" "$HOME/.config/bat"
bat cache --build 2>/dev/null && echo "    ✓ bat cache rebuilt" || true
echo "✓ bat ready"
