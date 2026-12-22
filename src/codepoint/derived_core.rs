use std::fmt::Display;

/// Derived core properties.
///
/// UCD: DerivedCoreProperties.txt
///
/// https://www.unicode.org/reports/tr44/#DerivedCoreProperties.txt
#[derive(Debug, Copy, Clone, PartialEq, Default)]
pub struct DerivedCoreProperties {
    pub math: bool,
    pub alphabetic: bool,
    pub lowercase: bool,
    pub uppercase: bool,
    pub cased: bool,
    pub case_ignorable: bool,
    pub changes_when_lowercased: bool,
    pub changes_when_uppercased: bool,
    pub changes_when_titlecased: bool,
    pub changes_when_casefolded: bool,
    pub changes_when_casemapped: bool,
    pub id_start: bool,
    pub id_continue: bool,
    pub xid_start: bool,
    pub xid_continue: bool,
    pub default_ignorable_codepoint: bool,
    pub grapheme_extend: bool,
    pub grapheme_base: bool,
    pub grapheme_link: bool,
    pub incb: InCB,
}

/// Indic_Conjunct_Break property.
#[derive(Debug, Copy, Clone, PartialEq, Default)]
#[repr(u8)]
pub enum InCB {
    #[default]
    None,
    Linker,
    Consonant,
    Extend,
}

impl Display for InCB {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            InCB::None => "None",
            InCB::Linker => "Linker",
            InCB::Consonant => "Consonant",
            InCB::Extend => "Extend",
        };

        write!(f, "{}", value)
    }
}
