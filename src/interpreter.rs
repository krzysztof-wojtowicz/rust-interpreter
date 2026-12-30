use crate::ast::{
    Binary, BinaryOp, Block, Condition, Decl, Expr, ExprKind, Fun, ItemKind, Program, Stmt,
    StmtKind,
};
use crate::error::{Error, ErrorKind};
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, RwLock};

#[derive(Clone, PartialEq)]
enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    Array(Vec<Value>),
    Void,
}

#[derive(PartialEq)]
enum Flow {
    Normal,
    Break,
    Continue,
    Return(Value),
}

struct Shared {
    functions: HashMap<String, Arc<Fun>>,
    globals: RwLock<HashMap<String, Value>>,
}

struct Thread {
    shared: Arc<Shared>,
    scopes: Vec<HashMap<String, Value>>,
}

impl Thread {
    // ---------- Expressions ----------
    // eval evaluates given expression and returns its value
    fn eval(&mut self, expr: &Expr) -> Result<Value, Error> {
        match &expr.kind {
            // Literals and names
            ExprKind::Number(n) => Ok(Value::Int(*n)),
            ExprKind::String(s) => Ok(Value::Str(s.clone())),
            ExprKind::Bool(b) => Ok(Value::Bool(*b)),
            ExprKind::Array(arr) => {
                let values = arr.iter().map(|e| self.eval(e)).collect::<Result<_, _>>()?;
                Ok(Value::Array(values))
            }
            ExprKind::Identifier(name) => self.get_var(name, expr.offset),

            // Operations
            ExprKind::Binary(bin) => self.binary(bin, expr.offset),
            ExprKind::Unary(un) => todo!(),
            ExprKind::Index(idx) => todo!(),
            ExprKind::Dot(dot) => todo!(),
            ExprKind::Call(call) => todo!(),
        }
    }

    fn binary(&mut self, bin: &Binary, offset: usize) -> Result<Value, Error> {
        let left = self.eval(&bin.left)?;

        // && and || evaluate the right side only if needed
        match (bin.op, &left) {
            (BinaryOp::Or, Value::Bool(true)) => return Ok(Value::Bool(true)),
            (BinaryOp::And, Value::Bool(false)) => return Ok(Value::Bool(false)),
            _ => {}
        }

        let right = self.eval(&bin.right)?;

        match (bin.op, left, right) {
            (BinaryOp::Or | BinaryOp::And, Value::Bool(_), Value::Bool(b)) => Ok(Value::Bool(b)),
            (BinaryOp::Equals, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a == b)),
            (BinaryOp::NotEquals, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a != b)),
            (BinaryOp::Equals, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a == b)),
            (BinaryOp::NotEquals, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a != b)),
            (BinaryOp::Add, Value::Str(a), Value::Str(b)) => Ok(Value::Str(a + &b)),
            (op, Value::Int(a), Value::Int(b)) => Self::int_binary(op, a, b, offset),
            _ => Err(Interpreter::error("Invalid operand types", offset)),
        }
    }

    fn int_binary(op: BinaryOp, a: i64, b: i64, offset: usize) -> Result<Value, Error> {
        // checked_* return None on overflow instead of panicking
        let result = match op {
            BinaryOp::Equals => return Ok(Value::Bool(a == b)),
            BinaryOp::NotEquals => return Ok(Value::Bool(a != b)),
            BinaryOp::Less => return Ok(Value::Bool(a < b)),
            BinaryOp::LessEqual => return Ok(Value::Bool(a <= b)),
            BinaryOp::Greater => return Ok(Value::Bool(a > b)),
            BinaryOp::GreaterEqual => return Ok(Value::Bool(a >= b)),
            BinaryOp::Add => a.checked_add(b),
            BinaryOp::Subtract => a.checked_sub(b),
            BinaryOp::Multiply => a.checked_mul(b),
            BinaryOp::Divide if b == 0 => {
                return Err(Interpreter::error("Division by zero", offset));
            }
            BinaryOp::Divide => a.checked_div(b),
            BinaryOp::Or | BinaryOp::And => {
                return Err(Interpreter::error("Invalid operand types", offset));
            }
        };

        result
            .map(Value::Int)
            .ok_or_else(|| Interpreter::error("Integer overflow", offset))
    }

    fn exec(&mut self, stmt: &Stmt) -> Result<Flow, Error> {
        match &stmt.kind {
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::Return(None) => Ok(Flow::Return(Value::Void)),
            StmtKind::Return(Some(expr)) => Ok(Flow::Return(self.eval(expr)?)),
            StmtKind::Declaration(decl) => todo!(),
            StmtKind::Assignment(assign) => todo!(),
            StmtKind::Print(expr) => self.print(expr),
            StmtKind::Expression(expr) => todo!(),
            StmtKind::Block(block) => self.exec_block(block),
            StmtKind::Condition(cond) => self.condition(cond),
            StmtKind::While(wh) => todo!(),
            StmtKind::For(fr) => todo!(),
        }
    }

    fn call(&mut self, fun: &Fun, args: Vec<Value>) -> Result<Value, Error> {
        let params = fun
            .parameters
            .iter()
            .map(|(name, _, _)| name.clone())
            .zip(args)
            .collect();
        let old = std::mem::replace(&mut self.scopes, vec![params]);
        let result = self.exec_block(&fun.block);
        self.scopes = old;

        match result? {
            Flow::Return(value) => Ok(value),
            _ => Ok(Value::Void),
        }
    }

    fn exec_block(&mut self, block: &Block) -> Result<Flow, Error> {
        self.scopes.push(HashMap::new());
        let result = self.exec_stmts(block);
        self.scopes.pop();
        result
    }

    fn exec_stmts(&mut self, block: &Block) -> Result<Flow, Error> {
        for stmt in block {
            let result = self.exec(stmt)?;
            if result != Flow::Normal {
                return Ok(result);
            }
        }
        Ok(Flow::Normal)
    }

    fn get_var(&self, name: &str, offset: usize) -> Result<Value, Error> {
        // search in scopes from inner to outer
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Ok(value.clone());
            }
        }
        // search in globals
        let globals = self
            .shared
            .globals
            .read()
            .map_err(|_| Interpreter::error("Global variables lock poisoned", offset))?;
        globals
            .get(name)
            .cloned()
            .ok_or_else(|| Interpreter::error(&format!("Undefined variable {name}"), offset))
    }

    fn print(&mut self, expr: &Expr) -> Result<Flow, Error> {
        let result = self.eval(expr)?;
        match result {
            Value::Str(s) => {
                writeln!(std::io::stdout(), "{s}").map_err(|e| {
                    Interpreter::error(&format!("Cannot write to output: {e}"), expr.offset)
                })?;
                Ok(Flow::Normal)
            }
            _ => Err(Interpreter::error(
                "Print expression has to be a string",
                expr.offset,
            )),
        }
    }

    fn condition(&mut self, cond: &Condition) -> Result<Flow, Error> {
        for (expr, block) in &cond.if_blocks {
            match self.eval(expr)? {
                Value::Bool(true) => return self.exec_block(block),
                Value::Bool(false) => continue,
                _ => {
                    return Err(Interpreter::error(
                        "If expression has to return bool value",
                        expr.offset,
                    ));
                }
            }
        }

        match &cond.else_block {
            Some(block) => self.exec_block(block),
            None => Ok(Flow::Normal),
        }
    }
}

pub struct Interpreter {
    parent: Thread,
}

impl Interpreter {
    pub fn new(program: Program) -> Result<Interpreter, Error> {
        let mut global_declarations: Vec<Decl> = vec![];
        let mut functions: HashMap<String, Arc<Fun>> = HashMap::new();
        for item in program {
            match item.kind {
                ItemKind::Function(f) => {
                    functions.insert(f.name.clone(), Arc::new(*f));
                }
                ItemKind::Declaration(d) => global_declarations.push(*d),
            };
        }

        let shared = Arc::new(Shared {
            functions,
            globals: RwLock::new(HashMap::new()),
        });

        let mut parent = Thread {
            shared,
            scopes: vec![],
        };

        for d in global_declarations {
            let value = parent.eval(&d.value)?;
            let (name, _, offset) = d.variable;

            parent
                .shared
                .globals
                .write()
                .map_err(|_| Self::error("Global variables lock poisoned", offset))?
                .insert(name, value);
        }

        Ok(Interpreter { parent })
    }

    pub fn start(&mut self) -> Result<(), Error> {
        // call main function (mn)
        let main = self
            .parent
            .shared
            .functions
            .get("mn")
            .cloned()
            .ok_or_else(|| Self::error("There is no main function", 0))?;
        self.parent.call(&main, vec![])?;
        Ok(())
    }

    fn error(text: &str, offset: usize) -> Error {
        Error {
            kind: ErrorKind::Runtime,
            text: text.to_string(),
            offset,
        }
    }
}
