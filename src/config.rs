use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct BitcoinConfig {
    pub payout_address: String,
}

impl BitcoinConfig {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)
            .map_err(|err| format!("Failed to read config '{}': {}", path.display(), err))?;
        toml::from_str(&content)
            .map_err(|err| format!("Failed to parse config '{}': {}", path.display(), err))
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.payout_address.starts_with('1')
            && !self.payout_address.starts_with('3')
            && !self.payout_address.starts_with("bc1")
        {
            return Err("Bitcoin payout address must start with 1, 3, or bc1".into());
        }

        let len = self.payout_address.len();
        if len < 26 || len > 62 {
            return Err(format!(
                "Bitcoin payout address length looks invalid: {}",
                len
            ));
        }

        Ok(())
    }
}
