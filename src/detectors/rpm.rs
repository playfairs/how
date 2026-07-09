use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    if !command_exists("rpm") {
        return Ok(None);
    }

    let display = path.to_string_lossy();
    if let Some(output) = run_command("rpm", &["-qf", &display])? {
        let package_name = output.trim();
        if !package_name.is_empty() {
            return Ok(Some(InstallationInfo {
                method: InstallMethod::Rpm,
                package_name: Some(package_name.to_string()),
                version: None,
                original_path: path.to_path_buf(),
                managed: true,
                source: Some("rpm".to_string()),
                notes: None,
            }));
        }
    }

    Ok(None)
}
