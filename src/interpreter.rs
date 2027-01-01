use crate::ast::{AssignOp, Assignment, Binary, BinaryOp, Block, Call, Condition, Decl, Dot, Expr, ExprKind, For, Fun, Index, ItemKind, Program, Stmt, StmtKind, Unary, UnaryOp, While};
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

const MAX_DEPTH: usize = 500;

struct Thread {
    shared: Arc<Shared>,
    scopes: Vec<HashMap<String, Value>>,
    depth: usize,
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
            ExprKind::Unary(un) => self.unary(un, expr.offset),
            ExprKind::Index(index) => self.index(index, expr.offset),
            ExprKind::Dot(dot) => self.dot(dot, expr.offset),
            ExprKind::Call(call) => self.call(call, expr.offset),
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
        Self::apply_binary(bin.op, left, right, offset)
    }

    fn apply_binary(op: BinaryOp, left: Value, right: Value, offset: usize) -> Result<Value, Error> {
        match (op, left, right) {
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
        match op {
            BinaryOp::Equals => Ok(Value::Bool(a == b)),
            BinaryOp::NotEquals => Ok(Value::Bool(a != b)),
            BinaryOp::Less => Ok(Value::Bool(a < b)),
            BinaryOp::LessEqual => Ok(Value::Bool(a <= b)),
            BinaryOp::Greater => Ok(Value::Bool(a > b)),
            BinaryOp::GreaterEqual => Ok(Value::Bool(a >= b)),
            BinaryOp::Add => Self::map_checked_int(&a.checked_add(b), offset),
            BinaryOp::Subtract => Self::map_checked_int(&a.checked_sub(b), offset),
            BinaryOp::Multiply => Self::map_checked_int(&a.checked_mul(b), offset),
            BinaryOp::Divide if b == 0 => Err(Interpreter::error("Division by zero", offset)),
            BinaryOp::Divide => Self::map_checked_int(&a.checked_div(b), offset),
            BinaryOp::Or | BinaryOp::And => {
                Err(Interpreter::error("Invalid operand types", offset))
            }
        }
    }

    fn unary(&mut self, un: &Unary, offset: usize) -> Result<Value, Error> {
        let operand = self.eval(&un.operand)?;

        match (&un.op, operand) {
            (UnaryOp::Minus, Value::Int(n)) => Self::map_checked_int(&n.checked_neg(), offset),
            (UnaryOp::Neg, Value::Bool(b)) => Ok(Value::Bool(!b)),
            (UnaryOp::Length, Value::Str(s)) => Ok(Value::Int(s.chars().count() as i64)),
            (UnaryOp::Length, Value::Array(arr)) => Ok(Value::Int(arr.len() as i64)),
            _ => Err(Interpreter::error("Invalid operand type", offset)),
        }
    }

    fn index(&mut self, index: &Index, offset: usize) -> Result<Value, Error> {
        let object = self.eval(&index.object)?;
        let idx = self.eval(&index.index)?;
        let idx = Self::unpack_int(&idx, index.index.offset)? as usize;

        let element = match &object {
            Value::Array(arr) => arr.get(idx).cloned(),
            Value::Str(s) => s.chars().nth(idx).map(|c| Value::Str(c.to_string())),
            _ => {
                return Err(Interpreter::error(
                    "Only strings and arrays can be indexed",
                    offset,
                ));
            }
        };
        element.ok_or_else(|| Interpreter::error("Index out of bounds", offset))
    }

    fn dot(&mut self, dot: &Dot, offset: usize) -> Result<Value, Error> {
        todo!()
    }

    fn call(&mut self, call: &Call, offset: usize) -> Result<Value, Error> {
        let mut args: Vec<Value> = vec![];

        let name = match &call.callee.kind {
            ExprKind::Identifier(name) => name,
            ExprKind::Dot(dot) => {
                args.push(self.eval(&dot.object)?);
                &dot.name
            }
            _ => return Err(Interpreter::error("Invalid call", offset)),
        };

        for expr in &call.arguments {
            args.push(self.eval(expr)?);
        }

        if let Some(result) = Self::builtin(name, &args, offset) {
            return result;
        }

        let fun = self.shared.functions.get(name).cloned().ok_or_else(|| {
            Interpreter::error(&format!("There is no function named {name}"), offset)
        })?;

        self.run_fun(&fun, args, offset)
    }

    // ---------- Built in functions ----------
    fn builtin(name: &str, args: &[Value], offset: usize) -> Option<Result<Value, Error>> {
        let result = match (name, args) {
            ("i2s", [Value::Int(n)]) => Ok(Value::Str(n.to_string())),
            ("b2s", [Value::Bool(b)]) => Ok(Value::Str(if *b { "tr" } else { "fl" }.to_string())),
            ("s2i", [Value::Str(s)]) => s
                .parse()
                .map(Value::Int)
                .map_err(|_| Interpreter::error("String is not a valid int", offset)),
            ("i2s" | "b2s" | "s2i", _) => Err(Interpreter::error("Invalid arguments", offset)),
            _ => return None,
        };
        Some(result)
    }

    // ---------- Statements ----------
    // exec executes given statement and returns the Flow enum
    fn exec(&mut self, stmt: &Stmt) -> Result<Flow, Error> {
        match &stmt.kind {
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::Return(None) => Ok(Flow::Return(Value::Void)),
            StmtKind::Return(Some(expr)) => Ok(Flow::Return(self.eval(expr)?)),
            StmtKind::Declaration(decl) => self.declaration(decl),
            StmtKind::Assignment(assign) => self.assignment(assign),
            StmtKind::Print(expr) => self.print(expr),
            StmtKind::Expression(expr) => {self.eval(expr)?; Ok(Flow::Normal)}
            StmtKind::Block(block) => self.exec_block(block),
            StmtKind::Condition(cond) => self.condition(cond),
            StmtKind::While(wh) => self.exec_while(wh),
            StmtKind::For(fr) => self.exec_for(fr),
        }
    }

    fn declaration(&mut self, decl: &Decl) -> Result<Flow, Error> {
        let value = self.eval(&decl.value)?;
        let (name, _, offset) = &decl.variable;
        self.add_var(name, value, *offset)?;
        Ok(Flow::Normal)
    }

    fn assignment(&mut self, assign: &Assignment) -> Result<Flow, Error> {
        let offset = assign.target.offset;
        let mut path = vec![];
        let name = self.target(&assign.target, &mut path)?;

        let op = match assign.op {
            AssignOp::Equal => None,
            AssignOp::EqualAdd => Some(BinaryOp::Add),
            AssignOp::EqualSubtract => Some(BinaryOp::Subtract),
            AssignOp::EqualMultiply => Some(BinaryOp::Multiply),
            AssignOp::EqualDivide => Some(BinaryOp::Divide),
        };

        let value = match op {
            None => self.eval(&assign.value)?,
            Some(op) => {
                let old = self.with_var(name, offset, |var| Ok(Self::element(var, &path)?.clone()))?;
                let right = self.eval(&assign.value)?;
                Self::compound(op, old, right, offset)?
            }
        };

        self.with_var(name, offset, |var| {
            *Self::element(var, &path)? = value;
            Ok(())
        })?;
        Ok(Flow::Normal)
    }

    fn target<'a>(
        &mut self,
        expr: &'a Expr,
        path: &mut Vec<(usize, usize)>,
    ) -> Result<&'a str, Error> {
        match &expr.kind {
            ExprKind::Identifier(name) => Ok(name),
            ExprKind::Index(index) => {
                let name = self.target(&index.object, path)?;
                let idx = self.eval(&index.index)?;
                let idx = Self::unpack_int(&idx, index.index.offset)? as usize;
                path.push((idx, expr.offset));
                Ok(name)
            }
            _ => Err(Interpreter::error("Invalid assignment target", expr.offset)),
        }
    }

    fn element<'a>(var: &'a mut Value, path: &[(usize, usize)]) -> Result<&'a mut Value, Error> {
        let mut current = var;
        for (idx, offset) in path {
            current = match current {
                Value::Array(arr) => arr
                    .get_mut(*idx)
                    .ok_or_else(|| Interpreter::error("Index out of bounds", *offset))?,
                _ => {
                    return Err(Interpreter::error(
                        "Only array elements can be assigned",
                        *offset,
                    ));
                }
            };
        }
        Ok(current)
    }

    fn compound(op: BinaryOp, old: Value, right: Value, offset: usize) -> Result<Value, Error> {
        match (op, old) {
            (BinaryOp::Add, Value::Array(mut arr)) => {
                arr.push(right);
                Ok(Value::Array(arr))
            }
            (op, old) => Self::apply_binary(op, old, right, offset),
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

    fn exec_while(&mut self, wh: &While) -> Result<Flow, Error> {
        while Self::unpack_bool(&self.eval(&wh.condition)?, wh.condition.offset)? {
            match self.exec_block(&wh.block)? {
                Flow::Break => break,
                Flow::Return(value) => return Ok(Flow::Return(value)),
                Flow::Normal | Flow::Continue => {}
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_for(&mut self, fr: &For) -> Result<Flow, Error> {
        let lower_bound = Self::unpack_int(&self.eval(&fr.lower_bound)?, fr.lower_bound.offset)?;
        let upper_bound = Self::unpack_int(&self.eval(&fr.upper_bound)?, fr.upper_bound.offset)?;

        for i in lower_bound..upper_bound {
            let mut scope = HashMap::new();
            if let Some((name, _, _)) = &fr.variable {
                scope.insert(name.clone(), Value::Int(i));
            }

            self.scopes.push(scope);
            let result = self.exec_block(&fr.block);
            self.scopes.pop();

            match result? {
                Flow::Break => break,
                Flow::Return(value) => return Ok(Flow::Return(value)),
                Flow::Normal | Flow::Continue => {}
            }
        }
        Ok(Flow::Normal)
    }

    // ---------- Helpers ----------
    fn unpack_int(val: &Value, offset: usize) -> Result<i64, Error> {
        match val {
            Value::Int(n) => Ok(*n),
            _ => Err(Interpreter::error("Value has to be an int", offset)),
        }
    }

    fn unpack_bool(val: &Value, offset: usize) -> Result<bool, Error> {
        match val {
            Value::Bool(b) => Ok(*b),
            _ => Err(Interpreter::error("Value has to be a bool", offset))
        }
    }

    fn map_checked_int(opt: &Option<i64>, offset: usize) -> Result<Value, Error> {
        opt.map(Value::Int)
            .ok_or_else(|| Interpreter::error("Integer overflow", offset))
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

    fn add_var(&mut self, name: &str, val: Value, offset: usize) -> Result<(), Error> {
        let scope = self
            .scopes
            .last_mut()
            .ok_or_else(|| Interpreter::error("No scope for variable", offset))?;
        scope.insert(name.to_string(), val);
        Ok(())
    }

    fn with_var<T>(
        &mut self,
        name: &str,
        offset: usize,
        action: impl FnOnce(&mut Value) -> Result<T, Error>,
    ) -> Result<T, Error> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(value) = scope.get_mut(name) {
                return action(value);
            }
        }

        let mut globals = self
            .shared
            .globals
            .write()
            .map_err(|_| Interpreter::error("Global variables lock poisoned", offset))?;
        match globals.get_mut(name) {
            Some(value) => action(value),
            None => Err(Interpreter::error(&format!("Undefined variable {name}"), offset)),
        }
    }

    fn run_fun(&mut self, fun: &Fun, args: Vec<Value>, offset: usize) -> Result<Value, Error> {
        if self.depth >= MAX_DEPTH {
            return Err(Interpreter::error("Too deep recursion", offset));
        }

        let params = fun
            .parameters
            .iter()
            .map(|(name, _, _)| name.clone())
            .zip(args)
            .collect();
        let old = std::mem::replace(&mut self.scopes, vec![params]);
        self.depth += 1;
        let result = self.exec_block(&fun.block);
        self.depth -= 1;
        self.scopes = old;

        match result? {
            Flow::Return(value) => Ok(value),
            _ => Ok(Value::Void),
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
            depth: 0,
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
        self.parent.run_fun(&main, vec![], 0)?;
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
