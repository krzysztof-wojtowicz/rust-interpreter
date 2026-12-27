use clap::{Arg, Command};
use crate::ast::Program;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::token::Token;

pub mod token;
pub mod lexer;
pub mod ast;
pub mod parser;

fn main() {
    let mut matches = Command::new("interpreter")
        .disable_help_flag(true)
        .arg(Arg::new("path").required(true))
        .get_matches();

    let path = matches.remove_one("path").expect("path is required");

    let input = get_file_content(path);

    let tokens = run_lexer(input);

    let program = run_parser(tokens);

    println!("{:?}", program);
}

fn get_file_content(path: String) -> String {
    match std::fs::read_to_string(&path) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("error: cannot read {path}: {e}");
            std::process::exit(1);
        }
    }
}

fn run_lexer(input: String) -> Vec<Token> {
    let mut lexer = Lexer::new(&input);
    match lexer.scan() {
        Ok(tokens) => tokens,
        Err(errors) => {
            for e in errors { eprintln!("{e}"); }
            std::process::exit(1);
        }
    }
}

fn run_parser(tokens: Vec<Token>) -> Program {
    let mut parser = Parser::new(tokens);
    match parser.parse() {
        Ok(program) => program,
        Err(err) => {
            eprintln!("{}", err.text);
            std::process::exit(1);
        }
    }
}
