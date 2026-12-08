use cobalt::*;
use colored::*;
use std::{
    io::{self, Write},
    path::PathBuf,
    process::exit,
};

use cobalt::config::{load_from_file, write_defaults};

const DEFAULT_CONFIG_PATH: &str = "~/.config/cobalt/config.toml";

fn main() {
    let mut input = String::new();
    let path: Vec<_> = std::env::var("PATH")
        .unwrap_or("/usr/bin:/bin".to_string())
        .split(":")
        .map(PathBuf::from)
        .collect();
    let mut current_dir = std::env::current_dir().unwrap_or(PathBuf::from("/var"));
    let user = std::env::var("USER").unwrap_or("unknown".to_string());
    let hostname = std::env::var("HOSTNAME").unwrap_or("unknown".to_string());

    let mut prompt: String;
    let cli = Cli::parse();
    let user_config = if let Some(path) = cli.temp_config {
        load_from_file(path).unwrap_or_else(|_| {
            println!("Unable to find config file. Exiting");
            println!("{}", "Use --init to initalize a new config.".dimmed());
            exit(2);
        })
    } else {
        load_from_file(DEFAULT_CONFIG_PATH).unwrap_or_else(|_| {
            let _ = write_defaults(DEFAULT_CONFIG_PATH);
            load_from_file(DEFAULT_CONFIG_PATH).unwrap_or_else(|_| {
                println!(
                    "{}",
                    format!(
                        "Unable to load config from {}. Loading default config...",
                        DEFAULT_CONFIG_PATH
                    )
                    .dimmed()
                );
                toml::from_str(include_str!("../example.toml")).unwrap()
            })
        })
    };

    loop {
        input.clear();
        prompt = make_prompt(&user_config, &current_dir, &user, &hostname);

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
                println!("{}", "Cmd exited with a non-zero error code".red().dimmed());
            }
        } else {
            println!("{}", format!("Command not found: {cmd}").red().dimmed());
        }
    }
}
