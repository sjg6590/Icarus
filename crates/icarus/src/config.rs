//! Layered configuration: defaults ← user ← project ← environment.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

const DEFAULT_USER_CONFIG: &str = "config.toml";
const DEFAULT_PROJECT_CONFIG: &str = ".icarus/config.toml";
const ENV_LOG_LEVEL: &str = "ICARUS_LOG_LEVEL";
const ENV_LOG_FILE: &str = "ICARUS_LOG_FILE";

/// Root configuration loaded at startup.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Logging settings.
    pub log: LogConfig,
}

/// File-based tracing configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogConfig {
    /// tracing filter directive (e.g. `info`, `debug`, `icarus=trace`).
    pub level: String,
    /// Log file path. Defaults to `~/.local/share/icarus/icarus.log`.
    pub file: Option<PathBuf>,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self { level: "info".to_owned(), file: None }
    }
}

/// Loads configuration using the standard layer order for an optional project path.
pub fn load(project_path: Option<&Path>) -> anyhow::Result<Config> {
    let user_config = user_config_path();
    let project_config =
        project_path.map(Path::to_path_buf).map(|p| p.join(DEFAULT_PROJECT_CONFIG));
    load_from_paths(user_config, project_config, project_path)
}

/// Loads configuration from explicit paths (testable).
pub fn load_from_paths(
    user_config: Option<PathBuf>,
    project_config: Option<PathBuf>,
    project_path: Option<&Path>,
) -> anyhow::Result<Config> {
    let mut config = Config::default();

    if let Some(path) = user_config.filter(|p| p.is_file()) {
        merge_file(&mut config, &path)?;
    }

    if let Some(path) = project_config.filter(|p| p.is_file()) {
        merge_file(&mut config, &path)?;
    }

    apply_env_overrides(&mut config, project_path)?;
    validate(&config)?;
    Ok(config)
}

fn merge_file(base: &mut Config, path: &Path) -> anyhow::Result<()> {
    let contents =
        fs::read_to_string(path).with_context(|| format!("read config file {}", path.display()))?;
    let overlay: Config = toml::from_str(&contents)
        .with_context(|| format!("parse config file {}", path.display()))?;
    merge_configs(base, overlay);
    Ok(())
}

fn merge_configs(base: &mut Config, overlay: Config) {
    base.log.level = overlay.log.level;
    if overlay.log.file.is_some() {
        base.log.file = overlay.log.file;
    }
}

fn apply_env_overrides(config: &mut Config, project_path: Option<&Path>) -> anyhow::Result<()> {
    if let Ok(level) = env::var(ENV_LOG_LEVEL) {
        if level.trim().is_empty() {
            bail!("{ENV_LOG_LEVEL} must not be empty");
        }
        config.log.level = level;
    }

    if let Ok(file) = env::var(ENV_LOG_FILE) {
        if file.trim().is_empty() {
            bail!("{ENV_LOG_FILE} must not be empty");
        }
        config.log.file = Some(PathBuf::from(file));
    }

    let _ = project_path;
    Ok(())
}

fn validate(config: &Config) -> anyhow::Result<()> {
    if config.log.level.trim().is_empty() {
        bail!("log.level must not be empty");
    }
    Ok(())
}

/// Returns the default user config path (`~/.config/icarus/config.toml`).
#[must_use]
pub fn user_config_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "icarus").map(|dirs| dirs.config_dir().join(DEFAULT_USER_CONFIG))
}

/// Returns the default log file path (`~/.local/share/icarus/icarus.log`).
#[must_use]
pub fn default_log_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "icarus").map(|dirs| dirs.data_dir().join("icarus.log"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let config = Config::default();
        validate(&config).expect("default config valid");
    }
}
