use is_executable::is_executable;
use resolve_path::PathResolveExt;
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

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
