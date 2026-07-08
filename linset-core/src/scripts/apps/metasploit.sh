#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Metasploit"
if is_installed "metasploit"; then
    echo "○ already installed: Metasploit"
else
    install_pkg metasploit
    echo "✓ Metasploit installed"
fi
