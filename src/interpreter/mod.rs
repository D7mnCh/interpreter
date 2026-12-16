pub mod environment;
mod error;
pub mod evaluate;

use environment::Environment;
use error::RuntimeError;
use evaluate::LoxValue;
use crate::parser::{Ast, stmt::Stmt};

#[derive(Default)]
pub struct Interpreter {
    env: Environment,
}

impl Interpreter {
    // program rule
    pub fn interpret(&mut self, statements: Ast) {
        for statement in statements {
            let _ = self.execute(statement).inspect_err(|why| why.report());
        }
    }

    fn execute(&mut self, stmt: Stmt) -> Result<(), RuntimeError> {
        match stmt {
            Stmt::Block(stmts) => {
                // snapshot current env cuz self.env will be child env, after the block
                // finish, the parent of self.env will be current env using prev_env.
                // the child will be at the top(begin with him), and the grand parent
                // will be all the way down the struct.
                let prev_env = self.env.clone();
                self.env = Environment::new_scope_enclosing(prev_env);

                for stmt in stmts {
                    let _ = self.execute(stmt).inspect_err(|why| why.report());
                }

                self.env = *self
                    .env
                    .enclosing
                    .take()
                    .expect("should have enclosing environemnt on current env");

                Ok(())
            }

            Stmt::Print(expr) => {
                let expr = LoxValue::evaluate(expr, &self.env)?;
                println!("{}", expr.pretty());
                Ok(())
            }

            Stmt::VarDecl { var_name, expr } => {
                let expr = LoxValue::evaluate(expr, &self.env)?;
                self.env.define_var(&var_name, expr);
                Ok(())
            }

            Stmt::ReAssing { var_name, expr } => {
                let expr = LoxValue::evaluate(expr, &self.env)?;
                let expr_old = self.env.get_mut_var_value(&var_name)?;
                *expr_old = expr;
                Ok(())
            }

            Stmt::If { expr, stmt, else_stmt } => {
                let value = LoxValue::evaluate(expr, &self.env)?;
                match value {
                    LoxValue::Bool(true) => self.execute(*stmt)?,
                    LoxValue::Bool(false) if let Some(stmt) = else_stmt => {
                        self.execute(*stmt)?;
                    }
                    LoxValue::Bool(false) => (),
                    _ => return Err(RuntimeError::InvalidIfCondition),
                }

                Ok(())
            }
            #[allow(unreachable_patterns)]
            _ => todo!(),
        }
    }
}
