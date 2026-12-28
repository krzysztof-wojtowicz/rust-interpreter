use crate::ast::{Call, Decl, Dot, Expr, ExprKind, Fun, Index, Item, ItemKind, Program, Type};
use crate::error::{Error, ErrorKind};
use crate::token::{Token, TokenType};
use std::iter::Peekable;
use std::vec::IntoIter;

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens: tokens.into_iter().peekable(),
        }
    }

    pub fn parse(&mut self) -> Result<Program, Error> {
        let mut program: Program = vec![];
        let mut token = self.next_token()?;

        while token.ttype() != &TokenType::Eof {
            let item = match token.ttype() {
                TokenType::Var => Item {
                    kind: ItemKind::Declaration(Box::new(self.declaration(true)?)),
                    offset: token.offset(),
                },
                TokenType::Val => Item {
                    kind: ItemKind::Declaration(Box::new(self.declaration(false)?)),
                    offset: token.offset(),
                },
                TokenType::Fun => Item {
                    kind: ItemKind::Function(Box::new(self.function()?)),
                    offset: token.offset(),
                },
                _ => return Err(Self::unexpected_token(&token, "vr, vl or fn")),
            };
            program.push(item);
            token = self.next_token()?;
        }

        Ok(program)
    }

    fn unexpected_token(token: &Token, expected: &str) -> Error {
        let text = if token.ttype() == &TokenType::Eof {
            format!("Expected {}, found end of file", expected)
        } else {
            format!("Expected {}, found {}", expected, token.lexeme())
        };

        Error {
            kind: ErrorKind::Parser,
            text,
            offset: token.offset(),
        }
    }

    fn unexpected_end() -> Error {
        Error {
            kind: ErrorKind::Parser,
            text: String::from("Unexpected end"),
            offset: 0,
        }
    }

    fn next_token(&mut self) -> Result<Token, Error> {
        if let Some(token) = self.tokens.next() {
            Ok(token)
        } else {
            Err(Self::unexpected_end())
        }
    }

    fn peek_token(&mut self) -> Result<&Token, Error> {
        if let Some(token) = self.tokens.peek() {
            Ok(token)
        } else {
            Err(Self::unexpected_end())
        }
    }

    fn check_next_token_type(
        &mut self,
        token_type: &TokenType,
        expected: &str,
    ) -> Result<(), Error> {
        let token = self.next_token()?;

        if token.ttype() != token_type {
            Err(Self::unexpected_token(&token, expected))
        } else {
            Ok(())
        }
    }

    fn check_peek_token_type(&mut self, token_type: &TokenType) -> bool {
        if let Some(token) = self.tokens.peek() {
            if token.ttype() != token_type {
                return false;
            }

            true
        } else {
            false
        }
    }

    fn declaration(&mut self, mutable: bool) -> Result<Decl, Error> {
        // get variable name from identifier
        let (name, var_offset) = self.identifier()?;

        // get type after colon
        self.check_next_token_type(&TokenType::Colon, ":")?;
        let var_type: Type = self.get_type()?;

        // get expression after equal sign
        self.check_next_token_type(&TokenType::Equal, "=")?;
        let expr = self.expression()?;

        // check semicolon at the end
        self.check_next_token_type(&TokenType::Semicolon, ";")?;

        Ok(Decl {
            mutable,
            variable: (name, var_type, var_offset),
            value: expr,
        })
    }

    fn get_type(&mut self) -> Result<Type, Error> {
        let token = self.next_token()?;

        match token.ttype() {
            TokenType::Int => Ok(Type::Int),
            TokenType::Bool => Ok(Type::Bool),
            TokenType::Str => Ok(Type::String),
            TokenType::Void => Ok(Type::Void),
            // array type, recursive call
            TokenType::LeftBracket => {
                let inner = self.get_type()?;
                self.check_next_token_type(&TokenType::RightBracket, "]")?;
                Ok(Type::Array(Box::new(inner)))
            }
            _ => Err(Self::unexpected_token(&token, "type")),
        }
    }

    fn identifier(&mut self) -> Result<(String, usize), Error> {
        let token = self.next_token()?;
        match token.ttype() {
            TokenType::Identifier(s) => Ok((s.clone(), token.offset())),
            _ => Err(Self::unexpected_token(&token, "identifier")),
        }
    }

    fn function(&mut self) -> Result<Fun, Error> {
        todo!()
    }

    fn expression(&mut self) -> Result<Expr, Error> {
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, Error> {
        let primary = self.primary()?;
        let offset = primary.offset;
        let token = self.peek_token()?;

        match token.ttype() {
            TokenType::LeftBracket => {
                self.next_token()?;
                let inner = self.expression()?;
                self.check_next_token_type(&TokenType::RightBracket, "]")?;

                Ok(Expr {
                    kind: ExprKind::Index(Box::new(Index {
                        object: primary,
                        index: inner,
                    })),
                    offset,
                })
            }
            TokenType::Dot => {
                self.next_token()?;
                let (id, _) = self.identifier()?;

                Ok(Expr {
                    kind: ExprKind::Dot(Box::new(Dot {
                        object: primary,
                        name: id,
                    })),
                    offset,
                })
            }
            TokenType::LeftParen => {
                self.next_token()?;
                let args = if self.check_peek_token_type(&TokenType::RightParen) {
                    self.next_token()?;
                    vec![]
                } else {
                    let inner = self.arguments()?;
                    self.check_next_token_type(&TokenType::RightParen, ")")?;
                    inner
                };
                Ok(Expr {
                    kind: ExprKind::Call(Box::new(Call {
                        callee: primary,
                        arguments: args,
                    })),
                    offset,
                })
            }
            _ => Ok(primary),
        }
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let token = self.next_token()?;

        let kind = match token.ttype() {
            TokenType::Number(n) => ExprKind::Number(*n),
            TokenType::String(s) => ExprKind::String(s.clone()),
            TokenType::Identifier(s) => ExprKind::Identifier(s.clone()),
            TokenType::True => ExprKind::Bool(true),
            TokenType::False => ExprKind::Bool(false),
            // expression inside (...)
            TokenType::LeftParen => {
                let inner = self.expression()?;
                self.check_next_token_type(&TokenType::RightParen, ")")?;
                return Ok(inner);
            }
            // arguments inside [...]
            TokenType::LeftBracket => {
                if self.check_peek_token_type(&TokenType::RightBracket) {
                    self.next_token()?;
                    ExprKind::Array(vec![])
                } else {
                    let inner = self.arguments()?;
                    self.check_next_token_type(&TokenType::RightBracket, "]")?;
                    ExprKind::Array(inner)
                }
            }
            _ => return Err(Self::unexpected_token(&token, "expression")),
        };

        Ok(Expr {
            kind,
            offset: token.offset(),
        })
    }

    fn arguments(&mut self) -> Result<Vec<Expr>, Error> {
        let mut exprs: Vec<Expr> = vec![];

        loop {
            exprs.push(self.expression()?);
            if self.check_peek_token_type(&TokenType::Comma) {
                self.next_token()?;
            } else {
                break;
            }
        }

        Ok(exprs)
    }
}
