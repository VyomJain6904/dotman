#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Bun JavaScript runtime"

if command -v bun &>/dev/null; then
    echo "○  Bun already installed: $(bun --version)"
else
    curl -fsSL https://bun.sh/install | bash
    export PATH="$HOME/.bun/bin:$PATH"
    echo "✓ Bun installed: $(bun --version)"
fi
