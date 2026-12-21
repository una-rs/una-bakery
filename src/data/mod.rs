pub mod ucd;

macro_rules! ucd_file {
    ($name:ident, $file:literal) => {
        const $name: &str = include_str!(concat!("./../../input/UCD_18.0.0/", $file));
    };
}

ucd_file!(UCD_BLOCKS, "Blocks.txt");
ucd_file!(UCD_DATA, "UnicodeData.txt");
ucd_file!(UCD_COMPOSITION_EXCLUSIONS, "CompositionExclusions.txt");
ucd_file!(UCD_DERIVED_NORM_PROPS, "DerivedNormalizationProps.txt");
ucd_file!(UCD_NORMALIZATION_TESTS, "NormalizationTest.txt");
ucd_file!(UCD_DERIVED_CORE_PROPS, "DerivedCoreProperties.txt");
ucd_file!(UCD_GBP, "auxiliary/GraphemeBreakProperty.txt");
ucd_file!(UCD_GBP_TESTS, "auxiliary/GraphemeBreakTest.txt");
ucd_file!(UCD_EMOJI_DATA, "emoji/emoji-data.txt");
