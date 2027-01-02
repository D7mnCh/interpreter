use crate::scanner::token::{Token, TokenType};

#[derive(Debug)]
pub enum ParseError {
    ExpectedExpr { found: Token },
    ExpectedToken { expected: TokenType, found: Token },
    // TODO convert to Expected_something, having Invalid variant is vague
    ExpectedBreakInsideLoop {line: usize},
    ExpectedFuncDeclOutisdeOtherFuncDecl {line: usize},
    ExpectedReturnInsideFuncDecl {line: usize },
    // TODO remove this variant, repalce it with other non-vague ones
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
            Self::ExpectedBreakInsideLoop {line} =>  {
                eprintln!("[Parse Error] at {line}, Expected break to be inside a loop")
            },
            Self::ExpectedFuncDeclOutisdeOtherFuncDecl {line} =>  {
                eprintln!("[Parse Error] at {line}, nested functions declarations not allowed")
            },
            Self::ExpectedReturnInsideFuncDecl {line}  =>  {
                eprintln!("[Parse Error] at {line}, exptect return to be inside a func declaration")
            },
        }
    }
}
