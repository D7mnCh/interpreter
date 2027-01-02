#[derive(Clone, Debug, PartialEq)]
pub enum ScanError {
    UnexpectedLexeme { c: char, line: usize, column: usize },
    UnterminatedString { line: usize, column: usize },
    UnterminatedMultiLineComment { line: usize, column: usize },
    ExpectedDigit { line: usize, column: usize },
}

impl ScanError {
    // caller shouldn't make step of giving line and column on each call
    pub fn report(&self) {
        match self {
            ScanError::UnexpectedLexeme { c, line, column } => {
                eprintln!("[Scan Error]: Unexpected lexeme \"{c:?}\" at {line}:{column}")
            }
            // TODO fix bad output error
            ScanError::UnterminatedString { line, column } => {
                eprintln!("[Scan Error]: Unterminated string, start at line {line}:{column}")
            }
            // TODO fix bad output error
            ScanError::UnterminatedMultiLineComment { line, column } => {
                eprintln!(
                    "[Scan Error]: Unterminated multiline comment, start at line {line}:{column}"
                )
            }
            ScanError::ExpectedDigit { line, column } => {
                eprintln!("[Scan Error]: Expected digit at {line}:{column}")
            }
        }
    }
}
