use std::fmt::{Display, Formatter};

#[derive(Clone, Debug, PartialEq)]
pub enum TokenType {
    // Types (one character)
    Int, Bool, Str, Void, Thread, Mutex,

    // Operators (one character)
    Plus, Minus, Star, Slash,   // + - * /
    Equal, Less, Greater,       // = < >
    Neg, At,                    // ! @

    // Other tokens (one character)
    Comma, Dot, Colon, Semicolon, // , . : ;
    Underscore, DotDot,     // _ ..
    LeftParen, RightParen,      // ()
    LeftBracket, RightBracket,  // []
    LeftBrace, RightBrace,      // {}

    // Operators (two characters)
    PlusEqual, MinusEqual, StarEqual, SlashEqual,   // += -= *= /=
    EqualEqual, NegEqual, LessEqual, GreaterEqual,  // == != <= >=
    And, Or, Arrow,             // && || ->

    // Keywords (two characters)
    Var, Val, Fun, Struct, Slf, // vr vl fn st sf
    If, Else, While, For, In,   // if el wh fr in
    Break, Continue, Return,    // br ct rn
    True, False,                // tr fl
    Go, Join, Print,            // go jn pt

    // Literals
    Identifier(String),
    String(String),
    Number(i64),

    Eof,
}

#[derive(Clone)]
pub struct Token {
    ttype: TokenType,
    lexeme: String,
    length: usize,
    offset: usize,
}

impl Token {
    pub fn new(ttype: TokenType, lexeme: String, length: usize, offset: usize) -> Self {
        Token { ttype, lexeme, length, offset }
    }

    pub fn ttype(&self) -> &TokenType { &self.ttype }

    pub fn lexeme(&self) -> &str { &self.lexeme }

    pub fn length(&self) -> usize { self.length }

    pub fn offset(&self) -> usize { self.offset }
}

impl Display for TokenType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} -> '{}' @{}, len:{}", self.ttype, self.lexeme, self.offset, self.length)
    }
}