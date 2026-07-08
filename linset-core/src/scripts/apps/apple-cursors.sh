#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing Apple Cursors"
git clone https://github.com/ful1e5/apple_cursor.git /tmp/apple_cursor
cd /tmp/apple_cursor
./install.sh
cd -
rm -rf /tmp/apple_cursor
