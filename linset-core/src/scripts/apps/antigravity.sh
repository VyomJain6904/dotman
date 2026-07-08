#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Antigravity"
if command -v antigravity &>/dev/null; then
    echo "○ already installed: Antigravity"
else
    echo "⚠ Antigravity is a proprietary tool and must be installed manually or via its official installer."
    echo "✓ Skipping Antigravity"
fi
