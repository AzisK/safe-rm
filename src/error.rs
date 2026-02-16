use thiserror::Error;

#[derive(Error, Debug)]
pub enum SafeRmError {
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Failed to access graveyard: {0}")]
    GraveyardAccess(String),

    #[error("Failed to read manifest: {0}")]
    ManifestRead(String),

    #[error("Failed to write manifest: {0}")]
    ManifestWrite(String),

    #[error("Failed to move file: {0}")]
    MoveFailed(String),

    #[error("Entry not found in graveyard: {0}")]
    EntryNotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, SafeRmError>;
