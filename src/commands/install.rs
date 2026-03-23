use anyhow::Result;
use clap::Args;

use crate::config::AntConfig;

#[derive(Args)]
pub struct InstallArgs {
    /// The package to install (e.g. my-package@1.0.0)
    pub package: String,
}

pub async fn run(args: InstallArgs) -> Result<()> {
    let cfg = AntConfig::load()?;
    Ok(())
}
