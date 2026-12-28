use super::{error::RuntimeError, lox_value::LoxValue};
use crate::parser::stmt::Stmt;
use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct FuncInfo {
    pub name: String,
    pub args_name: Vec<String>,
    pub body: Stmt = Stmt::Block(Vec::new()),
}

#[derive(Debug, Default, Clone)]
// Environment "only" manage ident bindings and also their scopes
pub struct Environment {
    // envirnomet should use lox value cuz used in a runtime context
    pub vars: HashMap<String, LoxValue>,
    pub functions: Vec<FuncInfo>,
    pub enclosing: Option<Box<Environment>>,
}

impl Environment {
    pub fn new_scope(enclosing: Environment) -> Self {
        Self { vars: HashMap::new(), enclosing: Some(Box::new(enclosing)), functions: Vec::new() }
    }

    pub fn define_func(&mut self, name: String, args_name: Vec<String>, body: Stmt) {
        let func_info = FuncInfo { name, args_name, body };
        self.functions.push(func_info);
    }

    pub fn get_func_info(&self, func_name: &str) -> Result<FuncInfo, RuntimeError> {
        for func_info in &self.functions {
            if func_info.name == func_name {
                return Ok(func_info.clone());
            }
        }
        let Some(func_info) =
            self.enclosing.as_ref().and_then(|enclosing| enclosing.get_func_info(func_name).ok())
        else {
            return Err(RuntimeError::FunctionCallNameNotValid);
        };
        Ok(func_info)

        // self.functions.get(func_name)
        //     .or_else(||{
        //         self.enclosing.as_ref().and_then(|enclosing| enclosing.get_func_name(func_name).ok())
        //     })
        //     .ok_or(RuntimeError::FunctionCallNameNotValid)
    }

    pub fn define_var(&mut self, var_name: &str, lox_value: LoxValue) {
        self.vars.insert(String::from(var_name), lox_value);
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
