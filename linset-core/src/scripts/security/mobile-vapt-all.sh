#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing All Mobile VAPT Tools"

# apktool - APK reverse engineering
aur_pkg apktool 2>/dev/null || install_pkg apktool 2>/dev/null || echo "⚠ apktool: manual install"

# jadx - Java decompiler for Android
aur_pkg jadx 2>/dev/null || {
    echo "==> Installing jadx from GitHub releases"
    JADX_VER="1.5.1"
    curl -sL "https://github.com/skylot/jadx/releases/download/v${JADX_VER}/jadx-${JADX_VER}.zip" -o /tmp/jadx.zip
    unzip -qo /tmp/jadx.zip -d /opt/jadx
    ln -sf /opt/jadx/bin/jadx /usr/local/bin/jadx
    echo "✓ jadx installed"
}

# adb - Android Debug Bridge
install_pkg android-tools 2>/dev/null || aur_pkg android-tools 2>/dev/null || echo "⚠ adb: install android-udev or platform-tools"

# frida + objection
pip3 install frida-tools objection 2>/dev/null || echo "⚠ frida/objection: install pip first"

# genymotion
aur_pkg genymotion 2>/dev/null || echo "⚠ genymotion: download from genymotion.com"

echo "✓ All mobile VAPT tools installed"
