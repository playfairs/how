use std::path::PathBuf;

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallMethod {
    Nix,
    Homebrew,
    Cargo,
    Pip,
    Npm,
    Apt,
    Pacman,
    Rpm,
    Flatpak,
    Snap,
    Manual,
    System,
    Unknown,
}

impl InstallMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Nix => "Nix",
            Self::Homebrew => "Homebrew",
            Self::Cargo => "Cargo",
            Self::Pip => "pip",
            Self::Npm => "npm",
            Self::Apt => "apt",
            Self::Pacman => "pacman",
            Self::Rpm => "rpm",
            Self::Flatpak => "Flatpak",
            Self::Snap => "Snap",
            Self::Manual => "Manual",
            Self::System => "System",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallationInfo {
    pub method: InstallMethod,
    pub package_name: Option<String>,
    pub version: Option<String>,
    pub original_path: PathBuf,
    pub managed: bool,
    pub source: Option<String>,
    pub notes: Option<String>,
}
