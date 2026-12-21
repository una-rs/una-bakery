mod classifier;
mod output;
mod table;

use std::fmt::Display;

pub use classifier::*;
pub use output::*;
pub use table::*;

pub struct PropertyValueError {
    pub name: String,
    pub value: String,
}

impl PropertyValueError {
    pub fn new(name: &str, val: &str) -> Self {
        Self {
            name: name.to_owned(),
            value: val.to_owned(),
        }
    }
}

impl Display for PropertyValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.name, self.value)
    }
}
