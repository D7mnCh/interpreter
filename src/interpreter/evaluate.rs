use super::{environment::Environment, error::RuntimeError};
use crate::parser::expr::{BinaryOp, Expr, UnaryOp};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum LoxValue {
    Number(f32),
    String(String),
    Bool(bool),
    Nil,
}

impl LoxValue {
    /*
    - evaluate() function produce a value from an expr, you'll return the type of that value,
    that type is one of lox's 4 types(number,string,bool,nil), so make an enum that represent
    one of those 4 types, else runtime error
    */
    pub fn evaluate(expr: Expr, env: &Environment) -> Result<LoxValue, RuntimeError> {
        match expr {
            Expr::NumLiter(liter) => Ok(LoxValue::Number(liter)),
            Expr::StringLiter(liter) => Ok(LoxValue::String(liter)),
            Expr::BoolLiter(liter) => Ok(LoxValue::Bool(liter)),
            Expr::Nil => Ok(LoxValue::Nil),
            Expr::Identifier(ident) => env.get_var_value(&ident).cloned(),
            Expr::Unary { op, right } => Self::handle_unary_op(op, *right, env),
            Expr::Binary { left, op, right } => Self::handle_binary_op(*left, op, *right, env),
            Expr::Grouping(expr) => LoxValue::evaluate(*expr, env),
        }
    }

    fn handle_binary_op(
        left: Expr,
        op: BinaryOp,
        right: Expr,
        env: &Environment,
    ) -> Result<LoxValue, RuntimeError> {
        // i should begin with left for some reason
        let left = LoxValue::evaluate(left, env)?;
        let right = LoxValue::evaluate(right, env)?;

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

    fn handle_unary_op(
        op: UnaryOp,
        right: Expr,
        env: &Environment,
    ) -> Result<LoxValue, RuntimeError> {
        let right = LoxValue::evaluate(right, env)?;

        match (op, right) {
            (UnaryOp::Neg, LoxValue::Number(value)) => Ok(LoxValue::Number(-value)),
            (UnaryOp::Neg, _) => Err(RuntimeError::UnaryOpMustBeNumber),

            (UnaryOp::Not, LoxValue::Bool(value)) => Ok(LoxValue::Bool(!value)),
            (UnaryOp::Not, _) => Err(RuntimeError::UnaryOpMustBeBool),
        }
    }
}

impl LoxValue {
    pub fn pretty(&self) -> String {
        match self {
            LoxValue::Number(liter) => format!("{liter}"),
            LoxValue::String(liter) => liter.to_owned(),
            LoxValue::Bool(liter) => format!("{liter}"),
            LoxValue::Nil => "Nil".to_owned(),
        }
    }
}

// these tests for expr evaluation and not for stmt execution
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::expr::Expr;

    // TODO use to remove repetition
    fn _assert_eval(expr: Expr, expected: LoxValue) {
        let env = Environment::default();
        let value = LoxValue::evaluate(expr, &env).unwrap();

        assert_eq!(value, expected);
    }

    // TODO use to remove repetition
    fn _assert_eval_with_env(expr: Expr, expected: LoxValue, env: &Environment) {
        let value = LoxValue::evaluate(expr, env).unwrap();

        assert_eq!(value, expected);
    }

    #[test]
    fn eval_lox_num() {
        let env = Environment::default();
        let expr = Expr::NumLiter(10.);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Number(10.);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_string() {
        let env = Environment::default();
        let expr = Expr::StringLiter("Hello".to_owned());
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::String("Hello".to_owned());

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_bool() {
        let env = Environment::default();
        let expr = Expr::BoolLiter(false);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Bool(false);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_nil() {
        let env = Environment::default();
        let expr = Expr::Nil;
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Nil;

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_ident_stores_number() {
        let mut env = Environment::default();
        env.define_var("x", LoxValue::Number(10.));
        let expr = Expr::ident("x");
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Number(10.);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_unary_number() {
        // "-99" -> -99 (number instead of unaryOp)

        let env = Environment::default();
        let (op, right) = (UnaryOp::Neg, Expr::NumLiter(99.));
        let expr = Expr::unary(op, right);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Number(-99.);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_binary_number() {
        // "0 > -1" -> true

        let env = Environment::default();
        let (left, op, right) = (Expr::NumLiter(0.), BinaryOp::Gt, Expr::NumLiter(-1.));
        let expr = Expr::binary(left, op, right);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Bool(true);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_binary_cmp_strings() {
        // " "hi" == "pp" " -> true

        let env = Environment::default();
        let (left, op, right) =
            (Expr::string_liter("hi"), BinaryOp::EqEq, Expr::string_liter("pp"));
        let expr = Expr::binary(left, op, right);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Bool(false);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_binary_add_strings() {
        // " "he" + "llo" " -> "hello"

        let env = Environment::default();
        let (left, op, right) =
            (Expr::string_liter("he"), BinaryOp::Add, Expr::string_liter("llo"));
        let expr = Expr::binary(left, op, right);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::String("hello".to_owned());

        assert_eq!(value, expect_value);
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

        let env = Environment::default();
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Number(9.);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn error_eval_binary_op_invalid_arithmtic_opaeration() {
        // " "false + 1" " -> error

        let env = Environment::default();
        let (left, op, right) = (Expr::bool_liter(false), BinaryOp::Add, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpInvalidArithmticOpaeration);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn error_eval_binary_op_invalid_comparison() {
        // " "Hello" > 1 " -> error

        let env = Environment::default();
        let (left, op, right) = (Expr::string_liter("Hello"), BinaryOp::Gt, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpInvalidComparison);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn error_eval_binary_op_divided_by_zero() {
        // " 100/0 " -> error

        let env = Environment::default();
        let (left, op, right) = (Expr::num_liter(100.), BinaryOp::Div, Expr::num_liter(0.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpDividedByZero);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn error_eval_binary_op_and_operands_must_be_bool() {
        // " true && 1 " -> error
        // same as having ||

        let env = Environment::default();
        let (left, op, right) = (Expr::bool_liter(true), BinaryOp::And, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpOperandsMustBeBool);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn error_eval_unary_op_invalid_number() {
        // " -"hack" " -> error

        let env = Environment::default();
        let (op, right) = (UnaryOp::Neg, Expr::string_liter("hack"));
        let expr = Expr::unary(op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::UnaryOpMustBeNumber);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn error_eval_unary_op_must_be_bool() {
        // "!1" -> error

        let env = Environment::default();
        let (op, right) = (UnaryOp::Not, Expr::num_liter(1.));
        let expr = Expr::unary(op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::UnaryOpMustBeBool);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn error_eval_variable_undeclared() {
        // "print x ;" -> error, where x come from ?

        let env = Environment::default(); // doesn't store any
        let expr = Expr::ident("x");
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::VariableUndeclared);

        assert_eq!(eval_error, expect_error);
    }
}
