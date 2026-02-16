# Architecture

This document describes the architecture of **safe-rm**.

## System Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                         User (CLI)                               │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                         main.rs                                  │
│                    (CLI Parsing & Routing)                       │
└─────────────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
     ┌────────────────┐ ┌─────────────┐ ┌──────────────┐
     │   graveyard.rs │ │ manifest.rs │ │  error.rs    │
     │  (Operations)  │ │  (Storage)  │ │ (Errors)     │
     └────────────────┘ └─────────────┘ └──────────────┘
              │               │
              ▼               ▼
     ┌─────────────────────────────────┐
     │      Filesystem & Manifest      │
     │  ~/.local/share/safe-rm/        │
     │    ├── graveyard/               │
     │    └── manifest.json            │
     └─────────────────────────────────┘
```

## Module Structure

```
src/
├── main.rs        # CLI entry point, command routing
├── error.rs       # Error types and Result alias
├── graveyard.rs   # Core file operations (delete, restore, cleanup)
└── manifest.rs    # Manifest data structures and persistence
```

## Component Responsibilities

### `main.rs` - CLI Layer
- Parses command-line arguments using `clap`
- Routes commands to appropriate functions
- Formats output for display
- Handles user interaction (confirmation prompts)

**Commands:**
- `delete` - Move files to graveyard
- `list` - Display graveyard contents
- `restore` - Recover files from graveyard
- `cleanup` - Remove expired entries
- `purge` - Delete all graveyard contents

### `error.rs` - Error Handling
- Defines `SafeRmError` enum with variants:
  - `FileNotFound` - Path doesn't exist
  - `GraveyardAccess` - Can't access graveyard directory
  - `ManifestRead` - Failed to read manifest
  - `ManifestWrite` - Failed to write manifest
  - `MoveFailed` - File move operation failed
  - `EntryNotFound` - ID not in manifest
  - `Io` - Wrapped `std::io::Error`
- Exports `Result<T>` type alias

### `graveyard.rs` - Core Operations
**Public Functions:**
| Function | Description |
|----------|-------------|
| `get_graveyard_dir()` | Returns path to graveyard directory |
| `get_manifest_path()` | Returns path to manifest.json |
| `delete(paths, verbose)` | Move files to graveyard |
| `list()` | Return all graveyard entries |
| `restore(id, verbose)` | Restore file by ID |
| `cleanup(dry_run, verbose)` | Remove expired entries |
| `purge()` | Delete everything |

**Key Logic:**
- Generates unique IDs using nanosecond timestamps
- Handles name collisions by prepending ID to filename
- Calculates directory sizes recursively with `walkdir`
- Tracks retention period (30 days) via `RETENTION_DAYS` constant

### `manifest.rs` - Data Persistence
**Data Structures:**

```rust
GraveyardEntry {
    id: String,              // Unique identifier
    original_path: PathBuf,  // Where file was deleted from
    graveyard_path: PathBuf, // Where file is stored now
    deleted_at: DateTime<Utc>, // When it was deleted
    is_directory: bool,      // File or directory
    size_bytes: u64,         // Size for display
}

Manifest {
    entries: Vec<GraveyardEntry>,
}
```

**Manifest Methods:**
- `load(path)` - Read manifest from disk (creates empty if missing)
- `save(path)` - Write manifest to disk (pretty-printed JSON)
- `add_entry(entry)` - Add new entry
- `remove_entry(id)` - Remove and return entry
- `find_by_id(id)` - Lookup entry by ID
- `find_expired(days)` - Filter entries older than retention period

## Data Flow

### Delete Operation
```
User: safe-rm delete file.txt
    │
    ▼
main.rs: Commands::Delete
    │
    ▼
graveyard.rs: delete()
    │
    ├──► get_graveyard_dir() → ~/.local/share/safe-rm/graveyard/
    ├──► get_manifest_path() → ~/.local/share/safe-rm/manifest.json
    ├──► Manifest::load()
    │
    ├──► For each path:
    │    ├──► Generate unique ID
    │    ├──► Calculate destination path
    │    ├──► fs::rename(src, dst)
    │    └──► Create GraveyardEntry
    │
    ├──► manifest.add_entry()
    │
    └──► Manifest::save()
```

### Restore Operation
```
User: safe-rm restore <ID>
    │
    ▼
main.rs: Commands::Restore
    │
    ▼
graveyard.rs: restore()
    │
    ├──► Manifest::load()
    ├──► manifest.remove_entry(ID)
    │
    ├──► fs::rename(graveyard_path, original_path)
    │
    └──► Manifest::save()
```

### Cleanup Operation
```
User: safe-rm cleanup
    │
    ▼
main.rs: Commands::Cleanup
    │
    ▼
graveyard.rs: cleanup()
    │
    ├──► Manifest::load()
    ├──► manifest.find_expired(30)
    │
    ├──► For each expired entry:
    │    ├──► fs::remove_file() or fs::remove_dir_all()
    │    └──► manifest.remove_entry()
    │
    └──► Manifest::save()
```

## Storage Layout

```
~/.local/share/safe-rm/          # Platform-specific data directory
├── graveyard/                   # Deleted files storage
│   ├── 1771279807211821000_file.txt
│   ├── 1771279807211822000_config.json
│   └── 1771279807211823000_my_project/
└── manifest.json                # Metadata tracking
```

### Manifest Format (JSON)
```json
{
  "entries": [
    {
      "id": "1771279807211821000",
      "original_path": "/Users/azis/Documents/file.txt",
      "graveyard_path": "/Users/azis/.local/share/safe-rm/graveyard/1771279807211821000_file.txt",
      "deleted_at": "2026-02-16T22:10:07Z",
      "is_directory": false,
      "size_bytes": 1024
    }
  ]
}
```

## Design Decisions

### Why Move Instead of Copy?
- **Atomic**: `fs::rename()` is atomic on same filesystem
- **Space-efficient**: No duplicate storage during retention
- **Fast**: Instant even for large files

### Why Timestamp-Based IDs?
- **No collision**: Nanosecond precision
- **Sortable**: Chronological order preserved
- **No state**: Doesn't require counter persistence

### Why JSON Manifest?
- **Human-readable**: Easy debugging with `cat` or editors
- **Portable**: Works across platforms
- **Simple**: No database dependencies

### Why User-Triggered Cleanup?
- **No daemon**: Reduces complexity, resource usage
- **Predictable**: User controls when cleanup runs
- **Portable**: Works on systems without cron/systemd

## Error Recovery

| Scenario | Handling |
|----------|----------|
| Manifest corrupted | JSON parse fails, user notified |
| Graveyard file missing | Restore fails with `FileNotFound` |
| Rename fails mid-operation | Original file may be lost (edge case) |
| Disk full | Operation fails, manifest not updated |

## Future Extensions

Potential enhancements:
- **Compression**: Gzip large files in graveyard
- **Encryption**: Secure deletion for sensitive files
- **Database backend**: SQLite for large manifests
- **Watch mode**: Auto-cleanup via file watcher
- **Remote storage**: Cloud backup of graveyard
