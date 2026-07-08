/// OS family detection for linset.
/// Auto-detected at startup by checking distro-specific files.
/// No user interaction required.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsFamily {
    Arch,
    Fedora,
    Debian,
    Unknown,
}

/// Detect the current OS family by checking distro-specific release files.
pub fn detect_os() -> OsFamily {
    if std::path::Path::new("/etc/arch-release").exists() {
        OsFamily::Arch
    } else if std::path::Path::new("/etc/fedora-release").exists() {
        OsFamily::Fedora
    } else if std::path::Path::new("/etc/debian_version").exists() {
        OsFamily::Debian
    } else {
        OsFamily::Unknown
    }
}

impl OsFamily {
    /// Returns the primary package manager command for this OS family.
    pub fn pkg_manager(&self) -> &'static str {
        match self {
            OsFamily::Arch => "pacman",
            OsFamily::Fedora => "dnf",
            OsFamily::Debian => "apt",
            OsFamily::Unknown => "unknown",
        }
    }

    /// Returns a human-readable label for display in the UI.
    pub fn label(&self) -> &'static str {
        match self {
            OsFamily::Arch => "Arch Linux",
            OsFamily::Fedora => "Fedora Linux",
            OsFamily::Debian => "Debian/Ubuntu",
            OsFamily::Unknown => "Unknown",
        }
    }

    /// Returns a short label for the topbar OS pill.
    pub fn short_label(&self) -> &'static str {
        match self {
            OsFamily::Arch => "arch",
            OsFamily::Fedora => "fedora",
            OsFamily::Debian => "debian",
            OsFamily::Unknown => "???",
        }
    }
}
