pub mod error;
pub mod token;

use error::ScanError;
use token::{Token, TokenType};

// scanner doesn't need to store Vec<Tokens>, his job is to return it
#[derive(Clone)]
pub struct Scanner<'a> {
    // &'a [char] is better then &'a str, former will allow working with utf8 chars
    source: &'a [char], // view
    current_char_indx: usize,
    lexeme_pos_current_line: usize,
    line: usize,
    start_lexeme_indx: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a [char]) -> Self {
        Self {
            source,
            start_lexeme_indx: 0,
            current_char_indx: 0,
            lexeme_pos_current_line: 1,
            line: 1,
        }
    }
    pub fn get_line(&self) -> usize {
        self.line
    }
    pub fn get_lexeme_pos_current_line(&self) -> usize {
        self.lexeme_pos_current_line
    }

    // used Option to ignore some lexemes e.g '\n','//*', ... cuz they're not either a ty or and scan error
    fn scan_tokens(&mut self) -> Option<Result<TokenType, ScanError>> {
        // i was scanning source with lines() method, i face a problem where if the lexeme is
        //compacted together like var=10, i've to impl the current approach and i think it make the
        //code a bit noisy, solution is to scan char by char without using lines()
        let character = self.next_char();
        match character {
            '(' => Some(Ok(TokenType::LeftParen)),
            ')' => Some(Ok(TokenType::RightParen)),
            '{' => Some(Ok(TokenType::LeftBrace)),
            '}' => Some(Ok(TokenType::RightBrace)),
            ',' => Some(Ok(TokenType::Comma)),
            '.' => Some(Ok(TokenType::Dot)),
            ';' => Some(Ok(TokenType::Semicolon)),
            '*' => Some(Ok(TokenType::Asterisk)),
            '-' => Some(Ok(TokenType::Minus)),
            '+' => Some(Ok(TokenType::Plus)),
            '=' => {
                if self.match_current_char_next('=') {
                    Some(Ok(TokenType::EqualEqual))
                } else {
                    Some(Ok(TokenType::Equal))
                }
            }
            '!' => {
                if self.match_current_char_next('=') {
                    Some(Ok(TokenType::BangEqual))
                } else {
                    Some(Ok(TokenType::Bang))
                }
            }
            '>' => {
                if self.match_current_char_next('=') {
                    Some(Ok(TokenType::GreaterEqual))
                } else {
                    Some(Ok(TokenType::Greater))
                }
            }
            '<' => {
                if self.match_current_char_next('=') {
                    Some(Ok(TokenType::LessEqual))
                } else {
                    Some(Ok(TokenType::Less))
                }
            }
            '"' => Some(self.scan_string()),
            '/' => match self.is_comment() {
                Ok(is_comment) if !is_comment => return Some(Ok(TokenType::Slash)),
                Err(err) => Some(Err(err)),
                _ => None,
            },
            '&' => {
                if self.match_current_char_next('&') {
                    Some(Ok(TokenType::And))
                } else {
                    Some(Ok(TokenType::Equal))
                }
            }
            '|' => {
                if self.match_current_char_next('|') {
                    Some(Ok(TokenType::Or))
                } else {
                    Some(Ok(TokenType::Equal))
                }
            }
            '\n' => {
                if !self.is_eof() {
                    self.line += 1;
                    self.lexeme_pos_current_line = 1;
                    // after new line, self.start_lexeme_indx - start_lexeme_indx_prev == 1, so
                    // self.lexeme_pos_current_line += self.start_lexeme_indx - start_lexeme_indx_prev
                    // == 2 instead of 1.
                    self.start_lexeme_indx += 1;
                }
                None
            }
            c if c.is_whitespace() => None,
            // handle numbers and identifiers
            c => {
                /*
                i was doing self.peek_current().is_numeric instead of c.is_numeric(), but i do forget that
                i increamnt current_char_indx at the begging of the function so when doing self.peek_current(),
                i am actually peeking to next char instead of current char.
                */
                // handle numbers
                if c.is_numeric() {
                    return Some(self.scan_num());
                }

                // handle identifiers
                if c.is_alphabetic() || c == '_' {
                    return Some(Ok(self.scan_ident()));
                }

                Some(Err(ScanError::UnexpectedChar {
                    c,
                    line: self.line,
                    column: self.lexeme_pos_current_line,
                }))
            }
        }
    }

    fn is_comment(&mut self) -> Result<bool, ScanError> {
        if self.match_current_char_next('/') {
            self.scan_one_line_comment();
        } else if self.match_current_char_next('*') {
            self.scan_multi_line_comment()?
        } else {
            return Ok(false);
        }

        Ok(true)
    }

    fn scan_one_line_comment(&mut self) {
        while !self.is_eof() {
            if self.peek_current() == Some('\n') {
                break;
            }
            let _char = self.next_char();
        }
    }

    fn scan_multi_line_comment(&mut self) -> Result<(), ScanError> {
        while !self.is_eof() {
            if self.peek_current() == Some('*') && self.peek_next() == Some('/') {
                let _asterisk = self.next_char();
                let _slash = self.next_char();
                return Ok(());
            } else if self.peek_current() == Some('\n') {
                self.line += 1;
                self.lexeme_pos_current_line = 1;
            }

            let _char = self.next_char();
        }

        return Err(ScanError::UnterminatedMultiLineComment {
            line: self.line,
            column: self.lexeme_pos_current_line,
        });
    }

    fn scan_ident(&mut self) -> TokenType {
        // idt that i can get ScanError from defining a var
        while !self.is_eof() {
            if let Some(char) = self.peek_current() && !char.is_alphabetic()
            // whitespaces are not considered as alphabetic, and also '_'
            && char != '_'
            // can't get "1_var" as ident cuz scan_num() called first
            && !char.is_numeric()
            {
                break;
            }
            let _char = self.next_char();
        }

        let lexeme =
            self.source[self.start_lexeme_indx..self.current_char_indx].iter().collect::<String>();

        let Some((_, keyword_as_ty)) = [
            ("end".to_string(), TokenType::End),
            ("struct".to_string(), TokenType::Struct),
            ("if".to_string(), TokenType::If),
            ("else".to_string(), TokenType::Else),
            ("false".to_string(), TokenType::False),
            ("true".to_string(), TokenType::True),
            ("func".to_string(), TokenType::Func),
            ("for".to_string(), TokenType::For),
            ("nil".to_string(), TokenType::Nil),
            ("print".to_string(), TokenType::Print),
            ("return".to_string(), TokenType::Return),
            ("self".to_string(), TokenType::SelfKeyword),
            ("var".to_string(), TokenType::Var),
            ("while".to_string(), TokenType::While),
            ("break".to_string(), TokenType::Break),
            ("continue".to_string(), TokenType::Continue),
        ]
        .into_iter()
        .find(|(keyword_as_lexeme, _)| *keyword_as_lexeme == lexeme) else {
            return TokenType::Identifier;
        };

        keyword_as_ty
    }

    fn scan_num(&mut self) -> Result<TokenType, ScanError> {
        let mut dot_found_once = false;
        while !self.is_eof() {
            if matches!(self.peek_current(), Some(char) if char.is_numeric()) {
                let _digit = self.next_char();
                continue;
            } else if matches!(self.peek_current(), Some(char) if char.is_whitespace())
                || self.peek_current() == Some(';')
                || self.peek_current() == Some(')')
            {
                break;
            } else if !dot_found_once && self.peek_current() == Some('.') {
                dot_found_once = true;
                let _dot = self.next_char();
                continue;
            }

            return Err(ScanError::ExpectedDigit {
                line: self.line,
                column: self.lexeme_pos_current_line,
            });
        }

        Ok(TokenType::Number)
    }

    fn scan_string(&mut self) -> Result<TokenType, ScanError> {
        while !self.is_eof() {
            if self.peek_current() == Some('"') {
                break;
            }
            // support for multiline
            if self.peek_current() == Some('\n') {
                self.line += 1;
            }

            let _char = self.next_char();
        }

        // needed cuz i'll advance char on next line, if not then out of bend
        if self.is_eof() {
            return Err(ScanError::UnterminatedString {
                line: self.line,
                column: self.lexeme_pos_current_line,
            });
        }

        let _slash = self.next_char();

        Ok(TokenType::StringLiter)
    }

    // peek will not consume/increment current char/char index like next_char
    fn peek_current(&self) -> Option<char> {
        self.source.get(self.current_char_indx).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.current_char_indx + 1).copied()
    }

    // the returned previous char
    fn next_char(&mut self) -> char {
        let character = self.source[self.current_char_indx];
        self.current_char_indx += 1;

        character
    }

    // you did return previews char and advance current_char_indx
    fn match_current_char_next(&mut self, expected: char) -> bool {
        // if didn't handle eof, i'll get out of bound index
        if self.is_eof() {
            return false;
        }

        let character = self.source[self.current_char_indx];
        if character != expected {
            return false;
        }

        self.current_char_indx += 1;

        true
    }

    // used to check eof and to prevent panic current_char_indx out of bound
    fn is_eof(&self) -> bool {
        self.current_char_indx >= self.source.len()
    }

    // it is reasonable to accept &mut self, it is needed cuz of scan_tokens() that advances
    // self.current_char_indx.
    pub fn tokenize(&mut self) -> Result<Vec<Token>, ScanError> {
        let mut tokens: Vec<Token> = Vec::new();

        while !self.is_eof() {
            let start_lexeme_indx_prev = self.start_lexeme_indx;
            self.start_lexeme_indx = self.current_char_indx;
            let prev_lexeme_len = self.start_lexeme_indx - start_lexeme_indx_prev;
            self.lexeme_pos_current_line += prev_lexeme_len;

            let Some(scan_result) = self.scan_tokens() else {
                continue;
            };
            let token_type = scan_result?;

            let lexeme: String =
                self.source[self.start_lexeme_indx..self.current_char_indx].iter().collect();
            let token = Token::new(token_type, &lexeme, self.line, self.lexeme_pos_current_line);
            tokens.push(token);
        }

        let token = Token::new(TokenType::Eof, "", self.line, self.lexeme_pos_current_line);
        tokens.push(token);

        Ok(tokens)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::assert_matches;

    fn scan(buffer: &str) -> Result<Vec<Token>, ScanError> {
        let buffer: Vec<char> = buffer.chars().collect();
        let mut scanner = Scanner::new(&buffer);
        scanner.tokenize()
    }

    #[test]
    fn scan_comments() {
        // if didn't handle end of line i'll get out of bend (it keep searching for \n)
        let _ = scan("// Hello world\n // this is a file\n // yeah");

        let tokens = scan("// Hello world\n // this is a file\n // yeah\n");
        assert_eq!(tokens.unwrap()[0].get_token_type(), TokenType::Eof);
    }

    #[test]
    fn scan_keyword() {
        let tokens = scan("var if while func break");
        let expected_tokens = vec![
            TokenType::Var,
            TokenType::If,
            TokenType::While,
            TokenType::Func,
            TokenType::Break,
            TokenType::Eof,
        ];
        assert_eq!(
            tokens.unwrap().into_iter().map(|token| token.get_token_type()).collect::<Vec<_>>(),
            expected_tokens
        );
    }
    #[test]
    fn scan_ident() {
        let tokens = scan("var_1 _var var_ var2");
        let expected_tokens = vec![
            TokenType::Identifier,
            TokenType::Identifier,
            TokenType::Identifier,
            TokenType::Identifier,
            TokenType::Eof,
        ];
        assert_eq!(
            tokens.unwrap().into_iter().map(|token| token.get_token_type()).collect::<Vec<_>>(),
            expected_tokens
        );
    }
    #[test]
    fn scan_op() {
        let tokens = scan("== != >= /");
        let expected_tokens = vec![
            TokenType::EqualEqual,
            TokenType::BangEqual,
            TokenType::GreaterEqual,
            TokenType::Slash,
            TokenType::Eof,
        ];
        assert_eq!(
            tokens.unwrap().into_iter().map(|token| token.get_token_type()).collect::<Vec<_>>(),
            expected_tokens
        );
    }

    #[test]
    fn scan_multiline_comment() {
        // if didn't handle end of line i'll get out of bend (it keep searching for \n)
        let tokens = scan("/* multiline\ncomment */").unwrap();
        assert_eq!(tokens[0].get_token_type(), TokenType::Eof);
    }

    #[test]
    fn error_scan_float_num_two_dats() {
        let scan_error = scan("10.100.00");
        assert_matches!(scan_error, Err(ScanError::ExpectedDigit { .. }));
    }

    #[test]
    fn scan_float_num() {
        let tokens = scan("10.1000").unwrap();
        assert_eq!(tokens[0].get_token_type(), TokenType::Number);
    }

    #[test]
    fn scan_float_num_ending_dot() {
        let tokens = scan("10.").unwrap();
        assert_eq!(tokens[0].get_token_type(), TokenType::Number);
    }

    #[test]
    fn scan_int_num() {
        let tokens = scan("10").unwrap();
        assert_eq!(tokens[0].get_token_type(), TokenType::Number);
    }

    #[test]
    fn scan_num() {
        let tokens = scan("10").unwrap();
        assert_eq!(tokens[0].get_token_type(), TokenType::Number);
    }

    #[test]
    fn scan_num_with_semicolon() {
        let tokens = scan("10;");
        assert_eq!(tokens.unwrap()[0].get_token_type(), TokenType::Number);
    }

    #[test]
    fn scan_num_with_paran() {
        let tokens = scan("(10)");
        assert_eq!(tokens.unwrap()[1].get_token_type(), TokenType::Number);
    }

    #[test]
    fn error_scan_garbage_num() {
        let scan_error = scan("10.10oo");
        assert_matches!(scan_error, Err(ScanError::ExpectedDigit { .. }));
    }

    #[test]
    fn scan_error_unterminated_multiline_comment() {
        let scan_err = scan("/* multiline\ncomment *");
        assert_matches!(scan_err, Err(ScanError::UnterminatedMultiLineComment { .. }));
    }

    #[test]
    fn scan_empty_file() {
        let tokens = scan("").unwrap();
        assert_eq!(tokens[0].get_token_type(), TokenType::Eof);
    }

    #[test]
    fn error_scan_invalid_token() {
        let scan_error = scan("var x @ 10");
        assert_matches!(scan_error, Err(ScanError::UnexpectedChar { c, .. }) if c == '@');
    }

    #[test]
    fn error_scan_unterminated_string() {
        let scan_error = scan("var x = \";\nprint x ;");
        assert_matches!(scan_error, Err(ScanError::UnterminatedString { .. }));
    }
}
