use std::{
    io::{self, Write},
    path::PathBuf,
};

fn main() {
    let mut input = String::new();
    let path: Vec<_> = std::env::var("PATH")
        .unwrap_or("/usr/bin:/bin".to_string())
        .split(":")
        .map(PathBuf::from)
        .collect();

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

        if let Some(path) = search_path(&path, cmd) {
            let mut cmd = std::process::Command::new(path);
            cmd.args(args);

            if !cmd.status().unwrap().success() {
                println!("Cmd exited with a non-zero error code");
            }
        } else {
            println!("Command not found: {cmd}");
        }
    }
}

fn search_path(_path: &[PathBuf], _target: &str) -> Option<PathBuf> {
    // Hardcoded cargo so it will work
    Some(PathBuf::from("/run/current-system/sw/bin/cargo"))
}
