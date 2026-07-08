#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> DWM — suckless tiling window manager"

echo "==> Cloning suckless DWM + st + dmenu"
DWM_TMP=$(mktemp -d)
git clone https://git.suckless.org/dwm   "$DWM_TMP/dwm"   --quiet
git clone https://git.suckless.org/st    "$DWM_TMP/st"    --quiet
git clone https://git.suckless.org/dmenu "$DWM_TMP/dmenu" --quiet

echo "==> Building and installing"
for proj in dwm st dmenu; do
    cd "$DWM_TMP/$proj"
    sudo make clean install
    echo "    ✓ $proj installed"
done

rm -rf "$DWM_TMP"
echo "✓ DWM + st + dmenu installed from suckless.org source"
