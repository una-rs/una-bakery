use std::collections::HashMap;

use crate::data::UCD_DERIVED_NORM_PROPS;
use crate::normalization::NormType;
use crate::utils::parse_range;

const SOURCE: &str = "DerivedNormalizationProps.txt";

pub struct QuickChecks {
    pub nfd: QCMap,
    pub nfc: QCMap,
    pub nfkd: QCMap,
    pub nfkc: QCMap,
}

pub struct QCMap(HashMap<u32, char>);

impl QCMap {
    pub fn get(&self, code: u32) -> char {
        match self.0.get(&code) {
            Some(&c) => c,
            None => 'Y',
        }
    }
}

/// Quick Checks: DerivedNormalizationProps.txt from the UCD.
///
/// https://www.unicode.org/reports/tr44/#Decompositions_and_Normalization
impl QuickChecks {
    pub fn parse() -> Self {
        let mut nfd = HashMap::new();
        let mut nfc = HashMap::new();
        let mut nfkd = HashMap::new();
        let mut nfkc = HashMap::new();

        for (i, line) in UCD_DERIVED_NORM_PROPS.lines().enumerate() {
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

            let [codes, group, value]: [&str; 3] = match line
                .split(';')
                .map(str::trim)
                .collect::<Vec<_>>()
                .try_into()
            {
                Ok(v) => v,
                Err(_) => continue,
            };

            let mark = value.trim().chars().next().unwrap_or_else(|| err!());

            if (["NFD_QC", "NFKD_QC"].contains(&group) && !['Y', 'N'].contains(&mark))
                || (["NFC_QC", "NFKC_QC"].contains(&group) && !['Y', 'N', 'M'].contains(&mark))
            {
                err!(prop: "value", mark);
            }

            let map = match group {
                "NFD_QC" => &mut nfd,
                "NFKD_QC" => &mut nfkd,
                "NFC_QC" => &mut nfc,
                "NFKC_QC" => &mut nfkc,
                _ => continue,
            };

            let (from, to) = parse_range(codes, SOURCE, line, i + 1);

            for code in from..=to {
                map.insert(code, mark);
            }
        }

        Self {
            nfd: QCMap(nfd),
            nfc: QCMap(nfc),
            nfkd: QCMap(nfkd),
            nfkc: QCMap(nfkc),
        }
    }

    pub fn composing(&self, norm_type: NormType) -> &QCMap {
        match norm_type {
            NormType::Canonical => &self.nfc,
            NormType::Compatibility => &self.nfkc,
        }
    }
}
