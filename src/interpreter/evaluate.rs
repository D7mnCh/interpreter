// TODO: tests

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
        return match expr {
            Expr::NumLiter(liter) => Ok(LoxValue::Number(liter)),
            Expr::StringLiter(liter) => Ok(LoxValue::String(liter)),
            Expr::BoolLiter(liter) => Ok(LoxValue::Bool(liter)),
            Expr::Nil => Ok(LoxValue::Nil),
            Expr::Identifier(token) => env.get_var_value(token.get_lexeme()).cloned(),
            Expr::Unary { op, right } => Self::handle_unary_op(op, right, &env),
            Expr::Binary { left, op, right } => Self::handle_binary_op(left, op, right, &env),
            Expr::Grouping(expr) => LoxValue::evaluate(*expr, &env),
        };
    }

    // NOTE can combine match tuple instead of nested match!
    // NOTE i suggest myself to refectore after building tests
    fn handle_binary_op(
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
        env: &Environment,
    ) -> Result<LoxValue, RuntimeError> {
        // i should begin with left for some reason
        let left = LoxValue::evaluate(*left, &env)?;
        let right = LoxValue::evaluate(*right, &env)?;

        // c0e8c0641a6ea3b5c94887552d2004e4c7ee8970(old impl) i was check LoxValue Type and then
        // extract value from that type in two different functions rather then doing match expr
        match op {
            // handle arithmetic operations
            BinaryOp::Sub => match (left, right) {
                (LoxValue::Number(left), LoxValue::Number(right)) => {
                    Ok(LoxValue::Number(left - right))
                }
                _ => {
                    return Err(RuntimeError::BinaryOpInvalidArithmticOpaeration);
                }
            },
            BinaryOp::Mul => match (left, right) {
                (LoxValue::Number(left), LoxValue::Number(right)) => {
                    Ok(LoxValue::Number(left * right))
                }
                _ => {
                    return Err(RuntimeError::BinaryOpInvalidArithmticOpaeration);
                }
            },

            BinaryOp::Div => match (left, right) {
                (LoxValue::Number(_), LoxValue::Number(right)) if right == 0. => {
                    return Err(RuntimeError::BinaryOpDividedByZero);
                }
                (LoxValue::Number(left), LoxValue::Number(right)) => {
                    Ok(LoxValue::Number(left / right))
                }
                _ => {
                    return Err(RuntimeError::BinaryOpInvalidArithmticOpaeration);
                }
            },
            BinaryOp::Add => match (left, right) {
                (LoxValue::Number(left), LoxValue::Number(right)) => {
                    Ok(LoxValue::Number(left + right))
                }
                (LoxValue::String(left), LoxValue::String(right)) => {
                    Ok(LoxValue::String(left + &right))
                }
                _ => {
                    return Err(RuntimeError::BinaryOpInvalidArithmticOpaeration);
                }
            },

            // handle comparison operations
            BinaryOp::Lt => {
                if matches!(
                    (&left, &right),
                    (LoxValue::String(_), LoxValue::String(_),)
                        | (LoxValue::Number(_), LoxValue::Number(_))
                ) {
                    return Ok(LoxValue::Bool(left < right));
                }
                return Err(RuntimeError::BinaryOpInvalidComparison);
            }
            BinaryOp::Le => {
                if matches!(
                    (&left, &right),
                    (LoxValue::String(_), LoxValue::String(_),)
                        | (LoxValue::Number(_), LoxValue::Number(_))
                ) {
                    return Ok(LoxValue::Bool(left <= right));
                }
                return Err(RuntimeError::BinaryOpInvalidComparison);
            }
            BinaryOp::Gt => {
                if matches!(
                    (&left, &right),
                    (LoxValue::String(_), LoxValue::String(_),)
                        | (LoxValue::Number(_), LoxValue::Number(_))
                ) {
                    return Ok(LoxValue::Bool(left > right));
                }
                return Err(RuntimeError::BinaryOpInvalidComparison);
            }
            BinaryOp::Ge => {
                if matches!(
                    (&left, &right),
                    (LoxValue::String(_), LoxValue::String(_),)
                        | (LoxValue::Number(_), LoxValue::Number(_))
                ) {
                    return Ok(LoxValue::Bool(left >= right));
                }
                return Err(RuntimeError::BinaryOpInvalidComparison);
            }
            BinaryOp::EqEq => {
                if matches!(
                    (&left, &right),
                    (LoxValue::String(_), LoxValue::String(_),)
                        | (LoxValue::Number(_), LoxValue::Number(_))
                        | (LoxValue::Bool(_), LoxValue::Bool(_))
                ) {
                    return Ok(LoxValue::Bool(left == right));
                }
                return Err(RuntimeError::BinaryOpInvalidComparison);
            }
            BinaryOp::Ne => {
                if matches!(
                    (&left, &right),
                    (LoxValue::Bool(_), LoxValue::Bool(_))
                        | (LoxValue::String(_), LoxValue::String(_),)
                        | (LoxValue::Number(_), LoxValue::Number(_))
                ) {
                    return Ok(LoxValue::Bool(left != right));
                }
                return Err(RuntimeError::BinaryOpInvalidComparison);
            }

            // logical binary operations
            BinaryOp::And => match (left, right) {
                (LoxValue::Bool(left), LoxValue::Bool(right)) => Ok(LoxValue::Bool(left && right)),
                _ => return Err(RuntimeError::BinaryOpOperandsMustBeBool),
            },
            BinaryOp::Or => match (left, right) {
                (LoxValue::Bool(left), LoxValue::Bool(right)) => Ok(LoxValue::Bool(left || right)),
                _ => return Err(RuntimeError::BinaryOpOperandsMustBeBool),
            },
        }
    }

    fn handle_unary_op(
        op: UnaryOp,
        right: Box<Expr>,
        env: &Environment,
    ) -> Result<LoxValue, RuntimeError> {
        let right = LoxValue::evaluate(*right, &env)?;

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
            LoxValue::String(liter) => format!("{liter}"),
            LoxValue::Bool(liter) => format!("{liter}"),
            LoxValue::Nil => format!("Nil"),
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
        let value = LoxValue::evaluate(expr, &env).unwrap();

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
        use crate::scanner::token::{Token, TokenType};

        let mut env = Environment::default();
        env.define_var("x", LoxValue::Number(10.));
        let token = Token::new(TokenType::Identifier, "x", 1, 1);
        let expr = Expr::Identifier(token);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Number(10.);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_unary_number() {
        // -, 99 -> -99

        let env = Environment::default();
        let (op, right) = (UnaryOp::Neg, Expr::NumLiter(99.));
        let expr = Expr::unary(op, right);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Number(-99.);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_binary_number() {
        // 0 > -1 -> true

        let env = Environment::default();
        let (left, op, right) = (Expr::NumLiter(0.), BinaryOp::Gt, Expr::NumLiter(-1.));
        let expr = Expr::binary(left, op, right);
        let value = LoxValue::evaluate(expr, &env).unwrap();

        let expect_value = LoxValue::Bool(true);

        assert_eq!(value, expect_value);
    }

    #[test]
    fn eval_lox_binary_cmp_strings() {
        // "hi" == "pp" -> true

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
        // "he" + "llo" -> "hello"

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
        // (1 + 2) * 3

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
    fn binary_op_invalid_arithmtic_opaeration() {
        // false + 1 -> error

        let env = Environment::default();
        let (left, op, right) = (Expr::bool_liter(false), BinaryOp::Add, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpInvalidArithmticOpaeration);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn binary_op_invalid_comparison() {
        // "Hello" > 1 -> error

        let env = Environment::default();
        let (left, op, right) = (Expr::string_liter("Hello"), BinaryOp::Gt, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpInvalidComparison);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn binary_op_divided_by_zero() {
        // 100/0 -> error

        let env = Environment::default();
        let (left, op, right) = (Expr::num_liter(100.), BinaryOp::Div, Expr::num_liter(0.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpDividedByZero);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn binary_op_and_operands_must_be_bool() {
        // true && 1 -> error
        // same as having ||

        let env = Environment::default();
        let (left, op, right) = (Expr::bool_liter(true), BinaryOp::And, Expr::num_liter(1.));
        let expr = Expr::binary(left, op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::BinaryOpOperandsMustBeBool);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn unary_op_invalid_number() {
        // -, "hack" -> error

        let env = Environment::default();
        let (op, right) = (UnaryOp::Neg, Expr::string_liter("hack"));
        let expr = Expr::unary(op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::UnaryOpMustBeNumber);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn unary_op_must_be_bool() {
        // !, 1 -> error

        let env = Environment::default();
        let (op, right) = (UnaryOp::Not, Expr::num_liter(1.));
        let expr = Expr::unary(op, right);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::UnaryOpMustBeBool);

        assert_eq!(eval_error, expect_error);
    }

    #[test]
    fn variable_undeclared() {
        use crate::scanner::token::{Token, TokenType};

        let env = Environment::default(); // doesn't store any
        let token = Token::new(TokenType::Identifier, "x", 1, 1);
        let expr = Expr::Identifier(token);
        let eval_error = LoxValue::evaluate(expr, &env);

        let expect_error = Err(RuntimeError::VariableUndeclared);

        assert_eq!(eval_error, expect_error);
    }
}
