use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

/// CLI linter and manager for `AGENTS.md` and skill files.
#[derive(Debug, Parser)]
#[command(
    name = "ag-lint",
    version,
    about = "Lint AGENTS.md and .agents/skills files, and sync global skills"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Analyze a repository for AGENTS.md and SKILL.md issues
    Check {
        /// Path to the project directory to analyze
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Maximum recommended number of lines per file before warning
        #[arg(long, default_value_t = 500)]
        max_lines: usize,

        /// Treat warnings as errors (exit with non-zero status)
        #[arg(long)]
        strict: bool,
    },

    /// Sync global skills into the current project's .agents/skills directory
    Sync {
        /// Optional skill names to sync (defaults to all available global skills)
        skills: Vec<String>,

        /// Custom source directory for global skills (defaults to ~/.gemini/config/skills)
        #[arg(long)]
        source: Option<PathBuf>,

        /// Target project directory
        #[arg(long, default_value = ".")]
        target: PathBuf,

        /// Create symbolic links instead of copying skill directories
        #[arg(long)]
        symlink: bool,

        /// Preview changes without writing to disk
        #[arg(long)]
        dry_run: bool,

        /// Overwrite existing skills in the target project
        #[arg(long)]
        force: bool,
    },
}

fn validate_directory(path: &Path, label: &str) -> Result<()> {
    if !path.exists() {
        bail!("{label} path does not exist: {}", path.display());
    }
    if !path.is_dir() {
        bail!("{label} path is not a directory: {}", path.display());
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Check {
            path,
            max_lines,
            strict,
        } => {
            if max_lines == 0 {
                bail!("--max-lines must be greater than 0");
            }
            validate_directory(&path, "Project")?;

            println!("Checking project at: {}", path.display());
            println!("Options -> max_lines: {max_lines}, strict: {strict}");
            println!("(File discovery and linting will be implemented in Steps 2-4.)");
        }
        Commands::Sync {
            skills,
            source,
            target,
            symlink,
            dry_run,
            force,
        } => {
            validate_directory(&target, "Target")?;
            if let Some(ref source_path) = source {
                validate_directory(source_path, "Source")?;
            }

            println!("Syncing skills into: {}", target.display());
            println!(
                "Options -> source: {:?}, skills: {:?}, symlink: {symlink}, dry_run: {dry_run}, force: {force}",
                source, skills
            );
            println!("(Global skill synchronization will be implemented in Step 5.)");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_check_with_defaults() {
        let cli = Cli::try_parse_from(["ag-lint", "check"]).expect("should parse check");
        match cli.command {
            Commands::Check {
                path,
                max_lines,
                strict,
            } => {
                assert_eq!(path, PathBuf::from("."));
                assert_eq!(max_lines, 500);
                assert!(!strict);
            }
            other => panic!("expected Check command, got {other:?}"),
        }
    }

    #[test]
    fn parses_sync_with_flags() {
        let cli = Cli::try_parse_from([
            "ag-lint",
            "sync",
            "tdd",
            "--dry-run",
            "--force",
            "--symlink",
        ])
        .expect("should parse sync");

        match cli.command {
            Commands::Sync {
                skills,
                symlink,
                dry_run,
                force,
                ..
            } => {
                assert_eq!(skills, vec!["tdd"]);
                assert!(symlink);
                assert!(dry_run);
                assert!(force);
            }
            other => panic!("expected Sync command, got {other:?}"),
        }
    }

    #[test]
    fn validate_directory_rejects_missing_path() {
        let missing = Path::new("definitely_nonexistent_dir_ag_lint_test");
        let err = validate_directory(missing, "Project").unwrap_err();
        assert!(err.to_string().contains("does not exist"));
    }
}
