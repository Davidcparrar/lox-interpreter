use crate::error::TokenError;
use crate::token::{Token, TokenType};

pub struct Scanner<'a> {
    source: &'a str,
    current: usize,
    pub line: usize,
    pub had_error: bool,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Scanner {
            source: source,
            current: 0,
            line: 1,
            had_error: false,
        }
    }
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn had_error(&self) -> bool {
        self.had_error
    }

    fn byte_index_at_char(&self, char_pos: usize) -> usize {
        self.source
            .char_indices()
            .nth(char_pos)
            .map(|(i, _)| i)
            .unwrap_or(self.source.len())
    }

    fn scan_token(&mut self) -> Option<Token<'a>> {
        let c = self.source.chars().nth(self.current)?;
        // dbg!((c, self.current));
        self.current += 1;

        if c == '\n' {
            self.line += 1;
            return None;
        }

        if c.is_whitespace() {
            // dbg!("Skipping whitespace");
            return None;
        }

        if c == '/' {
            // dbg!("Found slash");
            if self.peek_one() == Some('/') {
                // dbg!("Found Comment");
                self.advance_until('\n');
                // dbg!(self.current);
                return None;
            }
            // dbg!("Is not a comment");
        }

        if c == '"' {
            match self.find_literal() {
                Ok(tok) => return Some(tok),
                Err(e) => {
                    eprintln!("{e}");
                    self.had_error = true;
                    return None;
                }
            }
        }

        if c.is_numeric() {
            match self.scan_number() {
                Ok(tok) => return Some(tok),
                Err(e) => {
                    eprintln!("{e}");
                    self.had_error = true;
                    return None;
                }
            }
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

    fn scan_number(&mut self) -> Result<Token<'a>, TokenError> {
        // `self.current` is at the first char *after* the opening quote.
        let start_char = self.current;
        let found = self.advance_until_whitespace();
        dbg!(start_char);
        dbg!(found);
        dbg!(self.current);

        if found {
            // Inner content is from start_char .. self.current (char positions)
            let inner_start = self.byte_index_at_char(start_char - 1);
            let inner_end = self.byte_index_at_char(self.current);
            let inner: &'a str = &self.source[inner_start..inner_end];

            dbg!(inner);
            Ok(Token::new(TokenType::Number, inner, Some(inner), self.line))
        } else {
            Err(TokenError::UnterminatedString { line: self.line })
        }
    }

    fn find_literal(&mut self) -> Result<Token<'a>, TokenError> {
        // `self.current` is at the first char *after* the opening quote.
        let start_char = self.current;
        let found = self.advance_until('"');

        if found {
            // Inner content is from start_char .. self.current (char positions)
            let inner_start = self.byte_index_at_char(start_char);
            let inner_end = self.byte_index_at_char(self.current);
            let inner: &'a str = &self.source[inner_start..inner_end];

            // Now skip the closing quote
            self.current += 1;

            // Full lexeme includes quotes: opening is at (start_char - 1),
            // current is now one char past the closing quote.
            let lex_start = self.byte_index_at_char(start_char - 1);
            let lex_end = self.byte_index_at_char(self.current);
            let lexeme: &'a str = &self.source[lex_start..lex_end];

            Ok(Token::new(
                TokenType::String,
                lexeme,
                Some(inner),
                self.line,
            ))
        } else {
            Err(TokenError::UndefinedNumber { line: self.line })
        }
    }

    fn advance_until(&mut self, delimiter: char) -> bool {
        while !self.is_at_end() && self.peek_one() != Some(delimiter) {
            // dbg!(self.current, self.peek_one().unwrap_or('~'));
            self.current += 1;
        }
        if self.is_at_end() {
            false
        } else {
            true
        }
    }
    fn advance_until_whitespace(&mut self) -> bool {
        while !self.is_at_end() && !self.peek_one().unwrap_or('~').is_whitespace() {
            dbg!(self.current, self.peek_one().unwrap_or('~'));
            self.current += 1;
        }
        true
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
        single: (TokenType, &'static str),
        double: (TokenType, &'static str),
        line: usize,
    ) -> Result<Token<'a>, TokenError> {
        if self.if_match_advance(expected) {
            Ok(Token::new(double.0, double.1, None, line))
        } else {
            Ok(Token::new(single.0, single.1, None, line))
        }
    }

    fn scan_non_alphanumeric(&mut self, c: char, line: usize) -> Result<Token<'a>, TokenError> {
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
            '=' => self.match_two_char(
                '=',
                (TokenType::Equal, "="),
                (TokenType::EqualEqual, "=="),
                line,
            ),
            '!' => self.match_two_char(
                '=',
                (TokenType::Bang, "!"),
                (TokenType::BangEqual, "!="),
                line,
            ),
            '>' => self.match_two_char(
                '=',
                (TokenType::Greater, ">"),
                (TokenType::GreaterEqual, ">="),
                line,
            ),
            '<' => self.match_two_char(
                '=',
                (TokenType::Less, "<"),
                (TokenType::LessEqual, "<="),
                line,
            ),
            _ => Err(TokenError::InvalidToken { line, character: c }),
        }
    }

    pub fn run(&mut self) -> Result<Vec<Token<'a>>, TokenError> {
        let mut tokens = Vec::new();
        while !self.is_at_end() {
            if let Some(token) = self.scan_token() {
                tokens.push(token);
            }
        }
        Ok(tokens)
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

        let mut scanner = Scanner::new(&input);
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

        let mut scanner = Scanner::new(&input);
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

        let mut scanner = Scanner::new(&input);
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

        let mut scanner = Scanner::new(&input);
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

        let mut scanner = Scanner::new(&input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_comment() {
        let input = "// This is a comment";
        let expected_output = Vec::new();
        let mut scanner = Scanner::new(input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_comments_with_newline() {
        let input = "// This is a comment
        (/)"
        .to_string();
        let expected_output = vec![
            Token::new(TokenType::LeftParen, "(", None, 2),
            Token::new(TokenType::Slash, "/", None, 2),
            Token::new(TokenType::RightParen, ")", None, 2),
        ];

        let mut scanner = Scanner::new(&input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_multiline() {
        let input = "# (
            )   @"
            .to_string();
        let expected_output = vec![
            Token::new(TokenType::LeftParen, "(", None, 1),
            Token::new(TokenType::RightParen, ")", None, 2),
        ];

        let mut scanner = Scanner::new(&input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_string_literal() {
        let input = "\"Hello, world!\"".to_string();
        let expected_output = vec![Token::new(
            TokenType::String,
            "\"Hello, world!\"",
            Some("Hello, world!"),
            1,
        )];

        let mut scanner = Scanner::new(&input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_number_literal() {
        let input = "123".to_string();
        let expected_output = vec![Token::new(TokenType::Number, "123", Some("123"), 1)];

        let mut scanner = Scanner::new(&input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }

    #[test]
    fn test_number_literal_with_decimal() {
        let input = "123.456".to_string();
        let expected_output = vec![Token::new(TokenType::Number, "123.456", Some("123.456"), 1)];

        let mut scanner = Scanner::new(&input);
        let tokens = scanner.run().unwrap();

        assert_eq!(tokens, expected_output);
    }
}
