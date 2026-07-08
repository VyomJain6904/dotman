#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Burp Suite"
if is_installed "burp-suite"; then
    echo "○ already installed: Burp Suite"
else
    install_pkg burp-suite
    echo "✓ Burp Suite installed"
fi
