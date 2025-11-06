use thiserror::Error;

#[derive(Error, Debug)]
pub enum TokenError {
    #[error("[line {line}] Error: Unexpected character: {character}")]
    InvalidToken { line: usize, character: char },
    #[error("[line {line}] Error: Unterminated string.")]
    UnterminatedString { line: usize },
    #[error("[line {line}] Error: Undefined number.")]
    UndefinedNumber { line: usize },
}
