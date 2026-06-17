//! tracing subscriber wired to a log file. Never writes to stdout/stderr (TUI owns
//! the terminal).

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Context;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::prelude::*;

use crate::config::{LogConfig, default_log_path};

/// Initializes file-based tracing from `config`.
pub fn init(config: &LogConfig) -> anyhow::Result<()> {
    let log_path =
        config.file.clone().or_else(default_log_path).context("could not resolve log file path")?;

    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create log directory {}", parent.display()))?;
    }

    let file = open_log_file(&log_path)?;
    let shared = Arc::new(Mutex::new(file));
    let writer = {
        let shared = Arc::clone(&shared);
        move || SharedLogWriter(Arc::clone(&shared))
    };

    let filter = EnvFilter::try_new(&config.level)
        .with_context(|| format!("invalid log level `{}`", config.level))?;

    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer().with_writer(writer).with_ansi(false).with_target(true),
        )
        .try_init()
        .ok();

    Ok(())
}

fn open_log_file(path: &PathBuf) -> anyhow::Result<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("open log file {}", path.display()))
}

struct SharedLogWriter(Arc<Mutex<File>>);

impl Write for SharedLogWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.0.lock() {
            Ok(mut file) => file.write(buf),
            Err(_) => Err(io::Error::other("log file mutex poisoned")),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.0.lock() {
            Ok(mut file) => file.flush(),
            Err(_) => Err(io::Error::other("log file mutex poisoned")),
        }
    }
}
