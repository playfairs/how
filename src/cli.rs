use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "how", about = "how did I get this again?")]
pub struct Cli {
    pub path: std::path::PathBuf,
}
