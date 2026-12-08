use crate::{
    ast::stmt::Stmt,
    evaluate::{Environment, LoxValue, RuntimeError},
};

pub struct Interpreter {
    env: Environment,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter { env: Environment::default() }
    }
}

impl Interpreter {
    // program rule
    pub fn interpret(&mut self, statements: Vec<Stmt>) {
        for statement in statements {
            let _ = self.execute(statement).inspect_err(|why| why.report());
        }
    }

    fn execute(&mut self, stmt: Stmt) -> Result<(), RuntimeError> {
        match stmt {
            Stmt::Expr(expr) => {
                LoxValue::evaluate(expr, &self.env)?;
                Ok(())
            }

            Stmt::Block(stmts) => {
                let prev_env = self.env.clone();
                self.env = Environment::default();

                self.interpret(stmts);

                self.env = prev_env;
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
        }
    }
}
