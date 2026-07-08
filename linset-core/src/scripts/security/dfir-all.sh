#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing All Digital Forensics & IR Tools"

# volatility3 - memory forensics
pip3 install volatility3 2>/dev/null || aur_pkg volatility3 2>/dev/null || echo "⚠ volatility3: manual install"

# autopsy - digital forensics platform
aur_pkg autopsy 2>/dev/null || install_pkg autopsy 2>/dev/null || echo "⚠ autopsy: download from sleuthkit.org"

# wireshark - network protocol analyzer
install_pkg wireshark 2>/dev/null || aur_pkg wireshark 2>/dev/null || echo "⚠ wireshark: manual install"

# sleuthkit - file system forensics
install_pkg sleuthkit 2>/dev/null || aur_pkg sleuthkit 2>/dev/null || echo "⚠ sleuthkit: manual install"

echo "✓ All DFIR tools installed"
