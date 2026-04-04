use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Config {
    pub data_dir: Option<PathBuf>,
    #[serde(default)]
    pub git: GitConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GitConfig {
    #[serde(default = "default_sync_timeout")]
    pub sync_timeout_secs: u64,
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            sync_timeout_secs: default_sync_timeout(),
        }
    }
}

fn default_sync_timeout() -> u64 {
    300
}

impl Config {
    /// Load config from a specific path. Returns defaults if the file does not exist.
    pub fn load_from(path: Option<&Path>) -> Result<Self> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("reading config: {}", path.display()))?;
        let config: Config = serde_yaml::from_str(&contents)
            .with_context(|| format!("parsing config: {}", path.display()))?;
        Ok(config)
    }

    /// Load config from the default location (~/.config/delilah/config.yaml).
    pub fn load_default() -> Result<Self> {
        let path = default_config_path();
        Self::load_from(path.as_deref())
    }

    /// Save config to the given path, creating parent directories if needed.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating config directory: {}", parent.display()))?;
        }
        let yaml = serde_yaml::to_string(self).context("serializing config")?;
        std::fs::write(path, yaml)
            .with_context(|| format!("writing config: {}", path.display()))?;
        Ok(())
    }
}

/// Returns ~/.config/delilah/config.yaml if the home directory can be determined.
pub fn default_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("delilah").join("config.yaml"))
}

/// Resolve the data directory from flag > config > OS default.
pub fn resolve_data_dir(flag: Option<&Path>, config: &Config) -> PathBuf {
    if let Some(flag_path) = flag {
        return flag_path.to_path_buf();
    }
    if let Some(config_path) = &config.data_dir {
        return config_path.clone();
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("delilah")
}
