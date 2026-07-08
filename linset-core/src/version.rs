/// Runtime version detection for installed tools.
///
/// Used by the Development tab to show installed versions
/// and suggest updates when outdated.

use std::process::Command;

/// Check if a tool is installed by running its check command.
/// Returns the captured output (version string) if the command succeeds,
/// or None if the command is not found or fails.
pub fn check_installed(check_cmd: &str) -> Option<String> {
    let parts: Vec<&str> = check_cmd.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }

    let output = Command::new(parts[0])
        .args(&parts[1..])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if stdout.is_empty() {
        // Some tools output to stderr
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            None
        } else {
            Some(extract_version(&stderr))
        }
    } else {
        Some(extract_version(&stdout))
    }
}

/// Extract a version-like string from command output.
/// Looks for patterns like "1.87.0", "v26.0.0", "go1.24.4", etc.
fn extract_version(output: &str) -> String {
    // Take the first line only
    let first_line = output.lines().next().unwrap_or(output);

    // Try to find a version pattern (digits.digits or vDigits)
    for word in first_line.split_whitespace() {
        let trimmed = word.trim_start_matches('v').trim_start_matches("go");
        if trimmed.contains('.') && trimmed.chars().next().map_or(false, |c| c.is_ascii_digit()) {
            return word.to_string();
        }
    }

    // Fallback: return the whole first line
    first_line.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_version() {
        assert_eq!(extract_version("rustc 1.87.0 (17067e9ac 2025-05-09)"), "1.87.0");
        assert_eq!(extract_version("go version go1.24.4 linux/amd64"), "go1.24.4");
        assert_eq!(extract_version("v26.0.0"), "v26.0.0");
        assert_eq!(extract_version("Python 3.13.2"), "3.13.2");
    }
}
