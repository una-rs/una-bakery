use crate::codepoint::GraphemeClusterBreakProperty as GCB;
use crate::codepoint::InCB;

use crate::data::ucd::DerivedCorePropertiesMap;
use crate::data::ucd::clusterization::GraphemeBreakPropertyData;
use crate::data::ucd::clusterization::GraphemeBreakRule as GCBRule;
use crate::data::ucd::clusterization::GraphemeBreakTestRuleCode as GCBCode;
use crate::data::ucd::emoji::EmojiPropertiesMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraphemeChunk {
    pub rule: GCBRule,
    pub rule_code: GCBCode,
    pub codepoint: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
enum InCBState {
    None,
    Linker,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
enum EmojiState {
    None,
    ExtendedPictographic,
    ZeroWidthJoiner,
}

/// Grapheme clusterization. Source is a slice of a valid code points.
pub fn clusterize_graphemes(
    source: &[u32],
    gcb: &GraphemeBreakPropertyData,
    props_map: &DerivedCorePropertiesMap,
    emoji_map: &EmojiPropertiesMap,
) -> Vec<GraphemeChunk> {
    let mut chunks = vec![];

    if source.is_empty() {
        return chunks;
    }

    let mut prev = GCB::Other;
    let mut ri: usize = 0;
    let mut incb_state = InCBState::None;
    let mut emoji_state = EmojiState::None;

    for (i, &cp) in source.iter().enumerate() {
        let current = gcb.get(cp);
        let incb = props_map.get(cp).incb;
        let ext_pict = emoji_map.get(cp).extended_pictographic;

        let (rule, code) =
            // GB1
            if i == 0 {
                (GCBRule::Break, GCBCode::GB1)
            }
            // GB3
            else if prev == GCB::CR && current == GCB::LF {
                (GCBRule::Join, GCBCode::GB3)
            }
            // GB4
            else if matches!(prev, GCB::Control | GCB::CR | GCB::LF) {
                (GCBRule::Break, GCBCode::GB4)
            }
            // GB5
            else if matches!(current, GCB::Control | GCB::CR | GCB::LF) {
                (GCBRule::Break, GCBCode::GB5)
            }
            // GB6
            else if prev == GCB::L && matches!(current, GCB::L | GCB::V | GCB::LV | GCB::LVT) {
                (GCBRule::Join, GCBCode::GB6)
            }
            // GB7
            else if matches!(prev, GCB::LV | GCB::V) && matches!(current, GCB::V | GCB::T) {
                (GCBRule::Join, GCBCode::GB7)
            }
            // GB8
            else if current == GCB::T && matches!(prev, GCB::LVT | GCB::T) {
                (GCBRule::Join, GCBCode::GB8)
            }
            // GB9
            else if matches!(current, GCB::Extend | GCB::ZeroWidthJoiner) {
                (GCBRule::Join, GCBCode::GB9)
            }
            // GB9a
            else if current == GCB::SpacingMark {
                (GCBRule::Join, GCBCode::GB91)
            }
            // GB9b
            else if prev == GCB::Prepend {
                (GCBRule::Join, GCBCode::GB92)
            }
            // GB9c
            else if incb_state == InCBState::Linker && incb == InCB::Consonant {
                (GCBRule::Join, GCBCode::GB93)
            }
            // GB11
            else if emoji_state == EmojiState::ZeroWidthJoiner && ext_pict {
                (GCBRule::Join, GCBCode::GB11)
            }
            // GB12, GB13
            else if current == GCB::RegionalIndicator && prev == GCB::RegionalIndicator {
                if ri & 1 == 1 {
                    let code = if ri == i { GCBCode::GB12 } else { GCBCode::GB13 };
                    (GCBRule::Join, code)
                } else {
                    (GCBRule::Break, GCBCode::GB999)
                }
            }
            // GB999
            else {
                (GCBRule::Break, GCBCode::GB999)
            };

        chunks.push(GraphemeChunk {
            rule,
            rule_code: code,
            codepoint: cp,
        });

        // Regional Indicator (GB12, GB13)
        if current == GCB::RegionalIndicator {
            ri += 1;
        } else {
            ri = 0;
        }

        // InCB (GB9c)
        incb_state = match (incb, incb_state) {
            (InCB::Linker, _) => InCBState::Linker,
            (InCB::Extend, InCBState::Linker) => InCBState::Linker,
            _ => InCBState::None,
        };

        // Emojis (GB11)
        emoji_state = match (ext_pict, emoji_state, current) {
            (true, _, _) => EmojiState::ExtendedPictographic,
            (false, EmojiState::ExtendedPictographic, GCB::Extend) => {
                EmojiState::ExtendedPictographic
            }
            (false, EmojiState::ExtendedPictographic, GCB::ZeroWidthJoiner) => {
                EmojiState::ZeroWidthJoiner
            }
            _ => EmojiState::None,
        };

        prev = current;
    }

    chunks
}
