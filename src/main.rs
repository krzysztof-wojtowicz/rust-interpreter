use clap::{Arg, Command};
use crate::ast::Program;
use crate::error::{log_error};
use crate::interpreter::Interpreter;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::token::Token;

pub mod token;
pub mod lexer;
pub mod ast;
pub mod parser;
pub mod error;
pub mod interpreter;

fn main() {
    let mut matches = Command::new("interpreter")
        .disable_help_flag(true)
        .arg(Arg::new("path").required(true))
        .get_matches();

    let path: String = matches.remove_one("path").expect("path is required");

    let input = get_file_content(&path);

    let tokens = run_lexer(&input);

    let program = run_parser(tokens, &input);

    run_interpreter(program, &input);
}

fn get_file_content(path: &str) -> String {
    match std::fs::read_to_string(path) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("error: cannot read {path}: {e}");
            std::process::exit(1);
        }
    }
}

fn run_lexer(input: &str) -> Vec<Token> {
    let lexer = Lexer::new(input);
    match lexer.scan() {
        Ok(tokens) => tokens,
        Err(errors) => {
            for e in errors { log_error(input, &e) }
            std::process::exit(1);
        }
    }
}

fn run_parser(tokens: Vec<Token>, input: &str) -> Program {
    let mut parser = Parser::new(tokens);
    match parser.parse() {
        Ok(program) => program,
        Err(err) => {
            log_error(input, &err);
            std::process::exit(1);
        }
    }
}

fn run_interpreter(program: Program, input: &str) {
    match Interpreter::new(program).and_then(|mut i| i.start()) {
        Ok(_) => (),
        Err(err) => {
            log_error(input, &err);
            std::process::exit(1);
        }
    }
}
