mod error;
mod graveyard;
mod manifest;

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use std::path::PathBuf;

use error::SafeRmError;
use graveyard::RETENTION_DAYS;

#[derive(Parser)]
#[command(name = "safe-rm")]
#[command(author = "Your Name")]
#[command(version = "0.1.0")]
#[command(about = "A safe alternative to rm that moves files to a graveyard for 30 days", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Move files/directories to the graveyard
    #[command(alias = "rm")]
    Delete {
        /// Files or directories to delete
        #[arg(required = true)]
        paths: Vec<PathBuf>,

        /// Print detailed output
        #[arg(short, long)]
        verbose: bool,
    },

    /// List all items in the graveyard
    #[command(alias = "ls")]
    List {
        /// Show full paths
        #[arg(short, long)]
        long: bool,
    },

    /// Restore a file/directory from the graveyard
    #[command(alias = "restore")]
    Restore {
        /// Entry ID to restore (use 'safe-rm list' to find IDs)
        id: String,
    },

    /// Remove expired entries from the graveyard (older than 30 days)
    Cleanup {
        /// Show what would be removed without actually removing
        #[arg(short, long)]
        dry_run: bool,

        /// Print detailed output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Permanently remove all items from the graveyard
    Purge {
        /// Confirm without prompt
        #[arg(short, long)]
        force: bool,
    },

    /// Generate shell completions
    #[command(hide = true)]
    Completions {
        /// Shell type (bash, zsh, fish, elvish)
        #[arg(value_enum)]
        shell: Shell,
    },
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), SafeRmError> {
    match cli.command {
        Commands::Delete { paths, verbose } => {
            graveyard::delete(paths, verbose)?;
        }

        Commands::List { long } => {
            let entries = graveyard::list()?;

            if entries.is_empty() {
                println!("Graveyard is empty");
                return Ok(());
            }

            if long {
                println!("{:<20} {:<12} {:<10} {:<25} {}", 
                    "ID", "Size", "Type", "Deleted At", "Original Path");
                println!("{}", "-".repeat(90));
                
                for entry in &entries {
                    let size = format_size(entry.size_bytes);
                    let r#type = if entry.is_directory { "dir" } else { "file" };
                    let date = entry.deleted_at.format("%Y-%m-%d %H:%M:%S");
                    println!("{:<20} {:<12} {:<10} {:<25} {}", 
                        entry.id, size, r#type, date, entry.original_path.display());
                }
            } else {
                println!("{:<20} {:<12} {:<10} {:<25} {}", 
                    "ID", "Size", "Type", "Deleted At", "Path");
                println!("{}", "-".repeat(80));
                
                for entry in &entries {
                    let size = format_size(entry.size_bytes);
                    let r#type = if entry.is_directory { "dir" } else { "file" };
                    let date = entry.deleted_at.format("%Y-%m-%d %H:%M:%S");
                    let path = entry.original_path.file_name()
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default();
                    println!("{:<20} {:<12} {:<10} {:<25} {}", 
                        entry.id, size, r#type, date, path);
                }
            }

            println!("\nTotal: {} item(s)", entries.len());
        }

        Commands::Restore { id } => {
            graveyard::restore(&id, true)?;
        }

        Commands::Cleanup { dry_run, verbose } => {
            let count = graveyard::cleanup(dry_run, verbose)?;
            
            if dry_run {
                println!("Would remove {} expired item(s) (older than {} days)", count, RETENTION_DAYS);
            } else {
                println!("Removed {} expired item(s)", count);
            }
        }

        Commands::Purge { force } => {
            if !force {
                print!("This will permanently delete all items in the graveyard. Continue? [y/N] ");
                use std::io::{self, Write};
                io::stdout().flush().unwrap();

                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();

                if !input.trim().eq_ignore_ascii_case("y") {
                    println!("Aborted");
                    return Ok(());
                }
            }

            let count = graveyard::purge()?;
            println!("Purged {} item(s) from graveyard", count);
        }

        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            let name = cmd.get_name().to_string();
            clap_complete::generate(shell, &mut cmd, name, &mut std::io::stdout());
        }
    }

    Ok(())
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
