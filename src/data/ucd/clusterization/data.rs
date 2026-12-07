use std::ops::Deref;

use crate::{codepoint::GraphemeClusterBreakProperty, errors::*};

const NAME: &str = "auxilary/GraphemeBreakProperty.txt";

/// auxilary/GraphemeBreakProperty.txt from the UCD.
///
/// Grapheme break property.
///
/// https://www.unicode.org/reports/tr29
pub struct GraphemeBreakPropertyData(Vec<GraphemeClusterBreakProperty>);

impl GraphemeBreakPropertyData {
    pub fn parse(source: &str) -> Result<Self, ParserError> {
        let mut gb: Vec<GraphemeClusterBreakProperty> = Vec::new();

        for (i, line) in source.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let data = line.split_once('#').map_or(line, |(d, _)| d);

            let (range, value) =
                data.split_once(';')
                    .ok_or_else(|| ParserError::InvalidSourceLine {
                        source: NAME,
                        line: i + 1,
                    })?;

            let gcb = GraphemeClusterBreakProperty::try_from(value.trim()).map_err(|e| match e {
                GraphemesError::InvalidProperty { property } => ParserError::InvalidPropertyValue {
                    source: NAME,
                    line: i + 1,
                    property: "GCB type",
                    value: property,
                },
            })?;

            let (from, to) = parse_range(range, i)?;

            let from = usize::try_from(from).expect("u32 always fits in usize");
            let to = usize::try_from(to).expect("u32 always fints in usize");

            gb.resize(to + 1, GraphemeClusterBreakProperty::Other);
            gb[from..=to].fill(gcb);
        }

        Ok(Self(gb))
    }
}

impl Deref for GraphemeBreakPropertyData {
    type Target = Vec<GraphemeClusterBreakProperty>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn parse_range(range: &str, i: usize) -> Result<(u32, u32), ParserError> {
    macro_rules! err {
        ($prop:expr, $val:expr) => {
            ParserError::InvalidPropertyValue {
                source: NAME,
                line: i + 1,
                property: $prop,
                value: $val.to_string(),
            }
        };
    }

    let range = range.trim();

    let result = match range.split_once("..") {
        Some((from, to)) => {
            let from = u32::from_str_radix(from, 16).map_err(|_| err!("code", from))?;
            let to = u32::from_str_radix(to, 16).map_err(|_| err!("code", to))?;

            (from, to)
        }
        None => {
            let cp = u32::from_str_radix(range, 16).map_err(|_| err!("code", range))?;

            (cp, cp)
        }
    };

    Ok(result)
}
