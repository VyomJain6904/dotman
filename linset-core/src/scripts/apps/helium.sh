#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Installing Helium Browser"

if is_debian; then
    curl -fsSL https://raw.githubusercontent.com/imputnet/helium-linux/main/pubkey.asc | sudo gpg --dearmor -o /usr/share/keyrings/helium.gpg
    echo "deb [arch=amd64,arm64 signed-by=/usr/share/keyrings/helium.gpg] https://pkg.helium.computer/deb stable main" | sudo tee /etc/apt/sources.list.d/helium.list > /dev/null
    sudo apt update
    install_pkg helium-bin
elif is_fedora; then
    sudo dnf copr enable imput/helium -y
    install_pkg helium-bin
elif is_arch; then
    echo "Fetching latest AppImage release for Helium..."
    mkdir -p "$HOME/.local/bin"

    # Get latest release download URL
    LATEST_URL=$(curl -fsSL https://api.github.com/repos/imputnet/helium-linux/releases/latest | grep "browser_download_url" | grep "AppImage" | cut -d '"' -f 4 | head -n 1)

    if [ -n "$LATEST_URL" ]; then
        echo "Downloading $LATEST_URL ..."
        mkdir -p "$HOME/Downloads"
        curl -fsSLo "$HOME/Downloads/Helium.AppImage" "$LATEST_URL"
        chmod +x "$HOME/Downloads/Helium.AppImage"

        # Create Desktop Entry
        mkdir -p "$HOME/.local/share/applications"
        cat << 'DESKTOP' > "$HOME/.local/share/applications/helium.desktop"
[Desktop Entry]
Name=Helium
Exec=env "$HOME/Downloads/Helium.AppImage" %U
Terminal=false
Type=Application
Icon=web-browser
Categories=Network;WebBrowser;
DESKTOP
        echo "✓ Helium AppImage installed to ~/Downloads/Helium.AppImage"
    else
        echo "✗ Failed to find AppImage download URL"
    fi
else
    echo "Unsupported OS."
fi
