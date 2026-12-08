use resolve_path::PathResolveExt;
use std::{
    io::{self, Write},
    path::PathBuf,
};

use is_executable::is_executable;

fn main() {
    let mut input = String::new();
    let path: Vec<_> = std::env::var("PATH")
        .unwrap_or("/usr/bin:/bin".to_string())
        .split(":")
        .map(PathBuf::from)
        .collect();
    let mut current_dir = std::env::current_dir().unwrap_or(PathBuf::from("/var"));

    let prompt = ">> ";

    loop {
        input.clear();

        print!("{}", prompt);
        io::stdout().flush().unwrap();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }

        if input.is_empty() {
            continue;
        }

        // We will eventually add a lexer
        let tokens: Vec<_> = input.split_whitespace().collect();

        let cmd = tokens[0];
        let args = &tokens[1..];

        if cmd == "exit" {
            break;
        }

        match cmd {
            "exit" => break,
            "cd" => {
                change_dir(&mut current_dir, args[0]);
                continue;
            }
            _ => {}
        }

        if let Some(path) = search_path(&path, cmd) {
            let mut cmd = std::process::Command::new(path);
            cmd.args(args);
            cmd.current_dir(&current_dir);

            if !cmd.status().unwrap().success() {
                println!("Cmd exited with a non-zero error code");
            }
        } else {
            println!("Command not found: {cmd}");
        }
    }
}

fn search_path(path: &[PathBuf], target: &str) -> Option<PathBuf> {
    path.iter()
        .map(|dir| dir.join(target))
        .find(|candidate| candidate.is_file() && is_executable(candidate))
}

fn change_dir(dir: &mut PathBuf, new_path: &str) {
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
