use std::collections::HashMap;

use crate::codepoint::{DerivedCoreProperties, InCB};
use crate::data::UCD_DERIVED_CORE_PROPS;
use crate::utils::parse_range;

const SOURCE: &str = "DerivedCoreProperties.txt";

/// DerivedCoreProperties.txt from the UCD.
///
/// Code point properties that can be derived from the UCD data files.
///
/// https://www.unicode.org/reports/tr44/#DerivedCoreProperties.txt
pub struct DerivedCorePropertiesMap(HashMap<u32, DerivedCoreProperties>);

impl DerivedCorePropertiesMap {
    pub fn parse() -> Self {
        let mut map = HashMap::new();

        for (i, line) in UCD_DERIVED_CORE_PROPS.lines().enumerate() {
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

            let (from, to) = parse_range(range, SOURCE, line, i + 1);
            let value = value.trim();

            for cp in from..=to {
                let props: &mut DerivedCoreProperties = map.entry(cp).or_default();

                macro_rules! check_incb {
                    () => {
                        if props.incb != InCB::None {
                            err!(prop: "InCB property", value)
                        }
                    };
                }

                match value {
                    "Math" => props.math = true,
                    "Alphabetic" => props.alphabetic = true,
                    "Lowercase" => props.lowercase = true,
                    "Uppercase" => props.uppercase = true,
                    "Cased" => props.cased = true,
                    "Case_Ignorable" => props.case_ignorable = true,
                    "Changes_When_Lowercased" => props.changes_when_lowercased = true,
                    "Changes_When_Uppercased" => props.changes_when_uppercased = true,
                    "Changes_When_Titlecased" => props.changes_when_titlecased = true,
                    "Changes_When_Casefolded" => props.changes_when_casefolded = true,
                    "Changes_When_Casemapped" => props.changes_when_casemapped = true,
                    "ID_Start" => props.id_start = true,
                    "ID_Continue" => props.id_continue = true,
                    "XID_Start" => props.xid_start = true,
                    "XID_Continue" => props.xid_continue = true,
                    "Default_Ignorable_Code_Point" => props.default_ignorable_codepoint = true,
                    "Grapheme_Extend" => props.grapheme_extend = true,
                    "Grapheme_Base" => props.grapheme_base = true,
                    "Grapheme_Link" => props.grapheme_link = true,
                    "InCB; Linker" => {
                        check_incb!();
                        props.incb = InCB::Linker;
                    }
                    "InCB; Consonant" => {
                        check_incb!();
                        props.incb = InCB::Consonant;
                    }
                    "InCB; Extend" => {
                        check_incb!();
                        props.incb = InCB::Extend;
                    }
                    _ => err!(),
                }
            }
        }

        Self(map)
    }

    pub fn get(&self, cp: u32) -> DerivedCoreProperties {
        match self.0.get(&cp) {
            Some(v) => *v,
            None => DerivedCoreProperties::default(),
        }
    }
}
