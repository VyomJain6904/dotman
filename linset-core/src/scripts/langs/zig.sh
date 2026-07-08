#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Zig"

if command -v zig &>/dev/null; then
    echo "○  Zig already installed: $(zig version)"
else
    ZIG_VER="0.14.1"
    curl -sL "https://ziglang.org/download/${ZIG_VER}/zig-linux-x86_64-${ZIG_VER}.tar.xz" -o /tmp/zig.tar.xz
    sudo tar -C /usr/local -xf /tmp/zig.tar.xz
    sudo ln -sf /usr/local/zig-linux-x86_64-${ZIG_VER}/zig /usr/local/bin/zig
    echo "✓ Zig installed: $(zig version)"
fi
