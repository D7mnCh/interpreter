use crate::scanner::token::{Token, TokenType};

#[derive(Debug)]
pub enum ParseError {
    ExpectedExpr { found: Token },
    // NOTE maybe turn this variant into multiple one for custom msgs?
    ExpectedToken { expected: TokenType, found: Token },
    // NOTE give more info, or seperate to multiple variants
    InvalidStmt { line: usize },
}

impl ParseError {
    pub fn at_which_line(&self, token: &Token) -> String {
        let token_type = token.get_token_type();
        if token_type == TokenType::Eof {
            format!("Line {} at end", token.get_line(),)
        } else {
            format!("Line [{}:{}]", token.get_line(), token.get_lexeme_pos_current_line(),)
        }
    }

    pub fn report(&self) {
        match self {
            Self::ExpectedToken { expected, found } => eprintln!(
                "[Parse Error] {}: Expected '{}', found '{}'",
                self.at_which_line(found),
                expected.as_str(),
                found.get_lexeme()
            ),
            Self::ExpectedExpr { found } => eprintln!(
                "[Parse Error] {} Expected expr, found \"{}\"",
                self.at_which_line(found),
                found.get_lexeme()
            ),
            Self::InvalidStmt { line } => {
                eprintln!("[Parse Error] Invalid Statement at line {line}")
            }
        }
    }
}
