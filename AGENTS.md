# Agent Instructions

This document provides guidance for AI agents working on the **safe-rm** codebase.

## Project Overview

**safe-rm** is a Rust CLI tool that provides a safe alternative to `rm`. Instead of permanently deleting files, it moves them to a graveyard directory for 30 days, allowing recovery.

## Quick Reference

| Command | Description |
|---------|-------------|
| `cargo build --release` | Build the project |
| `cargo run -- <command>` | Run without installing |
| `cargo test` | Run tests |
| `cargo clippy` | Run linter |
| `cargo fmt` | Format code |

## Architecture

See [ARCHITECTURE.md](./ARCHITECTURE.md) for detailed architecture documentation.

## Code Style Guidelines

### General
- **Edition**: Rust 2021
- **Formatting**: Use `cargo fmt` (2-space indentation)
- **Linting**: Follow `clippy` recommendations
- **Error handling**: Use `thiserror` for custom error types, `Result<T>` for fallible operations

### Naming Conventions
- **Files**: `snake_case.rs` (e.g., `graveyard.rs`, `manifest.rs`)
- **Types**: `PascalCase` (e.g., `GraveyardEntry`, `SafeRmError`)
- **Functions**: `snake_case` (e.g., `get_graveyard_dir()`, `format_size()`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `RETENTION_DAYS`)

### Error Handling Pattern
```rust
use crate::error::{Result, SafeRmError};

pub fn some_operation(path: &Path) -> Result<()> {
    // Use ? for propagation
    fs::create_dir_all(path)?;
    
    // Custom errors with context
    fs::rename(src, dst)
        .map_err(|e| SafeRmError::MoveFailed(e.to_string()))?;
    
    Ok(())
}
```

### Module Structure
- Each module should have a clear single responsibility
- Public API should be minimal and well-documented
- Internal helpers should be `pub(crate)` or private

## Common Tasks

### Adding a New Command
1. Add variant to `Commands` enum in `main.rs`
2. Implement logic in `graveyard.rs` or new module
3. Add match arm in `run()` function
4. Update help text if needed

### Adding a New Error Type
1. Add variant to `SafeRmError` enum in `error.rs`
2. Use `#[error("message")]` or `#[from]` for `thiserror`
3. Update `Result` type alias if needed

### Modifying the Manifest
1. Update `GraveyardEntry` or `Manifest` struct in `manifest.rs`
2. Ensure serde serialization is compatible (or migrate existing data)
3. Update all affected functions

## Testing Guidelines

When adding tests:
- Place tests in `#[cfg(test)]` module at bottom of file
- Use `tempfile` crate for temporary directories
- Test error cases, not just happy paths
- Mock filesystem operations where practical

Example:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_format_size() {
        assert_eq!(format_size(1024), "1.00 KB");
    }
}
```

## Key Design Decisions

1. **Graveyard Location**: Uses `dirs::data_local_dir()` for cross-platform storage
2. **Unique IDs**: Timestamp-based (`timestamp_nanos`) for collision-free naming
3. **Manifest Format**: JSON for human readability and easy debugging
4. **No Background Process**: Cleanup is user-triggered (no daemon/cron dependency)

## Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` | CLI argument parsing with derive macros |
| `chrono` | Date/time handling with serde support |
| `serde`/`serde_json` | Manifest serialization |
| `dirs` | Cross-platform directory paths |
| `thiserror` | Error type derivation |
| `walkdir` | Recursive directory traversal |

## Performance Considerations

- Release build uses LTO and strip for minimal binary size
- File operations use `fs::rename` (atomic on same filesystem)
- Manifest is loaded/saved per operation (simple, consistent)

## Security Notes

- No setuid/setgid - runs as user
- Files moved to user-controlled directory
- No network access
- Manifest is local JSON (no database dependencies)
