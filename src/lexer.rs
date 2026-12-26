use std::iter::Peekable;
use std::str::Chars;
use crate::token::{Token, TokenType};

pub struct Lexer<'a> {
    tokens: Vec<Token>,
    input: &'a str,
    chars: Peekable<Chars<'a>>,
    current: usize,
    start: usize,
    lex: String,
    errors: Vec<String>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            tokens: vec![],
            input,
            chars: input.chars().peekable(),
            current: 0,
            start: 0,
            lex: String::new(),
            errors: vec![],
        }
    }

    pub fn scan(&mut self) -> Result<Vec<Token>, Vec<String>> {
        while let Some(c) = self.next() {
            if c.is_whitespace() {
                continue
            }

            self.start = self.current - c.len_utf8();
            self.lex.clear();
            self.lex.push(c);

            match c {
                // single char symbols
                '@' => self.add_token(TokenType::At),
                ':' => self.add_token(TokenType::Colon),
                ';' => self.add_token(TokenType::Semicolon),
                ',' => self.add_token(TokenType::Comma),
                '_' => self.add_token(TokenType::Underscore),
                '(' => self.add_token(TokenType::LeftParen),
                ')' => self.add_token(TokenType::RightParen),
                '[' => self.add_token(TokenType::LeftBracket),
                ']' => self.add_token(TokenType::RightBracket),
                '{' => self.add_token(TokenType::LeftBrace),
                '}' => self.add_token(TokenType::RightBrace),

                // double char symbols
                '+' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::PlusEqual),
                    _ => self.add_token(TokenType::Plus),
                }
                '-' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::MinusEqual),
                    Some('>') => self.add_double_token(TokenType::Arrow),
                    _ => self.add_token(TokenType::Minus),
                }
                '*' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::StarEqual),
                    _ => self.add_token(TokenType::Star),
                }
                '/' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::SlashEqual),
                    _ => self.add_token(TokenType::Slash),
                }
                '=' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::EqualEqual),
                    _ => self.add_token(TokenType::Equal),
                }
                '!' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::NegEqual),
                    _ => self.add_token(TokenType::Neg),
                }
                '<' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::LessEqual),
                    _ => self.add_token(TokenType::Less),
                }
                '>' => match self.peek() {
                    Some('=') => self.add_double_token(TokenType::GreaterEqual),
                    _ => self.add_token(TokenType::Greater),
                }
                '&' => match self.peek() {
                    Some('&') => self.add_double_token(TokenType::And),
                    _ => self.error(format!("Unexpected char {}", c)),
                }
                '|' => match self.peek() {
                    Some('|') => self.add_double_token(TokenType::Or),
                    _ => self.error(format!("Unexpected char {}", c)),
                }
                '.' => match self.peek() {
                    Some('.') => self.add_double_token(TokenType::DotDot),
                    _ => self.add_token(TokenType::Dot),
                }

                // comments (starting with #)
                '#' => self.comment(),

                // strings (starting with ")
                '"' => self.string(),

                // numbers
                '0'..='9' => self.number(),

                // keywords and identifiers (always start with a-z)
                'a'..='z' => self.identifier(),

                _ => self.error(format!("Unexpected char {}", c)),
            }
        }

        self.start = self.current;
        self.lex.clear();
        self.add_token(TokenType::Eof);

        if self.errors.is_empty() { Ok(self.tokens.clone()) } else { Err(self.errors.clone()) }
    }

    fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.chars.next()?;
        self.current += c.len_utf8();
        Some(c)
    }

    fn add_token(&mut self, ttype: TokenType) {
        self.tokens.push(Token::new(
            ttype,
            self.lex.clone(),
            self.current - self.start,
            self.start));
    }

    fn add_double_token(&mut self, ttype: TokenType) {
        if let Some(next) = self.next() {
            self.lex.push(next);
            self.add_token(ttype);
        }
    }

    fn error(&mut self, text: String) {
        let before = &self.input[..self.start];
        let line_no = before.matches('\n').count() + 1;
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        let column = before[line_start..].chars().count();
        let line = self.input[line_start..].lines().next().unwrap_or("");

        let e_text = format!("error[{}:{}] {}: ", line_no, column + 1, text);
        let caret = " ".repeat(e_text.chars().count() + column) + "^";
        self.errors.push(format!("{e_text}{line}\n{caret}"));
    }

    fn comment(&mut self) {
        while let Some(next) = self.next() {
            match next {
                '\n' => break,
                _ => continue,
            }
        }
    }

    fn identifier(&mut self) {
        while let Some(next) = self.peek() {
            match next {
                'a'..='z' | '0'..='9' | '_' => {
                    if let Some(c) = self.next() {
                        self.lex.push(c)
                    }
                }
                _ => break,
            }
        }

        match self.lex.as_str() {
            // types
            "i" => self.add_token(TokenType::Int),
            "b" => self.add_token(TokenType::Bool),
            "s" => self.add_token(TokenType::Str),
            "v" => self.add_token(TokenType::Void),
            "t" => self.add_token(TokenType::Thread),
            "m" => self.add_token(TokenType::Mutex),

            // declarations
            "vr" => self.add_token(TokenType::Var),
            "vl" => self.add_token(TokenType::Val),
            "fn" => self.add_token(TokenType::Fun),
            "st" => self.add_token(TokenType::Struct),
            "sf" => self.add_token(TokenType::Slf),

            // control flow
            "if" => self.add_token(TokenType::If),
            "el" => self.add_token(TokenType::Else),
            "wh" => self.add_token(TokenType::While),
            "fr" => self.add_token(TokenType::For),
            "in" => self.add_token(TokenType::In),
            "br" => self.add_token(TokenType::Break),
            "ct" => self.add_token(TokenType::Continue),
            "rn" => self.add_token(TokenType::Return),

            // other
            "tr" => self.add_token(TokenType::True),
            "fl" => self.add_token(TokenType::False),
            "go" => self.add_token(TokenType::Go),
            "jn" => self.add_token(TokenType::Join),
            "pt" => self.add_token(TokenType::Print),

            _ => self.add_token(TokenType::Identifier(self.lex.clone())),
        }
    }

    fn number(&mut self) {
        while let Some(next) = self.peek() &&
            next.is_ascii_digit() &&
            let Some(c) = self.next()  {
            self.lex.push(c)
        }

        match self.lex.parse::<i64>() {
            Ok(n) => self.add_token(TokenType::Number(n)),
            Err(_) => self.error(format!("Number parsing error for {}", self.lex)),
        }
    }

    fn string(&mut self) {
        while let Some(next) = self.next() {
            self.lex.push(next);
            match next {
                '"' => break,
                _ => continue,
            }
        }

        match self.lex.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            Some(s) => self.add_token(TokenType::String(s.to_string())),
            None => self.error(String::from("Unterminated string")),
        }
    }
}