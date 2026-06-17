//! Application entry point: CLI parsing, config, logging, and (Phase 1+) the
//! main event loop.

mod config;
mod logging;

use std::path::PathBuf;

use clap::Parser;
use tracing::info;

/// Terminal-native, AI-powered IDE for Rust.
#[derive(Debug, Parser)]
#[command(name = "icarus", version, about)]
struct Cli {
    /// Optional path to open (Phase 1+).
    path: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let config = config::load(cli.path.as_deref())?;
    logging::init(&config.log)?;
    info!(version = env!("CARGO_PKG_VERSION"), "icarus starting");
    if let Some(path) = cli.path {
        info!(?path, "open path deferred to Phase 1");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use tempfile::TempDir;

    use crate::config;

    #[test]
    fn layered_config_merges_project_over_user() {
        let dir = TempDir::new().expect("tempdir");
        let project_dir = dir.path().join("project");
        std::fs::create_dir_all(project_dir.join(".icarus")).expect("mkdir");
        std::fs::write(dir.path().join("config.toml"), "[log]\nlevel = \"debug\"\n")
            .expect("write user config");
        std::fs::write(project_dir.join(".icarus/config.toml"), "[log]\nlevel = \"warn\"\n")
            .expect("write project config");

        let cfg = config::load_from_paths(
            Some(dir.path().join("config.toml")),
            Some(project_dir.join(".icarus/config.toml")),
            Some(project_dir.as_path()),
        )
        .expect("load config");
        assert_eq!(cfg.log.level, "warn");
    }

    #[test]
    fn invalid_config_returns_helpful_error() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("bad.toml");
        let mut file = std::fs::File::create(&path).expect("create");
        writeln!(file, "log = not_valid").expect("write");
        let err = match config::load_from_paths(Some(path), None, None) {
            Err(err) => err,
            Ok(_) => panic!("expected config parse error"),
        };
        assert!(err.to_string().contains("parse config"));
    }
}
