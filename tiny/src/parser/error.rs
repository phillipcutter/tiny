use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct SyntaxError(pub String, pub String);

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Syntax error occurred, expected '{}' but got '{}'",
            self.0, self.1
        )
    }
}
