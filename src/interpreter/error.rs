// TODO: Metadata
#[derive(Debug, PartialEq)]
pub enum RuntimeError {
    BinaryOpInvalidArithmticOpaeration,
    BinaryOpInvalidComparison,
    BinaryOpDividedByZero,
    BinaryOpOperandsMustBeBool,

    UnaryOpMustBeNumber,
    UnaryOpMustBeBool,

    VariableUndeclared,

    IfConditionMustBeBool,
    WhileConditionMustBeBool,

    FunctionCallNameNotValid,
    FunctionNotDefined,
    FunctionCallArityNotValid,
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
            RuntimeError::UnaryOpMustBeNumber => {
                eprintln!("[Runtime Error]: Expected numbers")
            }
            RuntimeError::UnaryOpMustBeBool => {
                eprintln!("[Runtime Error]: Expected bool")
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
            RuntimeError::IfConditionMustBeBool => {
                eprintln!("[Runtime Error]: Invalid if condition, condition must be bool")
            }
            RuntimeError::WhileConditionMustBeBool => {
                eprintln!("[Runtime Error]: Invalid While condition, condition must be bool")
            }
            RuntimeError::FunctionCallNameNotValid => {
                eprintln!("[Runtime Error]: function call name not valid")
            }
            RuntimeError::FunctionNotDefined => {
                eprintln!("[Runtime Error]: function not defined")
            }
            RuntimeError::FunctionCallArityNotValid => {
                eprintln!("[Runtime Error]: function args is too many or too few")
            }
        }
    }
}
