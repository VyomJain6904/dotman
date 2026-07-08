#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing OpenJDK 21 LTS"

if command -v java &>/dev/null; then
    echo "○  Java already installed: $(java --version 2>&1 | head -1)"
else
    if command -v pacman &>/dev/null; then
        install_pkg jdk21-openjdk
    elif command -v dnf &>/dev/null; then
        install_pkg java-21-openjdk-devel
    else
        install_pkg openjdk-21-jdk
    fi
    echo "✓ Java installed: $(java --version 2>&1 | head -1)"
fi
