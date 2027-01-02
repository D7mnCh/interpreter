/*
set of rules (grammar) used by parser as valid language syntax, represented as _ .
program        → func_decl* EOF ;

statement      → VarDecl | printStmt | reAssignment | block | IfStmt
                  | break | whileLoop | continue | funcDecl | FuncCallStmt | return ;
VarDecl        → "var" IDENTIFIAR  '=' expression ';' ;
IfStmt         → "if" expression statement ( "else" statement )? ;
whileLoop      → "while" expression statement ;
continue       → "continue" ';' ;
break          → "break" ';' ;
block          → '{' statement* '}'
reAssignment   → IDENTIFIER '=' expression ';' ;
printStmt      → print expression ';' ;
funcDecl       → "func" IDENTIFIAR '(' parameters? ')' statement ;
FuncCallStmt   → FuncCallExpr ';' ;
parameters     → IDENTIFIAR (',' IDENTIFIAR)* ;
return         → "return" expression ';' ;

expression     → logical_or ;
logical_or     → logical_and ( "||" logical_and )* ;
logical_and    → equality ("&&" equality)* ;
equality       → comparison ( ( "!=" | "==" ) comparison )* ;
comparison     → term ( ( '>' | ">=" | '<' | "<=" ) term )* ;
term           → factor ( ( '-' | '+' ) factor )* ;
factor         → unary ( ( '/' | '*' ) unary )* ;
unary          → ( '!' | '-' ) unary | FuncCallExpr ;
FuncCallExpr   → primary '(' arguments? ')' ;
arguments      → expression (',' expression)* ;
primary        → NUMBER | STRING | "true" | "false" | "nil"
               | '(' expression ')' | IDENTIFIAR ;
*/

mod error;
pub mod expr;
pub mod stmt;

use crate::scanner::token::{Token, TokenType};
use error::ParseError;
use expr::{BinaryOp, Expr, UnaryOp};
use stmt::Stmt;

pub type Ast = Vec<Stmt>;

#[derive(Default)]
pub struct Parser {
    // NOTE I won't mutate tokens, maybe make it as &'static[Token]?
    tokens: Vec<Token>,
    current_token_indx: usize,
    func_depth: u8,
    while_depth: usize,
}

// parser utils
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Self { tokens, ..Default::default() }
    }

    // it's not the some one as in scanner, return next token instead of prev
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

        if token_types.iter().any(|token_type| token_type == &current_token_type) {
            self.next_token();
            return true;
        }

        false
    }

    // NOTE shouldn't be &Token ?
    fn peek_current_token(&self) -> Token {
        self.tokens[self.current_token_indx].clone()
    }

    fn peek_next_token(&self) -> Token {
        assert!(!self.is_tokens_end());
        self.tokens[self.current_token_indx + 1].clone()
    }

    // used after self.match_current_token_type()
    fn prev_token(&self) -> Token {
        self.tokens[self.current_token_indx - 1].clone()
    }

    fn is_tokens_end(&self) -> bool {
        let token_type = self.peek_current_token().get_token_type();
        token_type == TokenType::Eof
    }

    // NOTE should this method return Stmt instead of expr cuz of the name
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

    fn check_token_ident_next(&mut self, token: Token) -> Result<Token, ParseError> {
        if token.get_token_type() != TokenType::Identifier {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::RightParen,
                found: self.peek_current_token(),
            });
        }

        let _ident = self.next_token();

        Ok(token)
    }
}

// the actual parser impl using the recursion descenet method
impl Parser {
    fn stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.match_current_token_type_next(&[TokenType::Var]) {
            return self.variable_declaration();
        } else if self.match_current_token_type_next(&[TokenType::Print]) {
            return self.print_stmt();
            // only peek, right operand can be false, this will cause issues with the same right
            // operand of an if stmt (like the one under).
        } else if self.peek_current_token().get_token_type() == TokenType::Identifier
            && self.peek_next_token().get_token_type() == TokenType::Equal
        {
            return self.re_assignment();
            // can get func_call_expr with precedency (begin parsing at self.expr() instead of self.stmt())
        } else if self.peek_current_token().get_token_type() == TokenType::Identifier
            && self.peek_next_token().get_token_type() == TokenType::LeftParen
        {
            return self.func_call_stmt();
        } else if self.match_current_token_type_next(&[TokenType::LeftBrace]) {
            return self.block();
        } else if self.match_current_token_type_next(&[TokenType::If]) {
            return self.if_stmt();
        } else if self.match_current_token_type_next(&[TokenType::While]) {
            return self.while_stmt();
        } else if self.match_current_token_type_next(&[TokenType::Break]){
            return self.break_stmt();
        } else if self.match_current_token_type_next(&[TokenType::Continue])
            && self.while_depth != 0
        {
            return self.continue_stmt();
        } else if self.match_current_token_type_next(&[TokenType::Func]) {
            return self.func_decl();
        } else if self.match_current_token_type_next(&[TokenType::Return]) {
            return self.return_stmt();
        }

        Err(ParseError::InvalidStmt { line: self.peek_current_token().get_line() })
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

        Ok(Stmt::var_decl(&var_name, expr))
    }

    fn while_stmt(&mut self) -> Result<Stmt, ParseError> {
        self.while_depth += 1;

        let expr = self.expr()?;
        let stmt = self.stmt()?;

        self.while_depth -= 1;

        Ok(Stmt::r#while(expr, stmt))
    }

    fn break_stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.while_depth == 0 {
            return Err(ParseError::ExpectedBreakInsideLoop { line: self.peek_current_token().get_line() });
        }

        if !self.match_current_token_type_next(&[TokenType::Semicolon]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Semicolon,
                found: self.peek_current_token(),
            });
        }

        Ok(Stmt::r#break())
    }

    fn continue_stmt(&mut self) -> Result<Stmt, ParseError> {
        if !self.match_current_token_type_next(&[TokenType::Semicolon]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Semicolon,
                found: self.peek_current_token(),
            });
        }

        Ok(Stmt::r#continue())
    }

    fn if_stmt(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.expr()?;
        let stmt = self.stmt()?;

        if self.match_current_token_type_next(&[TokenType::Else]) {
            let else_stmt = self.stmt()?;
            return Ok(Stmt::r#if(expr, stmt, Some(else_stmt)));
        }

        Ok(Stmt::r#if(expr, stmt, None))
    }

    fn re_assignment(&mut self) -> Result<Stmt, ParseError> {
        let var_name = self.peek_current_token().get_lexeme().to_owned();
        let _ident = self.next_token();

        if !self.match_current_token_type_next(&[TokenType::Equal]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Equal,
                found: self.peek_current_token(),
            });
        }

        let expr = self.expr_stmt()?;

        Ok(Stmt::re_assign(&var_name, expr))
    }

    fn print_stmt(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.expr_stmt()?;
        Ok(Stmt::Print(expr))
    }

    fn block(&mut self) -> Result<Stmt, ParseError> {
        let mut stmts: Vec<Stmt> = Vec::new();

        // self.is_token_end() to avoid INF loop
        while !self.match_current_token_type_next(&[TokenType::RightBrace]) && !self.is_tokens_end()
        {
            let stmt = self.stmt()?;
            stmts.push(stmt);
        }

        if self.prev_token().get_token_type() != TokenType::RightBrace {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::RightBrace,
                found: self.peek_current_token(),
            });
        }

        Ok(Stmt::Block(stmts))
    }

    // NOTE procedure (func that returns nothing)
    // NOTE define a func/procedure as "foo :: (x,y) {...}", don't know about proc
    fn func_decl(&mut self) -> Result<Stmt, ParseError> {
        if self.func_depth != 0 {
            return Err(ParseError::ExpectedFuncDeclOutisdeOtherFuncDecl {line: self.peek_current_token().get_line()});
        }

        self.func_depth += 1;

        if !self.match_current_token_type_next(&[TokenType::Identifier]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::Identifier,
                found: self.peek_current_token(),
            });
        }

        // to_owend() to prevent self.prev_token() having no owner
        let func_name = self.prev_token().get_lexeme().to_owned();

        if !self.match_current_token_type_next(&[TokenType::LeftParen]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::LeftParen,
                found: self.peek_current_token(),
            });
        }

        let params_as_tokens: Vec<Token> = self.func_parameters()?;
        let params_as_string: Vec<&str> =
            params_as_tokens.iter().map(|ident| ident.get_lexeme()).collect();

        if !self.match_current_token_type_next(&[TokenType::RightParen]) {
            return Err(ParseError::ExpectedToken {
                expected: TokenType::RightParen,
                found: self.peek_current_token(),
            });
        }

        let body = self.stmt()?;

        self.func_depth -= 1;

        Ok(Stmt::func_decl(&func_name, params_as_string, body))
    }

    // TODO errors
    fn func_parameters(&mut self) -> Result<Vec<Token>, ParseError> {
        let mut idents = Vec::new();

        if self.peek_current_token().get_token_type() == TokenType::RightParen {
            return Ok(idents);
        }

        let ident = self.check_token_ident_next(self.peek_current_token())?;
        idents.push(ident);

        while self.match_current_token_type_next(&[TokenType::Comma]) {
            let ident = self.check_token_ident_next(self.peek_current_token())?;
            idents.push(ident);
        }

        Ok(idents)
    }

    fn return_stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.func_depth != 1 {
            return Err(ParseError::ExpectedReturnInsideFuncDecl {line: self.peek_current_token().get_line()});
        }

        let expr = self.expr_stmt()?;
        Ok(Stmt::r#return(expr))
    }

    fn func_call_stmt(&mut self) -> Result<Stmt, ParseError> {
        let func_call_expr = self.expr_stmt()?;
        Ok(Stmt::FuncCall { func_call_expr })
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

        Ok(left)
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
            let op: UnaryOp = self.prev_token().get_token_type().into();
            let right = self.unary()?;

            return Ok(Expr::unary(op, right));
        }

        self.func_call_expr()
    }

    fn func_call_expr(&mut self) -> Result<Expr, ParseError> {
        let expr = self.primary()?;

        if self.match_current_token_type_next(&[TokenType::LeftParen]) {
            let args = self.arguments()?;

            if !self.match_current_token_type_next(&[TokenType::RightParen]) {
                return Err(ParseError::ExpectedToken {
                    expected: TokenType::RightParen,
                    found: self.peek_current_token(),
                });
            }

            return Ok(Expr::func_call(expr, args));
        }

        Ok(expr)
    }

    // TODO errors
    fn arguments(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut exprs = Vec::new();

        if self.peek_current_token().get_token_type() == TokenType::RightParen {
            return Ok(exprs);
        }

        exprs.push(self.expr()?);
        while self.match_current_token_type_next(&[TokenType::Comma]) {
            exprs.push(self.expr()?);
        }

        Ok(exprs)
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        if self.match_current_token_type_next(&[TokenType::Number]) {
            let token = self.prev_token();
            let lexeme = token.get_lexeme();
            Ok(Expr::num_liter(lexeme.parse().unwrap()))
        } else if self.match_current_token_type_next(&[TokenType::StringLiter]) {
            let token = self.prev_token();
            let lexeme = token.get_lexeme();
            Ok(Expr::string_liter(lexeme))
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
            Ok(Expr::ident(token.get_lexeme()))
        } else {
            // NOTE idk how to get this error
            Err(ParseError::ExpectedExpr { found: self.peek_current_token() })
        }
    }

    pub fn parse(&mut self) -> Result<Ast, ParseError> {
        let mut stmts = Vec::new();
        while !self.is_tokens_end() {
            stmts.push(self.stmt()?);
        }

        Ok(stmts)
    }
}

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

// TODO should test also metatadata instead of match on a pattern
// NOTE writing tests is teduis, use llm, or, impl from trait to expr and stmt, or even impl a macro :D(or maybe not...)
#[cfg(test)]
mod test {
    use super::error::ParseError;
    use super::expr::UnaryOp;
    use super::*;
    use crate::scanner::Scanner;
    use std::assert_matches;

    fn parse(buffer: &str) -> Result<Ast, ParseError> {
        let buffer: Vec<char> = buffer.chars().collect();
        let mut scanner = Scanner::new(&buffer);
        let tokens = scanner.tokenize().unwrap();

        Parser::new(tokens).parse()
    }

    #[test]
    fn parse_var_declaration_num() {
        let ast = parse("var x = 123;").unwrap();
        let ast_expected = Stmt::var_decl("x", Expr::NumLiter(123.));
        assert_eq!(ast[0], ast_expected);
    }

    #[test]
    fn parse_var_declaration_neg_num() {
        let ast = parse("var x = -456;").unwrap();
        let ast_expected = Stmt::var_decl("x", Expr::unary(UnaryOp::Neg, Expr::NumLiter(456.)));
        assert_eq!(ast[0], ast_expected);
    }

    #[test]
    fn parse_print() {
        let ast = parse("print \"Hello World\";").unwrap();
        let ast_expected = Stmt::print(Expr::string_liter("\"Hello World\""));
        // NOTE idk why left is "\"....\"" instead of "...."
        assert_eq!(ast[0], ast_expected);
    }

    #[test]
    fn parse_re_assign_num() {
        let ast = parse("var x = 123; x = 0;").unwrap();
        let x_value_expected = Stmt::re_assign("x", Expr::NumLiter(0.));
        assert_eq!(ast[1], x_value_expected);
    }

    #[test]
    fn parse_block() {
        let ast = parse("{var x = 123; x = 0;}").unwrap();
        let ast_expected: Stmt = Stmt::block(vec![
            Stmt::var_decl("x", Expr::NumLiter(123.)),
            Stmt::re_assign("x", Expr::NumLiter(0.)),
        ]);
        assert_eq!(ast[0], ast_expected);
    }

    #[test]
    fn parse_if_condition() {
        let ast = parse("var x = 0; if false x = 123; else x = -20;").unwrap();
        let if_stmt: Stmt = Stmt::r#if(
            Expr::BoolLiter(false),
            Stmt::re_assign("x", Expr::NumLiter(123.)),
            Some(Stmt::re_assign("x", Expr::unary(UnaryOp::Neg, Expr::NumLiter(20.)))),
        );
        assert_eq!(ast[1], if_stmt);
    }

    #[test]
    fn parse_while_condition() {
        let ast = parse("var x = 0;\nwhile x < 2 x = x + 1;").unwrap();
        let while_condition = Expr::binary(Expr::ident("x"), BinaryOp::Lt, Expr::num_liter(2.));
        let while_body = Stmt::re_assign(
            "x",
            Expr::binary(Expr::ident("x"), BinaryOp::Add, Expr::num_liter(1.)),
        );
        let while_stmt = Stmt::r#while(while_condition, while_body);

        assert_eq!(ast[1], while_stmt); // ast
    }

    #[test]
    fn parse_func_decl() {
        let ast = parse("func hello() print \"Hello\";").unwrap();

        let body = Stmt::print(Expr::string_liter("\"Hello\""));
        let expt_stmt = Stmt::func_decl("hello", Vec::new(),body );

        assert_eq!(ast[0], expt_stmt)
    }

    #[test]
    fn parse_return_keyword() {
        let ast = parse("func return_10(x) if x == 10 {return 10;}").unwrap();

        let body: Stmt = Stmt::r#if(
            Expr::binary(Expr::ident("x"), BinaryOp::EqEq, Expr::num_liter(10.)),
            Stmt::Block(vec![Stmt::Return(Expr::num_liter(10.))]),
            None,
        );
        let expt_stmt = Stmt::func_decl("return_10", vec!["x"],body );

        assert_eq!(ast[0], expt_stmt)
    }

    #[test]
    fn parse_func_call_expr() {
        let ast = parse("var x = vas();").unwrap();

        let func_call_expr =  Expr::func_call(Expr::ident("vas"), Vec::new());
        let expected_stmt = Stmt::var_decl("x", func_call_expr);

        assert_eq!(ast[0], expected_stmt)
    }

    #[test]
    fn parse_func_call_stmt() {
        let ast = parse("vas();").unwrap();

        let expected_stmt =  Stmt::func_call(Expr::func_call(Expr::ident("vas"), Vec::new()));

        assert_eq!(ast[0], expected_stmt)
    }

    #[test]
    fn parse_error_expected_ident_var_declaration() {
        let parse_err = parse("var 3901");
        assert_matches!(
            parse_err,
            Err(ParseError::ExpectedToken { expected: TokenType::Identifier, .. })
        )
    }

    #[test]
    fn parse_error_expected_equal_after_ident_var_declaration() {
        let parse_err = parse("var x >= 10");
        assert_matches!(
            parse_err,
            Err(ParseError::ExpectedToken { expected: TokenType::Equal, .. })
        )
    }

    #[test]
    fn parse_error_expected_closing_right_brace_for_block() {
        let parse_err = parse("{ var x = 0;");
        assert_matches!(
            parse_err,
            Err(ParseError::ExpectedToken { expected: TokenType::RightBrace, .. })
        )
    }

    #[test]
    fn parse_error_defining_break_outside_loop() {
        let parse_err = parse("if true {break;}");
        assert_matches!(parse_err, Err(ParseError::ExpectedBreakInsideLoop {..}))
    }

    #[test]
    fn parse_error_defining_return_outside_func() {
        let parse_err = parse("if true {return;}");
        assert_matches!(parse_err, Err(ParseError::ExpectedReturnInsideFuncDecl {..}))
    }

    #[test]
    fn parse_error_nested_func_decl() {
        let parse_err = parse("func foo() {func fii() {} }");
        assert_matches!(parse_err, Err(ParseError::ExpectedFuncDeclOutisdeOtherFuncDecl {..}))
    }

    #[test]
    fn parse_errro_expected_closing_right_paren_for_block() {
        let parse_err = parse("var x = (-10 + 10");
        assert_matches!(
            parse_err,
            Err(ParseError::ExpectedToken { expected: TokenType::RightParen, .. })
        )
    }

    #[test]
    fn parse_error_invalid_stmt() {
        let parse_err = parse("10 x lol");
        assert_matches!(parse_err, Err(ParseError::InvalidStmt { .. }));

        let parse_err = parse("true");
        assert_matches!(parse_err, Err(ParseError::InvalidStmt { .. }));
    }

    #[test]
    fn error_expected_semicolon() {
        let parse_err = parse("print 10 ");
        assert_matches!(
            parse_err,
            Err(ParseError::ExpectedToken { expected: TokenType::Semicolon, .. })
        )
    }
}
