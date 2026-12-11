use super::{error::RuntimeError, evaluate::LoxValue};
use std::collections::HashMap;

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
