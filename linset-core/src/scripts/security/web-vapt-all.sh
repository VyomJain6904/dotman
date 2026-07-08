#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing All Web VAPT Tools"

# Burp Suite (community edition)
aur_pkg burpsuite 2>/dev/null || echo "⚠ Burp Suite: download from portswigger.net"

# ffuf - web fuzzer
if command -v cargo &>/dev/null; then
    if ! command -v ffuf &>/dev/null; then
        echo "==> Installing ffuf via go install"
        go install -v github.com/ffuf/ffuf/v2@latest 2>/dev/null || echo "⚠ ffuf: install go first"
    fi
else
    aur_pkg ffuf 2>/dev/null || echo "⚠ ffuf: install go or cargo"
fi

# sqlmap - SQL injection
install_pkg sqlmap 2>/dev/null || aur_pkg sqlmap 2>/dev/null || echo "⚠ sqlmap: manual install"

# nikto - web server scanner
install_pkg nikto 2>/dev/null || aur_pkg nikto 2>/dev/null || echo "⚠ nikto: manual install"

# nuclei - template-based scanner
if command -v cargo &>/dev/null; then
    if ! command -v nuclei &>/dev/null; then
        echo "==> Installing nuclei via go install"
        go install -v github.com/projectdiscovery/nuclei/v3/cmd/nuclei@latest 2>/dev/null || echo "⚠ nuclei: install go first"
    fi
else
    aur_pkg nuclei 2>/dev/null || echo "⚠ nuclei: install go or cargo"
fi

# gobuster - directory/DNS brute-forcer
if command -v cargo &>/dev/null; then
    if ! command -v gobuster &>/dev/null; then
        echo "==> Installing gobuster via go install"
        go install -v github.com/OJ/gobuster/v3@latest 2>/dev/null || echo "⚠ gobuster: install go first"
    fi
else
    aur_pkg gobuster 2>/dev/null || echo "⚠ gobuster: install go or cargo"
fi

echo "✓ All web VAPT tools installed"
