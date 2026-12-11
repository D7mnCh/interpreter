/*
- TODO: need rewrite to make i more idiomatic rust(using rust std/features)
- TODO: tests
- impl pretty for tokens
- https://github.com/vladmonea/crusty_interpreter/blob/main/docs/Project5_Parsing.md
- https://github.com/vladmonea/crusty_interpreter/blob/main/lux/src/tokenize.rs
*/

mod error;
pub mod token;
use error::ScanError;
use std::collections::HashMap;
use token::{Token, TokenType};

// NOTE Scanner can be an iterator, use https://github.com/jonhoo/lox/blob/master/src/lex.rs#L212C1-L212C36
pub struct Scanner<'a> {
    // &'a [char] is better then &'a str, former will allow working with utf8 chars,
    //and can iter without out of the box (cuz it's a slice)
    source: &'a [char], // view
    tokens: Vec<Token>,
    // depend on current_char_indx
    current_char_indx: usize,

    // NOTE I think i can depend on only one of these two
    start_lexeme_indx: usize,
    // used to show column in interpreter errors
    lexeme_pos_current_line: usize,

    line: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a [char]) -> Self {
        Self {
            source,
            tokens: Vec::new(),
            start_lexeme_indx: 0,
            current_char_indx: 0,
            lexeme_pos_current_line: 1,
            line: 1,
        }
    }

    // &mut needed to mute self.current_char_indx
    // scan do change state of self so it's reasonable to accept &mut self
    // used Option to ignore some lexemes e.g '\n','//*', ...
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
                - i was doing self.peek_current().is_numeric instead of c.is_numeric(), but i do forget that
                i increamnt current_char_indx at the begging of the function so when doing self.peek_current(),
                i am actually peeking to next char instead of current char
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

    /*
    NOTE
    - i am (kinda) want to have scan_comments() instead of is_comment()
    - maybe make scopped enum
        - is_comment() returns an enum one of three possible choices, then pattern match
        - scan_comment() main logic
    */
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

    // NOTE scan can means "search for more tokens" or "take a look on current token"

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

        let keywords: HashMap<String, TokenType> = HashMap::from([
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
        ]);

        let Some(keyword) = keywords.get(&lexeme) else {
            return Ok(TokenType::Identifier);
        };

        Ok(keyword.to_owned())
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

    // NOTE i can give Token literal at runtime,parsing,....
    fn get_literal(&self, token_type: &TokenType) -> String {
        match token_type {
            TokenType::StringLiter => {
                // trim that string first(remove both ")
                let begin_string = self.start_lexeme_indx + 1;
                let end_string = self.current_char_indx - 1;
                self.source[begin_string..end_string].iter().collect::<String>().trim().to_string()
            }

            TokenType::Number => {
                self.source[self.start_lexeme_indx..self.current_char_indx].iter().collect()
            }

            // NOTE other token types e.g identifiers are getting there values at parsing stage even
            //at RuntimeTime stage other then scanning stage
            _ => String::from("Unimplemented"),
        }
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

    // it is reasonable to accept &mut self, it is needed cuz of scan_tokens()
    //and it is also reasonable self.tokens() to accept &mut self cuz it gonna
    //to mutate state (i feel state is not correct word here)
    pub fn tokenize(&mut self) -> Vec<Token> {
        while !self.is_eof() {
            let start_lexeme_indx_prev = self.start_lexeme_indx;
            self.start_lexeme_indx = self.current_char_indx;
            self.lexeme_pos_current_line += self.start_lexeme_indx - start_lexeme_indx_prev;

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
            let literal = self.get_literal(&token_type);
            let token =
                Token::new(token_type, lexeme, literal, self.line, self.lexeme_pos_current_line);
            self.tokens.push(token);
        }

        let token = Token::new(
            TokenType::Eof,
            String::new(),
            String::new(),
            self.line,
            self.lexeme_pos_current_line,
        );
        self.tokens.push(token);

        // to visualize/debugging
        return self.tokens.clone();
    }
}
