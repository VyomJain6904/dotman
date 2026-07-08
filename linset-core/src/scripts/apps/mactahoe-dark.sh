#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing MacTahoe-Dark"
git clone https://github.com/vinceliuice/MacTahoe-cursors.git /tmp/mactahoe
cd /tmp/mactahoe
./install.sh
cd -
rm -rf /tmp/mactahoe
