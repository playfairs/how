use anyhow::Result;
use std::path::Path;

use crate::detectors;
use crate::types::InstallationInfo;

type Detector = fn(&Path) -> Result<Option<InstallationInfo>>;

pub fn detect(path: &Path) -> Result<Option<InstallationInfo>> {
    let detectors: [Detector; 11] = [
        detectors::nix::detect,
        detectors::brew::detect,
        detectors::cargo::detect,
        detectors::pip::detect,
        detectors::npm::detect,
        detectors::apt::detect,
        detectors::pacman::detect,
        detectors::rpm::detect,
        detectors::flatpak::detect,
        detectors::snap::detect,
        detectors::manual::detect,
    ];

    for detector in detectors {
        if let Some(info) = detector(path)? {
            return Ok(Some(info));
        }
    }

    Ok(None)
}
