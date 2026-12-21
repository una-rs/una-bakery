use std::fmt::Display;

use crate::errors::PropertyValueError;

/// Grapheme cluster break property.
///
/// UCD: auxilary/GraphemeBreakProperty.txt
#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(u8)]
pub enum GraphemeClusterBreakProperty {
    Other,       // XX
    SpacingMark, // SM
    CR,          // CR
    LF,          // LF
    Extend,      // EX

    LVT, // LVT
    LV,  // LV
    L,   // L
    V,   // V
    T,   // T

    Prepend, // PP
    Control, // CN

    ZeroWidthJoiner,   // ZWJ
    RegionalIndicator, // RI
}

// TR29: these GCB properties are obsolete and unused.
// P.S. auxiliary/GraphemeBreakTest.html ???
//
// GCB; EB                               ; E_Base
// GCB; EBG                              ; E_Base_GAZ
// GCB; EM                               ; E_Modifier
// GCB; GAZ                              ; Glue_After_Zwj

impl TryFrom<&str> for GraphemeClusterBreakProperty {
    type Error = PropertyValueError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = match value {
            "SpacingMark" => Self::SpacingMark,
            "CR" => Self::CR,
            "LF" => Self::LF,
            "Extend" => Self::Extend,
            "LVT" => Self::LVT,
            "LV" => Self::LV,
            "L" => Self::L,
            "V" => Self::V,
            "T" => Self::T,
            "Prepend" => Self::Prepend,
            "Control" => Self::Control,
            "ZWJ" => Self::ZeroWidthJoiner,
            "Regional_Indicator" => Self::RegionalIndicator,
            _ => {
                return Err(PropertyValueError::new("GCB property", value));
            }
        };

        Ok(value)
    }
}

impl Display for GraphemeClusterBreakProperty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            GraphemeClusterBreakProperty::Other => "XX",
            GraphemeClusterBreakProperty::SpacingMark => "SM",
            GraphemeClusterBreakProperty::CR => "CR",
            GraphemeClusterBreakProperty::LF => "LF",
            GraphemeClusterBreakProperty::Extend => "EX",
            GraphemeClusterBreakProperty::LVT => "LVT",
            GraphemeClusterBreakProperty::LV => "LV",
            GraphemeClusterBreakProperty::L => "L",
            GraphemeClusterBreakProperty::V => "V",
            GraphemeClusterBreakProperty::T => "T",
            GraphemeClusterBreakProperty::Prepend => "PP",
            GraphemeClusterBreakProperty::Control => "CN",
            GraphemeClusterBreakProperty::ZeroWidthJoiner => "ZWJ",
            GraphemeClusterBreakProperty::RegionalIndicator => "RI",
        };

        f.write_str(str)
    }
}
