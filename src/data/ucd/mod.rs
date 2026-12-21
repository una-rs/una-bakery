mod blocks;
mod derived_core;
mod unicode_data;

pub mod clusterization;
pub mod emoji;
pub mod normalization;

pub use blocks::*;
pub use derived_core::*;
pub use unicode_data::*;

pub struct UCD {
    pub blocks: Blocks,
    pub unicode: UnicodeData,
    pub composition_exclusions: normalization::CompositionExclusions,
    pub quick_checks: normalization::QuickChecks,
    pub compressed_ccc: crate::codepoint::CompressedCCCMap,
}

impl UCD {
    pub fn new() -> Self {
        let blocks = Blocks::parse();
        let unicode = UnicodeData::parse(&blocks);
        let composition_exclusions = normalization::CompositionExclusions::parse();
        let quick_checks = normalization::QuickChecks::parse();
        let compressed_ccc = crate::codepoint::CompressedCCCMap::generate(&unicode);

        Self {
            blocks,
            unicode,
            composition_exclusions,
            quick_checks,
            compressed_ccc,
        }
    }
}

impl Default for UCD {
    fn default() -> Self {
        Self::new()
    }
}
