use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct AntConfig {
    pub private_key: String,
}

impl Default for AntConfig {
    fn default() -> Self {
        Self {
            private_key: "".to_string(),
        }
    }
}

impl AntConfig {
    pub fn load() -> Result<Self> {
        let cfg: AntConfig = confy::load("ant", "config")?;
        confy::store("ant", "config", &cfg)?;
        Ok(cfg)
    }
}
