use crate::errors::GraphemesError;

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
    type Error = GraphemesError;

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
                return Err(GraphemesError::InvalidProperty {
                    property: value.to_owned(),
                });
            }
        };

        Ok(value)
    }
}
