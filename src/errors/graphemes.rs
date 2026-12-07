use std::fmt::{Display, Formatter, Result};

#[derive(Debug, PartialEq)]
pub enum GraphemesError {
    InvalidProperty { property: String },
}

impl Display for GraphemesError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            GraphemesError::InvalidProperty { property } => {
                write!(f, "invalid property: {}", property)
            }
        }
    }
}
