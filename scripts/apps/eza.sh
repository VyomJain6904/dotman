#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> eza — modern ls replacement"
is_installed eza || install_pkg eza
echo "==> Applying config"
apply_config_file "$LINSET_REPO/eza/theme.yml" "$HOME/.config/eza/theme.yml"
echo "✓ eza ready"
