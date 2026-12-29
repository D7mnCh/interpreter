pub mod environment;
pub mod error;
pub mod lox_value;
pub mod eval_expr;
pub mod exec_stmt;

use environment::Environment;

#[derive(Default)]
pub struct Interpreter {
    pub env: Environment,
    pub print_output_raw: String,
}
