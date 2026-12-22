use super::expr::Expr;
use std::fmt::Debug;

#[derive(Clone, PartialEq, Debug)]
pub enum Stmt {
    Print(Expr),
    VarDecl { var_name: String, expr: Expr },
    ReAssing { var_name: String, expr: Expr },
    Block(Vec<Stmt>),
    If { condition_expr: Expr, stmt: Box<Stmt>, else_stmt: Option<Box<Stmt>> },
    // TODO add support for break
    While { condition_expr: Expr, stmt: Box<Stmt> },
    Break,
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

    pub fn r#break() -> Stmt {
        Self::Break
    }
}
