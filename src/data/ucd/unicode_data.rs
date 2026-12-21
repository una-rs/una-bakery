use std::collections::HashMap;
use std::ops::{Deref, Index};

use crate::codepoint::*;
use crate::data::UCD_DATA;
use crate::data::ucd::blocks::Blocks;

const PRIVATE_USE_START: u32 = 0xF0000;
const CODEPOINT_COLUMNS_COUNT: usize = 15;

const SOURCE: &str = "UnicodeData.txt";

pub struct UnicodeData(HashMap<u32, Codepoint>);

impl UnicodeData {
    pub fn parse(blocks: &Blocks) -> Self {
        let mut map: HashMap<u32, Codepoint> = HashMap::new();
        let mut range_start: Option<Codepoint> = None;

        for (i, line) in UCD_DATA.lines().enumerate() {
            #[rustfmt::skip]
            macro_rules! err {
                () => {
                    panic!("Invalid source line: {}[{}]: {}", SOURCE, i + 1, line)
                };
                (invalid range line) => {
                    panic!("Invalid range line: {}[{}]: {}", SOURCE, i + 1, line)
                }
            }

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let codepoint = parse_codepoint(line, blocks, i + 1);

            if !codepoint.name.starts_with('<') || codepoint.name == "<control>" {
                map.insert(codepoint.code, codepoint);
                continue;
            }

            if codepoint.code >= PRIVATE_USE_START
                || codepoint.name.contains("Private Use")
                || codepoint.name.contains("Surrogate")
            {
                continue;
            }

            // CJK, Hangul, Tangut, Jurchen, Seal ranges.
            if !codepoint.name.starts_with("<CJK")
                && !codepoint.name.starts_with("<Tangut")
                && !codepoint.name.starts_with("<Hangul")
                && !codepoint.name.starts_with("<Jurchen")
                && !codepoint.name.starts_with("<Seal")
            {
                err!(invalid range line);
            }

            if codepoint.name.ends_with("First>") {
                range_start = Some(codepoint);
                continue;
            }

            if !codepoint.name.ends_with("Last>") {
                err!(invalid range line);
            }

            let group_codepoint = range_start.unwrap_or_else(|| err!());

            // In our case, code point names are not important.
            // If needed, they can be obtained from UCD: extracted/DerivedName.txt

            let trimmed_group_name = &group_codepoint.name[1..group_codepoint.name.len() - 8];

            for code in group_codepoint.code..=codepoint.code {
                let mut codepoint = group_codepoint.clone();

                codepoint.code = code;
                codepoint.name = format!("{} - {:X}", trimmed_group_name, code);

                map.insert(code, codepoint);
            }

            range_start = None;
        }

        Self(map)
    }
}

impl Deref for UnicodeData {
    type Target = HashMap<u32, Codepoint>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Index<u32> for UnicodeData {
    type Output = Codepoint;

    fn index(&self, key: u32) -> &Self::Output {
        &self.0[&key]
    }
}

fn parse_codepoint(line: &str, blocks: &Blocks, line_number: usize) -> Codepoint {
    macro_rules! unwrap {
        ($expr: expr) => {
            $expr.unwrap_or_else(|e| panic!("{}, {}[{}]: {}", e, SOURCE, line_number, line))
        };
    }

    let props: Vec<&str> = line.split(';').collect();

    if props.len() != CODEPOINT_COLUMNS_COUNT {
        panic!(
            "Invalid columns count: {}, {}[{}]: {}",
            props.len(),
            SOURCE,
            line_number,
            line
        )
    }

    // Code and name.
    let code = unwrap!(u32::from_str_radix(props[0], 16));
    let name = props[1].to_owned();

    // General category and canonical combining class (CCC).
    let gc = unwrap!(GeneralCategory::try_from(props[2]));
    let ccc = unwrap!(CanonicalCombiningClass::try_from(props[3]));

    // Bidi class and Bidi Mirrored.
    let bc = unwrap!(BidiClass::try_from(props[4]));
    let bidi_mirrored = unwrap!(BidiMirrored::try_from(props[9]));

    // Decomposition mapping and decomposition tag.
    let decomposition = unwrap!(Decomposition::try_from(props[5]));

    // Various numeric values.
    let numeric = unwrap!(NumericType::try_from((props[6], props[7], props[8])));

    // Simple case mappings (if present).
    let simple_uppercase_mapping = unwrap!(SimpleCaseMapping::try_from(props[12]));
    let simple_lowercase_mapping = unwrap!(SimpleCaseMapping::try_from(props[13]));
    let simple_titlecase_mapping = unwrap!(SimpleCaseMapping::try_from(props[14]));

    // Skip columns 10 and 11:
    //
    // * Unicode_1_Name (Obsolete as of Unicode 6.2.0)
    // * ISO_Comment (Obsolete as of Unicode 5.2.0; Deprecated and Stabilized as of 6.0.0)

    Codepoint {
        code,
        name: name.clone(),
        gc,
        ccc,
        bc,
        numeric,
        bidi_mirrored,
        simple_uppercase_mapping,
        simple_lowercase_mapping,
        simple_titlecase_mapping,
        decomposition_tag: decomposition.tag,
        decomposition: decomposition.codes,
        block: blocks.get_by_codepoint(code),
    }
}
