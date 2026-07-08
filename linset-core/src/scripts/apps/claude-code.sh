#!/bin/bash
source "$(dirname "$0")/../common.sh"
if ! command -v bun &> /dev/null; then
    echo "Installing bun..."
    curl -fsSL https://bun.sh/install | bash
    export PATH="$HOME/.bun/bin:$PATH"
fi
bun install -g @anthropic-ai/claude-code
