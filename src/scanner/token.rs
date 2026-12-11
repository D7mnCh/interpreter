#[derive(Clone, Debug, PartialEq)]
// token == valid word/lexeme
pub struct Token {
    token_type: TokenType,
    lexeme: String,
    literal: String,
    line: usize,
    lexeme_pos_current_line: usize,
}

impl Token {
    pub fn new(
        // it was set Option<TokenType> as a type, with it i could have None TokenType,
        //i could just continue or do early return when face None situation
        token_type: TokenType,
        lexeme: String,
        literal: String, // NOTE i think it should be generic type, not a String
        line: usize,
        lexeme_pos_current_line: usize,
    ) -> Self {
        Self { token_type, lexeme, literal, line, lexeme_pos_current_line }
    }

    pub fn get_token_type(&self) -> TokenType {
        self.token_type.clone()
    }

    pub fn get_lexeme(&self) -> &String {
        &self.lexeme
    }

    pub fn get_literal(&self) -> &String {
        &self.literal
    }

    pub fn get_line(&self) -> usize {
        self.line
    }

    pub fn get_lexeme_pos_current_line(&self) -> usize {
        self.lexeme_pos_current_line
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Asterisk,
    // needed in parser
    Eof,

    // one or two character tokens.
    Bang, // -> !
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // literals.
    Identifier,
    StringLiter,
    // NOTE turn Number into an Int and Float ?
    Number,

    // keywords.
    Func,
    End,
    And,
    Or,
    Struct,
    If,
    Else,
    False,
    True,
    For,
    Nil,
    Print,
    Return,
    SelfKeyword,
    Var,
    While,
}

impl TokenType {
    pub fn as_str(&self) -> &'static str {
        match self {
            // Single-character tokens.
            Self::LeftParen => "(",
            Self::RightParen => ")",
            Self::LeftBrace => "{",
            Self::RightBrace => "}",
            Self::Comma => ",",
            Self::Dot => ".",
            Self::Minus => "-",
            Self::Plus => "+",
            Self::Semicolon => ";",
            Self::Slash => "/",
            Self::Asterisk => "*",
            Self::Eof => "EOF",

            // One or two character tokens.
            Self::Bang => "!",
            Self::BangEqual => "!=",
            Self::Equal => "=",
            Self::EqualEqual => "==",
            Self::Greater => ">",
            Self::GreaterEqual => ">=",
            Self::Less => "<",
            Self::LessEqual => "<=",

            // Literals.
            Self::Identifier => "identifier",
            Self::StringLiter => "string",
            Self::Number => "number",

            // Keywords.
            Self::Func => "func",
            Self::End => "end",
            Self::And => "&&",
            Self::Or => "||",
            Self::Struct => "struct",
            Self::If => "if",
            Self::Else => "else",
            Self::False => "false",
            Self::True => "true",
            Self::For => "for",
            Self::Nil => "nil",
            Self::Print => "print",
            Self::Return => "return",
            Self::SelfKeyword => "self",
            Self::Var => "var",
            Self::While => "while",
        }
    }
}
