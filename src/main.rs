use clap::{Arg, Command};
use crate::lexer::Lexer;

pub mod token;
pub mod lexer;
pub mod ast;
pub mod parser;

fn main() {
    let mut matches = Command::new("interpreter")
        .disable_help_flag(true)
        .arg(Arg::new("path").required(true))
        .get_matches();

    let path: String = matches.remove_one("path").expect("path is required");

    let input: String = match std::fs::read_to_string(&path) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("error: cannot read {path}: {e}");
            std::process::exit(1);
        }
    };

    let mut lexer = Lexer::new(&input);

    let tokens = match lexer.scan() {
        Ok(tokens) => tokens,
        Err(errors) => {
            for e in errors { eprintln!("{e}"); }
            std::process::exit(1);
        }
    };

    for tk in tokens {
        println!("{}", tk);
    }
}
