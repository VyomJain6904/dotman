add helium and librawolf browser also
helium browser :
debain :
curl -fsSL https://raw.githubusercontent.com/imputnet/helium-linux/main/pubkey.asc | sudo gpg --dearmor -o /usr/share/keyrings/helium.gpg
echo "deb [arch=amd64,arm64 signed-by=/usr/share/keyrings/helium.gpg] https://pkg.helium.computer/deb stable main" | sudo tee /etc/apt/sources.list.d/helium.list
sudo apt update && sudo apt install helium-bin

fedora :
sudo dnf copr enable imput/helium
sudo dnf install helium-bin

Arch :
https://github.com/imputnet/helium-linux/releases/download/0.14.3.1/helium-0.14.3.1-x86_64.AppImage
use the latest release

librawolf :
debain :
sudo apt update && sudo apt install extrepo -y

sudo extrepo enable librewolf && sudo extrepo update librewolf

sudo apt update && sudo apt install librewolf -y

fedora :

# add the repo

sudo dnf config-manager addrepo --from-repofile=https://repo.librewolf.net/librewolf.repo

# install the package

sudo dnf install librewolf

# or on atomic desktops

rpm-ostree install librewolf

Arch :
yay -S librewolf
# dotman
