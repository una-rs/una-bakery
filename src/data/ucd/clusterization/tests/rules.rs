use std::fmt::Display;

use crate::errors::GraphemesError;

#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(u8)]
pub enum GraphemeBreakRule {
    Join,
    Break,
}

impl TryFrom<char> for GraphemeBreakRule {
    type Error = GraphemesError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let value = match value {
            '×' => Self::Join,
            '÷' => Self::Break,
            _ => {
                return Err(GraphemesError::InvalidProperty {
                    property: value.to_string(),
                });
            }
        };

        Ok(value)
    }
}

impl Display for GraphemeBreakRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            GraphemeBreakRule::Join => "×",
            GraphemeBreakRule::Break => "÷",
        })
    }
}

/// Not the original TR29 GB codes.
///
/// auxiliary/GraphemeBreakTest.html
#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(u8)]
pub enum GraphemeBreakTestRuleCode {
    GB02,
    GB03,
    GB3,
    GB4,
    GB5,
    GB6,
    GB7,
    GB8,
    GB9,
    GB91,
    GB92,
    GB93,
    GB11,
    GB12,
    GB13,
    GB999,
}

impl TryFrom<&str> for GraphemeBreakTestRuleCode {
    type Error = GraphemesError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let rule = match value {
            "0.2" => Self::GB02,
            "0.3" => Self::GB03,
            "3.0" => Self::GB3,
            "4.0" => Self::GB4,
            "5.0" => Self::GB5,
            "6.0" => Self::GB6,
            "7.0" => Self::GB7,
            "8.0" => Self::GB8,
            "9.0" => Self::GB9,
            "9.1" => Self::GB91,
            "9.2" => Self::GB92,
            "9.3" => Self::GB93,
            "11.0" => Self::GB11,
            "12.0" => Self::GB12,
            "13.0" => Self::GB13,
            "999.0" => Self::GB999,
            _ => {
                return Err(GraphemesError::InvalidProperty {
                    property: value.to_owned(),
                });
            }
        };

        Ok(rule)
    }
}

impl Display for GraphemeBreakTestRuleCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            GraphemeBreakTestRuleCode::GB02 => "0.2",
            GraphemeBreakTestRuleCode::GB03 => "0.3",
            GraphemeBreakTestRuleCode::GB3 => "3.0",
            GraphemeBreakTestRuleCode::GB4 => "4.0",
            GraphemeBreakTestRuleCode::GB5 => "5.0",
            GraphemeBreakTestRuleCode::GB6 => "6.0",
            GraphemeBreakTestRuleCode::GB7 => "7.0",
            GraphemeBreakTestRuleCode::GB8 => "8.0",
            GraphemeBreakTestRuleCode::GB9 => "9.0",
            GraphemeBreakTestRuleCode::GB91 => "9.1",
            GraphemeBreakTestRuleCode::GB92 => "9.2",
            GraphemeBreakTestRuleCode::GB93 => "9.3",
            GraphemeBreakTestRuleCode::GB11 => "11.0",
            GraphemeBreakTestRuleCode::GB12 => "12.0",
            GraphemeBreakTestRuleCode::GB13 => "13.0",
            GraphemeBreakTestRuleCode::GB999 => "999.0",
        })
    }
}
