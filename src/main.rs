use std::env;
use std::fmt;
use std::fs;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenType {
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
            TokenType::EOF => write!(f, "EOF"),
            _ => write!(f, "NOT_IMPLEMENTED"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    token_type: TokenType,
    lexeme: String,
    literal: Option<String>,
    line: usize,
}

impl Token {
    fn new(token_type: TokenType, lexeme: &str, literal: Option<String>, line: usize) -> Self {
        Token {
            token_type,
            lexeme: lexeme.to_string(),
            literal,
            line,
        }
    }
}

struct Scanner {
    source: String,
    current: usize,
    line: usize,
}

impl Scanner {
    fn new(source: String) -> Self {
        Scanner {
            source: source,
            current: 0,
            line: 1,
        }
    }
    fn scan_token(&mut self) -> Option<Token> {
        let c = self.source.chars().nth(self.current)?;
        self.current += 1;
        match c {
            '(' => Some(Token::new(TokenType::LeftParen, "(", None, self.line)),
            ')' => Some(Token::new(TokenType::RightParen, ")", None, self.line)),
            '{' => Some(Token::new(TokenType::LeftBrace, "{", None, self.line)),
            '}' => Some(Token::new(TokenType::RightBrace, "}", None, self.line)),
            ',' => Some(Token::new(TokenType::Comma, ",", None, self.line)),
            '.' => Some(Token::new(TokenType::Dot, ".", None, self.line)),
            '-' => Some(Token::new(TokenType::Minus, "-", None, self.line)),
            '+' => Some(Token::new(TokenType::Plus, "+", None, self.line)),
            ';' => Some(Token::new(TokenType::Semicolon, ";", None, self.line)),
            '/' => Some(Token::new(TokenType::Slash, "/", None, self.line)),
            '*' => Some(Token::new(TokenType::Star, "*", None, self.line)),
            '=' => Some(Token::new(TokenType::Equal, "=", None, self.line)),
            _ => None,
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        writeln!(io::stderr(), "Usage: {} tokenize <filename>", args[0]).unwrap();
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            if !file_contents.is_empty() {
                let mut scanner = Scanner::new(file_contents);
                while let Some(token) = scanner.scan_token() {
                    println!("{} {} null", token.token_type, token.lexeme);
                }
                println!("EOF  null");
            } else {
                println!("EOF  null");
            }
        }
        _ => {
            writeln!(io::stderr(), "Unknown command: {}", command).unwrap();
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_tokenization_paren() {
        let input = "(()";
        let expected_output = vec![
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::RightParen, ")", None, 1),
        ];

        let mut scanner = Scanner::new(input.to_string());
        let mut tokens = Vec::new();
        while let Some(token) = scanner.scan_token() {
            tokens.push(token);
        }

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_tokenization_brace() {
        let input = "{{}}";
        let expected_output = vec![
            Token::new(TokenType::LeftBrace, "{", None, 1),
            Token::new(TokenType::LeftBrace, "{", None, 1),
            Token::new(TokenType::RightBrace, "}", None, 1),
            Token::new(TokenType::RightBrace, "}", None, 1),
        ];

        let mut scanner = Scanner::new(input.to_string());
        let mut tokens = Vec::new();
        while let Some(token) = scanner.scan_token() {
            tokens.push(token);
        }

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_single_char_tokens() {
        let input = "(){}*.+/-";
        let expected_output = vec![
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::RightParen, ")", None, 1),
            Token::new(TokenType::LeftBrace, "{", None, 1),
            Token::new(TokenType::RightBrace, "}", None, 1),
            Token::new(TokenType::Star, "*", None, 1),
            Token::new(TokenType::Dot, ".", None, 1),
            Token::new(TokenType::Plus, "+", None, 1),
            Token::new(TokenType::Slash, "/", None, 1),
            Token::new(TokenType::Minus, "-", None, 1),
        ];

        let mut scanner = Scanner::new(input.to_string());
        let mut tokens = Vec::new();
        while let Some(token) = scanner.scan_token() {
            tokens.push(token);
        }

        assert_eq!(tokens, expected_output);
    }
}
