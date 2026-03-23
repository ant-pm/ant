use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::commands::init;

#[derive(Parser)]
#[command(
    name = "Amt",
    version,
    about = "A package manager for ColonyOS",
    long_about = None,
    propagate_version = true,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new project
    Init(init::InitArgs),
}

impl Cli {
    pub fn run(self) -> Result<()> {
        match self.command {
            Commands::Init(args) => init::run(args),
        }
    }
}
