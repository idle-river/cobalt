use is_executable::is_executable;
use resolve_path::PathResolveExt;
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

pub mod config;
pub mod format;
use config::Config;
use format::PromptContext;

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

/// Returns false if the path could not be found.
pub fn change_dir(dir: &mut PathBuf, new_path: &str) -> bool {
    let new_path = PathBuf::from(new_path);
    if new_path.exists() {
        *dir = new_path;
        true
    } else {
        if let Ok(path) = new_path.try_resolve() {
            *dir = path.to_path_buf();
            return true;
        }
        let new_path = PathBuf::from("./").join(new_path);
        if let Ok(path) = new_path.try_resolve() {
            *dir = path.to_path_buf();
            return true;
        }

        println!("Path not found.");
        false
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

/// The current git branch for `dir`, found by walking up to the nearest `.git`.
/// Detached HEADs show the short commit hash. Reads files directly instead of
/// spawning `git`, since this runs on every prompt.
pub fn git_branch(dir: &Path) -> Option<String> {
    let dot_git = dir
        .ancestors()
        .map(|d| d.join(".git"))
        .find(|p| p.exists())?;

    // In worktrees and submodules `.git` is a file: `gitdir: <path>`.
    let git_dir = if dot_git.is_file() {
        let contents = std::fs::read_to_string(&dot_git).ok()?;
        let target = contents.strip_prefix("gitdir:")?.trim();
        dot_git.parent()?.join(target)
    } else {
        dot_git
    };

    let head = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    let head = head.trim();
    match head.strip_prefix("ref: ") {
        Some(r) => Some(r.strip_prefix("refs/heads/").unwrap_or(r).to_string()),
        None => Some(head.chars().take(7).collect()),
    }
}

/// Builds the prompt: `left`, then the ok/err char, with `right` drawn
/// against the right edge of the terminal.
pub fn make_prompt(config: &Config, ctx: &PromptContext) -> String {
    let prompt = &config.prompt;
    let char = if ctx.exit_code == 0 {
        &prompt.char.ok
    } else {
        &prompt.char.err
    };
    let left = format!("{}{} ", prompt.left.render(ctx), char);

    let right = prompt.right.render(ctx);
    let right = right.trim();
    if right.is_empty() {
        return left;
    }

    // Jump to the far right (the terminal clamps the 999), step back by the
    // right prompt's width, draw it, then return to column 0 for the left part.
    format!(
        "\x1b[999C\x1b[{}D{}\r{}",
        right.chars().count(),
        right,
        left
    )
}
