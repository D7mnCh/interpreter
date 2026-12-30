use super::Interpreter;
use super::environment::Environment;
use super::error::RuntimeError;
use super::lox_value::LoxValue;
use crate::parser::expr::{BinaryOp, Expr, UnaryOp};

use std::ops::ControlFlow;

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
                    ControlFlow::Continue(_) => LoxValue::Nil,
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
// these tests for expr evaluation and not for stmt execution
#[cfg(test)]
mod tests {
    use super::*;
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
