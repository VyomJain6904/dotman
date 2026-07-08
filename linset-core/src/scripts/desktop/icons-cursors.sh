#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Icons & Cursors — GTK/X11 only (zero KDE deps)"

# Install icon and cursor themes
if command -v pacman &>/dev/null; then
    # macOS-style icon themes
    yay -S --noconfirm mac-tahoe-icon-theme 2>/dev/null || echo "⚠ mac-tahoe-icon-theme not in AUR"
    # macOS-style cursors
    yay -S --noconfirm apple-cursors 2>/dev/null || echo "⚠ apple-cursors not in AUR"
elif command -v dnf &>/dev/null; then
    echo "⚠ Icon/cursor themes may need manual install on Fedora"
elif command -v apt &>/dev/null; then
    echo "⚠ Icon/cursor themes may need manual install on Debian"
fi

# Apply GTK settings (zero KDE deps)
mkdir -p "$HOME/.config/gtk-3.0"
cat > "$HOME/.config/gtk-3.0/settings.ini" << 'EOF'
[Settings]
gtk-theme-name=MacTahoe-dark
gtk-icon-theme-name=MacTahoe-dark
gtk-cursor-theme-name=Apple-cursors
gtk-font-name=Inter 11
EOF
echo "    ● GTK3 settings written"

mkdir -p "$HOME/.config/gtk-4.0"
cat > "$HOME/.config/gtk-4.0/settings.ini" << 'EOF'
[Settings]
gtk-theme-name=MacTahoe-dark
gtk-icon-theme-name=MacTahoe-dark
gtk-cursor-theme-name=Apple-cursors
gtk-font-name=Inter 11
EOF
echo "    ● GTK4 settings written"

# Xresources for X11 cursor
mkdir -p "$HOME/.Xresources"
echo "Xcursor.theme: Apple-cursors" >> "$HOME/.Xresources"
echo "Xcursor.size: 24" >> "$HOME/.Xresources"
xrdb -merge "$HOME/.Xresources" 2>/dev/null || true
echo "    ● Xresources updated"

echo "✓ Icons & cursors applied"
