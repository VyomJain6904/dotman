#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Java JDK 21"
if is_installed "java-jdk-21"; then
    echo "○ already installed: Java JDK 21"
else
    install_pkg java-jdk-21
    echo "✓ Java JDK 21 installed"
fi
