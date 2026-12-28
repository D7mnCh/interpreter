#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum LoxValue {
    Number(f32),
    String(String),
    Bool(bool),
    Nil,
}

impl LoxValue {
    pub fn pretty(&self) -> String {
        match self {
            LoxValue::Number(liter) => format!("{liter}"),
            LoxValue::String(liter) => liter.to_owned(),
            LoxValue::Bool(liter) => format!("{liter}"),
            LoxValue::Nil => "Nil".to_owned(),
        }
    }
}
