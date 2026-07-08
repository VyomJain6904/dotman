#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing UFW Firewall"
install_pkg ufw gufw
echo "✓ UFW installed"
