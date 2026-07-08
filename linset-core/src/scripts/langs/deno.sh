#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Deno"

if command -v deno &>/dev/null; then
    echo "○  Deno already installed: $(deno --version | head -1)"
else
    curl -fsSL https://deno.land/install.sh | sh
    export DENO_INSTALL="$HOME/.deno"
    export PATH="$DENO_INSTALL/bin:$PATH"
    echo "✓ Deno installed: $(deno --version | head -1)"
fi
