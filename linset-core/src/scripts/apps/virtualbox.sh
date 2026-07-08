#!/bin/bash
source "$(dirname "$0")/../common.sh"
if is_debian; then
    install_pkg virtualbox virtualbox-ext-pack
elif is_fedora; then
    install_pkg VirtualBox
elif is_arch; then
    install_pkg virtualbox virtualbox-host-modules-arch
fi
