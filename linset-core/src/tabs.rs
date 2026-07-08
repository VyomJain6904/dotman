/// All 6 tabs for linset, curated and organized logically.
///
/// Tab structure:
///   0: Applications   — user-facing software
///   1: Security        — pentesting & security tools
///   2: System Setup    — OS-level configuration by distro
///   3: Development     — programming languages & dev tools
///   4: Customization   — shell, CLI tools, fonts, theming
///   5: Config Manager  — dotfile symlink management

use crate::entry::*;

/// Helper to create an Item entry with config metadata.
fn item_with_config(
    name: &'static str,
    desc: &'static str,
    flags: &'static str,
    config_src: &'static str,
    config_dst: &'static str,
    script: &'static str,
) -> Entry {
    Entry::Item(ItemEntry {
        name,
        desc,
        flags,
        has_config: true,
        has_debloat: false,
        version: None,
        install_script: Some(script),
        config_source: Some(config_src),
        config_target: Some(config_dst),
        post_hook: None,
        check_cmd: None,
    })
}

/// Helper to create an Item entry with config AND an install script.
fn item_with_config_script(
    name: &'static str,
    desc: &'static str,
    flags: &'static str,
    config_source: &'static str,
    config_target: &'static str,
    install_script: &'static str,
) -> Entry {
    Entry::Item(ItemEntry {
        name,
        desc,
        flags,
        has_config: true,
        has_debloat: false,
        version: None,
        install_script: Some(install_script),
        config_source: Some(config_source),
        config_target: Some(config_target),
        post_hook: None,
        check_cmd: None,
    })
}

/// Helper to create a simple installable item with an install script.
fn item_with_script(
    name: &'static str,
    desc: &'static str,
    flags: &'static str,
    install_script: &'static str,
) -> Entry {
    Entry::Item(ItemEntry {
        name,
        desc,
        flags,
        has_config: false,
        has_debloat: false,
        version: None,
        install_script: Some(install_script),
        config_source: None,
        config_target: None,
        post_hook: None,
        check_cmd: None,
    })
}

/// Helper to create a simple installable item.
fn item(name: &'static str, desc: &'static str, flags: &'static str) -> Entry {
    Entry::Item(ItemEntry::simple(name, desc, flags))
}

/// Helper to create a directory entry.
fn dir(name: &'static str, desc: &'static str, children: Vec<Entry>) -> Entry {
    Entry::Dir(DirEntry {
        name,
        desc,
        children,
    })
}

/// Helper for development items with version + check command.
fn dev_item(
    name: &'static str,
    desc: &'static str,
    flags: &'static str,
    version: &'static str,
    check_cmd: &'static str,
    script: &'static str,
) -> Entry {
    Entry::Item(ItemEntry {
        name,
        desc,
        flags,
        has_config: false,
        has_debloat: false,
        version: Some(version),
        install_script: Some(script),
        config_source: None,
        config_target: None,
        post_hook: None,
        check_cmd: Some(check_cmd),
    })
}

/// Returns all 6 tabs with their complete entry trees.
pub fn build_tabs() -> Vec<Tab> {
    vec![
        tab_applications(),
        tab_security(),
        tab_system_setup(),
        tab_development(),
        tab_customization(),
        tab_config_manager(),
    ]
}

// ─────────────────────────────────────────────────────────────────────────────
// TAB 0: Applications
// ─────────────────────────────────────────────────────────────────────────────

fn tab_applications() -> Tab {
    Tab {
        name: "Applications",
        entries: vec![
            dir("Terminals", "Terminal emulators", vec![
                item_with_config_script("Ghostty", "GPU-accelerated terminal emulator", "I C",
                    "ghostty", "ghostty", "apps/ghostty.sh"),
                item_with_config_script("Alacritty", "OpenGL terminal emulator", "I C",
                    "alacritty", "alacritty", "apps/alacritty.sh"),
                item_with_config_script("Kitty", "GPU-based terminal with ligatures", "I C",
                    "kitty", "kitty", "apps/kitty.sh"),
                item_with_config_script("Terminator", "Tiling terminal emulator", "I C",
                    "terminator/config", "terminator/config", "apps/terminator.sh"),
            ]),
            dir("Browsers", "Web browsers", vec![
                item_with_script("Brave", "Privacy-focused Chromium browser", "I", "apps/brave.sh"),
                item_with_script("Brave Origin", "Next-gen Brave browser (official repos)", "I",
                    "apps/brave-origin.sh"),
                Entry::Item(ItemEntry {
                    name: "Brave (Debloated)",
                    desc: "Brave with telemetry disabled and hardened settings",
                    flags: "I C",
                    has_config: true,
                    has_debloat: true,
                    version: None,
                    install_script: Some("apps/brave-debloat.sh"),
                    config_source: Some("brave-config"),
                    config_target: Some("BraveSoftware/Brave-Browser"),
                    post_hook: None,
                    check_cmd: None,
                }),
                item_with_script("Firefox", "Mozilla Firefox web browser", "I", "apps/firefox.sh"),
                item_with_script("Google Chrome", "Google's web browser", "I", "apps/google-chrome.sh"),
                item_with_script("Tor Browser", "Privacy browser using Tor network", "I", "apps/tor-browser.sh"),
                item_with_script("Zen Browser", "Firefox-based privacy browser", "I", "apps/zen-browser.sh"),
                item_with_script("Helium", "Lightweight Chromium-based browser", "I", "apps/helium.sh"),
                item_with_script("Librewolf", "Privacy-focused Firefox fork", "I", "apps/librewolf.sh"),
            ]),
            dir("Communication", "Messaging and collaboration", vec![
                item_with_script("Discord", "Voice, video, and text chat", "I", "apps/discord.sh"),
                item_with_script("Telegram", "Cloud-based messaging", "I", "apps/telegram.sh"),
                item_with_script("LocalSend", "Local network file sharing", "I", "apps/localsend.sh"),
            ]),
            dir("Productivity", "Editors and productivity tools", vec![
                item_with_config_script("Neovim", "Hyperextensible Vim-based editor", "I C S",
                    "nvim", "nvim", "apps/neovim.sh"),
                item_with_script("VS Code", "Visual Studio Code editor", "I", "apps/vscode.sh"),
                item_with_script("Zed", "High-performance code editor", "I", "apps/zed.sh"),
                item_with_script("Cursor", "AI-native code editor", "I", "apps/cursor.sh"),
                item_with_script("Antigravity", "Google Deepmind AI IDE", "I", "apps/antigravity.sh"),
                item_with_script("Obsidian", "Markdown knowledge base", "I", "apps/obsidian.sh"),
                item_with_script("Tmux", "Terminal multiplexer", "I S", "apps/tmux.sh"),
            ]),
            dir("Media", "Media players and editors", vec![
                item_with_script("VLC", "Universal media player", "I", "apps/vlc.sh"),
                item_with_script("OBS Studio", "Streaming and recording", "I", "apps/obs-studio.sh"),
                item_with_script("Shotcut", "Video editor", "I", "apps/shotcut.sh"),
            ]),
            dir("Design & Documents", "Graphics and document tools", vec![
                item_with_script("GIMP", "Image editor", "I", "apps/gimp.sh"),
                item_with_script("Inkscape", "Vector graphics editor", "I", "apps/inkscape.sh"),
                item_with_script("ExcaliApp", "Native Excalidraw app (Tauri)", "I", "apps/excaliapp.sh"),
                item_with_script("Stirling PDF", "PDF toolkit (native JAR)", "I S", "apps/stirling-pdf.sh"),
            ]),

            dir("Virtualization", "Container and VM ecosystem (Docker, Podman, LXC, Qemu, etc.)", vec![
                item_with_script("Docker + Compose", "Docker engine with Compose", "I C S", "apps/docker-compose.sh"),
                item_with_script("Podman", "Docker‑compatible container engine", "I C", "apps/podman.sh"),
                item_with_script("Qemu (KVM)", "Full system virtualization with KVM support", "I C S", "apps/qemu-kvm.sh"),
                item_with_script("Virt‑Manager", "GUI for GTK virtual machines", "I C", "apps/virt-manager.sh"),
                item_with_script("VirtualBox", "Oracle VM VirtualBox", "I", "apps/virtualbox.sh"),
                item_with_script("Docker Image Cleanup", "Prune unused Docker images & volumes", "S", "apps/docker-image-cleanup.sh"),
            ]),
            dir("AI Tools", "AI assistants and models", vec![
                item_with_config_script("OpenCode", "AI coding assistant TUI", "I C",
                    "opencode", "opencode", "apps/opencode.sh"),
                item_with_script("Ollama", "Run local LLMs", "I S", "apps/ollama.sh"),
                item_with_script("Claude Code", "Anthropic AI coding CLI (bun)", "I S", "apps/claude-code.sh"),
                item_with_script("Claude Desktop", "Anthropic Claude Desktop app", "I", "apps/claude-desktop.sh"),
                item_with_script("Codex", "OpenAI Codex CLI (bun)", "I S", "apps/codex.sh"),
            ]),
        ],
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAB 1: Security
// ─────────────────────────────────────────────────────────────────────────────

fn tab_security() -> Tab {
    Tab {
        name: "Security",
        entries: vec![
            dir("Reconnaissance", "Network and target discovery tools", vec![
                item_with_script("nmap", "Network scanner and port mapper", "I", "apps/nmap.sh"),
                item_with_script("rustscan", "Fast port scanner written in Rust", "I", "apps/rustscan.sh"),
                item_with_script("subfinder", "Subdomain discovery tool", "I", "apps/subfinder.sh"),
                item_with_script("amass", "Attack surface mapping", "I", "apps/amass.sh"),
                item_with_script("httpx", "HTTP toolkit for probing", "I", "apps/httpx.sh"),
                item_with_script("shodan-cli", "Shodan search engine CLI", "I", "apps/shodan-cli.sh"),
                item_with_script("Install All Recon", "Install all reconnaissance tools", "I", "apps/install-all-recon.sh"),
            ]),
            dir("Web VAPT", "Web application vulnerability assessment", vec![
                item_with_script("Burp Suite", "Web security testing platform", "I", "apps/burp-suite.sh"),
                item_with_script("ffuf", "Fast web fuzzer", "I", "apps/ffuf.sh"),
                item_with_script("sqlmap", "SQL injection detection and exploitation", "I", "apps/sqlmap.sh"),
                item_with_script("nikto", "Web server scanner", "I", "apps/nikto.sh"),
                item_with_script("nuclei", "Template-based vulnerability scanner", "I", "apps/nuclei.sh"),
                item_with_script("gobuster", "Directory and DNS brute-forcer", "I", "apps/gobuster.sh"),
                item_with_script("Install All Web", "Install all web VAPT tools", "I", "apps/install-all-web.sh"),
            ]),
            dir("Exploitation", "Exploitation frameworks and tools", vec![
                item_with_script("Metasploit", "Penetration testing framework", "I", "apps/metasploit.sh"),
                item_with_script("searchsploit", "Exploit database search tool", "I", "apps/searchsploit.sh"),
                item_with_script("evil-winrm", "Windows remote management shell", "I", "apps/evil-winrm.sh"),
                item_with_script("impacket", "Network protocol toolkit", "I", "apps/impacket.sh"),
            ]),
            dir("Mobile VAPT", "Mobile application security testing", vec![
                item_with_script("apktool", "APK reverse engineering tool", "I", "apps/apktool.sh"),
                item_with_script("jadx", "Java decompiler for Android", "I", "apps/jadx.sh"),
                item_with_script("adb", "Android Debug Bridge", "I", "apps/adb.sh"),
                item_with_script("frida + objection", "Dynamic instrumentation toolkit", "I", "apps/frida-objection.sh"),
                item_with_script("genymotion", "Android emulator for testing", "I", "apps/genymotion.sh"),
            ]),
            dir("Digital Forensics & IR", "Forensics and incident response", vec![
                item_with_script("volatility3", "Memory forensics framework", "I", "apps/volatility3.sh"),
                item_with_script("autopsy", "Digital forensics platform", "I", "apps/autopsy.sh"),
                item_with_script("wireshark", "Network protocol analyzer", "I", "apps/wireshark.sh"),
                item_with_script("sleuthkit", "File system forensics toolkit", "I", "apps/sleuthkit.sh"),
            ]),
            dir("Cloud Security", "Cloud infrastructure security tools", vec![
                item_with_script("awscli", "AWS command line interface", "I", "apps/awscli.sh"),
                item_with_script("pacu", "AWS exploitation framework", "I", "apps/pacu.sh"),
                item_with_script("prowler", "Cloud security assessment tool", "I", "apps/prowler.sh"),
                item_with_script("trivy", "Container and IaC vulnerability scanner", "I", "apps/trivy.sh"),
            ]),
        ],
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAB 2: System Setup
// ─────────────────────────────────────────────────────────────────────────────

/// Helper: builds common X11 stack entries (shared across Arch/Fedora/Debian).
fn x11_stack_entries() -> Vec<Entry> {
    vec![
        item_with_config("i3 WM", "Tiling window manager for X11", "I C",
            "i3", "i3", "apps/i3-wm.sh"),
        item_with_config("Polybar", "Status bar for i3", "I C",
            "polybar", "polybar", "apps/polybar.sh"),
        item_with_config("Picom", "X11 compositor for transparency", "I C",
            "picom", "picom", "apps/picom.sh"),
        item_with_config("Rofi (X11)", "Application launcher for X11", "I C",
            "rofi", "rofi", "apps/rofi-x11.sh"),
        item_with_script("Dunst", "Lightweight notification daemon", "I", "apps/dunst.sh"),
        item_with_script("Thunar", "XFCE file manager", "I", "apps/thunar.sh"),
        item_with_script("NM Applet", "NetworkManager system tray applet", "I", "apps/nm-applet.sh"),
        item_with_script("PipeWire", "Modern audio/video server", "I SS", "apps/pipewire.sh"),
        item_with_script("feh", "Image viewer and wallpaper setter", "I", "apps/feh.sh"),
        Entry::Item(ItemEntry {
            name: "Full X11 Stack",
            desc: "Install all X11 components with configs",
            flags: "I C S",
            has_config: true,
            has_debloat: false,
            version: None,
            install_script: Some("desktop/x11-stack.sh"),
            config_source: None,
            config_target: None,
            post_hook: None,
            check_cmd: None,
        }),
    ]
}

/// Helper: builds common Wayland stack entries (shared across Arch/Fedora/Debian).
fn wayland_stack_entries(hyprland_desc: &'static str) -> Vec<Entry> {
    vec![
        Entry::Item(ItemEntry {
            name: "Hyprland",
            desc: hyprland_desc,
            flags: "I C S",
            has_config: true,
            has_debloat: false,
            version: None,
            install_script: Some("apps/hyprland.sh"),
            config_source: Some("hypr"),
            config_target: Some("hypr"),
            post_hook: None,
            check_cmd: None,
        }),
        item_with_config("Waybar", "Status bar for Wayland", "I C",
            "waybar", "waybar", "apps/waybar.sh"),
        item_with_config("Rofi (Wayland)", "Application launcher for Wayland", "I C",
            "rofi", "rofi", "apps/rofi-wayland.sh"),
        item_with_script("Dunst", "Lightweight notification daemon", "I", "apps/dunst.sh"),
        item_with_script("PipeWire", "Modern audio/video server", "I SS", "apps/pipewire.sh"),
        item_with_script("grim + slurp", "Screenshot tools for Wayland (used by Hyprland keybinds)", "I", "apps/grim-slurp.sh"),
        item_with_script("wl-clipboard", "Clipboard manager for Wayland (wl-copy/wl-paste)", "I", "apps/wl-clipboard.sh"),
        item_with_script("brightnessctl", "Backlight brightness control", "I", "apps/brightnessctl.sh"),
        Entry::Item(ItemEntry {
            name: "Qt Theming",
            desc: "Kvantum + Qt6ct for consistent Qt app styling",
            flags: "I C",
            has_config: true,
            has_debloat: false,
            version: None,
            install_script: None,
            config_source: Some("Kvantum"),
            config_target: Some("Kvantum"),
            post_hook: None,
            check_cmd: None,
        }),
        Entry::Item(ItemEntry {
            name: "Full Wayland Stack",
            desc: "Install all Wayland components with configs",
            flags: "I C S",
            has_config: true,
            has_debloat: false,
            version: None,
            install_script: Some("desktop/wayland-stack.sh"),
            config_source: None,
            config_target: None,
            post_hook: None,
            check_cmd: None,
        }),
    ]
}

fn tab_system_setup() -> Tab {
    Tab {
        name: "System Setup",
        entries: vec![
            // ── Arch Linux ──────────────────────────────────────────────
            dir("Arch Linux", "Arch Linux specific setup", vec![
                dir("Desktop Environments", "Window managers and desktop environments", vec![
                    dir("X11 Stack (i3 + configs)", "Complete i3 + X11 setup with configs",
                        x11_stack_entries()),
                    dir("Wayland Stack (Hyprland + configs)", "Complete Hyprland + Wayland setup",
                        {
                            let mut entries = wayland_stack_entries("Dynamic tiling Wayland compositor");
                            // Arch-specific: add libinput-gestures
                            entries.insert(5, item_with_script("libinput-gestures", "Touchpad gesture support", "I S", "apps/libinput-gestures.sh"));
                            entries
                        }),
                    item_with_script("GNOME", "GNOME desktop environment", "I SS", "apps/gnome.sh"),
                    item_with_script("KDE Plasma", "KDE Plasma desktop environment", "I SS", "apps/kde-plasma.sh"),
                    item_with_script("XFCE", "Lightweight desktop environment", "I SS", "apps/xfce.sh"),
                    item_with_script("DWM (suckless)", "Dynamic window manager (suckless)", "I SS",
                        "desktop/dwm.sh"),
                ]),
                item_with_script("Full System Update", "Update all packages via pacman", "SS", "apps/full-system-update.sh"),
                item_with_script("Topgrade Update", "Update everything with topgrade", "I SS", "apps/topgrade-update.sh"),
                item_with_script("Install Yay", "AUR helper — yay", "I", "apps/install-yay.sh"),
                item_with_script("Install Paru", "AUR helper — paru", "I", "apps/install-paru.sh"),
                item_with_script("Install Chaotic-AUR", "Pre-built AUR packages repository", "I", "apps/install-chaotic-aur.sh"),
                item_with_script("Build Prerequisites", "Base development packages", "I", "apps/build-prerequisites.sh"),
                item_with_script("Nvidia Drivers", "Proprietary Nvidia GPU drivers", "I SS", "apps/nvidia-drivers.sh"),
                item_with_script("Full System Cleanup", "Remove orphans and clean caches", "SS", "apps/full-system-cleanup.sh"),
            ]),

            // ── Fedora Linux ────────────────────────────────────────────
            dir("Fedora Linux", "Fedora specific setup", vec![
                dir("Desktop Environments", "Window managers and desktop environments", vec![
                    dir("X11 Stack (i3 + configs)", "Complete i3 + X11 setup with configs",
                        x11_stack_entries()),
                    dir("Wayland Stack (Hyprland + configs)", "Complete Hyprland + Wayland setup",
                        wayland_stack_entries("Dynamic tiling Wayland compositor")),
                    item_with_script("GNOME", "GNOME desktop environment", "I SS", "apps/gnome.sh"),
                    item_with_script("KDE Plasma", "KDE Plasma desktop environment", "I SS", "apps/kde-plasma.sh"),
                    item_with_script("XFCE", "Lightweight desktop environment", "I SS", "apps/xfce.sh"),
                ]),
                item_with_script("Full System Update", "Update all packages via dnf", "SS", "apps/full-system-update.sh"),
                item_with_script("Enable RPM Fusion", "Enable RPM Fusion free and nonfree repos", "I", "apps/enable-rpm-fusion.sh"),
                item_with_script("Build Prerequisites", "Development tools and libraries", "I", "apps/build-prerequisites.sh"),
                item_with_script("Nvidia Drivers", "Proprietary Nvidia GPU drivers from RPM Fusion", "I SS", "apps/nvidia-drivers.sh"),
            ]),

            // ── Debian / Ubuntu ─────────────────────────────────────────
            dir("Debian / Ubuntu", "Debian and Ubuntu specific setup", vec![
                dir("Desktop Environments", "Window managers and desktop environments", vec![
                    dir("X11 Stack (i3 + configs)", "Complete i3 + X11 setup with configs",
                        x11_stack_entries()),
                    dir("Wayland Stack (Hyprland + configs)", "Complete Hyprland + Wayland setup (build from source)",
                        wayland_stack_entries("Dynamic tiling Wayland compositor (build from source on Debian)")),
                    item_with_script("GNOME", "GNOME desktop environment", "I SS", "apps/gnome.sh"),
                    item_with_script("KDE Plasma", "KDE Plasma desktop environment", "I SS", "apps/kde-plasma.sh"),
                    item_with_script("XFCE", "Lightweight desktop environment", "I SS", "apps/xfce.sh"),
                ]),
                item_with_script("Full System Update", "Update and upgrade all packages", "SS", "apps/full-system-update.sh"),
                item_with_script("Build Prerequisites", "Build essentials and dev libraries", "I", "apps/build-prerequisites.sh"),
                item_with_script("Nvidia Drivers", "Proprietary Nvidia GPU drivers", "I SS", "apps/nvidia-drivers.sh"),
            ]),

            // ── Common Setup ────────────────────────────────────────────
            dir("Common Setup", "Distro-agnostic system configuration", vec![
                item_with_script("Enable Services", "Enable and start common system services", "SS", "apps/enable-services.sh"),
                item_with_script("Bluetooth Setup", "Install and configure Bluetooth", "I SS", "apps/bluetooth-setup.sh"),
                item_with_script("User Account Manager", "Create or manage user accounts", "SS", "apps/user-account-manager.sh"),
                item_with_script("Auto Login — TTY", "Configure auto-login on TTY", "SS", "apps/auto-login-tty.sh"),
                item_with_script("Auto Login — SDDM", "Configure auto-login for SDDM", "SS", "apps/auto-login-sddm.sh"),
                item_with_script("Time Sync", "Enable NTP time synchronization", "SS", "apps/time-sync.sh"),
                item_with_script("Firewall (ufw)", "Install and configure UFW firewall", "I SS", "apps/firewall-ufw.sh"),
                item_with_script("SSH Hardening", "Harden SSH server configuration", "SS", "apps/ssh-hardening.sh"),
                item_with_script("Virtualization", "Install KVM/QEMU/libvirt stack + set up libvirt (systemd unit enabled: libvirtd.service, libvirtd.socket)", "I SS", "apps/virtualization.sh"),
            ]),
        ],
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAB 3: Development
// ─────────────────────────────────────────────────────────────────────────────

fn tab_development() -> Tab {
    Tab {
        name: "Development",
        entries: vec![
            dev_item("Rust",       "Install Rust via rustup (stable toolchain)",       "I S", "1.87.0 (stable)", "rustc --version", "langs/rust.sh"),
            dev_item("Go",         "Install Go from official tarball",                 "I",   "1.24.4",          "go version", "langs/go.sh"),
            dev_item("Node.js",    "Install Node.js (Current, not LTS)",               "I",   "v26.x",           "node --version", "langs/node-js.sh"),
            dev_item("Python",     "Install Python 3 from package manager",            "I",   "3.13",            "python3 --version", "langs/python.sh"),
            dev_item("Bun",        "Install Bun JavaScript runtime",                   "I S", "1.2.x",           "bun --version", "langs/bun.sh"),
            dev_item("Deno",       "Install Deno JavaScript/TypeScript runtime",        "I",   "2.3.x",           "deno --version", "langs/deno.sh"),
            dev_item("Zig",        "Install Zig programming language",                 "I",   "0.14.1",          "zig version", "langs/zig.sh"),
            dev_item("Java JDK 21","Install OpenJDK 21 LTS",                          "I",   "JDK 21",          "java --version", "langs/java-jdk-21.sh"),
            dir("Dev Tools", "Developer utilities", vec![
                item_with_script("Git", "Distributed version control system", "I", "apps/git.sh"),
                item_with_script("Docker", "Container runtime engine", "I SS", "apps/docker.sh"),
                item_with_script("Lazygit", "Terminal UI for Git", "I", "apps/lazygit.sh"),
                item_with_script("Stylua", "Lua code formatter", "I", "apps/stylua.sh"),
            ]),
        ],
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAB 4: Customization
// ─────────────────────────────────────────────────────────────────────────────

fn tab_customization() -> Tab {
    Tab {
        name: "Customization",
        entries: vec![
            dir("ZSH", "Z Shell with plugins (auto‑detects Arch/Fedora/Debian config)", vec![
                item_with_config_script("ZSH (Arch)", "Z Shell config for Arch", "I C S", "zsh/arch.zshrc", "~/.zshrc", "apps/zsh.sh"),
                item_with_config_script("ZSH (Fedora)", "Z Shell config for Fedora", "I C S", "zsh/fedora.zshrc", "~/.zshrc", "apps/zsh.sh"),
                item_with_config_script("ZSH (Debian)", "Z Shell config for Debian/others", "I C S", "zsh/.zshrc", "~/.zshrc", "apps/zsh.sh"),
                item_with_script("ZSH Plugins", "Install ZSH plugins only", "I C S", "apps/zsh.sh"),
            ]),
            dir("CLI Tools", "Command-line utilities and enhancements", vec![
                item_with_config_script("bat", "cat clone with syntax highlighting", "I C S",
                    "bat", "bat", "apps/bat.sh"),
                item_with_config_script("btop", "Resource monitor with TUI", "I C",
                    "btop/btop.conf", "btop/btop.conf", "apps/btop.sh"),
                item_with_config_script("eza", "Modern ls replacement", "I C",
                    "eza/theme.yml", "eza/theme.yml", "apps/eza.sh"),
                item_with_config_script("fastfetch", "System info fetch tool", "I C",
                    "fastfetch", "fastfetch", "apps/fastfetch.sh"),
                item_with_config_script("yazi", "Terminal file manager", "I C S",
                    "yazi", "yazi", "apps/yazi.sh"),
                item_with_script("fzf", "Command-line fuzzy finder", "I", "apps/fzf.sh"),
                item_with_script("ripgrep", "Fast recursive grep", "I", "apps/ripgrep.sh"),
                item_with_script("fd", "Fast find alternative", "I", "apps/fd.sh"),
                item_with_script("glow", "Terminal Markdown renderer", "I", "apps/glow.sh"),
                item_with_script("zoxide", "Smarter cd replacement with frecency", "I S", "apps/zoxide.sh"),
            ]),
            dir("System Utilities", "GUI system utilities", vec![
                item_with_script("Flameshot", "Screenshot tool with editor", "I", "apps/flameshot.sh"),
                item_with_script("pavucontrol", "PulseAudio volume control GUI", "I", "apps/pavucontrol.sh"),
                item_with_script("lxappearance", "GTK theme switcher", "I", "apps/lxappearance.sh"),
            ]),
            dir("Fonts", "Font installation and management", vec![
                dir("Nerd Fonts", "Patched fonts with icons", vec![
                    item_with_script("JetBrainsMono NF", "JetBrains Mono with Nerd Font patches", "I", "apps/jetbrainsmono-nf.sh"),
                    item_with_script("FiraCode NF", "Fira Code with ligatures and icons", "I", "apps/firacode-nf.sh"),
                    item_with_script("Hack NF", "Hack font with Nerd Font patches", "I", "apps/hack-nf.sh"),
                    item_with_script("MesloLGS NF", "Meslo font for Powerlevel10k", "I", "apps/meslolgs-nf.sh"),
                    item_with_script("Iosevka NF", "Iosevka with Nerd Font patches", "I", "apps/iosevka-nf.sh"),
                    item_with_script("CaskaydiaCove NF", "Cascadia Code with Nerd Font patches", "I", "apps/caskaydiacove-nf.sh"),
                    item_with_script("All Nerd Fonts", "Install all Nerd Font packages", "I", "apps/all-nerd-fonts.sh"),
                ]),
                dir("System Fonts", "General-purpose system fonts", vec![
                    item_with_script("Noto Fonts", "Google Noto fonts + Emoji + CJK", "I", "apps/noto-fonts.sh"),
                    item_with_script("Inter", "Modern sans-serif UI font", "I", "apps/inter.sh"),
                    item_with_script("SF Pro / Mono", "San Francisco fonts", "I", "apps/sf-pro-mono.sh"),
                ]),
                item_with_script("Refresh Font Cache", "Rebuild system font cache", "S", "apps/refresh-font-cache.sh"),
            ]),
            dir("Icons & Cursors", "Icon themes and cursor themes (GTK/X11 only, zero KDE deps)", vec![
                dir("Icon Themes", "Desktop icon themes", vec![
                    item_with_script("MacTahoe-dark", "macOS-style dark icon theme", "I S", "apps/mactahoe-dark.sh"),
                    item_with_script("MacTahoe-light", "macOS-style light icon theme", "I S", "apps/mactahoe-light.sh"),
                    item_with_script("MacTahoe (base)", "macOS-style base icon theme", "I S", "apps/mactahoe-base.sh"),
                ]),
                dir("Cursor Themes", "Mouse cursor themes", vec![
                    item_with_script("Apple-cursors", "macOS-style cursor theme", "I S", "apps/apple-cursors.sh"),
                ]),
                Entry::Item(ItemEntry {
                    name: "Apply Icons + Cursors",
                    desc: "Write GTK2/3/4 + Xresources settings (zero KDE deps)",
                    flags: "S",
                    has_config: false,
                    has_debloat: false,
                    version: None,
                    install_script: Some("desktop/icons-cursors.sh"),
                    config_source: None,
                    config_target: None,
                    post_hook: None,
                    check_cmd: None,
                }),
            ]),
        ],
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TAB 5: Config Manager
// ─────────────────────────────────────────────────────────────────────────────

fn tab_config_manager() -> Tab {
    Tab {
        name: "Config Manager",
        entries: vec![
            Entry::Item(ItemEntry {
                name: "Install All Configs",
                desc: "Symlink all configs from ~/Study/Config (backups to *.linset-bak)",
                flags: "C S",
                has_config: true,
                has_debloat: false,
                version: None,
                install_script: Some("configs/install_all.sh"),
                config_source: None,
                config_target: None,
                post_hook: None,
                check_cmd: None,
            }),
            item_with_script("Update Configs", "Git pull ~/Study/Config and re-check statuses", "S", "apps/update-configs.sh"),
            item("Status Check", "Show symlink status: ● installed · ○ missing · ⚠ conflict · ↯ outdated", ""),
            Entry::Item(ItemEntry {
    name: "Unlink All",
    desc: "Remove all symlinks and restore *.linset-bak backups",
    flags: "S",
    has_config: false,
    has_debloat: false,
    version: None,
    install_script: Some("configs/unlink_all.sh"),
    config_source: None,
    config_target: None,
    post_hook: None,
    check_cmd: None,
}),
            item("Set Repo Path", "Change config repo path (default: ~/Study/Config)", ""),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_tabs_returns_6() {
        let tabs = build_tabs();
        assert_eq!(tabs.len(), 6);
    }

    #[test]
    fn test_tab_names() {
        let tabs = build_tabs();
        let names: Vec<&str> = tabs.iter().map(|t| t.name).collect();
        assert_eq!(
            names,
            vec![
                "Applications",
                "Security",
                "System Setup",
                "Development",
                "Customization",
                "Config Manager"
            ]
        );
    }

    #[test]
    fn test_applications_has_entries() {
        let tabs = build_tabs();
        assert!(!tabs[0].entries.is_empty());
        // Should have 8 top-level directories
        assert_eq!(tabs[0].entries.len(), 8);
    }

    #[test]
    fn test_ai_tools_count() {
        let tabs = build_tabs();
        // AI Tools directory should have 5 entries (last dir in Applications)
        let ai_idx = tabs[0].entries.len() - 1;
        if let Entry::Dir(ai) = &tabs[0].entries[ai_idx] {
            assert_eq!(ai.name, "AI Tools");
            assert_eq!(ai.children.len(), 5, "AI Tools should have 5 entries");
        } else {
            panic!("Expected AI Tools directory at last index");
        }
    }

    #[test]
    fn test_three_level_nesting_all_distros() {
        let tabs = build_tabs();
        // Verify Arch, Fedora, and Debian all have nested DE stacks
        for distro_idx in 0..3 {
            if let Entry::Dir(distro) = &tabs[2].entries[distro_idx] {
                if let Entry::Dir(de) = &distro.children[0] {
                    assert!(de.children.len() >= 5,
                        "{} should have at least 5 DE entries", distro.name);
                    // First two should be X11 and Wayland stacks
                    assert!(matches!(&de.children[0], Entry::Dir(_)),
                        "{}: first DE entry should be X11 Stack dir", distro.name);
                    assert!(matches!(&de.children[1], Entry::Dir(_)),
                        "{}: second DE entry should be Wayland Stack dir", distro.name);
                }
            }
        }
    }

    #[test]
    fn test_dev_items_have_check_cmd() {
        let tabs = build_tabs();
        // First 8 entries in Development should have check_cmd
        for entry in tabs[3].entries.iter().take(8) {
            if let Entry::Item(item) = entry {
                assert!(item.check_cmd.is_some(),
                    "{} should have check_cmd", item.name);
                assert!(item.version.is_some(),
                    "{} should have version", item.name);
            }
        }
    }

    #[test]
    fn test_zoxide_in_cli_tools() {
        let tabs = build_tabs();
        // zoxide should be in CLI Tools (index 1 of Customization), not Shell
        if let Entry::Dir(cli) = &tabs[4].entries[1] {
            assert_eq!(cli.name, "CLI Tools");
            let has_zoxide = cli.children.iter().any(|e| e.name() == "zoxide");
            assert!(has_zoxide, "zoxide should be in CLI Tools");
        }
        // zoxide should NOT be in Shell
        if let Entry::Dir(shell) = &tabs[4].entries[0] {
            let has_zoxide = shell.children.iter().any(|e| e.name() == "zoxide");
            assert!(!has_zoxide, "zoxide should NOT be in Shell");
        }
    }

    #[test]
    fn test_wayland_has_hyprland_deps() {
        let tabs = build_tabs();
        // Check Arch Wayland Stack has grim+slurp, wl-clipboard, brightnessctl
        if let Entry::Dir(arch) = &tabs[2].entries[0] {
            if let Entry::Dir(de) = &arch.children[0] {
                if let Entry::Dir(wayland) = &de.children[1] {
                    let names: Vec<&str> = wayland.children.iter().map(|e| e.name()).collect();
                    assert!(names.contains(&"grim + slurp"), "Missing grim+slurp");
                    assert!(names.contains(&"wl-clipboard"), "Missing wl-clipboard");
                    assert!(names.contains(&"brightnessctl"), "Missing brightnessctl");
                }
            }
        }
    }
}
