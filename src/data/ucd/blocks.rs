use std::collections::HashMap;

use crate::codepoint::CodepointsBlock;
use crate::data::UCD_BLOCKS;

const SOURCE: &str = "Blocks.txt";

/// Blocks.txt from the UCD.
///
/// The list of block names for ranges of code points.
///
/// https://www.unicode.org/reports/tr44/#Blocks.txt
pub struct Blocks(HashMap<String, CodepointsBlock>);

impl Blocks {
    pub fn parse() -> Self {
        let mut map = HashMap::new();

        for (i, line) in UCD_BLOCKS.lines().enumerate() {
            #[rustfmt::skip]
            macro_rules! err {
                () => {
                    panic!("Invalid source line: {}[{}]: {}", SOURCE, i + 1, line)
                };
                (prop: $prop: expr, $val: expr) => {
                    panic!("Invalid property `{}` = \"{}\", {}[{}]: {}", $prop, $val, SOURCE, i + 1, line)
                };
                (key: $key: expr) => {
                    panic!("Key already exists: \"{}\", {}[{}]: {}", $key, SOURCE, i + 1, line)
                }
            }

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let (range, name) = line.split_once(';').unwrap_or_else(|| err!());
            let (from, to) = range.split_once("..").unwrap_or_else(|| err!());

            // When comparing block names, casing, whitespace, hyphens, and underbars are ignored.
            let key: String = name
                .chars()
                .filter(|&c| !c.is_whitespace() && c != '_' && c != '-')
                .flat_map(|c| c.to_lowercase())
                .collect();

            let name = name.trim();

            let from = u32::from_str_radix(from, 16).unwrap_or_else(|v| err!(prop: "from", v));
            let to = u32::from_str_radix(to, 16).unwrap_or_else(|_| err!(prop: "to", to));

            if map.contains_key(&key) {
                err!(key: key);
            }

            map.insert(
                key,
                CodepointsBlock {
                    name: name.to_owned(),
                    from,
                    to,
                },
            );
        }

        Self(map)
    }

    pub fn get_by_codepoint(&self, code: u32) -> Option<CodepointsBlock> {
        self.0
            .values()
            .into_iter()
            .find(|block| block.range().contains(&code))
            .cloned()
    }
}
