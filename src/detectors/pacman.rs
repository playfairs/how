use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    if !command_exists("pacman") {
        return Ok(None);
    }

    let display = path.to_string_lossy();
    if let Some(output) = run_command("pacman", &["-Qo", &display])? {
        if let Some((package_name, _)) = output.split_once(" is owned by ") {
            return Ok(Some(InstallationInfo {
                method: InstallMethod::Pacman,
                package_name: Some(package_name.trim().to_string()),
                version: None,
                original_path: path.to_path_buf(),
                managed: true,
                source: Some("pacman".to_string()),
                notes: None,
            }));
        }
    }

    Ok(None)
}
