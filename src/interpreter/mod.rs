pub mod environment;
mod error;
pub mod evaluate;

use crate::parser::{Ast, stmt::Stmt};
use environment::Environment;
use error::RuntimeError;
use evaluate::LoxValue;

use std::ops::ControlFlow;

#[derive(Default)]
pub struct Interpreter {
    pub env: Environment,
    pub print_output_raw: String,
    pub loop_depth: usize,
}

impl Interpreter {
    // program rule
    pub fn interpret(&mut self, statements: Ast) -> Result<(), RuntimeError> {
        for statement in statements {
            let _ = self.execute(statement)?;
        }
        Ok(())
    }

    fn execute(&mut self, stmt: Stmt) -> Result<ControlFlow<()>, RuntimeError> {
        match stmt {
            Stmt::Block(stmts) => {
                // snapshot current env cuz self.env will be child env, after the block
                // finish, the parent of self.env will be current env using prev_env.
                // the child will be at the top(begin with him), and the grand parent
                // will be all the way down the struct. (linked list impl)
                let prev_env = self.env.clone();
                self.env = Environment::new_scope_enclosing(prev_env);

                let mut flow = ControlFlow::Continue(());
                for stmt in stmts {
                    let check_flow = self.execute(stmt)?;
                    if check_flow == ControlFlow::Break(()) {
                        flow = check_flow
                    }
                }

                // ki** current env and replace with current parent
                self.env = *self
                    .env
                    .enclosing
                    .take()
                    .expect("should have enclosing environment on current env");

                Ok(flow)
            }

            Stmt::Print(expr) => {
                let expr = LoxValue::evaluate(expr, &self.env)?;
                self.print_output_raw = expr.pretty();
                println!("{}", self.print_output_raw);
                Ok(ControlFlow::Continue(()))
            }

            Stmt::VarDecl { var_name, expr } => {
                let expr = LoxValue::evaluate(expr, &self.env)?;
                self.env.define_var(&var_name, expr);
                Ok(ControlFlow::Continue(()))
            }

            Stmt::ReAssing { var_name, expr } => {
                let expr = LoxValue::evaluate(expr, &self.env)?;
                let expr_old = self.env.get_mut_var_value(&var_name)?;
                *expr_old = expr;
                Ok(ControlFlow::Continue(()))
            }

            Stmt::If { condition_expr, stmt, else_stmt } => {
                let condition_value = LoxValue::evaluate(condition_expr, &self.env)?;
                match condition_value {
                    LoxValue::Bool(true) => self.execute(*stmt),
                    LoxValue::Bool(false) if let Some(else_stmt) = else_stmt => {
                        self.execute(*else_stmt)
                    }
                    LoxValue::Bool(false) => Ok(ControlFlow::Continue(())),
                    _ => Err(RuntimeError::IfConditionMustBeBool),
                }
            }

            Stmt::While { condition_expr, stmt } => {
                loop {
                    self.loop_depth += 1;
                    let value = LoxValue::evaluate(condition_expr.clone(), &self.env)?;

                    match value {
                        LoxValue::Bool(true) => match self.execute(*stmt.clone())? {
                            ControlFlow::Continue(()) => (),
                            ControlFlow::Break(()) => break,
                        },
                        LoxValue::Bool(false) => break,
                        _ => return Err(RuntimeError::WhileConditionMustBeBool),
                    }

                    self.loop_depth -= 1;
                }

                Ok(ControlFlow::Continue(()))
            }

            Stmt::Break => {
                if self.loop_depth == 0 {
                    return Err(RuntimeError::BreakDefinedOutsideWhile);
                }
                Ok(ControlFlow::Break(()))
            }
        }
    }
}

// TODO convert hard codding ast with generated one using parse()
// these tests are for stmt execution
#[cfg(test)]
mod test {
    use super::*;
    use crate::parser::{
        expr::{BinaryOp, Expr},
        stmt::Stmt,
    };

    fn parse(source: &str) -> Ast {
        use crate::parser::Parser;
        use crate::scanner::Scanner;

        let source: Vec<char> = source.chars().collect();
        let mut scanner = Scanner::new(&source);
        let tokens = scanner.tokenize().unwrap();

        Parser::new(tokens).parse().unwrap()
    }

    #[test]
    fn exec_print() {
        // print 10 ;

        let expr = Expr::NumLiter(10.);
        let stmt = Stmt::print(expr);

        let mut interpreter = Interpreter::default();
        let _ = interpreter.execute(stmt).unwrap();

        assert_eq!(interpreter.print_output_raw, "10");
    }

    #[test]
    fn exec_var_decl() {
        // var x = true ;
        // x is true

        let expr = Expr::BoolLiter(true);
        let stmt = Stmt::var_decl("x", expr);

        let mut interpreter = Interpreter::default();
        let _ = interpreter.execute(stmt).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Bool(true))
    }

    #[test]
    fn exec_re_assign() {
        // var x = true; x = false

        let expr = Expr::BoolLiter(true);
        let stmt_1 = Stmt::var_decl("x", expr);

        let expr = Expr::BoolLiter(false);
        let stmt_2 = Stmt::re_assign("x", expr);

        let mut interpreter = Interpreter::default();
        let _ = interpreter.execute(stmt_1).unwrap();
        let _ = interpreter.execute(stmt_2).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Bool(false))
    }

    #[test]
    fn exec_block_shadowing_feature() {
        // var x = false; { var x = true} print x ;
        // x is false

        let mut program_stmts = Vec::new();

        let expr = Expr::BoolLiter(false);
        let enclosing_stmt = Stmt::var_decl("x", expr);
        program_stmts.push(enclosing_stmt);

        let mut block_stmts = Vec::new();
        let expr = Expr::BoolLiter(true);
        let stmt = Stmt::var_decl("x", expr);
        block_stmts.push(stmt);
        let block = Stmt::block(block_stmts);

        program_stmts.push(block);

        let mut interpreter = Interpreter::default();
        interpreter.interpret(program_stmts).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Bool(false))
    }

    #[test]
    fn exec_if() {
        // var x = 0 ; if false {x = 100;} else {-99}
        // x is -99

        let mut stmts = Vec::new();
        let expr = Expr::NumLiter(0.);
        let var_dec_stmt = Stmt::var_decl("x", expr);
        stmts.push(var_dec_stmt);

        let condition_expr = Expr::BoolLiter(false);
        let if_stmt_block = Stmt::re_assign("x", Expr::num_liter(100.));
        let else_stmt = Stmt::re_assign("x", Expr::num_liter(-99.));
        let if_stmt = Stmt::r#if(condition_expr, if_stmt_block, Some(else_stmt));
        stmts.push(if_stmt);

        let mut interpreter = Interpreter::default();
        interpreter.interpret(stmts).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Number(-99.))
    }

    #[test]
    fn exec_while() {
        // var x = 0;\nwhile x < 2 {x = x + 1}\nprint x ;
        // x is 2

        let mut stmts = Vec::new();
        let expr = Expr::NumLiter(0.);
        let var_dec_stmt = Stmt::var_decl("x", expr);
        stmts.push(var_dec_stmt);

        let while_condition = Expr::binary(Expr::ident("x"), BinaryOp::Lt, Expr::num_liter(2.));
        let while_body = Stmt::re_assign(
            "x",
            Expr::binary(Expr::ident("x"), BinaryOp::Add, Expr::num_liter(1.)),
        );
        let while_stmt: Stmt = Stmt::r#while(while_condition, while_body);
        stmts.push(while_stmt);

        let mut interpreter = Interpreter::default();
        interpreter.interpret(stmts).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Number(2.))
    }

    #[test]
    fn exec_while_with_break() {
        // var x = 0;\nwhile x < 10 {x = x + 5; break;}\nprint x ;
        // x is 2

        let mut stmts = Vec::new();
        let expr = Expr::NumLiter(0.);
        let var_dec_stmt = Stmt::var_decl("x", expr);
        stmts.push(var_dec_stmt);

        let while_condition = Expr::binary(Expr::ident("x"), BinaryOp::Lt, Expr::num_liter(10.));
        let block_body = vec![
            Stmt::re_assign(
                "x",
                Expr::binary(Expr::ident("x"), BinaryOp::Add, Expr::num_liter(5.)),
            ),
            Stmt::Break,
        ];
        let block_stmt = Stmt::block(block_body);
        let while_stmt: Stmt = Stmt::r#while(while_condition, block_stmt);
        stmts.push(while_stmt);

        let mut interpreter = Interpreter::default();
        interpreter.interpret(stmts).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Number(5.))
    }

    #[test]
    fn exec_nested_while_loop() {
        let source = "
            var x = 0;
            var y = 0;
            while true {
                x = x + 1;
                while y != 1 {
                    y = y + 1;
                    break;
                }

                if x == 5 {
                    break;
                }
            }
            ";
        let ast = parse(source);

        let mut interpreter = Interpreter::default();
        interpreter.interpret(ast).unwrap();

        let x = interpreter.env.get_var_value("x").unwrap();
        let y = interpreter.env.get_var_value("y").unwrap();

        assert_eq!(*x, LoxValue::Number(5.));
        assert_eq!(*y, LoxValue::Number(1.));
    }

    #[test]
    fn error_exec_if_inside_while_contain_break() {
        /*
        var x = 0;
        var y = 0;
        while true {
            x = x + 1;
            if x == 10 break;
        }

        x should be 10
        */
        let mut stmts = Vec::new();

        stmts.push(Stmt::var_decl("x", Expr::num_liter(0.)));
        stmts.push(Stmt::var_decl("y", Expr::num_liter(0.)));

        let block_body = vec![
            Stmt::re_assign(
                "x",
                Expr::binary(Expr::ident("x"), BinaryOp::Add, Expr::num_liter(1.)),
            ),
            Stmt::r#if(
                Expr::binary(Expr::ident("x"), BinaryOp::EqEq, Expr::num_liter(10.)),
                Stmt::Break,
                None,
            ),
        ];

        let while_body = Stmt::Block(block_body);
        let while_stmt = Stmt::r#while(Expr::bool_liter(true), while_body);

        stmts.push(while_stmt);

        let mut interpreter = Interpreter::default();
        interpreter.interpret(stmts).unwrap();

        let value = interpreter.env.get_var_value("x").unwrap();
        assert_eq!(*value, LoxValue::Number(10.))
    }

    #[test]
    fn error_exec_while_defined_outside_while() {
        // "if true {break;}" -> error
        let if_stmt = Stmt::r#if(Expr::bool_liter(true), Stmt::r#break(), None);
        let mut interpreter = Interpreter::default();
        let error = interpreter.execute(if_stmt);
        assert_eq!(error, Err(RuntimeError::BreakDefinedOutsideWhile))
    }

    #[test]
    fn error_exec_if_condition_must_be_bool() {
        // if "not true" {}

        let condition_expr = Expr::string_liter("not true");
        let stmt = Stmt::block(Vec::new());
        let else_stmt = None;
        let stmt = Stmt::r#if(condition_expr, stmt, else_stmt);

        let mut interpreter = Interpreter::default();
        let exec_error = interpreter.execute(stmt);

        let expect_error = Err(RuntimeError::IfConditionMustBeBool);

        assert_eq!(exec_error, expect_error);
    }
}
