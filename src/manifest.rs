use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::error::{Result, SafeRmError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraveyardEntry {
    pub id: String,
    pub original_path: PathBuf,
    pub graveyard_path: PathBuf,
    pub deleted_at: DateTime<Utc>,
    pub is_directory: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
    pub entries: Vec<GraveyardEntry>,
}

impl Manifest {
    pub fn load(manifest_path: &PathBuf) -> Result<Self> {
        if !manifest_path.exists() {
            return Ok(Manifest::default());
        }

        let content = fs::read_to_string(manifest_path)
            .map_err(|e| SafeRmError::ManifestRead(e.to_string()))?;

        serde_json::from_str(&content)
            .map_err(|e| SafeRmError::ManifestRead(e.to_string()))
    }

    pub fn save(&self, manifest_path: &PathBuf) -> Result<()> {
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| SafeRmError::ManifestWrite(e.to_string()))?;

        fs::write(manifest_path, content)
            .map_err(|e| SafeRmError::ManifestWrite(e.to_string()))?;

        Ok(())
    }

    pub fn add_entry(&mut self, entry: GraveyardEntry) {
        self.entries.push(entry);
    }

    pub fn remove_entry(&mut self, id: &str) -> Option<GraveyardEntry> {
        if let Some(pos) = self.entries.iter().position(|e| e.id == id) {
            Some(self.entries.remove(pos))
        } else {
            None
        }
    }

    pub fn find_by_id(&self, id: &str) -> Option<&GraveyardEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn find_expired(&self, retention_days: i64) -> Vec<&GraveyardEntry> {
        let now = Utc::now();
        self.entries
            .iter()
            .filter(|e| {
                now.signed_duration_since(e.deleted_at).num_days() > retention_days
            })
            .collect()
    }
}
