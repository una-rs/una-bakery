use std::ops::Deref;

use crate::codepoint::GraphemeClusterBreakProperty;
use crate::data::UCD_GBP;
use crate::utils::parse_range;

const SOURCE: &str = "auxiliary/GraphemeBreakProperty.txt";

/// auxiliary/GraphemeBreakProperty.txt from the UCD.
///
/// Grapheme break property.
///
/// https://www.unicode.org/reports/tr29
pub struct GraphemeBreakPropertyData(Vec<GraphemeClusterBreakProperty>);

impl GraphemeBreakPropertyData {
    pub fn parse() -> Self {
        let mut gb: Vec<GraphemeClusterBreakProperty> = Vec::new();

        for (i, line) in UCD_GBP.lines().enumerate() {
            #[rustfmt::skip]
            macro_rules! err {
                () => {
                    panic!("Invalid source line: {}[{}]: {}", SOURCE, i + 1, line)
                };
                (prop: $prop: expr, $val: expr) => {
                    panic!("Invalid property `{}` = \"{}\", {}[{}]: {}", $prop, $val, SOURCE, i + 1, line)
                };
            }

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let data = line.split_once('#').map_or(line, |(d, _)| d);

            let (range, value) = data.split_once(';').unwrap_or_else(|| err!());

            let gcb = GraphemeClusterBreakProperty::try_from(value.trim())
                .unwrap_or_else(|e| err!(prop: e.name, e.value));

            let (from, to) = parse_range(range, SOURCE, line, i + 1);

            let from = from as usize;
            let to = to as usize;

            if gb.len() <= to {
                gb.resize(to + 1, GraphemeClusterBreakProperty::Other);
            }

            gb[from..=to].fill(gcb);
        }

        Self(gb)
    }

    pub fn get(&self, cp: u32) -> GraphemeClusterBreakProperty {
        let cp = cp as usize;

        match cp < self.0.len() {
            true => self.0[cp],
            false => GraphemeClusterBreakProperty::Other,
        }
    }
}

impl Deref for GraphemeBreakPropertyData {
    type Target = Vec<GraphemeClusterBreakProperty>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
