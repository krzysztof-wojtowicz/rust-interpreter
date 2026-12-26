// Abstract syntax tree of mini_lang
// ---------- Program ----------
pub type Program = Vec<Item>;

#[derive(Debug, Clone)]
pub struct Item {
    pub kind: ItemKind,
    pub offset: usize,
}

#[derive(Debug, Clone)]
pub enum ItemKind {
    Function(Box<Function>),
    Declaration(Box<Declaration>),  // global variable
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<Variable>,
    pub return_type: Type,
    pub block: Block,
}

// Name with its declared type
pub type Variable = (String, Type);

// ---------- Statements ----------

pub type Block = Vec<Stmt>;

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub offset: usize,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Declaration(Box<Declaration>),
    Assignment(Box<Assignment>),
    Break,
    Continue,
    Return(Option<Expr>),
    Print(Expr),
    Expression(Expr),   // only a call, checked by the parser
    Block(Block),
    Condition(Box<Condition>),
    While(Box<While>),
    For(Box<For>),
}

#[derive(Debug, Clone)]
pub struct Declaration {
    pub mutable: bool,  // true for vr, false for vl
    pub variable: Variable,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct Assignment {
    pub target: Expr,   // only Identifier or Index, checked by the parser
    pub op: AssignOp,
    pub value: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AssignOp {
    Equal,                          // =
    EqualAdd, EqualSubtract,        // += -=
    EqualMultiply, EqualDivide,     // *= /=
}

#[derive(Debug, Clone)]
pub struct Condition {
    pub if_blocks: Vec<(Expr, Block)>,  // if, then every el if
    pub else_block: Option<Block>,
}

#[derive(Debug, Clone)]
pub struct While {
    pub condition: Expr,
    pub block: Block,
}

#[derive(Debug, Clone)]
pub struct For {
    pub variable: Option<Variable>,     // None for _
    pub lower_bound: Expr,
    pub upper_bound: Expr,              // exclusive
    pub block: Block,
}

// ---------- Expressions ----------

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub offset: usize,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    // Operations
    Binary(Box<Binary>),
    Unary(Box<Unary>),
    Index(Box<Index>),
    Dot(Box<Dot>),
    Call(Box<Call>),

    // Literals and names
    Number(i64),
    String(String),
    Bool(bool),
    Array(Vec<Expr>),
    Identifier(String),
}

#[derive(Debug, Clone)]
pub struct Binary {
    pub op: BinaryOp,
    pub left: Expr,
    pub right: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOp {
    Or, And,                                // || &&
    Equals, NotEquals,                      // == !=
    Less, LessEqual, Greater, GreaterEqual, // < <= > >=
    Add, Subtract, Multiply, Divide,        // + - * /
}

#[derive(Debug, Clone)]
pub struct Unary {
    pub op: UnaryOp,
    pub operand: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    Neg,        // -
    Not,        // !
    Length,     // @
}

// object[index]
#[derive(Debug, Clone)]
pub struct Index {
    pub object: Expr,
    pub index: Expr,
}

// object.name
#[derive(Debug, Clone)]
pub struct Dot {
    pub object: Expr,
    pub name: String,
}

// callee(arguments), where callee is Identifier for f(x) and Dot for x.f()
#[derive(Debug, Clone)]
pub struct Call {
    pub callee: Expr,
    pub arguments: Vec<Expr>,
}

// ---------- Types ----------

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Bool,
    String,
    Void,
    Array(Box<Type>),
}
