# safe-rm

A safe alternative to `rm` that moves files to a graveyard for 30 days instead of permanently deleting them.

## Features

- **Safe deletion** - Files are moved to a graveyard directory, not permanently deleted
- **30-day retention** - Files are automatically marked for cleanup after 30 days
- **Easy restore** - Recover accidentally deleted files with a single command
- **CLI-native** - Stay in your terminal workflow
- **Cross-platform** - Works on macOS, Linux, and Windows

## Installation

```bash
cd safe-rm
cargo build --release
```

The binary will be at `./target/release/safe-rm`.

Optionally, add it to your PATH:
```bash
cp ./target/release/safe-rm /usr/local/bin/
```

### Shell Completions

Generate completions for your shell:

```bash
# Bash
safe-rm completions bash > /etc/bash_completion.d/safe-rm

# Zsh
safe-rm completions zsh > /usr/local/share/zsh/site-functions/_safe-rm

# Fish
safe-rm completions fish > ~/.config/fish/completions/safe-rm.fish
```

## Usage

### Delete files/directories
```bash
safe-rm delete file.txt
safe-rm delete dir/
safe-rm delete -v file1.txt file2.txt  # verbose mode
```

### List deleted items
```bash
safe-rm list
safe-rm list --long  # show full paths
```

### Restore from graveyard
```bash
safe-rm restore <ID>  # use 'safe-rm list' to find IDs
```

### Cleanup expired items
```bash
safe-rm cleanup --dry-run  # preview what would be removed
safe-rm cleanup -v         # remove items older than 30 days
```

### Purge everything
```bash
safe-rm purge      # prompts for confirmation
safe-rm purge -f   # force without prompt
```

## Shell Aliases

Add to your `~/.bashrc` or `~/.zshrc`:
```bash
alias rm='safe-rm delete'
alias safe-restore='safe-rm restore'
alias safe-ls='safe-rm list'
```

## Storage Location

- **macOS/Linux**: `~/.local/share/safe-rm/`
- **Windows**: `%LOCALAPPDATA%/safe-rm/`

## How It Works

1. When you delete a file, it's moved to the graveyard directory with a unique ID
2. A manifest (`manifest.json`) tracks original paths, timestamps, and metadata
3. After 30 days, files are marked as expired and can be cleaned up
4. Restore moves files back to their original location

## License

MIT
