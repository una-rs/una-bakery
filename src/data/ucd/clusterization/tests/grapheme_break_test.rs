use std::ops::Deref;

use super::GraphemeBreakRule;
use super::GraphemeBreakTestRuleCode;
use crate::data::UCD_GBP_TESTS;

const SOURCE: &str = "auxiliary/GraphemeBreakTest.txt";

/// auxiliary/GraphemeBreakTest.txt from the UCD.
///
/// Grapheme clustering tests.
///
/// https://www.unicode.org/reports/tr29
pub struct GraphemeBreakTests(Vec<Vec<GraphemeBreakTestChunk>>);

pub struct GraphemeBreakTestChunk {
    pub rule: GraphemeBreakRule,
    pub code: GraphemeBreakTestRuleCode,
    pub codepoint: u32,
    pub description: String,
}

impl GraphemeBreakTests {
    pub fn parse() -> Self {
        let mut tests = vec![];

        for (i, line) in UCD_GBP_TESTS.lines().enumerate() {
            #[rustfmt::skip]
            macro_rules! err {
                () => {
                    panic!("Invalid source line: {}[{}]: {}", SOURCE, i + 1, line)
                };
            }

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let (rules, description) = line.split_once("#").unwrap_or_else(|| err!());

            let rules = parse_rules(rules, i + 1);
            let description = parse_description(description, i + 1);

            tests.push(make_entry(rules, description, line, i + 1));
        }

        Self(tests)
    }
}

impl Deref for GraphemeBreakTests {
    type Target = Vec<Vec<GraphemeBreakTestChunk>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn parse_rules(line: &str, line_index: usize) -> Vec<(GraphemeBreakRule, u32)> {
    #[rustfmt::skip]
    macro_rules! err {
        (prop: $prop: expr, $val: expr) => {
            panic!("Invalid property `{}` = \"{}\", {}[{}]: {}", $prop, $val, SOURCE, line_index, line)
        };
    }

    let mut chunks = vec![];

    let mut rule = GraphemeBreakRule::Join;
    let mut code = String::new();

    for c in line.trim().chars() {
        match c {
            '÷' | '×' => {
                if !code.is_empty() {
                    let cp =
                        u32::from_str_radix(&code, 16).unwrap_or_else(|_| err!(prop: "code", code));
                    chunks.push((rule, cp));
                };

                rule =
                    GraphemeBreakRule::try_from(c).unwrap_or_else(|e| err!(prop: e.name, e.value));
                code.clear();
            }
            '0'..='9' | 'A'..='F' => code.push(c),
            _ => continue,
        }
    }

    if !code.is_empty() {
        err!(prop: "code", code);
    }

    if rule != GraphemeBreakRule::Break {
        err!(prop: "rule", rule);
    }

    chunks
}

fn parse_description(
    line: &str,
    line_index: usize,
) -> Vec<(GraphemeBreakRule, GraphemeBreakTestRuleCode, String)> {
    #[rustfmt::skip]
    macro_rules! err {
        () => {
            panic!("Invalid source line: {}[{}]: {}", SOURCE, line_index, line)
        };
        (prop: $prop: expr, $val: expr) => {
            panic!("Invalid property `{}` = \"{}\", {}[{}]: {}", $prop, $val, SOURCE, line_index, line)
        };
    }

    let mut chunks = vec![];

    let mut code = String::new();
    let mut desc = String::new();
    let mut rule = None;
    let mut rule_code = GraphemeBreakTestRuleCode::GB02;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum State {
        Rule,
        Code,
        Desc,
    }

    let mut expect = State::Rule;

    macro_rules! check_state {
        ($state: expr) => {
            if expect != $state {
                err!();
            }
        };
    }
    macro_rules! switch_state {
        ($from: expr, $to: expr) => {
            check_state!($from);
            expect = $to
        };
    }

    for c in line.trim().chars() {
        match c {
            '÷' | '×' => {
                if let Some(rule) = rule {
                    chunks.push((rule, rule_code, desc.trim().to_owned()));
                }

                expect = State::Rule;

                rule = Some(
                    GraphemeBreakRule::try_from(c).unwrap_or_else(|e| err!(prop: e.name, e.value)),
                );

                code.clear();
                desc.clear();
            }
            '[' => {
                switch_state!(State::Rule, State::Code);
            }
            ']' => {
                switch_state!(State::Code, State::Desc);

                rule_code = GraphemeBreakTestRuleCode::try_from(code.as_str())
                    .unwrap_or_else(|e| err!(prop: e.name, e.value))
            }
            _ => match expect {
                State::Rule => (),
                State::Code => code.push(c),
                State::Desc => desc.push(c),
            },
        }
    }

    if rule != Some(GraphemeBreakRule::Break) {
        err!(prop: "rule",
            match rule {
                Some(rule) => rule.to_string(),
                None => "None".to_owned(),
            }
        );
    };

    if rule_code != GraphemeBreakTestRuleCode::GB03 {
        err!(prop: "code", rule_code);
    }

    chunks
}

fn make_entry(
    rules: Vec<(GraphemeBreakRule, u32)>,
    desc: Vec<(GraphemeBreakRule, GraphemeBreakTestRuleCode, String)>,
    line: &str,
    line_index: usize,
) -> Vec<GraphemeBreakTestChunk> {
    #[rustfmt::skip]
    macro_rules! err {
        () => {
            panic!("Invalid source line: {}[{}]: {}", SOURCE, line_index, line)
        };
    }

    if rules.len() != desc.len() {
        err!();
    }

    let mut entry = vec![];

    for i in 0..rules.len() {
        if rules[i].0 != desc[i].0 {
            err!();
        }

        entry.push(GraphemeBreakTestChunk {
            rule: rules[i].0,
            code: desc[i].1,
            codepoint: rules[i].1,
            description: desc[i].2.clone(),
        });
    }

    entry
}
