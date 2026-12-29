use crate::ast::{
    AssignOp, Assignment, Binary, BinaryOp, Block, Call, Condition, Decl, Dot, Expr, ExprKind, For,
    Fun, Index, Item, ItemKind, Program, Stmt, StmtKind, Type, Unary, UnaryOp, Variable, While,
};
use crate::error::{Error, ErrorKind};
use crate::token::{Token, TokenType};
use std::iter::Peekable;
use std::vec::IntoIter;

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Parser {
    // ---------- Constructor ----------
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens: tokens.into_iter().peekable(),
        }
    }

    // ---------- Main parsing method ----------
    // Returns Program as defined in GRAMMAR.md and ast.rs
    pub fn parse(&mut self) -> Result<Program, Error> {
        self.program()
    }

    // ---------- Helpers ----------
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
        self.tokens.peek().is_some_and(|t| t.ttype() == token_type)
    }

    // ---------- GRAMMAR ----------
    // Constructed based on GRAMMAR.md, functions correspond to non-terminals

    // ---------- Program ----------
    fn program(&mut self) -> Result<Program, Error> {
        let mut program: Program = vec![];
        let mut token = self.peek_token()?;

        while token.ttype() != &TokenType::Eof {
            let offset = token.offset();
            let item = match token.ttype() {
                // declarations (global variables)
                TokenType::Var => Item {
                    kind: ItemKind::Declaration(Box::new(self.declaration(true)?)),
                    offset,
                },
                TokenType::Val => Item {
                    kind: ItemKind::Declaration(Box::new(self.declaration(false)?)),
                    offset,
                },
                // function
                TokenType::Fun => Item {
                    kind: ItemKind::Function(Box::new(self.function()?)),
                    offset,
                },
                _ => return Err(Self::unexpected_token(&token, "vr, vl or fn")),
            };
            program.push(item);
            token = self.peek_token()?;
        }

        Ok(program)
    }

    fn function(&mut self) -> Result<Fun, Error> {
        self.check_next_token_type(&TokenType::Fun, "fn")?;

        // get name
        let (name, _) = self.identifier()?;

        // ger params if any
        self.check_next_token_type(&TokenType::LeftParen, "(")?;
        let parameters = if self.check_peek_token_type(&TokenType::RightParen) {
            self.next_token()?;
            vec![]
        } else {
            let temp = self.parameters()?;
            self.check_next_token_type(&TokenType::RightParen, ")")?;
            temp
        };

        // check return type
        self.check_next_token_type(&TokenType::Arrow, "->")?;
        let return_type = self.get_type()?;

        // get fun block
        let block = self.block()?;

        Ok(Fun {
            name,
            parameters,
            return_type,
            block,
        })
    }

    fn parameters(&mut self) -> Result<Vec<Variable>, Error> {
        let mut vars: Vec<Variable> = vec![];

        loop {
            vars.push(self.variable()?);
            if self.check_peek_token_type(&TokenType::Comma) {
                self.next_token()?;
            } else {
                break;
            }
        }

        Ok(vars)
    }

    // ---------- Statements ----------
    fn block(&mut self) -> Result<Block, Error> {
        self.check_next_token_type(&TokenType::LeftBrace, "{")?;

        let mut stmts: Block = vec![];

        while !self.check_peek_token_type(&TokenType::RightBrace) {
            stmts.push(self.statement()?);
        }

        self.check_next_token_type(&TokenType::RightBrace, "}")?;

        Ok(stmts)
    }

    fn statement(&mut self) -> Result<Stmt, Error> {
        let token = self.peek_token()?;
        let offset = token.offset();

        let kind = match token.ttype() {
            TokenType::Var => StmtKind::Declaration(Box::new(self.declaration(true)?)),
            TokenType::Val => StmtKind::Declaration(Box::new(self.declaration(false)?)),
            TokenType::LeftBrace => StmtKind::Block(self.block()?),
            TokenType::Identifier(_) => self.assignment()?,
            TokenType::Break => self.get_break()?,
            TokenType::Continue => self.get_continue()?,
            TokenType::Return => self.get_return()?,
            TokenType::Print => self.get_print()?,
            TokenType::If => self.get_if()?,
            TokenType::While => self.get_while()?,
            TokenType::For => self.get_for()?,
            _ => {
                let expr = self.expression()?;
                self.check_next_token_type(&TokenType::Semicolon, ";")?;
                StmtKind::Expression(expr)
            }
        };

        Ok(Stmt { kind, offset })
    }

    fn declaration(&mut self, mutable: bool) -> Result<Decl, Error> {
        if mutable {
            self.check_next_token_type(&TokenType::Var, "vr")?;
        } else {
            self.check_next_token_type(&TokenType::Val, "vl")?;
        }

        let var = self.variable()?;

        // get expression after equal sign
        self.check_next_token_type(&TokenType::Equal, "=")?;
        let expr = self.expression()?;

        // check semicolon at the end
        self.check_next_token_type(&TokenType::Semicolon, ";")?;

        Ok(Decl {
            mutable,
            variable: var,
            value: expr,
        })
    }

    fn assignment(&mut self) -> Result<StmtKind, Error> {
        let target = self.target()?;

        let token = self.next_token()?;
        let op = match token.ttype() {
            TokenType::Equal => AssignOp::Equal,
            TokenType::PlusEqual => AssignOp::EqualAdd,
            TokenType::MinusEqual => AssignOp::EqualSubtract,
            TokenType::StarEqual => AssignOp::EqualMultiply,
            TokenType::SlashEqual => AssignOp::EqualMultiply,
            _ => return Err(Self::unexpected_token(&token, "assign operator")),
        };

        let value = self.expression()?;
        self.check_next_token_type(&TokenType::Semicolon, ";")?;

        Ok(StmtKind::Assignment(Box::new(Assignment {
            target,
            op,
            value,
        })))
    }

    fn target(&mut self) -> Result<Expr, Error> {
        let (name, offset) = self.identifier()?;
        let mut object = Expr {
            kind: ExprKind::Identifier(name),
            offset,
        };

        while self.check_peek_token_type(&TokenType::LeftBracket) {
            self.next_token()?;
            let index = self.expression()?;
            self.check_next_token_type(&TokenType::RightBracket, "]")?;

            object = Expr {
                kind: ExprKind::Index(Box::new(Index { object, index })),
                offset,
            }
        }

        Ok(object)
    }

    fn get_break(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::Break, "br")?;
        self.check_next_token_type(&TokenType::Semicolon, ";")?;
        Ok(StmtKind::Break)
    }

    fn get_continue(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::Continue, "ct")?;
        self.check_next_token_type(&TokenType::Semicolon, ";")?;
        Ok(StmtKind::Continue)
    }

    fn get_return(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::Return, "rn")?;

        if self.check_peek_token_type(&TokenType::Semicolon) {
            self.next_token()?;
            Ok(StmtKind::Return(None))
        } else {
            let expr = self.expression()?;
            self.check_next_token_type(&TokenType::Semicolon, ";")?;
            Ok(StmtKind::Return(Some(expr)))
        }
    }

    fn get_print(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::Print, "pt")?;
        let expr = self.expression()?;
        self.check_next_token_type(&TokenType::Semicolon, ";")?;

        Ok(StmtKind::Print(expr))
    }

    fn get_if(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::If, "if")?;
        let mut if_blocks: Vec<(Expr, Block)> = vec![];
        if_blocks.push((self.expression()?, self.block()?));
        let mut else_block: Option<Block> = None;

        while self.check_peek_token_type(&TokenType::Else) {
            self.next_token()?;
            if self.check_peek_token_type(&TokenType::If) {
                if_blocks.push((self.expression()?, self.block()?));
            } else {
                else_block = Some(self.block()?)
            }
        }

        Ok(StmtKind::Condition(Box::new(Condition {
            if_blocks,
            else_block,
        })))
    }

    fn get_while(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::While, "wh")?;
        let condition = self.expression()?;
        let block = self.block()?;

        Ok(StmtKind::While(Box::new(While { condition, block })))
    }

    fn get_for(&mut self) -> Result<StmtKind, Error> {
        self.check_next_token_type(&TokenType::For, "fr")?;

        let variable: Option<Variable> = if self.check_peek_token_type(&TokenType::Underscore) {
            self.next_token()?;
            None
        } else {
            Some(self.variable()?)
        };

        self.check_next_token_type(&TokenType::In, "in")?;
        let lower_bound = self.expression()?;
        self.check_next_token_type(&TokenType::DotDot, "..")?;
        let upper_bound = self.expression()?;
        let block = self.block()?;

        Ok(StmtKind::For(Box::new(For {
            variable,
            lower_bound,
            upper_bound,
            block,
        })))
    }

    // ---------- Expressions ----------
    fn expression(&mut self) -> Result<Expr, Error> {
        self.or()
    }

    fn or(&mut self) -> Result<Expr, Error> {
        let mut expr = self.and()?;

        loop {
            let offset: usize;
            let op = match self.peek_token()?.ttype() {
                TokenType::Or => {
                    offset = self.next_token()?.offset();
                    BinaryOp::Or
                }
                _ => return Ok(expr),
            };

            expr = Expr {
                kind: ExprKind::Binary(Box::new(Binary {
                    op,
                    left: expr,
                    right: self.and()?,
                })),
                offset,
            }
        }
    }

    fn and(&mut self) -> Result<Expr, Error> {
        let mut expr = self.equality()?;

        loop {
            let offset: usize;
            let op = match self.peek_token()?.ttype() {
                TokenType::And => {
                    offset = self.next_token()?.offset();
                    BinaryOp::And
                }
                _ => return Ok(expr),
            };

            expr = Expr {
                kind: ExprKind::Binary(Box::new(Binary {
                    op,
                    left: expr,
                    right: self.equality()?,
                })),
                offset,
            }
        }
    }

    fn equality(&mut self) -> Result<Expr, Error> {
        let comparison = self.comparison()?;
        let offset: usize;

        let op = match self.peek_token()?.ttype() {
            TokenType::EqualEqual => {
                offset = self.next_token()?.offset();
                BinaryOp::Equals
            }
            TokenType::NegEqual => {
                offset = self.next_token()?.offset();
                BinaryOp::NotEquals
            }
            _ => return Ok(comparison),
        };

        Ok(Expr {
            kind: ExprKind::Binary(Box::new(Binary {
                op,
                left: comparison,
                right: self.comparison()?,
            })),
            offset,
        })
    }

    fn comparison(&mut self) -> Result<Expr, Error> {
        let term = self.term()?;
        let offset: usize;

        let op = match self.peek_token()?.ttype() {
            TokenType::Greater => {
                offset = self.next_token()?.offset();
                BinaryOp::Greater
            }
            TokenType::GreaterEqual => {
                offset = self.next_token()?.offset();
                BinaryOp::GreaterEqual
            }
            TokenType::Less => {
                offset = self.next_token()?.offset();
                BinaryOp::Less
            }
            TokenType::LessEqual => {
                offset = self.next_token()?.offset();
                BinaryOp::LessEqual
            }
            _ => return Ok(term),
        };

        Ok(Expr {
            kind: ExprKind::Binary(Box::new(Binary {
                op,
                left: term,
                right: self.term()?,
            })),
            offset,
        })
    }

    fn term(&mut self) -> Result<Expr, Error> {
        let mut expr = self.factor()?;

        loop {
            let offset: usize;
            let op = match self.peek_token()?.ttype() {
                TokenType::Plus => {
                    offset = self.next_token()?.offset();
                    BinaryOp::Add
                }
                TokenType::Minus => {
                    offset = self.next_token()?.offset();
                    BinaryOp::Subtract
                }
                _ => return Ok(expr),
            };

            expr = Expr {
                kind: ExprKind::Binary(Box::new(Binary {
                    op,
                    left: expr,
                    right: self.factor()?,
                })),
                offset,
            }
        }
    }

    fn factor(&mut self) -> Result<Expr, Error> {
        let mut expr = self.unary()?;

        loop {
            let offset: usize;
            let op = match self.peek_token()?.ttype() {
                TokenType::Star => {
                    offset = self.next_token()?.offset();
                    BinaryOp::Multiply
                }
                TokenType::Slash => {
                    offset = self.next_token()?.offset();
                    BinaryOp::Divide
                }
                _ => return Ok(expr),
            };

            expr = Expr {
                kind: ExprKind::Binary(Box::new(Binary {
                    op,
                    left: expr,
                    right: self.unary()?,
                })),
                offset,
            };
        }
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        let offset: usize;
        let op = match self.peek_token()?.ttype() {
            TokenType::Minus => {
                offset = self.next_token()?.offset();
                UnaryOp::Minus
            }
            TokenType::Neg => {
                offset = self.next_token()?.offset();
                UnaryOp::Neg
            }
            TokenType::At => {
                offset = self.next_token()?.offset();
                UnaryOp::Length
            }
            _ => return self.postfix(),
        };

        let operand = self.unary()?;
        Ok(Expr {
            kind: ExprKind::Unary(Box::new(Unary { op, operand })),
            offset,
        })
    }

    fn postfix(&mut self) -> Result<Expr, Error> {
        let mut expr = self.primary()?;

        loop {
            let offset: usize;
            let kind = match self.peek_token()?.ttype() {
                TokenType::LeftBracket => {
                    offset = self.next_token()?.offset();
                    let index = self.expression()?;
                    self.check_next_token_type(&TokenType::RightBracket, "]")?;

                    ExprKind::Index(Box::new(Index {
                        object: expr,
                        index,
                    }))
                }
                TokenType::Dot => {
                    offset = self.next_token()?.offset();
                    let (id, _) = self.identifier()?;

                    ExprKind::Dot(Box::new(Dot {
                        object: expr,
                        name: id,
                    }))
                }
                TokenType::LeftParen => {
                    offset = self.next_token()?.offset();
                    let args = if self.check_peek_token_type(&TokenType::RightParen) {
                        self.next_token()?;
                        vec![]
                    } else {
                        let inner = self.arguments()?;
                        self.check_next_token_type(&TokenType::RightParen, ")")?;
                        inner
                    };
                    ExprKind::Call(Box::new(Call {
                        callee: expr,
                        arguments: args,
                    }))
                }
                _ => return Ok(expr),
            };
            expr = Expr { kind, offset };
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

    // ---------- Types, Variables & other ----------
    fn variable(&mut self) -> Result<Variable, Error> {
        // get variable name from identifier
        let (name, var_offset) = self.identifier()?;

        // get type after colon
        self.check_next_token_type(&TokenType::Colon, ":")?;
        let var_type: Type = self.get_type()?;

        Ok((name, var_type, var_offset))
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
}
