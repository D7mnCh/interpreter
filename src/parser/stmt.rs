use super::expr::Expr;
use std::fmt::Debug;

// TODO continue stmt
#[derive(Clone, PartialEq, Debug)]
pub enum Stmt {
    // TODO print should be an std function
    Print(Expr),
    VarDecl { var_name: String, expr: Expr },
    ReAssing { var_name: String, expr: Expr },
    Block(Vec<Stmt>),
    If { condition_expr: Expr, stmt: Box<Stmt>, else_stmt: Option<Box<Stmt>> },
    While { condition_expr: Expr, stmt: Box<Stmt> },
    Break,
    Continue,
    // TODO recursion, some recursions work, other don't
    // TODO deny decl func inside innner scope e.g if, while or block stmts
    // TODO func_call if return nil == func_call_stmt
    // TODO test
    // TODO std api
    FuncDecl { name: String, params: Vec<String>, body: Box<Stmt> },
    Return(Expr),
}

impl Stmt {
    pub fn func_decl(name: String, params: Vec<String>, body: Stmt) -> Stmt {
        Stmt::FuncDecl { name, params, body: Box::new(body) }
    }

    pub fn r#return(expr: Expr) -> Stmt {
        Stmt::Return(expr)
    }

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

    pub fn r#continue() -> Stmt {
        Self::Continue
    }
}
