// TODO use custom ControlFlow
pub mod environment;
pub mod error;
pub mod eval_expr;
pub mod exec_stmt;
pub mod lox_value;

use environment::Environment;

#[derive(Default)]
pub struct Interpreter {
    pub env: Environment,
    pub print_output_raw: String,
}
