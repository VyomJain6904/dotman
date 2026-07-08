#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing All Reconnaissance Tools"

# nmap - network scanner
install_pkg nmap

# rustscan - fast port scanner (cargo install or AUR)
if command -v cargo &>/dev/null; then
    if ! command -v rustscan &>/dev/null; then
        echo "==> Installing rustscan via cargo"
        cargo install rustscan
    fi
else
    aur_pkg rustscan 2>/dev/null || echo "⚠ rustscan: install cargo first"
fi

# subfinder - subdomain discovery
if command -v cargo &>/dev/null; then
    if ! command -v subfinder &>/dev/null; then
        echo "==> Installing subfinder via go install"
        go install -v github.com/projectdiscovery/subfinder/v2/cmd/subfinder@latest 2>/dev/null || echo "⚠ subfinder: install go first"
    fi
else
    aur_pkg subfinder 2>/dev/null || echo "⚠ subfinder: install go or cargo"
fi

# amass - attack surface mapping
if command -v amass &>/dev/null; then
    echo "○  amass already installed"
else
    aur_pkg amass 2>/dev/null || echo "⚠ amass: manual install required"
fi

# httpx - HTTP toolkit
if command -v cargo &>/dev/null; then
    if ! command -v httpx &>/dev/null; then
        echo "==> Installing httpx via go install"
        go install -v github.com/projectdiscovery/httpx/cmd/httpx@latest 2>/dev/null || echo "⚠ httpx: install go first"
    fi
else
    aur_pkg httpx 2>/dev/null || echo "⚠ httpx: install go or cargo"
fi

# shodan-cli
aur_pkg shodan 2>/dev/null || pip3 install shodan 2>/dev/null || echo "⚠ shodan-cli: manual install required"

echo "✓ All recon tools installed"
