use std::collections::HashMap;
use std::ops::Deref;

use crate::codepoint::{EmojiProperties, EmojiProperty};
use crate::data::UCD_EMOJI_DATA;
use crate::utils::parse_range;

const SOURCE: &str = "emoji/emoji-data.txt";

pub struct EmojiPropertiesMap(HashMap<u32, EmojiProperties>);

impl EmojiPropertiesMap {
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

            let property = EmojiProperty::try_from(prop.trim())
                .unwrap_or_else(|e| err!(prop: e.name, e.value));

            for cp in from..=to {
                map.entry(cp)
                    .or_insert(EmojiProperties::default())
                    .set(property, true);
            }
        }

        Self(map)
    }

    pub fn get(&self, cp: u32) -> EmojiProperties {
        self.0.get(&cp).copied().unwrap_or_default()
    }
}

impl Deref for EmojiPropertiesMap {
    type Target = HashMap<u32, EmojiProperties>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
