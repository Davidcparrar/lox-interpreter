use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier,
    String,
    Number,

    // Keywords.
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    EOF,
}
impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::LeftParen => write!(f, "LEFT_PAREN"),
            TokenType::RightParen => write!(f, "RIGHT_PAREN"),
            TokenType::LeftBrace => write!(f, "LEFT_BRACE"),
            TokenType::RightBrace => write!(f, "RIGHT_BRACE"),
            TokenType::Comma => write!(f, "COMMA"),
            TokenType::Dot => write!(f, "DOT"),
            TokenType::Minus => write!(f, "MINUS"),
            TokenType::Plus => write!(f, "PLUS"),
            TokenType::Semicolon => write!(f, "SEMICOLON"),
            TokenType::Slash => write!(f, "SLASH"),
            TokenType::Star => write!(f, "STAR"),
            TokenType::Equal => write!(f, "EQUAL"),
            TokenType::EqualEqual => write!(f, "EQUAL_EQUAL"),
            TokenType::Bang => write!(f, "BANG"),
            TokenType::BangEqual => write!(f, "BANG_EQUAL"),
            TokenType::Greater => write!(f, "GREATER"),
            TokenType::GreaterEqual => write!(f, "GREATER_EQUAL"),
            TokenType::Less => write!(f, "LESS"),
            TokenType::LessEqual => write!(f, "LESS_EQUAL"),
            TokenType::String => write!(f, "STRING"),
            TokenType::Number => write!(f, "NUMBER"),
            TokenType::EOF => write!(f, "EOF"),
            _ => write!(f, "NOT_IMPLEMENTED"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    token_type: TokenType,
    lexeme: &'a str,
    literal: Option<&'a str>,
    line: usize,
}

impl<'a> Token<'a> {
    pub fn new(
        token_type: TokenType,
        lexeme: &'a str,
        literal: Option<&'a str>,
        line: usize,
    ) -> Self {
        Token {
            token_type,
            lexeme: lexeme,
            literal,
            line,
        }
    }
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.literal {
            Some(literal) => match self.token_type {
                TokenType::String => {
                    write!(f, "{} \"{}\" {}", self.token_type, literal, self.lexeme)
                }
                TokenType::Number => {
                    if self.lexeme.contains(".") {
                        write!(f, "{} {} {}", self.token_type, literal, self.lexeme)
                    } else {
                        write!(f, "{} {} {}.0", self.token_type, literal, self.lexeme)
                    }
                }
                _ => write!(f, "{} {} {}", self.token_type, self.lexeme, literal),
            },
            None => write!(f, "{} {} null", self.token_type, self.lexeme),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_token_display() {
        let token = Token::new(TokenType::LeftParen, "(", None, 1);
        assert_eq!(format!("{}", token), "LEFT_PAREN ( null");

        let token = Token::new(TokenType::String, "hello", Some("hello"), 1);
        assert_eq!(format!("{}", token), "STRING \"hello\" hello");

        let token = Token::new(TokenType::EOF, "", None, 1);
        assert_eq!(format!("{}", token), "EOF  null");

        let token = Token::new(TokenType::Number, "123", Some("123"), 1);
        assert_eq!(format!("{}", token), "NUMBER 123 123.0");

        let token = Token::new(TokenType::Number, "123.456", Some("123.456"), 1);
        assert_eq!(format!("{}", token), "NUMBER 123.456 123.456");
    }
}
