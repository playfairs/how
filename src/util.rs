use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn canonicalize_path(path: &Path) -> Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .context("unable to determine current directory")?
            .join(path)
    };
    fs::canonicalize(&absolute).with_context(|| format!("invalid path: {}", path.display()))
}

pub fn resolve_symlinks(path: &Path) -> Result<PathBuf> {
    resolve_input_path(path)
}

pub fn resolve_input_path(path: &Path) -> Result<PathBuf> {
    if path.is_absolute()
        || path == Path::new(".")
        || path == Path::new("..")
        || path.to_string_lossy().contains(std::path::MAIN_SEPARATOR)
    {
        return canonicalize_path(path);
    }

    if let Some(resolved) = resolve_command(path) {
        return Ok(resolved);
    }

    canonicalize_path(path)
}

pub fn resolve_command(path: &Path) -> Option<PathBuf> {
    let name = path.to_string_lossy().to_string();
    if name.contains(std::path::MAIN_SEPARATOR) {
        return None;
    }

    let Some(paths) = std::env::var_os("PATH") else {
        return None;
    };

    for search_path in std::env::split_paths(&paths) {
        let candidate = search_path.join(&name);
        if (candidate.is_file() || candidate.is_symlink()) && fs::metadata(&candidate).is_ok() {
            return fs::canonicalize(candidate).ok();
        }
    }

    None
}

pub fn command_exists(name: &str) -> bool {
    if name.contains(std::path::MAIN_SEPARATOR) {
        return fs::metadata(name).is_ok();
    }
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    for search_path in std::env::split_paths(&paths) {
        let candidate = search_path.join(name);
        if (candidate.is_file() || candidate.is_symlink()) && fs::metadata(&candidate).is_ok() {
            return true;
        }
    }
    false
}

pub fn run_command(program: &str, args: &[&str]) -> Result<Option<String>> {
    if !command_exists(program) {
        return Ok(None);
    }
    let output = Command::new(program).args(args).output()?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(Some(trim_output(&output.stdout)))
}

pub fn trim_output(output: &[u8]) -> String {
    String::from_utf8_lossy(output).trim().to_string()
}
