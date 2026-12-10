// TODO: tests

use crate::ast::expr::{BinaryOp, Expr, UnaryOp};
use std::collections::HashMap;

// TODO: give info for debug
pub enum RuntimeError {
    BinaryOpInvalidArithmticOpaeration,
    BinaryOpInvalidComparison,
    BinaryOpDividedByZero,
    BinaryOpMustBothBeBool,
    BinaryOpOperandsMustBeBool,

    UnaryOpInvalidNumber,
    UnaryOpMustBeBool,

    VariableUndeclared,

    InvalidIfCondition,
}

impl RuntimeError {
    pub fn report(&self) {
        match self {
            RuntimeError::BinaryOpInvalidArithmticOpaeration => {
                eprintln!("[Runtime Error]: Invalid arithmetic operation")
            }
            RuntimeError::BinaryOpDividedByZero => {
                eprintln!("[Runtime Error]: Diveded by zero")
            }
            RuntimeError::UnaryOpInvalidNumber => {
                eprintln!("[Runtime Error]: Expected numbers")
            }
            RuntimeError::UnaryOpMustBeBool => {
                eprintln!("[Runtime Error]: Expected bool")
            }
            RuntimeError::BinaryOpMustBothBeBool => {
                eprintln!("[Runtime Error]: Expected both to be bool")
            }
            RuntimeError::BinaryOpInvalidComparison => {
                eprintln!("[Runtime Error]: Invalid comparison")
            }
            RuntimeError::BinaryOpOperandsMustBeBool => {
                eprintln!("[Runtime Error]: Operands must evaluate to bool")
            }
            RuntimeError::VariableUndeclared => {
                eprintln!("[Runtime Error]: Try of use of undeclared variable")
            }
            RuntimeError::InvalidIfCondition => {
                eprintln!("[Runtime Error]: Invalid if condition")
            }
        }
    }
}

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

#[derive(Debug, Default, Clone)]
pub struct Environment {
    // envirnomet should use lox value cuz used in a runtime context
    pub vars: HashMap<String, LoxValue>,
    // child take ownership for a bit and then return it back after getted deconstructed
    pub enclosing: Option<Box<Environment>>,
}

impl Environment {
    pub fn new_scope_enclosing(enclosing: Environment) -> Self {
        Self { vars: HashMap::new(), enclosing: Some(Box::new(enclosing)) }
    }

    pub fn define_var(&mut self, var_name: &str, expr: LoxValue) {
        self.vars.insert(String::from(var_name), expr);
    }

    pub fn get_var_value(&self, var_name: &str) -> Result<&LoxValue, RuntimeError> {
        self.vars
            .get(var_name)
            .or_else(|| {
                self.enclosing.as_ref().and_then(|enclosing| enclosing.get_var_value(var_name).ok())
            })
            .ok_or(RuntimeError::VariableUndeclared)
    }

    pub fn get_mut_var_value(&mut self, var_name: &str) -> Result<&mut LoxValue, RuntimeError> {
        self.vars
            .get_mut(var_name)
            .or_else(|| {
                self.enclosing.as_mut().and_then(|env| env.get_mut_var_value(var_name).ok())
            })
            .ok_or(RuntimeError::VariableUndeclared)
    }
}
