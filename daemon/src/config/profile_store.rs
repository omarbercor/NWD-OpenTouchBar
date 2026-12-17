use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use tracing::{info, warn};

use crate::core::models::Profile;
use crate::core::protocol::ManifestEntry;

use super::inheritance::fallback_default_profile;
use super::{is_valid_profile_id, ConfigError};

/// In-memory catalog of validated deck profiles and `.exe` bindings.
#[derive(Debug, Clone)]
pub struct ProfileStore {
    dir: Option<PathBuf>,
    pub(super) profiles: HashMap<String, Profile>,
    hashes: HashMap<String, String>,
    exe_bindings: HashMap<String, String>,
}

impl ProfileStore {
    /// Loads and validates all `*.json` files inside `dir`.
    pub fn load_from_dir(dir: &Path) -> Result<Self, ConfigError> {
        let mut profiles = HashMap::new();
        let mut hashes = HashMap::new();
        let mut exe_bindings = HashMap::new();

        if dir.exists() {
            let entries = fs::read_dir(dir).map_err(|source| io_err(dir, source))?;
            for entry_res in entries {
                let path = entry_res.map_err(|source| io_err(dir, source))?.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let raw = fs::read_to_string(&path).map_err(|source| io_err(&path, source))?;
                let profile: Profile = serde_json::from_str(&raw)
                    .map_err(|source| ConfigError::Json { path, source })?;
                if !is_valid_profile_id(&profile.id) {
                    return Err(ConfigError::InvalidProfileId(profile.id));
                }
                let hash = compute_sha256_hex(raw.as_bytes());
                bind_profile_exes(&mut exe_bindings, &profile);
                info!(profile_id = %profile.id, name = %profile.name, "Loaded profile");
                hashes.insert(profile.id.clone(), hash);
                profiles.insert(profile.id.clone(), profile);
            }
        } else {
            warn!(path = %dir.display(), "Profiles directory not found; using fallback default");
        }

        if !profiles.contains_key("default") {
            warn!("No default.json found; synthesizing fallback default profile");
            let fallback = fallback_default_profile();
            let raw = serde_json::to_string(&fallback).unwrap_or_default();
            hashes.insert(fallback.id.clone(), compute_sha256_hex(raw.as_bytes()));
            profiles.insert(fallback.id.clone(), fallback);
        }

        Ok(Self { dir: Some(dir.to_path_buf()), profiles, hashes, exe_bindings })
    }

    /// Returns all profiles sorted with `default` first, then alphabetically by ID.
    pub fn list(&self) -> Vec<Profile> {
        let mut out: Vec<Profile> = self.profiles.values().cloned().collect();
        out.sort_by(|a, b| match (a.id == "default", b.id == "default") {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.id.cmp(&b.id),
        });
        out
    }

    /// Validates, persists to disk, and inserts or updates a profile in memory.
    pub fn upsert(&mut self, profile: Profile) -> Result<String, ConfigError> {
        if !is_valid_profile_id(&profile.id) {
            return Err(ConfigError::InvalidProfileId(profile.id));
        }
        if !(1..=6).contains(&profile.grid.rows) || !(1..=8).contains(&profile.grid.cols) {
            return Err(ConfigError::InvalidGrid(format!(
                "{}x{} (allowed rows 1..=6, cols 1..=8)",
                profile.grid.rows, profile.grid.cols
            )));
        }

        let pretty = serde_json::to_string_pretty(&profile).map_err(|source| ConfigError::Json {
            path: PathBuf::from(format!("{}.json", profile.id)),
            source,
        })?;
        if let Some(dir) = &self.dir {
            fs::create_dir_all(dir).map_err(|source| io_err(dir, source))?;
            let path = dir.join(format!("{}.json", profile.id));
            fs::write(&path, pretty.as_bytes()).map_err(|source| io_err(&path, source))?;
        }

        let hash = compute_sha256_hex(pretty.as_bytes());
        self.hashes.insert(profile.id.clone(), hash.clone());
        self.profiles.insert(profile.id.clone(), profile);
        self.rebuild_exe_bindings();
        Ok(hash)
    }

    /// Deletes a non-default profile from disk and memory.
    pub fn delete(&mut self, id: &str) -> Result<bool, ConfigError> {
        if !is_valid_profile_id(id) {
            return Err(ConfigError::InvalidProfileId(id.to_string()));
        }
        if id == "default" {
            return Err(ConfigError::CannotDeleteDefault);
        }
        let removed = self.profiles.remove(id).is_some();
        self.hashes.remove(id);
        if removed {
            if let Some(dir) = &self.dir {
                let path = dir.join(format!("{id}.json"));
                if path.exists() {
                    fs::remove_file(&path).map_err(|source| io_err(&path, source))?;
                }
            }
            self.rebuild_exe_bindings();
        }
        Ok(removed)
    }

    fn rebuild_exe_bindings(&mut self) {
        self.exe_bindings.clear();
        for profile in self.profiles.values() {
            bind_profile_exes(&mut self.exe_bindings, profile);
        }
    }

    /// Resolves the profile matching `exe_name` (case-insensitive), falling back to `default`.
    pub fn resolve_for_exe(&self, exe_name: &str) -> &Profile {
        let key = exe_name.trim().to_ascii_lowercase();
        if let Some(id) = self.exe_bindings.get(&key) {
            if let Some(profile) = self.profiles.get(id) {
                return profile;
            }
        }
        self.default_profile()
    }

    /// Returns the `default` profile.
    pub fn default_profile(&self) -> &Profile {
        &self.profiles["default"]
    }

    /// Returns a profile by exact validated ID.
    pub fn get(&self, id: &str) -> Option<&Profile> {
        is_valid_profile_id(id).then(|| self.profiles.get(id)).flatten()
    }

    /// Returns manifest entries sorted by profile ID for deterministic sync.
    pub fn manifest_entries(&self) -> Vec<ManifestEntry> {
        let mut entries: Vec<ManifestEntry> = self
            .hashes
            .iter()
            .map(|(id, hash)| ManifestEntry { id: id.clone(), hash: hash.clone() })
            .collect();
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        entries
    }

    /// Returns total loaded profile count.
    pub fn len(&self) -> usize {
        self.profiles.len()
    }

    /// Returns true if no profiles are loaded.
    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }
}

fn io_err(path: &Path, source: std::io::Error) -> ConfigError {
    ConfigError::Io { path: path.to_path_buf(), source }
}

fn bind_profile_exes(map: &mut HashMap<String, String>, profile: &Profile) {
    let iter = profile.target_exe.iter().chain(profile.target_exes.iter());
    for exe in iter {
        let normalized = exe.trim().to_ascii_lowercase();
        if !normalized.is_empty() {
            map.insert(normalized, profile.id.clone());
        }
    }
}

fn compute_sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
