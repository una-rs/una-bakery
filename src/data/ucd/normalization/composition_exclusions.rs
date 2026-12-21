use std::ops::Deref;

use crate::data::UCD_COMPOSITION_EXCLUSIONS;

const SOURCE: &str = "CompositionExclusions.txt";

/// CompositionExclusions.txt from the UCD.
///
/// Composition exclusions cannot be computed algorithmically; this list is manually maintained by the Unicode Consortium.
///
/// https://www.unicode.org/reports/tr15/#Primary_Exclusion_List_Table
pub struct CompositionExclusions(Vec<u32>);

impl CompositionExclusions {
    pub fn parse() -> Self {
        let mut exclusions = vec![];

        for (i, line) in UCD_COMPOSITION_EXCLUSIONS.lines().enumerate() {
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

            let (code, _) = line.split_once('#').unwrap_or_else(|| err!());

            let code =
                u32::from_str_radix(code.trim(), 16).unwrap_or_else(|_| err!(prop: "code", code));

            exclusions.push(code);
        }

        Self(exclusions)
    }
}

impl Deref for CompositionExclusions {
    type Target = Vec<u32>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
