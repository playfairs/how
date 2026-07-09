use anyhow::Result;
use std::path::{Path, PathBuf};

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    if let Some((formula, version, original_path)) = parse_cellar_path(path) {
        return Ok(Some(InstallationInfo {
            method: InstallMethod::Homebrew,
            package_name: Some(formula),
            version: Some(version),
            original_path,
            managed: true,
            source: Some("Homebrew Cellar".to_string()),
            notes: None,
        }));
    }

    if command_exists("brew") {
        if let Some(prefix) = run_command("brew", &["--prefix"])?.and_then(|value| {
            let trimmed = value.trim();
            (!trimmed.is_empty()).then_some(trimmed.to_string())
        }) {
            let display = path.to_string_lossy();
            if display.starts_with(&prefix) {
                if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                    return Ok(Some(InstallationInfo {
                        method: InstallMethod::Homebrew,
                        package_name: Some(name.to_string()),
                        version: None,
                        original_path: path.to_path_buf(),
                        managed: true,
                        source: Some("Homebrew".to_string()),
                        notes: None,
                    }));
                }
            }
        }
    }

    Ok(None)
}

fn parse_cellar_path(path: &Path) -> Option<(String, String, PathBuf)> {
    let display = path.to_string_lossy();
    let marker = "/Cellar/";
    let start = display.find(marker)?;
    let remainder = &display[start + marker.len()..];
    let mut parts = remainder.split('/');
    let formula = parts.next()?.to_string();
    let version = parts.next()?.to_string();
    Some((formula, version, path.to_path_buf()))
}
