use anyhow::Result;
use std::path::Path;

use crate::types::InstallationInfo;

pub fn print_report(info: &InstallationInfo, requested_path: &Path) -> Result<()> {
    println!("Path: {}", requested_path.display());
    println!();
    println!("Installation Method: {}", info.method.as_str());
    if let Some(package_name) = &info.package_name {
        println!("Package: {package_name}");
    }
    if let Some(version) = &info.version {
        println!("Version: {version}");
    }
    println!("Managed: {}", if info.managed { "Yes" } else { "No" });
    println!();
    println!("Original Location:");
    println!("{}", info.original_path.display());
    if let Some(source) = &info.source {
        println!();
        println!("Source: {source}");
    }
    if let Some(notes) = &info.notes {
        println!();
        println!("Notes: {notes}");
    }
    Ok(())
}
