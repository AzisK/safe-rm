use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::error::{Result, SafeRmError};
use crate::manifest::{GraveyardEntry, Manifest};

pub const RETENTION_DAYS: i64 = 30;

pub fn get_graveyard_dir() -> Result<PathBuf> {
    let base = dirs::data_local_dir()
        .ok_or_else(|| SafeRmError::GraveyardAccess("Could not determine data directory".into()))?;

    let graveyard = base.join("safe-rm").join("graveyard");
    fs::create_dir_all(&graveyard)
        .map_err(|e| SafeRmError::GraveyardAccess(e.to_string()))?;

    Ok(graveyard)
}

pub fn get_manifest_path() -> Result<PathBuf> {
    let base = dirs::data_local_dir()
        .ok_or_else(|| SafeRmError::GraveyardAccess("Could not determine data directory".into()))?;

    Ok(base.join("safe-rm").join("manifest.json"))
}

fn generate_id() -> String {
    format!("{}", Utc::now().timestamp_nanos_opt().unwrap_or_default())
}

fn get_unique_graveyard_path(graveyard_dir: &Path, original_path: &Path) -> Result<PathBuf> {
    let file_name = original_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();

    let mut dest = graveyard_dir.join(format!("{}_{}", generate_id(), file_name));

    let mut counter = 0;
    while dest.exists() {
        counter += 1;
        dest = graveyard_dir.join(format!("{}_{}_{}", generate_id(), counter, file_name));
    }

    Ok(dest)
}

fn get_dir_size(path: &Path) -> Result<u64> {
    let mut total = 0u64;
    for entry in WalkDir::new(path).into_iter().flatten() {
        if let Ok(metadata) = entry.metadata() {
            if metadata.is_file() {
                total += metadata.len();
            }
        }
    }
    Ok(total)
}

pub fn delete(paths: Vec<PathBuf>, verbose: bool) -> Result<()> {
    let graveyard_dir = get_graveyard_dir()?;
    let manifest_path = get_manifest_path()?;
    let mut manifest = Manifest::load(&manifest_path)?;

    for path in paths {
        if !path.exists() {
            eprintln!("Warning: {} does not exist", path.display());
            continue;
        }

        let abs_path = path.canonicalize().unwrap_or(path.clone());
        let is_directory = abs_path.is_dir();

        let size = if is_directory {
            get_dir_size(&abs_path)?
        } else {
            abs_path.metadata()?.len()
        };

        let dest = get_unique_graveyard_path(&graveyard_dir, &abs_path)?;

        fs::create_dir_all(dest.parent().unwrap())?;
        fs::rename(&abs_path, &dest)
            .map_err(|e| SafeRmError::MoveFailed(format!("{}: {}", abs_path.display(), e)))?;

        let entry = GraveyardEntry {
            id: generate_id(),
            original_path: abs_path.clone(),
            graveyard_path: dest.clone(),
            deleted_at: Utc::now(),
            is_directory,
            size_bytes: size,
        };

        manifest.add_entry(entry);

        if verbose {
            println!(
                "Moved {} to graveyard: {}",
                abs_path.display(),
                dest.display()
            );
        }
    }

    manifest.save(&manifest_path)?;
    Ok(())
}

pub fn list() -> Result<Vec<GraveyardEntry>> {
    let manifest_path = get_manifest_path()?;
    let manifest = Manifest::load(&manifest_path)?;
    Ok(manifest.entries)
}

pub fn restore(id: &str, verbose: bool) -> Result<()> {
    let manifest_path = get_manifest_path()?;
    let mut manifest = Manifest::load(&manifest_path)?;

    let entry = manifest
        .remove_entry(id)
        .ok_or_else(|| SafeRmError::EntryNotFound(id.to_string()))?;

    if !entry.graveyard_path.exists() {
        return Err(SafeRmError::FileNotFound(
            entry.graveyard_path.display().to_string(),
        ));
    }

    let original_parent = entry.original_path.parent().unwrap();
    fs::create_dir_all(original_parent)?;

    fs::rename(&entry.graveyard_path, &entry.original_path)
        .map_err(|e| SafeRmError::MoveFailed(format!("{}: {}", entry.graveyard_path.display(), e)))?;

    if entry.is_directory && verbose {
        println!("Restored directory: {}", entry.original_path.display());
    } else if verbose {
        println!("Restored file: {}", entry.original_path.display());
    }

    manifest.save(&manifest_path)?;
    Ok(())
}

pub fn cleanup(dry_run: bool, verbose: bool) -> Result<usize> {
    let manifest_path = get_manifest_path()?;
    let mut manifest = Manifest::load(&manifest_path)?;

    let expired = manifest.find_expired(RETENTION_DAYS);
    let expired_ids: Vec<String> = expired.iter().map(|e| e.id.clone()).collect();
    let count = expired_ids.len();

    for id in expired_ids {
        if let Some(entry) = manifest.entries.iter().find(|e| e.id == id) {
            let entry_clone = entry.clone();
            if dry_run {
                if verbose {
                    println!("Would remove: {}", entry_clone.graveyard_path.display());
                }
            } else {
                if entry_clone.is_directory {
                    fs::remove_dir_all(&entry_clone.graveyard_path)?;
                } else {
                    fs::remove_file(&entry_clone.graveyard_path)?;
                }
                manifest.remove_entry(&entry_clone.id);

                if verbose {
                    println!("Removed: {}", entry_clone.graveyard_path.display());
                }
            }
        }
    }

    if !dry_run {
        manifest.save(&manifest_path)?;
    }

    Ok(count)
}

pub fn purge() -> Result<usize> {
    let manifest_path = get_manifest_path()?;
    let graveyard_dir = get_graveyard_dir()?;
    let mut manifest = Manifest::load(&manifest_path)?;

    let count = manifest.entries.len();

    for entry in manifest.entries.drain(..) {
        if entry.is_directory {
            fs::remove_dir_all(&entry.graveyard_path).ok();
        } else {
            fs::remove_file(&entry.graveyard_path).ok();
        }
    }

    manifest.save(&manifest_path)?;

    fs::remove_dir_all(&graveyard_dir).ok();

    Ok(count)
}
