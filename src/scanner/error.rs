#[derive(Clone, Debug, PartialEq)]
pub enum ScanError {
    UnexpectedLexeme(char),
    UnterminatedString,
    ExpectedDigit,
    ExpectedAnotherAmpersandSymbol,
    ExpectedAnotherPipeSymbol,
}

impl ScanError {
    pub fn report(&self, line: usize, column: usize) {
        match self {
            ScanError::UnexpectedLexeme(c) => {
                eprintln!("[Scan Error]: Unexpected lexeme \"{c:?}\" at {line}:{column}")
            }
            ScanError::UnterminatedString => {
                eprintln!("[Scan Error]: Unterminated string")
            }
            ScanError::ExpectedDigit => {
                eprintln!("[Scan Error]: Expected digit")
            }
            ScanError::ExpectedAnotherAmpersandSymbol => {
                eprintln!("[Scan Error]: Expected another '&' after '&'")
            }
            ScanError::ExpectedAnotherPipeSymbol => {
                eprintln!("[Scan Error]: Expected another '|' after '|'")
            }
        }
    }
}
