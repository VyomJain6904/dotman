#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> OpenCode — AI Coding Agent"

if command -v opencode &>/dev/null; then
    echo "○  already installed"
else
    echo "==> Installing opencode"
    if command -v bun &>/dev/null; then
        bun install -g opencode@latest
    elif command -v npm &>/dev/null; then
        npm install -g opencode@latest
    else
        echo "⚠ bun or npm not found. Install via Development → Bun or Node.js first."
        exit 1
    fi
    echo "✓ opencode installed"
fi

echo "==> Applying config"
apply_config_dir "$LINSET_REPO/opencode" "$HOME/.config/opencode"

echo "✓ OpenCode ready"
