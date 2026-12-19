// TODO: Metadata
#[derive(Debug)]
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
