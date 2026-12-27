use std::iter::Peekable;
use std::vec::IntoIter;
use crate::ast::{Decl, Expr, ExprKind, Fun, Item, Program, Type};
use crate::ast::ItemKind::{Declaration, Function};
use crate::token::{Token, TokenType};

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

pub struct ParserError {
    pub text: String,
    pub offset: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens: tokens.into_iter().peekable(),
        }
    }

    pub fn parse(&mut self) -> Result<Program, ParserError> {
        let mut program: Program = vec![];
        let mut token = self.next_token()?;

        while token.ttype() != &TokenType::Eof {
            let item = match token.ttype() {
                TokenType::Var => Item {
                    kind: Declaration(Box::new(self.declaration(true)?)),
                    offset: token.offset(),
                },
                TokenType::Val => Item {
                    kind: Declaration(Box::new(self.declaration(false)?)),
                    offset: token.offset(),
                },
                TokenType::Fun => Item {
                      kind: Function(Box::new(self.function()?)),
                      offset: token.offset(),
                },
                _ => {
                    return Err(Self::unexpected_token(&token, "vr, vl or fn"))
                }
            };
            program.push(item);
            token = self.next_token()?;
        }

        Ok(program)
    }

    fn unexpected_token(token: &Token, expected: &str) -> ParserError {
        let text = if token.ttype() == &TokenType::Eof {
            format!("Expected {}, found end of file", expected)
        }
        else {
            format!("Expected {}, found {}", expected, token.lexeme())
        };

        ParserError {
            text,
            offset: token.offset(),
        }
    }

    fn unexpected_end() -> ParserError {
        ParserError {
            text: String::from("Unexpected end"),
            offset: 0,
        }
    }

    fn next_token(&mut self) -> Result<Token, ParserError> {
        if let Some(token) = self.tokens.next() {
            Ok(token)
        }
        else {
            Err(Self::unexpected_end())
        }
    }

    fn check_token_type(&mut self, token_type: &TokenType, expected: &str) -> Result<(), ParserError> {
        let token = self.next_token()?;

        if token.ttype() != token_type {
            Err(Self::unexpected_token(&token, expected))
        }
        else {
            Ok(())
        }
    }

    fn declaration(&mut self, mutable: bool) -> Result<Decl, ParserError> {
        // get variable name from identifier
        let name = self.identifier()?;

        // get type after colon
        self.check_token_type(&TokenType::Colon, ":")?;
        let var_type: Type = self.get_type()?;

        // get expression after equal sign
        self.check_token_type(&TokenType::Equal, "=")?;
        let expr = self.expression()?;

        // check semicolon at the end
        self.check_token_type(&TokenType::Semicolon, ";")?;

        Ok(Decl {
            mutable,
            variable: (name, var_type),
            value: expr,
        })
    }

    fn get_type(&mut self) -> Result<Type, ParserError> {
        let token = self.next_token()?;

        match token.ttype() {
            TokenType::Int => Ok(Type::Int),
            TokenType::Bool => Ok(Type::Bool),
            TokenType::Str => Ok(Type::String),
            TokenType::Void => Ok(Type::Void),
            // array type, recursive call
            TokenType::LeftBracket => {
                let inner = self.get_type()?;
                self.check_token_type(&TokenType::RightBracket, "]")?;
                Ok(Type::Array(Box::new(inner)))
            },
            _ => Err(Self::unexpected_token(&token, "type")),
        }
    }

    fn identifier(&mut self) -> Result<String, ParserError> {
        let token = self.next_token()?;
        match token.ttype() {
            TokenType::Identifier(s) => Ok(s.clone()),
            _ => Err(Self::unexpected_token(&token, "identifier")),
        }
    }

    fn function(&mut self) -> Result<Fun, ParserError> {
        todo!()
    }

    fn expression(&mut self) -> Result<Expr, ParserError> {
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParserError> {
        let token = self.next_token()?;

        let kind = match token.ttype() {
            TokenType::Number(n) => ExprKind::Number(*n),
            TokenType::String(s) => ExprKind::String(s.clone()),
            TokenType::Identifier(s) => ExprKind::Identifier(s.clone()),
            TokenType::True => ExprKind::Bool(true),
            TokenType::False => ExprKind::Bool(false),
            _ => return Err(Self::unexpected_token(&token, "expression")),
        };

        Ok(Expr {
            kind,
            offset: token.offset(),
        })
    }
}
