/// linset-core: Core library for linset.
///
/// Provides OS detection, entry data types, tab definitions,
/// version checking, PTY-based script runner, and embedded scripts.

use include_dir::{include_dir, Dir};
use std::path::PathBuf;

/// GitHub config repository URL — cloned at runtime for config download.
pub const GITHUB_CONFIG_REPO: &str = "https://github.com/VyomJain6904/Config";

/// Default local config repo path (fallback when LINSET_LOCAL_REPO is set).
pub const DEFAULT_LOCAL_REPO: &str = "~/Study/Config";

/// All scripts embedded at compile time from linset-core/src/scripts/.
pub static SCRIPTS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/src/scripts");

pub mod entry;
pub mod os;
pub mod runner;
pub mod tabs;
pub mod version;

/// Extract all embedded scripts to a temporary directory and return the path.
/// The caller is responsible for cleaning up (or letting the temp dir auto-clean).
pub fn extract_scripts() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("linset_scripts_{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).ok();
    }
    SCRIPTS.extract(&dir).expect("failed to extract embedded scripts");
    // Make all .sh files executable
    make_executable(&dir);
    dir
}

/// Recursively chmod +x all .sh files under the given directory.
fn make_executable(dir: &std::path::Path) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                make_executable(&path);
            } else if path.extension().map_or(false, |e| e == "sh") {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
                }
            }
        }
    }
}
