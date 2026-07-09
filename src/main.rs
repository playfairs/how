mod cli;
mod detector;
mod detectors;
mod report;
mod types;
mod util;

use anyhow::{Context, Result};
use clap::Parser;

use crate::cli::Cli;
use crate::types::{InstallMethod, InstallationInfo};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let resolved = util::resolve_symlinks(&cli.path)
        .with_context(|| format!("invalid path: {}", cli.path.display()))?;
    let info = detector::detect(&resolved)?.unwrap_or_else(|| InstallationInfo {
        method: InstallMethod::Manual,
        package_name: None,
        version: None,
        original_path: resolved.clone(),
        managed: false,
        source: None,
        notes: Some("No supported package manager matched this path.".to_string()),
    });
    report::print_report(&info, &resolved)?;
    Ok(())
}
