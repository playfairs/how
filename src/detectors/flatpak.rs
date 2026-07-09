use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::command_exists;

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    let display = path.to_string_lossy();
    if !display.contains("/flatpak/") && !display.contains("/.local/share/flatpak/") {
        return Ok(None);
    }

    if !command_exists("flatpak") {
        return Ok(None);
    }

    Ok(Some(InstallationInfo {
        method: InstallMethod::Flatpak,
        package_name: path
            .file_name()
            .and_then(|value| value.to_str())
            .map(str::to_string),
        version: None,
        original_path: path.to_path_buf(),
        managed: true,
        source: Some("flatpak".to_string()),
        notes: None,
    }))
}
