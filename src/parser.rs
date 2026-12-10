/*
set of rules used by parser as valid langauge syntax, repsented as BNF
program        → declaration* EOF ;
declaration    → VarDecl
               | statement ;
VarDecl        → "var" IDENTIFIAR  '=' expression ';' ;
statement      → printStmt
               | reAssignment
               | block
               | IfStmt ;
IfStmt         → "if" expression statement ( "else" statment )? ;
block          → '{' declaration* '}'
reAssignment   → IDENTIFIER '=' expression ';' ;
printStmt      → print expression ';' ;
expression     → logical_or ;
logical_or     → logical_and ( "||" logical_and )* ;
logical_and    → equality ("&&" equality)* ;
equality       → comparison ( ( "!=" | "==" ) comparison )* ;
comparison     → term ( ( '>' | ">=" | '<' | "<=" ) term )* ;
term           → factor ( ( '-' | '+' ) factor )* ;
factor         → unary ( ( '/' | '*' ) unary )* ;
unary          → ( '!' | '-' ) unary
               | primary ;
primary        → NUMBER | STRING | "true" | "false" | "nil"
               | '(' expression ')' | IDENTIFIAR ;
*/

/*
TODO:
    - impl logical_or logical_and in parser
    - impl tests
    - report error in place if doesn't need context
NOTE
    - error handling is kinda bad
    - how do i get a bool or nil ?
*/

use crate::{
    ast::{expr::{BinaryOp, Expr, UnaryOp},
    stmt::Stmt},
    scanner::{Token, TokenType},
};

impl From<TokenType> for BinaryOp {
    fn from(token_type: TokenType) -> Self {
        match token_type {
            TokenType::Plus => BinaryOp::Add,
            TokenType::Minus => BinaryOp::Sub,
            TokenType::Slash => BinaryOp::Div,
            TokenType::Asterisk => BinaryOp::Mul,
            TokenType::BangEqual => BinaryOp::Ne,
            TokenType::EqualEqual => BinaryOp::EqEq,
            TokenType::Less => BinaryOp::Lt,
            TokenType::LessEqual => BinaryOp::Le,
            TokenType::Greater => BinaryOp::Gt,
            TokenType::GreaterEqual => BinaryOp::Ge,
            TokenType::And => BinaryOp::And,
            TokenType::Or => BinaryOp::Or,
            _ => {
                panic!(
                    "caller should only convert to BinaryOp if TokenType is an operation variant"
                )
            }
        }
    }
}

impl From<TokenType> for UnaryOp {
    fn from(token_type: TokenType) -> Self {
        match token_type {
            TokenType::Minus => UnaryOp::Neg,
            TokenType::Bang => UnaryOp::Not,
            // BUG i cannot accept negative value although a do accept to have UnaryOp::Neg? (track)
            _ => panic!(
                "caller should only convert to UnaryOp if token's is an unary operation variant"
            ),
        }
    }
}

#[derive(Debug)]
enum ParseError {
    ExpectedExpr { found: Token },
    // NOTE maybe turn this variant into multiple one for custom msgs?
    ExpectedToken { expected: TokenType, found: Token },
    InvalidStmt {token: Token},
}

impl ParseError {
    fn at_which_line(&self, token: &Token) -> String {
        let token_type = token.get_token_type();
        if token_type == TokenType::Eof {
            format!("Line {} at end", token.get_line(),)
        } else {
            format!(
                "Line [{}:{}]",
                token.get_line(),
                token.get_lexeme_pos_current_line(),
            )
        }
    }

    fn report(&self) {
        match self {
            Self::ExpectedToken { expected, found } => eprintln!(
                "[Parse Error] {}: Expected '{}', found '{}'",
                self.at_which_line(&found),
                expected.as_str(),
                found.get_lexeme()
            ),
            Self::ExpectedExpr { found } => eprintln!(
                "[Parse Error] {} Expected expr, found \"{}\"",
                self.at_which_line(&found),
                found.get_lexeme()
            ),
            Self::InvalidStmt{token} => eprintln!("[Parse Error] Invalid Statement at line {}", token.get_line()),
        }
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    parse_errors: Vec<ParseError>,
    current_token_indx: usize,
}

// parser utils
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Self {
            tokens,
            parse_errors: Vec::new(),
            current_token_indx: 0,
        }
    }

    fn next_token(&mut self) -> Token {
        // needed especially for REPL, e.g if missing ';' before "EOF", next_token() get called
        // at parse() for next tokens resulting out of bound indexing
        if !self.is_tokens_end() {
            self.current_token_indx += 1;
        }

        self.tokens[self.current_token_indx].clone()
    }

    // advance/call self.next() if match
    fn match_current_token_type_next(&mut self, token_types: &[TokenType]) -> bool {
        if self.is_tokens_end() {
            return false;
        }

        let current_token_type = self.peek_current_token().get_token_type();

        if token_types
            .iter()
            .any(|token_type| token_type == &current_token_type)
        {
            self.next_token();
            return true;
        }

        false
    }

    // NOTE shouldn't be &Token ?
    fn peek_current_token(&self) -> Token {
        self.tokens[self.current_token_indx].clone()
    }

    // used after self.match_current_token_type()
    fn prev_token(&self) -> Token {
        self.tokens[self.current_token_indx - 1].clone()
    }

    fn is_tokens_end(&self) -> bool {
        let token_type = self.peek_current_token().get_token_type();
        if token_type != TokenType::Eof {
            return false;
        }
        true
    }

        fn expr_stmt(&mut self) -> Result<Expr, ParseError> {
            let expr = self.expr()?;

            if !self.match_current_token_type_next(&[TokenType::Semicolon]) {
                return Err(ParseError::ExpectedToken {
                    expected: TokenType::Semicolon,
                    found: self.peek_current_token(),
                });
            }

            Ok(expr)
        }


    // TODO:
    // NOTE: need tracking
    fn pretty(&self) -> String {
        todo!()
    }
}

// the actuall parser impl using the recursion descenet method
impl Parser {
    fn declaration(&mut self) -> Result<Stmt, ParseError> {
        if self.match_current_token_type_next(&[TokenType::Var]) {
            return self.variable_declaration();
        }

        self.stmt()
    }

    fn variable_declaration(&mut self) -> Result<Stmt, ParseError> {
        if !self.match_current_token_type_next(&[TokenType::Identifier]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Identifier,
                found: self.peek_current_token(),
            });
        }

        let var_name = self.prev_token().get_lexeme().to_owned();

        if !self.match_current_token_type_next(&[TokenType::Equal]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Equal,
                found: self.peek_current_token(),
            });
        }

        let expr = self.expr_stmt()?;

        Ok(Stmt::var_decl(var_name, expr))
    }

    fn stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.match_current_token_type_next(&[TokenType::Print]) {
            return self.print_stmt();
        } else if self.match_current_token_type_next(&[TokenType::Identifier]) {
            return self.re_assignment();
        } else if self.match_current_token_type_next(&[TokenType::LeftBrace]) {
            return self.block();
        } else if self.match_current_token_type_next(&[TokenType::If]) {
            return self.if_stmt();
        }

        // NOTE i think this is unreachable
        Err(ParseError::InvalidStmt {token: self.peek_current_token()})
    }

    fn if_stmt(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.expr()?;
        let stmt = self.stmt()?;

        if self.match_current_token_type_next(&[TokenType::Else]){
            let else_stmt = self.stmt()?;
            return Ok(Stmt::r#if(expr, stmt, Some(else_stmt)))
        }

        Ok(Stmt::r#if(expr, stmt, None))
    }

    fn re_assignment(&mut self) -> Result<Stmt, ParseError> {
        let var_name = self.prev_token().get_lexeme().to_owned();

        if !self.match_current_token_type_next(&[TokenType::Equal]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Equal,
                found: self.peek_current_token(),
            });
        }

        let expr = self.expr_stmt()?;

        Ok(Stmt::re_assign(var_name, expr))
    }

    fn print_stmt(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.expr_stmt()?;
        Ok(Stmt::Print(expr))
    }

    fn block(&mut self) -> Result<Stmt, ParseError> {
        let mut stmts:Vec<Stmt> = Vec::new();

        // self.is_token_end() to avoid INF loop
        while !self.match_current_token_type_next(&[TokenType::RightBrace]) && !self.is_tokens_end() {
            let stmt = self.declaration()?;
            stmts.push(stmt);
        };

        if self.prev_token().get_token_type() != TokenType::RightBrace {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::RightBrace,
                found: self.peek_current_token(),
            });
        }

        Ok(Stmt::Block(stmts))

    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        self.logical_or()
    }

    fn logical_or(&mut self) -> Result<Expr, ParseError> {
        // left side get change on each iter
        let mut left = self.logical_and()?;

        while self.match_current_token_type_next(&[TokenType::Or]) {
            // don't build op yourself, or debugging later will be hell
            let op = self.prev_token().get_token_type().into();
            let right = self.logical_and()?;
            left = Expr::binary(left, op, right);
        }

        Ok(left)
    }

    fn logical_and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.equality()?;

        while self.match_current_token_type_next(&[TokenType::And]) {
            let op = self.prev_token().get_token_type().into();
            let right = self.equality()?;
            left = Expr::binary(left, op, right);
        }

        Ok(left)
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        // expr could be only left-side, or be a binary expr
        let mut left = self.comparison()?;

        // (...)* maps to while loop
        while self.match_current_token_type_next(&[TokenType::BangEqual, TokenType::EqualEqual]) {
            let op = self.prev_token().get_token_type().into();
            let right = self.comparison()?;
            left = Expr::binary(left, op, right);
        }

        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.term()?;

        while self.match_current_token_type_next(&[
            TokenType::Greater,
            TokenType::GreaterEqual,
            TokenType::Less,
            TokenType::LessEqual,
        ]) {
            let op = self.prev_token().get_token_type().into();
            let right = self.term()?;

            left = Expr::binary(left, op, right);
        }

        Ok(left)
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.factor()?;

        while self.match_current_token_type_next(&[TokenType::Minus, TokenType::Plus]) {
            let op = self.prev_token().get_token_type().into();
            let right = self.factor()?;

            left = Expr::binary(left, op, right);
        }

        Ok( left )
    }

    fn factor(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.unary()?;

        while self.match_current_token_type_next(&[TokenType::Slash, TokenType::Asterisk]) {
            let op = self.prev_token().get_token_type().into();
            let right = self.unary();

            left = Expr::binary(left, op, right?);
        }

        Ok(left)
    }
    fn unary(&mut self) -> Result<Expr, ParseError> {
        // first match if it an unary op or a priamry (need a method?)
        if self.match_current_token_type_next(&[TokenType::Bang, TokenType::Minus]) {
            let right = self.unary()?;
            let op: UnaryOp = self.prev_token().get_token_type().into();

            return Ok(Expr::unary(op, right));
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        return if self.match_current_token_type_next(&[TokenType::Number]) {
            let token = self.prev_token();
            let literal = token.get_literal();
            Ok(Expr::num_liter(literal.parse().unwrap()))
        } else if self.match_current_token_type_next(&[TokenType::StringLiter]) {
            let token = self.prev_token();
            let literal = token.get_literal();
            Ok(Expr::string_liter(literal.to_owned()))
        } else if self.match_current_token_type_next(&[TokenType::True]) {
            Ok(Expr::bool_liter(true))
        } else if self.match_current_token_type_next(&[TokenType::False]) {
            Ok(Expr::bool_liter(false))
        } else if self.match_current_token_type_next(&[TokenType::Nil]) {
            Ok(Expr::Nil)
        } else if self.match_current_token_type_next(&[TokenType::LeftParen]) {
            let expr = self.expr()?;
            if !self.match_current_token_type_next(&[TokenType::RightParen]) {
                return Err(ParseError::ExpectedToken {
                    expected: TokenType::RightParen,
                    found: self.peek_current_token(),
                });
            }
            Ok(Expr::grouping(expr))
            // did handle if trying to access of an undeclared variable at runtime
        } else if self.match_current_token_type_next(&[TokenType::Identifier]) {
            let token = self.prev_token();
            Ok(Expr::ident(token))
        } else {
            Err(ParseError::ExpectedExpr {
                found: self.peek_current_token(),
            })
        };
    }

    // i was retuning Vec<Option<Stmt>> output of self.statement(), there's no need for the None
    pub fn parse(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();
        while !self.is_tokens_end() {
            // i was doing match expr inside push() -.-. that's make the code less readable.
            //match first then push
            match self.declaration().inspect_err(|err| err.report()) {
                Ok(statement) => statements.push(statement),
                Err(_) => {
                    self.next_token();
                }
            };
        }
        statements
    }
}
