#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing All Development Languages"

SCRIPT_DIR="$(dirname "${BASH_SOURCE[0]}")"

for lang in rust go node python bun deno zig java; do
    echo ""
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    bash "$SCRIPT_DIR/$lang.sh" || echo "⚠ $lang install failed"
done

echo ""
echo "✓ All development languages installed"
