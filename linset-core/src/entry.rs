/// Core data types for linset entries, tabs, and config management.

/// A top-level tab in the UI (e.g., "Applications", "Security").
#[derive(Debug, Clone)]
pub struct Tab {
    pub name: &'static str,
    pub entries: Vec<Entry>,
}

/// An entry in a tab — either a directory (container) or an actionable item.
#[derive(Debug, Clone)]
pub enum Entry {
    Dir(DirEntry),
    Item(ItemEntry),
}

impl Entry {
    /// Returns the display name of this entry.
    pub fn name(&self) -> &'static str {
        match self {
            Entry::Dir(d) => d.name,
            Entry::Item(i) => i.name,
        }
    }

    /// Returns the description of this entry.
    pub fn desc(&self) -> &'static str {
        match self {
            Entry::Dir(d) => d.desc,
            Entry::Item(i) => i.desc,
        }
    }
}

/// A directory entry that contains child entries. Can be nested arbitrarily.
#[derive(Debug, Clone)]
pub struct DirEntry {
    pub name: &'static str,
    pub desc: &'static str,
    pub children: Vec<Entry>,
}

/// An actionable item entry that can be installed/configured/run.
#[derive(Debug, Clone)]
pub struct ItemEntry {
    pub name: &'static str,
    pub desc: &'static str,
    /// Flag string shown in the right column, e.g. "I C S"
    pub flags: &'static str,
    /// Whether this item has a config in ~/Study/Config (shows ⚙ badge)
    pub has_config: bool,
    /// Whether this item has a debloat variant (shows ⚡ badge)
    pub has_debloat: bool,
    /// Version string shown as a badge (e.g. "1.95.0"), if applicable
    pub version: Option<&'static str>,
    /// Path to the install script within scripts/ directory
    pub install_script: Option<&'static str>,
    /// Subfolder name in ~/Study/Config (source for symlink)
    pub config_source: Option<&'static str>,
    /// Destination path for symlink (relative to ~/.config/ or absolute)
    pub config_target: Option<&'static str>,
    /// Path to a post-install script within scripts/ directory
    pub post_hook: Option<&'static str>,
    /// Command to check if installed (e.g. "rustc --version"), used for version display
    pub check_cmd: Option<&'static str>,
}

impl ItemEntry {
    /// Convenience constructor for a simple installable item with no config.
    pub const fn simple(name: &'static str, desc: &'static str, flags: &'static str) -> Self {
        Self {
            name,
            desc,
            flags,
            has_config: false,
            has_debloat: false,
            version: None,
            install_script: None,
            config_source: None,
            config_target: None,
            post_hook: None,
            check_cmd: None,
        }
    }
}

/// How to create the symlink when installing a config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkMode {
    /// Symlink entire directory: `ln -sfn src/ target/`
    DirLink,
    /// Symlink individual file: `ln -sf src/file target/file`
    FileLink,
    /// Multiple individual file symlinks within a directory
    MultiFile,
}

/// Runtime status of a config symlink, checked at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigStatus {
    /// Symlink exists and points to the correct source
    Installed,
    /// Target does not exist at all
    Missing,
    /// A real file/directory exists at the target (not a symlink)
    Conflict,
    /// Symlink exists but points to a different path
    Outdated,
}
