use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::command_exists;

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    let display = path.to_string_lossy();
    if !display.contains("/snap/") && !display.contains("/snapd/") {
        return Ok(None);
    }

    if !command_exists("snap") {
        return Ok(None);
    }

    Ok(Some(InstallationInfo {
        method: InstallMethod::Snap,
        package_name: path
            .file_name()
            .and_then(|value| value.to_str())
            .map(str::to_string),
        version: None,
        original_path: path.to_path_buf(),
        managed: true,
        source: Some("snap".to_string()),
        notes: None,
    }))
}
