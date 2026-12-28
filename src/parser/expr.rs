/*
expression representation
expression     → literal
               | unary
               | binary
               | grouping ;
literal        → NUMBER | STRING | "true" | "false" | "nil" ;
grouping       → "(" expression ")" ;
unary          → ( "-" | "!" ) expression ;
binary         → expression operator expression ;
operator       → "==" | "!=" | "<" | "<=" | ">" | ">="
               | "+"  | "-"  | "*" | "/" ;
*/

use std::fmt::Debug;

// can't do Expr<T> cuz the recursion of Expr when choosing Literal(T) variant, all will have the
//the same T value(and you don't want that)
#[derive(Debug, Clone, PartialEq)]
// Expr == primary rule from the grammar graph
pub enum Expr {
    NumLiter(f32),
    StringLiter(String),
    BoolLiter(bool),
    // Identifier(Token) used to get the value of that ident from that Token
    Identifier(String),
    Nil,
    Unary { op: UnaryOp, right: Box<Expr> },
    Binary { left: Box<Expr>, op: BinaryOp, right: Box<Expr> },
    Grouping(Box<Expr>), // ( )
    FuncCall { expr: Box<Expr>, args: Vec<Expr> },
}

impl Expr {
    // Constructors to simplify and hide some details when creating an instance of Expr (e.g Box::new())
    pub fn num_liter(value: f32) -> Expr {
        Expr::NumLiter(value)
    }

    pub fn bool_liter(value: bool) -> Expr {
        Expr::BoolLiter(value)
    }

    pub fn string_liter(value: &str) -> Expr {
        Expr::StringLiter(value.into())
    }

    pub fn nil() -> Expr {
        Expr::Nil
    }

    pub fn ident(ident: &str) -> Expr {
        Expr::Identifier(ident.to_owned())
    }

    pub fn binary(left: Expr, op: BinaryOp, right: Expr) -> Expr {
        Expr::Binary { right: right.into(), op, left: left.into() }
    }

    pub fn unary(op: UnaryOp, right: Expr) -> Expr {
        Expr::Unary { right: right.into(), op }
    }

    pub fn grouping(expr: Expr) -> Expr {
        Expr::Grouping(expr.into())
    }

    pub fn func_call(expr: Expr, args: Vec<Expr>) -> Expr {
        Expr::FuncCall { expr: Box::new(expr), args }
    }
}

impl Expr {
    // pretty printer is going to represent AST in a pretty way
    pub fn pretty(&self) -> String {
        match self {
            Expr::NumLiter(value) => format!("{value}"),
            Expr::BoolLiter(value) => format!("{value}"),
            Expr::StringLiter(value) => value.to_owned(),
            Expr::Nil => "nil".to_string(),
            Expr::Identifier(ident) => ident.to_owned(),
            Expr::Binary { right, op, left } => {
                format!(
                    "({op} {left} {right})",
                    right = right.pretty(),
                    op = op.as_str(),
                    left = left.pretty()
                )
            }
            Expr::Unary { right, op } => {
                format!("({1} {0})", right.pretty(), op.as_str())
            }
            Expr::Grouping(expr) => format!("(group {})", expr.pretty()),
            Expr::FuncCall { expr, args } => format!("(func {} ({args:?}))", expr.pretty()), // NOTE i might need custom Vec<Expr> Display
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}

impl UnaryOp {
    fn as_str(&self) -> &'static str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "!",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
// contains arithimitc, logical and comparison operators
pub enum BinaryOp {
    Add,
    Sub,
    Div,
    Mul,
    Lt,
    Le,
    Gt,
    Ge,
    EqEq,
    Ne,
    And,
    Or,
}

impl BinaryOp {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::EqEq => "==",
            Self::Ne => "!=",
            Self::And => "&&",
            Self::Or => "||",
        }
    }
}
