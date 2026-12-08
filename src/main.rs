use cobalt::*;
use colored::*;
use resolve_path::PathResolveExt;
use std::{
    io::{self, Write},
    path::PathBuf,
    process::exit,
    time::{Duration, Instant},
};

use cobalt::config::{ConfigError, default_config, load_from_file, write_defaults};
use cobalt::format::PromptContext;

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

    let mut last_exit: i32 = 0;
    let mut last_duration: Option<Duration> = None;
    let cli = Cli::parse();
    let user_config = if let Some(path) = cli.temp_config {
        match load_from_file(&path) {
            Ok(config) => config,
            Err(ConfigError::NotFound) => {
                println!("Unable to find config file. Exiting");
                println!("{}", "Use --init to initalize a new config.".dimmed());
                exit(2);
            }
            Err(e) => {
                warn_loading_default(&path.display().to_string(), &e);
                default_config()
            }
        }
    } else {
        let config_path = DEFAULT_CONFIG_PATH
            .try_resolve()
            .map(|p| p.into_owned())
            .unwrap_or_else(|_| PathBuf::from(DEFAULT_CONFIG_PATH));
        let config_path_str = config_path.display().to_string();
        match load_from_file(&config_path) {
            Ok(config) => config,
            Err(ConfigError::NotFound) => {
                let _ = write_defaults(&config_path);
                load_from_file(&config_path).unwrap_or_else(|_| {
                    println!(
                        "{}",
                        format!(
                            "Unable to load config from {}. Loading default config...",
                            config_path_str
                        )
                        .dimmed()
                    );
                    default_config()
                })
            }
            Err(e) => {
                warn_loading_default(&config_path_str, &e);
                default_config()
            }
        }
    };

    loop {
        input.clear();
        let branch = git_branch(&current_dir);
        let ctx = PromptContext {
            cwd: &current_dir,
            git_branch: branch.as_deref(),
            user: &user,
            host: &hostname,
            exit_code: last_exit,
            duration: last_duration,
        };

        print!("{}", make_prompt(&user_config, &ctx));
        io::stdout().flush().unwrap();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }

        // We will eventually add a lexer
        let tokens: Vec<_> = input.split_whitespace().collect();

        // Blank or whitespace-only line: just show the prompt again.
        let Some((&cmd, args)) = tokens.split_first() else {
            continue;
        };

        let started = Instant::now();
        last_exit = match cmd {
            "exit" => break,
            "cd" => {
                if change_dir(&mut current_dir, args.first().copied().unwrap_or("~")) {
                    0
                } else {
                    1
                }
            }
            _ => run_external(&path, &current_dir, cmd, args),
        };
        last_duration = Some(started.elapsed());
    }
}

/// Runs an external command and returns its exit code, using the shell
/// conventions: 127 when not found, 128 + N when killed by signal N.
fn run_external(path: &[PathBuf], cwd: &std::path::Path, cmd: &str, args: &[&str]) -> i32 {
    let Some(exe) = search_path(path, cmd) else {
        println!("{}", format!("Command not found: {cmd}").red().dimmed());
        return 127;
    };

    match std::process::Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .status()
    {
        Ok(status) => {
            use std::os::unix::process::ExitStatusExt;
            status
                .code()
                .or_else(|| status.signal().map(|s| 128 + s))
                .unwrap_or(1)
        }
        Err(e) => {
            println!("{}", format!("Failed to run {cmd}: {e}").red().dimmed());
            126
        }
    }
}

fn warn_loading_default(path: &str, err: &ConfigError) {
    match err {
        ConfigError::Invalid(e) => {
            println!("{}", format!("Config at {} is not valid:", path).yellow());
            println!("{}", e.to_string().trim_end().dimmed());
        }
        e => println!("{}", format!("Config at {}: {}", path, e).yellow()),
    }
    println!("{}", "Loading default config...".dimmed());
}
