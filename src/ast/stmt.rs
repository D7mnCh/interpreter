use super::expr::Expr;
use std::fmt::Debug;

#[derive(Clone)]
pub enum Stmt {
    // exprStmt rule
    Expr(Expr),
    Print(Expr),
    VarDecl { var_name: String, expr: Expr },
    ReAssing { var_name: String, expr: Expr },
    Block(Vec<Stmt>),
}

impl Stmt {
    pub fn block(stmts: Vec<Stmt>) -> Stmt{
        Self::Block(stmts)
    }

    pub fn expr(expr: Expr) -> Stmt {
        Self::Expr(expr)
    }

    pub fn print(expr: Expr) -> Stmt {
        Self::Print(expr)
    }

    pub fn var_decl(var_name: String, expr: Expr) -> Stmt {
        Self::VarDecl { var_name, expr }
    }

    pub fn re_assign(var_name: String, expr: Expr) -> Stmt {
        Self::ReAssing { var_name, expr }
    }
}

// pretty printer
impl Debug for Stmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Stmt::Block(stmt) => f.debug_tuple("block").field(&stmt).finish(),
            Stmt::Expr(expr) => f.debug_tuple("Expr").field(&expr.pretty()).finish(),
            Stmt::Print(expr) => f.debug_tuple("Print").field(&expr.pretty()).finish(),
            Stmt::VarDecl { var_name, expr } => f
                .debug_tuple("VarDecl")
                .field(&var_name)
                .field(&expr.pretty())
                .finish(),
            Stmt::ReAssing { var_name, expr } => f
                .debug_tuple("ReAssign")
                .field(&var_name)
                .field(&expr.pretty())
                .finish(),
        }
    }
}
