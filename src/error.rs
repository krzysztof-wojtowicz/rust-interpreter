
#[derive(Debug, Clone)]
pub enum ErrorKind {
    Lexer,
    Parser,
    Runtime
}

#[derive(Clone)]
pub struct Error {
    pub kind: ErrorKind,
    pub text: String,
    pub offset: usize,
}

pub fn log_error(input: &str, err: &Error) {
    let before = &input[..err.offset];
    let line_no = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let column = before[line_start..].chars().count();
    let line = input[line_start..].lines().next().unwrap_or("");

    let e_text = format!("{:?}_error[{}:{}] {}: ", err.kind, line_no, column + 1, err.text);
    let caret = " ".repeat(e_text.chars().count() + column) + "^";
    eprintln!("{e_text}{line}\n{caret}")
}