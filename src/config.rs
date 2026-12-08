use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::format::FormatString;

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    #[serde(rename = "include")]
    includes: Vec<PathBuf>,
    env: EnvConfig,
    aliases: HashMap<String, String>,
    pub prompt: Prompt,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)] // catches typos like `path.prepnd`
pub struct PathConfig {
    prepend: Vec<String>,
    append: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Prompt {
    pub left: FormatString,
    pub right: FormatString,
    pub char: CharConfig,
}

#[derive(Debug, Deserialize, Default)]
pub struct CharConfig {
    pub ok: String,
    pub err: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct EnvConfig {
    #[serde(default)]
    pub path: PathConfig,
    // Every other key in [env] ends up here: EDITOR, etc.
    #[serde(flatten)]
    pub vars: HashMap<String, String>,
}

#[derive(Debug)]
pub enum ConfigError {
    /// The config file does not exist.
    NotFound,
    /// The file exists but could not be read (permissions, etc).
    Io(std::io::Error),
    /// The file was read but is not a valid config.
    Invalid(toml::de::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::NotFound => write!(f, "config file not found"),
            ConfigError::Io(e) => write!(f, "unable to read config file: {e}"),
            ConfigError::Invalid(e) => write!(f, "config file is not valid: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

pub fn load_from_file<P: AsRef<Path>>(src: P) -> Result<Config, ConfigError> {
    let contents = std::fs::read_to_string(src).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => ConfigError::NotFound,
        _ => ConfigError::Io(e),
    })?;
    toml::from_str(&contents).map_err(ConfigError::Invalid)
}

/// The built-in default config, parsed from the bundled example.toml.
pub fn default_config() -> Config {
    toml::from_str(include_str!("../example.toml")).expect("bundled example.toml must be valid")
}

pub fn write_defaults<P: AsRef<Path>>(path: P) -> Result<(), Box<dyn std::error::Error>> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let contents = include_str!("../example.toml");
    std::fs::write(path, contents)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_example_is_valid() {
        toml::from_str::<Config>(include_str!("../example.toml")).unwrap();
    }

    #[test]
    fn invalid_format_string_fails_config_load() {
        let toml = r#"
            include = []
            [env]
            [aliases]
            [prompt]
            left = "{bogus}"
            right = ""
            char = { ok = ">", err = "x" }
        "#;
        assert!(toml::from_str::<Config>(toml).is_err());
    }
}
