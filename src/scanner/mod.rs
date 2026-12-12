/*
TODO: need rewrite to make i more idiomatic rust(using rust std/features)
TODO: tests
NOTE Scanner can be an iterator, use https://github.com/jonhoo/lox/blob/master/src/lex.rs#L212C1-L212C36

- impl pretty for tokens
*/

mod error;
pub mod token;
use error::ScanError;
use token::{Token, TokenType};

// scanner doesn't need to store Vec<Tokens>, his job is to return it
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

    // used Option to ignore some lexemes e.g '\n','//*', ... cuz they either a ty or and scan error
    fn scan_tokens(&mut self) -> Option<Result<TokenType, ScanError>> {
        // i was scanning source with lines() method, i face a problem where if the lexeme is
        //compacted together like var=10, i've to impl the current approach and i think it make the
        //code a bit noisy, solution is to scan char by char without using lines()
        let character = self.next_char();
        return match character {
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
                if self.match_current_char('=') {
                    Some(Ok(TokenType::EqualEqual))
                } else {
                    Some(Ok(TokenType::Equal))
                }
            }
            '!' => {
                if self.match_current_char('=') {
                    Some(Ok(TokenType::BangEqual))
                } else {
                    Some(Ok(TokenType::Bang))
                }
            }
            '>' => {
                if self.match_current_char('=') {
                    Some(Ok(TokenType::GreaterEqual))
                } else {
                    Some(Ok(TokenType::Greater))
                }
            }
            '<' => {
                if self.match_current_char('=') {
                    Some(Ok(TokenType::LessEqual))
                } else {
                    Some(Ok(TokenType::Less))
                }
            }
            '"' => Some(self.scan_string()),
            '/' => {
                if !self.is_comment() {
                    return Some(Ok(TokenType::Slash));
                }
                None
            }
            '&' => {
                if self.match_current_char('&') {
                    Some(Ok(TokenType::And))
                } else {
                    Some(Ok(TokenType::Equal))
                }
            }
            '|' => {
                if self.match_current_char('|') {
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
                    return Some(self.scan_ident());
                }

                Some(Err(ScanError::UnexpectedLexeme(c)))
            }
        };
    }

    fn is_comment(&mut self) -> bool {
        // handle one line comments
        if self.match_current_char('/') {
            // didn't consume "\n", will get consumed later after next call of scan_token()
            while self.peek_current() != '\n' {
                let _ = self.next_char();
            }
            // handle multi line comments
        } else if self.match_current_char('*') {
            while self.peek_current() != '*' && self.peek_next() != '/' {
                if self.peek_current() == '\n' {
                    self.line += 1;
                    self.lexeme_pos_current_line = 1;
                }
                let _ = self.next_char();
            }
            // consume '*' and '/'
            let _ = self.next_char();
            let _ = self.next_char();
        } else {
            return false;
        }

        true
    }

    // NOTE didn't handle any scan errors
    fn scan_ident(&mut self) -> Result<TokenType, ScanError> {
        // whitespaces are not considered as alphabetic
        while self.peek_current().is_alphabetic()
            || self.peek_current() == '_'
            || self.peek_current().is_numeric()
        {
            let _ = self.next_char();
        }

        let lexeme: String =
            self.source[self.start_lexeme_indx..self.current_char_indx].iter().collect();

        let Some((_, keyword_as_ty)) = [
            (("end".to_string(), TokenType::End)),
            (("struct".to_string(), TokenType::Struct)),
            (("if".to_string(), TokenType::If)),
            (("else".to_string(), TokenType::Else)),
            (("false".to_string(), TokenType::False)),
            (("true".to_string(), TokenType::True)),
            (("func".to_string(), TokenType::Func)),
            (("for".to_string(), TokenType::For)),
            (("nil".to_string(), TokenType::Nil)),
            (("print".to_string(), TokenType::Print)),
            (("return".to_string(), TokenType::Return)),
            (("self".to_string(), TokenType::SelfKeyword)),
            (("var".to_string(), TokenType::Var)),
            (("while".to_string(), TokenType::While)),
        ]
        .into_iter()
        .find(|(keyword_as_lexeme, _)| *keyword_as_lexeme == lexeme) else {
            return Ok(TokenType::Identifier);
        };

        Ok(keyword_as_ty)
    }

    fn scan_num(&mut self) -> Result<TokenType, ScanError> {
        while self.peek_current().is_numeric() {
            if self.peek_next().is_alphabetic() {
                return Err(ScanError::ExpectedDigit);
            }
            let _ = self.next_char();
        }

        if self.peek_current() == '.' && self.peek_next().is_numeric() {
            // consume the '.' in order the while loop under to work
            let _ = self.next_char();

            while self.peek_current().is_numeric() {
                if self.peek_next().is_alphabetic() {
                    return Err(ScanError::ExpectedDigit);
                }
                let _ = self.next_char();
            }
        }

        return Ok(TokenType::Number);
    }

    fn scan_string(&mut self) -> Result<TokenType, ScanError> {
        while self.peek_current() != '"' {
            // support for multiline
            if self.peek_current() == '\n' {
                self.line += 1;
            }
            let _ = self.next_char();
        }

        if self.is_eof() {
            return Err(ScanError::UnterminatedString);
        }

        // consume the closing '\"'
        let _ = self.next_char();

        Ok(TokenType::StringLiter)
    }

    // peek will not consume/increment current char/char index like next_char
    fn peek_current(&self) -> char {
        return self.source[self.current_char_indx];
    }

    fn peek_next(&self) -> char {
        return self.source[self.current_char_indx + 1];
    }

    // the returned char is the current character before increment current_char_indx
    fn next_char(&mut self) -> char {
        let character = self.source[self.current_char_indx];
        self.current_char_indx += 1;

        character
    }

    // you did return previews char and advance current_char_indx
    fn match_current_char(&mut self, expected: char) -> bool {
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
    // self.current_char_indx
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens: Vec<Token> = Vec::new();

        while !self.is_eof() {
            let start_lexeme_indx_prev = self.start_lexeme_indx;
            self.start_lexeme_indx = self.current_char_indx;
            let prev_lexeme_len = self.start_lexeme_indx - start_lexeme_indx_prev;
            self.lexeme_pos_current_line += prev_lexeme_len;

            let Some(scan_result) = self.scan_tokens() else {
                continue;
            };
            let token_type = match scan_result
                .inspect_err(|err| err.report(self.line, self.lexeme_pos_current_line))
            {
                Ok(token_type) => token_type,
                Err(_) => {
                    continue;
                }
            };

            let lexeme =
                self.source[self.start_lexeme_indx..self.current_char_indx].iter().collect();
            let token = Token::new(token_type, lexeme, self.line, self.lexeme_pos_current_line);
            tokens.push(token);
        }

        let token =
            Token::new(TokenType::Eof, String::new(), self.line, self.lexeme_pos_current_line);
        tokens.push(token);

        return tokens;
    }
}
