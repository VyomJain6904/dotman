#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing Go from official tarball"

if command -v go &>/dev/null; then
    echo "○  Go already installed: $(go version)"
else
    GO_VER="1.24.4"
    curl -sL "https://go.dev/dl/go${GO_VER}.linux-amd64.tar.gz" -o /tmp/go.tar.gz
    sudo rm -rf /usr/local/go
    sudo tar -C /usr/local -xzf /tmp/go.tar.gz
    echo 'export PATH=$PATH:/usr/local/go/bin' >> "$HOME/.bashrc"
    export PATH=$PATH:/usr/local/go/bin
    echo "✓ Go installed: $(go version)"
fi
