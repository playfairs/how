use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    if !command_exists("dpkg") {
        return Ok(None);
    }

    let display = path.to_string_lossy();
    if let Some(output) = run_command("dpkg", &["-S", &display])? {
        if let Some((package_name, _)) = output.split_once(':') {
            return Ok(Some(InstallationInfo {
                method: InstallMethod::Apt,
                package_name: Some(package_name.trim().to_string()),
                version: None,
                original_path: path.to_path_buf(),
                managed: true,
                source: Some("dpkg".to_string()),
                notes: None,
            }));
        }
    }

    Ok(None)
}
