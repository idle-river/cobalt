use is_executable::is_executable;
use resolve_path::PathResolveExt;
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

pub mod config;
use config::Config;

pub struct Cli {
    pub temp_config: Option<PathBuf>,
}

impl Cli {
    pub fn parse() -> Self {
        let mut path = PathBuf::new();

        for arg in std::env::args() {
            if arg.starts_with("--config=") {
                path = path.join(arg.strip_prefix("--config=").unwrap());
                continue;
            }
        }

        if !path.is_empty() {
            Self {
                temp_config: Some(path),
            }
        } else {
            Self { temp_config: None }
        }
    }
}

pub fn search_path(path: &[PathBuf], target: &str) -> Option<PathBuf> {
    path.iter()
        .map(|dir| dir.join(target))
        .find(|candidate| candidate.is_file() && is_executable(candidate))
}

pub fn change_dir(dir: &mut PathBuf, new_path: &str) {
    let new_path = PathBuf::from(new_path);
    if new_path.exists() {
        *dir = new_path;
    } else {
        if let Ok(path) = new_path.try_resolve() {
            *dir = path.to_path_buf();
            return;
        }
        let new_path = PathBuf::from("./").join(new_path);
        if let Ok(path) = new_path.try_resolve() {
            *dir = path.to_path_buf();
            return;
        }

        println!("Path not found.")
    }
}

pub fn simplify_home_dir(input: &str) -> Cow<'_, str> {
    let Ok(home) = "~".try_resolve() else {
        return Cow::Borrowed(input);
    };

    match Path::new(input).strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => Cow::Borrowed("~"),
        Ok(rest) => Cow::Owned(format!("~/{}", rest.display())),
        Err(_) => Cow::Borrowed(input),
    }
}

pub fn make_prompt(_config: &Config, current_dir: &Path, user: &str, hostname: &str) -> String {
    format!(
        "{}@{}:{}",
        user,
        hostname,
        simplify_home_dir(&current_dir.display().to_string())
    )
}
