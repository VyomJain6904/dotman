#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing QEMU / KVM"
install_pkg qemu-full virt-manager libvirt dnsmasq || install_pkg qemu virt-manager libvirt dnsmasq
echo "✓ QEMU/KVM installed"
