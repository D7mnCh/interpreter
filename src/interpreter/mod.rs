// TODO exec mod and eval mod
pub mod environment;
mod error;
pub mod lox_value;

use crate::parser::{
    Ast,
    expr::{BinaryOp, Expr, UnaryOp},
    stmt::Stmt,
};
use environment::Environment;
use error::RuntimeError;
use lox_value::LoxValue;

use std::ops::ControlFlow;

#[derive(Default)]
pub struct Interpreter {
    pub env: Environment,
    pub print_output_raw: String,
}

impl Interpreter {
    pub fn evaluate(&mut self, expr: Expr) -> Result<LoxValue, RuntimeError> {
        match expr {
            Expr::NumLiter(liter) => Ok(LoxValue::Number(liter)),
            Expr::StringLiter(liter) => Ok(LoxValue::String(liter)),
            Expr::BoolLiter(liter) => Ok(LoxValue::Bool(liter)),
            Expr::Nil => Ok(LoxValue::Nil),
            Expr::Identifier(ident) => self.env.get_var_value(&ident).cloned(),
            Expr::Unary { op, right } => self.handle_unary_op_eval(op, *right),
            Expr::Binary { left, op, right } => self.handle_binary_op_eval(*left, op, *right),
            Expr::Grouping(expr) => self.evaluate(*expr),
            Expr::FuncCall { expr, args } => self.handle_function_call_eval(*expr, args),
        }
    }

    fn handle_function_call_eval(
        &mut self,
        expr: Expr,
        args: Vec<Expr>,
    ) -> Result<LoxValue, RuntimeError> {
        match expr {
            Expr::Identifier(ident) => {
                let func_info = self.env.get_func_info(&ident)?;

                if args.len() != func_info.args_name.len() {
                    return Err(RuntimeError::FunctionCallArityNotValid);
                }

                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.evaluate(arg)?)
                }

                let prev_env = self.env.clone();
                self.env = Environment::new_scope(prev_env);
                for (arg_name, eval_arg) in func_info.args_name.iter().zip(eval_args) {
                    self.env.define_var(arg_name, eval_arg);
                }

                let control_flow = self.execute(func_info.body)?;
                let return_value = match control_flow {
                    ControlFlow::Break(lv) => lv,
                    ControlFlow::Continue(lv) => lv,
                };

                self.env = *self
                    .env
                    .enclosing
                    .take()
                    .expect("should have enclosing environment on current env");

                Ok(return_value)
            }
            _ => Err(RuntimeError::FunctionCallNameNotValid),
        }
    }

    fn handle_binary_op_eval(
        &mut self,
        left: Expr,
        op: BinaryOp,
        right: Expr,
    ) -> Result<LoxValue, RuntimeError> {
        // i should begin with left for some reason
        let left = self.evaluate(left)?;
        let right = self.evaluate(right)?;

        match (left, op, right) {
            // handle arithmetic operations
            (LoxValue::Number(left), BinaryOp::Sub, LoxValue::Number(right)) => {
                Ok(LoxValue::Number(left - right))
            }
            (LoxValue::Number(left), BinaryOp::Add, LoxValue::Number(right)) => {
                Ok(LoxValue::Number(left + right))
            }
            (LoxValue::String(left), BinaryOp::Add, LoxValue::String(right)) => {
                Ok(LoxValue::String(left + &right))
            }
            (LoxValue::Number(left), BinaryOp::Mul, LoxValue::Number(right)) => {
                Ok(LoxValue::Number(left * right))
            }
            (LoxValue::Number(_), BinaryOp::Div, LoxValue::Number(0.)) => {
                Err(RuntimeError::BinaryOpDividedByZero)
            }
            (LoxValue::Number(left), BinaryOp::Div, LoxValue::Number(right)) => {
                Ok(LoxValue::Number(left / right))
            }
            (_, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div, _) => {
                Err(RuntimeError::BinaryOpInvalidArithmticOpaeration)
            }

            // handle comparison operations
            (LoxValue::String(left), BinaryOp::Lt, LoxValue::String(right)) => {
                Ok(LoxValue::Bool(left < right))
            }
            (LoxValue::Number(left), BinaryOp::Lt, LoxValue::Number(right)) => {
                Ok(LoxValue::Bool(left < right))
            }
            (LoxValue::String(left), BinaryOp::Le, LoxValue::String(right)) => {
                Ok(LoxValue::Bool(left <= right))
            }
            (LoxValue::Number(left), BinaryOp::Le, LoxValue::Number(right)) => {
                Ok(LoxValue::Bool(left <= right))
            }
            (LoxValue::String(left), BinaryOp::Gt, LoxValue::String(right)) => {
                Ok(LoxValue::Bool(left > right))
            }
            (LoxValue::Number(left), BinaryOp::Gt, LoxValue::Number(right)) => {
                Ok(LoxValue::Bool(left > right))
            }
            (LoxValue::String(left), BinaryOp::Ge, LoxValue::String(right)) => {
                Ok(LoxValue::Bool(left >= right))
            }
            (LoxValue::Number(left), BinaryOp::Ge, LoxValue::Number(right)) => {
                Ok(LoxValue::Bool(left >= right))
            }
            (LoxValue::String(left), BinaryOp::EqEq, LoxValue::String(right)) => {
                Ok(LoxValue::Bool(left == right))
            }
            (LoxValue::Number(left), BinaryOp::EqEq, LoxValue::Number(right)) => {
                Ok(LoxValue::Bool(left == right))
            }
            (LoxValue::Bool(left), BinaryOp::EqEq, LoxValue::Bool(right)) => {
                Ok(LoxValue::Bool(left == right))
            }
            (LoxValue::String(left), BinaryOp::Ne, LoxValue::String(right)) => {
                Ok(LoxValue::Bool(left != right))
            }
            (LoxValue::Number(left), BinaryOp::Ne, LoxValue::Number(right)) => {
                Ok(LoxValue::Bool(left != right))
            }
            (LoxValue::Bool(left), BinaryOp::Ne, LoxValue::Bool(right)) => {
                Ok(LoxValue::Bool(left != right))
            }
            (
                _,
                BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge
                | BinaryOp::EqEq
                | BinaryOp::Ne,
                _,
            ) => Err(RuntimeError::BinaryOpInvalidComparison),

            // logical binary operations
            (LoxValue::Bool(left), BinaryOp::And, LoxValue::Bool(right)) => {
                Ok(LoxValue::Bool(left && right))
            }
            (LoxValue::Bool(left), BinaryOp::Or, LoxValue::Bool(right)) => {
                Ok(LoxValue::Bool(left || right))
            }
            (_, BinaryOp::And | BinaryOp::Or, _) => Err(RuntimeError::BinaryOpOperandsMustBeBool),
        }
    }

    fn handle_unary_op_eval(&mut self, op: UnaryOp, right: Expr) -> Result<LoxValue, RuntimeError> {
        let right = self.evaluate(right)?;

        match (op, right) {
            (UnaryOp::Neg, LoxValue::Number(value)) => Ok(LoxValue::Number(-value)),
            (UnaryOp::Neg, _) => Err(RuntimeError::UnaryOpMustBeNumber),

            (UnaryOp::Not, LoxValue::Bool(value)) => Ok(LoxValue::Bool(!value)),
            (UnaryOp::Not, _) => Err(RuntimeError::UnaryOpMustBeBool),
        }
    }
}

impl Interpreter {
    // program rule
    pub fn interpret(&mut self, statements: Ast) -> Result<(), RuntimeError> {
        for statement in statements {
            let _ = self.execute(statement)?;
        }
        Ok(())
    }

    fn execute(&mut self, stmt: Stmt) -> Result<ControlFlow<LoxValue, LoxValue>, RuntimeError> {
        match stmt {
            Stmt::Block(stmts) => {
                // snapshot current env cuz self.env will be child env, after the block
                // finish, the parent of self.env will be current env using prev_env.
                // the child will be at the top(begin with him), and the grand parent
                // will be all the way down the struct. (linked list impl)
                let prev_env = self.env.clone();
                self.env = Environment::new_scope(prev_env);

                let mut flow = ControlFlow::Continue(LoxValue::Nil);
                for stmt in stmts {
                    let check_flow = self.execute(stmt)?;
                    if check_flow == ControlFlow::Break(LoxValue::Nil) {
                        flow = check_flow;
                    } else if matches!(check_flow, ControlFlow::Break(_)) {
                        flow = check_flow;
                        break;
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
                let expr = self.evaluate(expr)?;
                self.print_output_raw = expr.pretty();
                println!("{}", self.print_output_raw);
                Ok(ControlFlow::Continue(LoxValue::Nil))
            }

            Stmt::VarDecl { var_name, expr } => {
                let expr = self.evaluate(expr)?;
                self.env.define_var(&var_name, expr);
                Ok(ControlFlow::Continue(LoxValue::Nil))
            }

            Stmt::ReAssing { var_name, expr } => {
                let expr = self.evaluate(expr)?;
                let expr_old = self.env.get_mut_var_value(&var_name)?;
                *expr_old = expr;
                Ok(ControlFlow::Continue(LoxValue::Nil))
            }

            Stmt::If { condition_expr, stmt, else_stmt } => {
                let condition_value = self.evaluate(condition_expr)?;
                match condition_value {
                    LoxValue::Bool(true) => self.execute(*stmt),
                    LoxValue::Bool(false) if let Some(else_stmt) = else_stmt => {
                        self.execute(*else_stmt)
                    }
                    LoxValue::Bool(false) => Ok(ControlFlow::Continue(LoxValue::Nil)),
                    _ => Err(RuntimeError::IfConditionMustBeBool),
                }
            }

            Stmt::While { condition_expr, stmt } => {
                loop {
                    let value = self.evaluate(condition_expr.clone())?;

                    match value {
                        LoxValue::Bool(true) => match self.execute(*stmt.clone())? {
                            ControlFlow::Continue(_) => (),
                            ControlFlow::Break(_) => break,
                        },
                        LoxValue::Bool(false) => break,
                        _ => return Err(RuntimeError::WhileConditionMustBeBool),
                    }
                }

                Ok(ControlFlow::Continue(LoxValue::Nil))
            }

            Stmt::Break => Ok(ControlFlow::Break(LoxValue::Nil)),

            Stmt::FuncDecl { name, params, body } => {
                self.env.define_func(name, params, *body);
                Ok(ControlFlow::Continue(LoxValue::Nil))
            }

            Stmt::Return(expr) => Ok(ControlFlow::Break(self.evaluate(expr)?)),
        }
    }
}

// these tests for expr evaluation and not for stmt execution
#[cfg(test)]
mod eval_tests {
    use super::*;
    use super::{Environment, Interpreter, error::RuntimeError};
    use crate::parser::expr::Expr;
    use crate::parser::expr::{BinaryOp, UnaryOp};

    fn assert_eval(expr: Expr, expected: LoxValue) {
        let mut interpreter = Interpreter::default();
        let value = interpreter.evaluate(expr).unwrap();

        assert_eq!(value, expected);
    }

    fn assert_eval_error(expr: Expr, expected_error: RuntimeError) {
        let mut interpreter = Interpreter::default();
        let error = interpreter.evaluate(expr);

        assert_eq!(error, Err(expected_error));
    }

    fn assert_eval_with_env(expr: Expr, expected: LoxValue, env: Environment) {
        let mut interpreter = Interpreter { env, ..Default::default() };
        let value = interpreter.evaluate(expr).unwrap();

        assert_eq!(value, expected);
    }

    #[test]
    fn eval_lox_num() {
        let expr = Expr::NumLiter(10.);
        let expect_value = LoxValue::Number(10.);

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_string() {
        let expr = Expr::StringLiter("Hello".to_owned());
        let expect_value = LoxValue::String("Hello".to_owned());

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_bool() {
        let expr = Expr::BoolLiter(false);
        let expect_value = LoxValue::Bool(false);

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_nil() {
        let expr = Expr::Nil;
        let expect_value = LoxValue::Nil;

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_ident_stores_number() {
        let mut env = Environment::default();
        env.define_var("x", LoxValue::Number(10.));

        let expr = Expr::ident("x");
        let expect_value = LoxValue::Number(10.);

        assert_eval_with_env(expr, expect_value, env);
    }

    #[test]
    fn eval_lox_unary_number() {
        // "-99" -> -99 (number instead of unaryOp)

        let (op, right) = (UnaryOp::Neg, Expr::NumLiter(99.));
        let expr = Expr::unary(op, right);
        let expect_value = LoxValue::Number(-99.);

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_binary_number() {
        // "0 > -1" -> true

        let (left, op, right) = (Expr::NumLiter(0.), BinaryOp::Gt, Expr::NumLiter(-1.));
        let expr = Expr::binary(left, op, right);
        let expect_value = LoxValue::Bool(true);

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_binary_cmp_strings() {
        // " "hi" == "pp" " -> true

        let (left, op, right) =
            (Expr::string_liter("hi"), BinaryOp::EqEq, Expr::string_liter("pp"));
        let expr = Expr::binary(left, op, right);
        let expect_value = LoxValue::Bool(false);

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_binary_add_strings() {
        // " "he" + "llo" " -> "hello"

        let (left, op, right) =
            (Expr::string_liter("he"), BinaryOp::Add, Expr::string_liter("llo"));
        let expr = Expr::binary(left, op, right);
        let expect_value = LoxValue::String("hello".to_owned());

        assert_eval(expr, expect_value);
    }

    #[test]
    fn eval_lox_group() {
        // " (1 + 2) * 3 "

        // (1 + 2)
        let (left, op, right) = (Expr::NumLiter(1.), BinaryOp::Add, Expr::NumLiter(2.));
        let expr_add = Expr::binary(left, op, right);
        let expr_group = Expr::grouping(expr_add);
        // .. * 3
        let (left, op, right) = (expr_group, BinaryOp::Mul, Expr::NumLiter(3.));
        let expr = Expr::binary(left, op, right);

        let expect_value = LoxValue::Number(9.);

        assert_eval(expr, expect_value);
    }

    #[test]
    fn error_eval_binary_op_invalid_arithmtic_opaeration() {
        // " "false + 1" " -> error

        let (left, op, right) = (Expr::bool_liter(false), BinaryOp::Add, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let expect_error = RuntimeError::BinaryOpInvalidArithmticOpaeration;

        assert_eval_error(expr, expect_error);
    }

    #[test]
    fn error_eval_binary_op_invalid_comparison() {
        // " "Hello" > 1 " -> error

        let (left, op, right) = (Expr::string_liter("Hello"), BinaryOp::Gt, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let expect_error = RuntimeError::BinaryOpInvalidComparison;

        assert_eval_error(expr, expect_error);
    }

    #[test]
    fn error_eval_binary_op_divided_by_zero() {
        // " 100/0 " -> error

        let (left, op, right) = (Expr::num_liter(100.), BinaryOp::Div, Expr::num_liter(0.));
        let expr = Expr::binary(left, op, right);
        let expect_error = RuntimeError::BinaryOpDividedByZero;

        assert_eval_error(expr, expect_error);
    }

    #[test]
    fn error_eval_binary_op_and_operands_must_be_bool() {
        // " true && 1 " -> error
        // same as having ||

        let (left, op, right) = (Expr::bool_liter(true), BinaryOp::And, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let expect_error = RuntimeError::BinaryOpOperandsMustBeBool;

        assert_eval_error(expr, expect_error);
    }

    #[test]
    fn error_eval_unary_op_invalid_number() {
        // " -"hack" " -> error

        let (op, right) = (UnaryOp::Neg, Expr::string_liter("hack"));
        let expr = Expr::unary(op, right);
        let expect_error = RuntimeError::UnaryOpMustBeNumber;

        assert_eval_error(expr, expect_error);
    }

    #[test]
    fn error_eval_unary_op_must_be_bool() {
        // "!1" -> error

        let (op, right) = (UnaryOp::Not, Expr::num_liter(1.));
        let expr = Expr::unary(op, right);
        let expect_error = RuntimeError::UnaryOpMustBeBool;

        assert_eval_error(expr, expect_error);
    }

    #[test]
    fn error_eval_variable_undeclared() {
        // "print x ;" -> error, where x come from ?

        let expr = Expr::ident("x");
        let expect_error = RuntimeError::VariableUndeclared;

        assert_eval_error(expr, expect_error);
    }
}

// TODO convert hard codding ast with generated one using parse()
// these tests are for stmt execution
#[cfg(test)]
mod exec_test {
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

    // TODO port it to parser
    // #[test]
    // fn error_exec_while_defined_outside_while() {
    //     // "if true {break;}" -> error
    //     let if_stmt = Stmt::r#if(Expr::bool_liter(true), Stmt::r#break(), None);
    //     let mut interpreter = Interpreter::default();
    //     let error = interpreter.execute(if_stmt);
    //     assert_eq!(error, Err(RuntimeError::BreakDefinedOutsideWhile))
    // }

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
