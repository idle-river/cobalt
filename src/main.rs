use std::io::{self, Write};

fn main() {
    let mut input = String::new();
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

        if input == "exit" {
            break;
        }

        // We will eventually add a lexer
        let tokens: Vec<_> = input.split_whitespace().collect();

        let cmd = tokens[0];
        let args = &tokens[1..];

        println!("Command: {cmd}");
        println!("Args: {args:#?}")
    }
}
