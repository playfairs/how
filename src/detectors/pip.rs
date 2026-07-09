use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};
use crate::util::{command_exists, run_command};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    let target_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    let output = if command_exists("pip") {
        run_command("pip", &["list", "--format=freeze"])?
    } else if command_exists("python") {
        run_command("python", &["-m", "pip", "list", "--format=freeze"])?
    } else if command_exists("python3") {
        run_command("python3", &["-m", "pip", "list", "--format=freeze"])?
    } else {
        None
    };

    if let Some(output) = output {
        for line in output.lines() {
            let trimmed = line.trim();
            if let Some((name, version)) = trimmed.split_once("==") {
                if name.eq_ignore_ascii_case(target_name) {
                    return Ok(Some(InstallationInfo {
                        method: InstallMethod::Pip,
                        package_name: Some(name.to_string()),
                        version: Some(version.to_string()),
                        original_path: path.to_path_buf(),
                        managed: true,
                        source: Some("pip".to_string()),
                        notes: None,
                    }));
                }
            }
        }
    }

    Ok(None)
}
