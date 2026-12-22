use una_bakery::clusterization::GraphemeChunk;
use una_bakery::clusterization::clusterize_graphemes;
use una_bakery::codepoint::GraphemeClusterBreakProperty as GCB;
use una_bakery::codepoint::InCB;
use una_bakery::data::ucd::DerivedCorePropertiesMap;
use una_bakery::data::ucd::clusterization::GraphemeBreakPropertyData;
use una_bakery::data::ucd::clusterization::GraphemeBreakTestChunk;
use una_bakery::data::ucd::clusterization::GraphemeBreakTests;
use una_bakery::data::ucd::emoji::EmojiPropertiesMap;

#[test]
fn grapheme_clusterization_tests() {
    let gcbp = GraphemeBreakPropertyData::parse();
    let tests = GraphemeBreakTests::parse();
    let props_map = DerivedCorePropertiesMap::parse();
    let emoji_props_map = EmojiPropertiesMap::parse();

    for (index, test) in tests.iter().enumerate() {
        let codepoints: Vec<u32> = test.iter().map(|entry| entry.codepoint).collect();

        let test = chunks_vec(test);
        let result = clusterize_graphemes(codepoints.as_slice(), &gcbp, &props_map, &emoji_props_map);

        if test != result {
            panic!(
                "Grapheme clusterization test failure (test #{}):\nTEST:   {}\nRESULT: {}\n",
                index + 1,
                chunks_str(&test),
                chunks_str(&result)
            );
        }
    }
}

fn chunks_vec(chunks: &[GraphemeBreakTestChunk]) -> Vec<GraphemeChunk> {
    chunks
        .iter()
        .map(|c| GraphemeChunk {
            rule: c.rule,
            rule_code: c.code,
            codepoint: c.codepoint,
        })
        .collect()
}

fn chunks_str(s: &[GraphemeChunk]) -> String {
    let mut result = vec![];

    for te in s.iter() {
        result.push(format!(
            "{}[{}] `U+{:04X}`",
            te.rule, te.rule_code, te.codepoint
        ));
    }

    result.join(" ")
}

/// GCB + InCB properties
#[test]
fn test_incb() {
    let props_map = DerivedCorePropertiesMap::parse();
    let gcbm = GraphemeBreakPropertyData::parse();

    for (cp, gcb) in gcbm.iter().enumerate() {
        let props = props_map.get(cp as u32);

        match props.incb {
            InCB::None => (),
            InCB::Linker => {
                assert!(*gcb == GCB::Extend || *gcb == GCB::Other);
            }
            InCB::Consonant => {
                assert_eq!(*gcb, GCB::Other);
            }
            InCB::Extend => {
                assert!(*gcb == GCB::Extend || *gcb == GCB::ZeroWidthJoiner);
            }
        }
    }
}
