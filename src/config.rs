use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    includes: Vec<PathBuf>,
    env: EnvConfig,
    aliases: HashMap<String, String>,
    prompt: Prompt,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)] // catches typos like `path.prepnd`
pub struct PathConfig {
    prepend: Vec<String>,
    append: Vec<String>,
}

// Helper Type
pub type FormatString = String;

#[derive(Debug, Deserialize, Default)]
pub struct Prompt {
    left: FormatString,
    char: CharConfig,
}

#[derive(Debug, Deserialize, Default)]
pub struct CharConfig {
    ok: String,
    err: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct EnvConfig {
    #[serde(default)]
    pub path: PathConfig,
    // Every other key in [env] ends up here: EDITOR, etc.
    #[serde(flatten)]
    pub vars: HashMap<String, String>,
}

pub fn load_from_file<P: AsRef<Path>>(src: P) -> Result<Config, Box<dyn std::error::Error>> {
    let contents = std::fs::read_to_string(src)?;
    toml::from_str(&contents).map_err(Into::into)
}

pub fn write_defaults<P: AsRef<Path>>(path: P) -> Result<(), Box<dyn std::error::Error>> {
    let contents = include_str!("../example.toml");
    std::fs::write(path, contents)?;
    Ok(())
}
