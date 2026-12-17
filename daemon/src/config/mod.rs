mod inheritance;
mod profile_store;

#[cfg(test)]
mod tests_settings;
#[cfg(test)]
mod tests_store;

use std::fs;
use std::path::{Path, PathBuf};

use rand::RngCore;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::core::models::{GlobalDefaults, TelemetryThresholds};

pub use profile_store::ProfileStore;

const DEFAULT_BIND_ADDR: &str = "127.0.0.1:9120";
const DEFAULT_POLL_INTERVAL_MS: u64 = 350;

/// Errors returned when loading configuration or profiles.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("unable to determine PhoenixDeck configuration directory")]
    MissingConfigDir,
    #[error("I/O error accessing {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("JSON parse error in {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid profile id '{0}': must be non-empty ASCII alphanumeric, '-' or '_'")]
    InvalidProfileId(String),
    #[error("cannot delete built-in 'default' profile")]
    CannotDeleteDefault,
    #[error("invalid grid dimensions: {0}")]
    InvalidGrid(String),
}

/// Persistent daemon configuration stored in `config.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_bind_addr")]
    pub bind_addr: String,
    pub pairing_token: String,
    #[serde(default = "default_poll_interval_ms")]
    pub poll_interval_ms: u64,
    #[serde(default)]
    pub telemetry_thresholds: TelemetryThresholds,
    #[serde(default)]
    pub global_defaults: GlobalDefaults,
}

fn default_bind_addr() -> String {
    DEFAULT_BIND_ADDR.to_string()
}

const fn default_poll_interval_ms() -> u64 {
    DEFAULT_POLL_INTERVAL_MS
}

impl AppConfig {
    /// Resolves the user configuration directory without polluting the workspace.
    pub fn resolve_config_dir() -> Result<PathBuf, ConfigError> {
        if let Ok(custom) = std::env::var("PHOENIXDECK_CONFIG_DIR") {
            if !custom.trim().is_empty() {
                return Ok(PathBuf::from(custom));
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.trim().is_empty() {
                return Ok(PathBuf::from(appdata).join("PhoenixDeck"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return Ok(PathBuf::from(home).join(".config").join("phoenixdeck"));
            }
        }
        Err(ConfigError::MissingConfigDir)
    }

    /// Loads `config.json` from `dir`, generating a fresh pairing token if absent.
    /// Returns `(config, newly_created, config_file_path)`.
    pub fn load_or_create(dir: &Path) -> Result<(Self, bool, PathBuf), ConfigError> {
        fs::create_dir_all(dir).map_err(|source| ConfigError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let config_path = dir.join("config.json");
        if config_path.exists() {
            let raw = fs::read_to_string(&config_path).map_err(|source| ConfigError::Io {
                path: config_path.clone(),
                source,
            })?;
            let cfg: Self = serde_json::from_str(&raw).map_err(|source| ConfigError::Json {
                path: config_path.clone(),
                source,
            })?;
            return Ok((cfg, false, config_path));
        }

        let cfg = Self {
            bind_addr: default_bind_addr(),
            pairing_token: generate_pairing_token(),
            poll_interval_ms: default_poll_interval_ms(),
            telemetry_thresholds: TelemetryThresholds::default(),
            global_defaults: GlobalDefaults::default(),
        };
        cfg.save(&config_path)?;
        Ok((cfg, true, config_path))
    }

    /// Writes `config.json` to disk using pretty-printed JSON.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        let pretty = serde_json::to_string_pretty(self).map_err(|source| ConfigError::Json {
            path: path.to_path_buf(),
            source,
        })?;
        fs::write(path, pretty).map_err(|source| ConfigError::Io {
            path: path.to_path_buf(),
            source,
        })
    }
}

/// Generates a 256-bit random hex pairing token using the OS CSPRNG.
pub fn generate_pairing_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Constant-time byte-slice comparison for pairing tokens.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Validates that a profile ID cannot cause path traversal.
pub fn is_valid_profile_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
