use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    if !command_exists("npm") {
        return Ok(None);
    }

    if let Some(package_name) = parse_node_module_package(path) {
        return Ok(Some(InstallationInfo {
            method: InstallMethod::Npm,
            package_name: Some(package_name),
            version: None,
            original_path: path.to_path_buf(),
            managed: true,
            source: Some("npm".to_string()),
            notes: None,
        }));
    }

    if let Some(prefix) = run_command("npm", &["root", "-g"])? {
        let display = path.to_string_lossy();
        if display.contains(&prefix) {
            return Ok(Some(InstallationInfo {
                method: InstallMethod::Npm,
                package_name: path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .map(str::to_string),
                version: None,
                original_path: path.to_path_buf(),
                managed: true,
                source: Some("npm".to_string()),
                notes: None,
            }));
        }
    }

    Ok(None)
}

fn parse_node_module_package(path: &Path) -> Option<String> {
    let display = path.to_string_lossy();
    let marker = "/node_modules/";
    let start = display.rfind(marker)?;
    let remainder = &display[start + marker.len()..];
    remainder.split('/').next().map(str::to_string)
}
