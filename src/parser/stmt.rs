use super::expr::Expr;
use std::fmt::Debug;

#[derive(Clone, PartialEq)]
pub enum Stmt {
    Print(Expr),
    VarDecl { var_name: String, expr: Expr },
    ReAssing { var_name: String, expr: Expr },
    Block(Vec<Stmt>),
    If { condition_expr: Expr, stmt: Box<Stmt>, else_stmt: Option<Box<Stmt>> },
    While { condition_expr: Expr, stmt: Box<Stmt> },
}

impl Stmt {
    pub fn r#if(condition_expr: Expr, stmt: Stmt, else_stmt: Option<Stmt>) -> Self {
        match else_stmt {
            Some(else_stmt) => Self::If {
                condition_expr,
                stmt: Box::new(stmt),
                else_stmt: Some(Box::new(else_stmt)),
            },
            None => Self::If { condition_expr, stmt: Box::new(stmt), else_stmt: None },
        }
    }

    pub fn r#while(condition_expr: Expr, stmt: Stmt) -> Stmt {
        Self::While { condition_expr, stmt: Box::new(stmt) }
    }

    pub fn block(stmts: Vec<Stmt>) -> Stmt {
        Self::Block(stmts)
    }

    pub fn print(expr: Expr) -> Stmt {
        Self::Print(expr)
    }

    pub fn var_decl(var_name: &str, expr: Expr) -> Stmt {
        Self::VarDecl { var_name: var_name.to_string(), expr }
    }

    pub fn re_assign(var_name: &str, expr: Expr) -> Stmt {
        Self::ReAssing { var_name: var_name.to_string(), expr }
    }
}

// pretty printer
impl Debug for Stmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Stmt::If { condition_expr, stmt, else_stmt } => {
                f.debug_tuple("if").field(&condition_expr).field(&stmt).field(&else_stmt).finish()
            }
            Stmt::Block(stmt) => f.debug_tuple("block").field(&stmt).finish(),
            Stmt::Print(expr) => f.debug_tuple("Print").field(&expr).finish(),
            Stmt::VarDecl { var_name, expr } => {
                f.debug_tuple("VarDecl").field(&var_name).field(&expr).finish()
            }
            Stmt::ReAssing { var_name, expr } => {
                f.debug_tuple("ReAssign").field(&var_name).field(&expr).finish()
            }
            Stmt::While { condition_expr, stmt } => {
                f.debug_tuple("while").field(&condition_expr).field(&stmt).finish()
            }
        }
    }
}
