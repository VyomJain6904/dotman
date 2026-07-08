#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing Frida & Objection"
install_pkg python3-pip || install_pkg python-pip
pip3 install --user frida-tools objection
echo "✓ Frida & Objection installed"
