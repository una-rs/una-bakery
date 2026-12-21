use std::collections::HashMap;
use std::ops::Deref;

use crate::codepoint::{EmojiProperties, EmojiProperty};
use crate::data::UCD_EMOJI_DATA;
use crate::utils::parse_range;

const SOURCE: &str = "emoji/emoji-data.txt";

pub struct EmojiData(HashMap<u32, EmojiProperties>);

impl EmojiData {
    pub fn parse() -> Self {
        let mut map = HashMap::new();

        for (i, line) in UCD_EMOJI_DATA.lines().enumerate() {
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

            let (range, desc) = line.split_once(';').unwrap_or_else(|| err!());
            let (prop, _) = desc.split_once('#').unwrap_or_else(|| err!());
            let (from, to) = parse_range(range, SOURCE, line, i + 1);

            let property =
                EmojiProperty::try_from(prop.trim()).unwrap_or_else(|e| err!(prop: e.name, e.value));

            for cp in from..=to {
                map.entry(cp)
                    .or_insert(EmojiProperties::default())
                    .set(property, true);
            }
        }

        Self(map)
    }
}

impl Deref for EmojiData {
    type Target = HashMap<u32, EmojiProperties>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
