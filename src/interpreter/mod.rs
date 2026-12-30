pub mod environment;
pub mod error;
pub mod eval_expr;
pub mod exec_stmt;
pub mod lox_value;

use environment::Environment;
use lox_value::LoxValue;

#[derive(Default)]
pub struct Interpreter {
    pub env: Environment,
    pub print_output_raw: String,
}

#[derive(Debug, PartialEq)]
pub enum ControlFlow {
    Continue,
    ContinueLoop,
    BreakLoop,
    Return(LoxValue),
}
