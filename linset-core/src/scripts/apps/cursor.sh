#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"
echo "==> Installing Cursor"
if is_installed "cursor-bin" || is_installed "cursor" || [ -x "$HOME/Downloads/Cursor.AppImage" ]; then
    echo "○ already installed: Cursor"
else
    if is_arch; then
        aur_pkg cursor-bin || install_pkg cursor
    else
        echo "Downloading Cursor AppImage..."
        mkdir -p "$HOME/Downloads"
        curl -fsSLo "$HOME/Downloads/Cursor.AppImage" "https://downloader.cursor.sh/linux/appImage/x64"
        chmod +x "$HOME/Downloads/Cursor.AppImage"
        
        # Create Desktop Entry
        mkdir -p "$HOME/.local/share/applications"
        cat << 'DESKTOP' > "$HOME/.local/share/applications/cursor.desktop"
[Desktop Entry]
Name=Cursor
Exec=env "$HOME/Downloads/Cursor.AppImage" %U --no-sandbox
Terminal=false
Type=Application
Icon=text-editor
Categories=Development;TextEditor;
DESKTOP
    fi
    echo "✓ Cursor installed"
fi
