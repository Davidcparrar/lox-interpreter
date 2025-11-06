use thiserror::Error;

#[derive(Error, Debug)]
pub enum TokenError {
    #[error("[line {line}] Error: Unexpected character: {character}")]
    InvalidToken { line: usize, character: char },
}
