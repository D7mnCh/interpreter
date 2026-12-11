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

    fn handle_binary_op(
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
        env: &Environment,
    ) -> Result<LoxValue, RuntimeError> {
        // i should begin with left for some reason
        let left = LoxValue::evaluate(*left, &env)?;
        let right = LoxValue::evaluate(*right, &env)?;

        /*
        i was checking l and r on a separate function, and extract in another function
        that leads to unnessesery unreachable!() (cuz used two match expr), and the extraction
        function is useless cuz i did the extraction of enum's variant value in other function rather
        then in place (like what -.-)
        */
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

        match op {
            UnaryOp::Neg => match right {
                LoxValue::Number(value) => Ok(LoxValue::Number(-value)),
                _ => Err(RuntimeError::UnaryOpInvalidNumber),
            },

            UnaryOp::Not => match right {
                LoxValue::Bool(value) => Ok(LoxValue::Bool(!value)),
                _ => Err(RuntimeError::UnaryOpMustBeBool),
            },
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
