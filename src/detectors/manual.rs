use anyhow::Result;
use std::path::Path;

use crate::types::{InstallMethod, InstallationInfo};

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    let display = path.to_string_lossy();
    let command_name = display.rsplit('/').next().unwrap_or(&display);

    if is_builtin_or_system_command(command_name) {
        return Ok(Some(InstallationInfo {
            method: InstallMethod::System,
            package_name: Some(command_name.to_string()),
            version: None,
            original_path: path.to_path_buf(),
            managed: true,
            source: Some("system".to_string()),
            notes: Some("Shell builtin or core system command.".to_string()),
        }));
    }

    Ok(Some(InstallationInfo {
        method: InstallMethod::Manual,
        package_name: None,
        version: None,
        original_path: path.to_path_buf(),
        managed: false,
        source: None,
        notes: Some("No supported package manager matched this path.".to_string()),
    }))
}

fn is_builtin_or_system_command(name: &str) -> bool {
    matches!(
        name,
        "cd"
            | "echo"
            | "export"
            | "false"
            | "pwd"
            | "read"
            | "set"
            | "shift"
            | "test"
            | "true"
            | "umask"
            | "unset"
            | "alias"
            | "bg"
            | "bind"
            | "break"
            | "builtin"
            | "caller"
            | "command"
            | "compgen"
            | "complete"
            | "continue"
            | "dirs"
            | "disown"
            | "enable"
            | "fc"
            | "fg"
            | "hash"
            | "help"
            | "jobs"
            | "let"
            | "local"
            | "logout"
            | "popd"
            | "printf"
            | "pushd"
            | "return"
            | "source"
            | "suspend"
            | "times"
            | "trap"
            | "type"
            | "typeset"
            | "ulimit"
            | "unalias"
            | "wait"
            | "sudo"
            | "su"
            | "chsh"
            | "passwd"
            | "whoami"
            | "hostname"
    )
}
