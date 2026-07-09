use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    let display = path.to_string_lossy();
    if !display.contains("/nix/store/") {
        return Ok(None);
    }

    let package_name = parse_store_name(path);
    let version = parse_store_version(path);
    let mut source = None;
    let mut notes = None;

    if command_exists("nix-store") {
        if let Some(deriver) = run_command("nix-store", &["--query", "--deriver", &display])? {
            if !deriver.is_empty() {
                source = Some("nix-store".to_string());
                notes = Some(deriver);
            }
        }
    }

    Ok(Some(InstallationInfo {
        method: InstallMethod::Nix,
        package_name: Some(package_name.unwrap_or_else(|| {
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string()
        })),
        version,
        original_path: path.to_path_buf(),
        managed: true,
        source,
        notes,
    }))
}

fn parse_store_name(path: &Path) -> Option<String> {
    let display = path.to_string_lossy();
    let prefix = "/nix/store/";
    let after = display.strip_prefix(prefix)?;
    let store_entry = after.split('/').next()?;
    let mut parts = store_entry.splitn(3, '-');
    let _hash = parts.next()?;
    let name = parts.next()?;
    Some(name.replace('_', "-"))
}

fn parse_store_version(path: &Path) -> Option<String> {
    let display = path.to_string_lossy();
    let prefix = "/nix/store/";
    let after = display.strip_prefix(prefix)?;
    let store_entry = after.split('/').next()?;
    let mut parts = store_entry.splitn(3, '-');
    let _hash = parts.next()?;
    let _name = parts.next()?;
    let version = parts.next()?;

    if version.is_empty() {
        return None;
    }

    let version = version.trim();
    let stripped = version.trim_start_matches(|ch: char| ch.is_ascii_digit() || ch == '.');
    if stripped.is_empty() {
        Some(version.to_string())
    } else {
        Some(stripped.to_string())
    }
}
