use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    if !command_exists("cargo") {
        return Ok(None);
    }

    let output = match run_command("cargo", &["install", "--list"])? {
        Some(value) => value,
        None => return Ok(None),
    };

    let target_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if target_name.is_empty() {
        return Ok(None);
    }

    let mut package_name = None;
    let mut version = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some((candidate_name, candidate_version)) = parse_package_line(trimmed) {
            package_name = Some(candidate_name);
            version = Some(candidate_version);
            continue;
        }

        if trimmed.starts_with("    ") {
            let binary = trimmed.trim();
            let name = Path::new(binary)
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or_default();
            if name == target_name {
                return Ok(Some(InstallationInfo {
                    method: InstallMethod::Cargo,
                    package_name: package_name.clone(),
                    version: version.clone(),
                    original_path: path.to_path_buf(),
                    managed: true,
                    source: Some("cargo install".to_string()),
                    notes: None,
                }));
            }
        }
    }

    Ok(None)
}

fn parse_package_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if !trimmed.ends_with(':') {
        return None;
    }
    let without_colon = trimmed.strip_suffix(':')?;
    let mut parts = without_colon.rsplitn(2, ' ');
    let version = parts.next()?.to_string();
    let package = parts.next()?.to_string();
    Some((package, version))
}
