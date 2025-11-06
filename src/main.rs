use std::env;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use thiserror::Error;

#[derive(Error, Debug)]
enum TokenError {
    #[error("[line {line}] Error: Unexpected character: {character}")]
    InvalidToken { line: usize, character: char },
}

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
            TokenType::EqualEqual => write!(f, "EQUAL_EQUAL"),
            TokenType::Bang => write!(f, "BANG"),
            TokenType::BangEqual => write!(f, "BANG_EQUAL"),
            TokenType::Greater => write!(f, "GREATER"),
            TokenType::GreaterEqual => write!(f, "GREATER_EQUAL"),
            TokenType::Less => write!(f, "LESS"),
            TokenType::LessEqual => write!(f, "LESS_EQUAL"),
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

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.literal {
            Some(literal) => write!(f, "{} {} {}", self.token_type, self.lexeme, literal),
            None => write!(f, "{} {} null", self.token_type, self.lexeme),
        }
    }
}

struct Scanner {
    source: String,
    current: usize,
    line: usize,
    had_error: bool,
}

impl Scanner {
    fn new(source: String) -> Self {
        Scanner {
            source: source,
            current: 0,
            line: 1,
            had_error: false,
        }
    }

    fn scan_token(&mut self) -> Option<Token> {
        dbg!("Scanning token at {}", self.current);

        let c = self.source.chars().nth(self.current)?;
        self.current += 1;

        if c.is_whitespace() {
            dbg!("Skipping whitespace");
            return None;
        }

        if c == '/' {
            dbg!("Found slash");
            if self.peek_one() == Some('/') {
                dbg!("Found Comment");
                self.advance_until('\n');
                dbg!(self.current);
                return None;
            }
            dbg!("Is not a comment");
        }

        if !c.is_alphanumeric() {
            match self.scan_non_alphanumeric(c, self.line) {
                Ok(tok) => Some(tok),
                Err(e) => {
                    eprintln!("{e}");
                    self.had_error = true;
                    None
                }
            }
        } else {
            None
        }
    }

    fn advance_until(&mut self, delimiter: char) {
        while !self.is_at_end() && self.peek_one() != Some(delimiter) {
            dbg!(self.current, self.peek_one().unwrap_or('~'));
            self.current += 1;
        }
    }

    fn peek_one(&self) -> Option<char> {
        if self.is_at_end() {
            None
        } else {
            Some(self.source.chars().nth(self.current)?)
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn if_match_advance(&mut self, expected: char) -> bool {
        if self.peek_one() == Some(expected) {
            self.current += 1;
            true
        } else {
            false
        }
    }

    fn match_two_char(
        &mut self,
        expected: char,
        single: TokenType,
        double: TokenType,
        single_char: char,
        line: usize,
    ) -> Result<Token, TokenError> {
        if self.if_match_advance(expected) {
            Ok(Token::new(
                double,
                &format!("{}{}", single_char, expected),
                None,
                line,
            ))
        } else {
            Ok(Token::new(single, &single_char.to_string(), None, line))
        }
    }
    fn scan_non_alphanumeric(&mut self, c: char, line: usize) -> Result<Token, TokenError> {
        match c {
            '(' => Ok(Token::new(TokenType::LeftParen, "(", None, line)),
            ')' => Ok(Token::new(TokenType::RightParen, ")", None, line)),
            '{' => Ok(Token::new(TokenType::LeftBrace, "{", None, line)),
            '}' => Ok(Token::new(TokenType::RightBrace, "}", None, line)),
            ',' => Ok(Token::new(TokenType::Comma, ",", None, line)),
            '.' => Ok(Token::new(TokenType::Dot, ".", None, line)),
            '-' => Ok(Token::new(TokenType::Minus, "-", None, line)),
            '+' => Ok(Token::new(TokenType::Plus, "+", None, line)),
            ';' => Ok(Token::new(TokenType::Semicolon, ";", None, line)),
            '/' => Ok(Token::new(TokenType::Slash, "/", None, line)),
            '*' => Ok(Token::new(TokenType::Star, "*", None, line)),
            '=' => self.match_two_char('=', TokenType::Equal, TokenType::EqualEqual, '=', line),
            '!' => self.match_two_char('=', TokenType::Bang, TokenType::BangEqual, '!', line),
            '>' => self.match_two_char('=', TokenType::Greater, TokenType::GreaterEqual, '>', line),
            '<' => self.match_two_char('=', TokenType::Less, TokenType::LessEqual, '<', line),
            _ => Err(TokenError::InvalidToken {
                line: line,
                character: c,
            }),
        }
    }

    fn run(&mut self) -> Result<Vec<Token>, TokenError> {
        let mut tokens = Vec::new();
        while !self.is_at_end() {
            if let Some(token) = self.scan_token() {
                tokens.push(token);
            }
        }
        Ok(tokens)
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

            let mut tokens = Vec::new();
            let is_file_empty = file_contents.is_empty();
            let mut scanner = Scanner::new(file_contents);
            if !is_file_empty {
                tokens = scanner.run().unwrap();
            }

            tokens.push(Token::new(TokenType::EOF, "", None, scanner.line));

            for token in tokens {
                println!("{}", token);
            }

            if scanner.had_error {
                std::process::exit(65);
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
        let tokens = scanner.run().unwrap();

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
        let tokens = scanner.run().unwrap();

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
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_bad_tokens() {
        let input = ",.$(#$$$$&&&((";
        let expected_output = vec![
            Token::new(TokenType::Comma, ",", None, 1),
            Token::new(TokenType::Dot, ".", None, 1),
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::LeftParen, "(", None, 1),
        ];

        let mut scanner = Scanner::new(input.to_string());
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_double_char_tokens() {
        let input = "==/==!=>=<=";
        let expected_output = vec![
            Token::new(TokenType::EqualEqual, "==", None, 1),
            Token::new(TokenType::Slash, "/", None, 1),
            Token::new(TokenType::EqualEqual, "==", None, 1),
            Token::new(TokenType::BangEqual, "!=", None, 1),
            Token::new(TokenType::GreaterEqual, ">=", None, 1),
            Token::new(TokenType::LessEqual, "<=", None, 1),
        ];

        let mut scanner = Scanner::new(input.to_string());
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_comment() {
        let input = "// This is a comment";
        let expected_output = Vec::new();
        let mut scanner = Scanner::new(input.to_string());
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_comments_with_newline() {
        let input = "\
        // This is a comment
        (/)"
        .to_string();
        let expected_output = vec![
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::Slash, "/", None, 1),
            Token::new(TokenType::RightParen, ")", None, 1),
        ];

        let mut scanner = Scanner::new(input.to_string());
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }
}
