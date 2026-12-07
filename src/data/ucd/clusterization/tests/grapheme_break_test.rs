use std::ops::Deref;

use super::GraphemeBreakRule;
use super::GraphemeBreakTestRuleCode;
use crate::errors::*;

const NAME: &str = "auxilary/GraphemeBreakTest.txt";

/// auxilary/GraphemeBreakTest.txt from the UCD.
///
/// Grapheme clustering tests.
///
/// https://www.unicode.org/reports/tr29
pub struct GraphemeBreakTest(Vec<Vec<GraphemeBreakTestChunk>>);

pub struct GraphemeBreakTestChunk {
    rule: GraphemeBreakRule,
    code: GraphemeBreakTestRuleCode,
    codepoint: u32,
    description: String,
}

impl GraphemeBreakTest {
    pub fn parse(source: &str) -> Result<Self, ParserError> {
        let mut tests = vec![];

        for (i, line) in source.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let (rules, description) =
                line.split_once("#")
                    .ok_or_else(|| ParserError::InvalidSourceLine {
                        source: NAME,
                        line: i + 1,
                    })?;

            let rules = parse_rules(rules, i)?;
            let description = parse_description(description, i)?;

            tests.push(make_entry(rules, description, i)?);
        }

        Ok(Self(tests))
    }
}

impl Deref for GraphemeBreakTest {
    type Target = Vec<Vec<GraphemeBreakTestChunk>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn parse_rules(
    source: &str,
    line_index: usize,
) -> Result<Vec<(GraphemeBreakRule, u32)>, ParserError> {
    macro_rules! err {
        ($prop: expr, $val: expr) => {
            ParserError::InvalidPropertyValue {
                source: NAME,
                line: line_index + 1,
                property: $prop,
                value: $val.to_string(),
            }
        };
    }

    let mut chunks = vec![];

    let mut rule = GraphemeBreakRule::Join;
    let mut code = String::new();

    for c in source.trim().chars() {
        match c {
            '÷' | '×' => {
                if !code.is_empty() {
                    let cp = u32::from_str_radix(&code, 16).map_err(|_| err!("code", code))?;
                    chunks.push((rule, cp));
                };

                rule = GraphemeBreakRule::try_from(c).unwrap();
                code.clear();
            }
            '0'..='9' | 'A'..='F' => code.push(c),
            _ => continue,
        }
    }

    if !code.is_empty() {
        return Err(err!("code", code));
    }

    if rule != GraphemeBreakRule::Break {
        return Err(err!("rule", rule));
    }

    Ok(chunks)
}

fn parse_description(
    source: &str,
    line_index: usize,
) -> Result<Vec<(GraphemeBreakRule, GraphemeBreakTestRuleCode, String)>, ParserError> {
    macro_rules! err {
        ($prop: expr, $val: expr) => {
            ParserError::InvalidPropertyValue {
                source: NAME,
                line: line_index + 1,
                property: $prop,
                value: $val.to_string(),
            }
        };
    }

    let mut chunks = vec![];

    let mut code = String::new();
    let mut desc = String::new();
    let mut rule = None;
    let mut rule_code = GraphemeBreakTestRuleCode::GB02;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum State {
        ExpectRule,
        ExpectCode,
        ExpectDesc,
    }

    let mut state = State::ExpectRule;

    macro_rules! check_state {
        ($state: expr) => {
            if state != $state {
                return Err(ParserError::InvalidSourceLine {
                    source: NAME,
                    line: line_index + 1,
                });
            }
        };
    }
    macro_rules! switch_state {
        ($from: expr, $to: expr) => {
            check_state!($from);
            state = $to
        };
    }

    for c in source.trim().chars() {
        match c {
            '÷' | '×' => {
                if let Some(rule) = rule {
                    chunks.push((rule, rule_code, desc.trim().to_owned()));
                }

                state = State::ExpectRule;

                rule = Some(GraphemeBreakRule::try_from(c).unwrap());
                code.clear();
                desc.clear();
            }
            '[' => {
                switch_state!(State::ExpectRule, State::ExpectCode);
            }
            ']' => {
                switch_state!(State::ExpectCode, State::ExpectDesc);

                rule_code = GraphemeBreakTestRuleCode::try_from(code.as_str()).map_err(|e| {
                    err!(
                        "rule",
                        match e {
                            GraphemesError::InvalidProperty { property } => property,
                        }
                    )
                })?
            }
            _ => match state {
                State::ExpectRule => (),
                State::ExpectCode => code.push(c),
                State::ExpectDesc => desc.push(c),
            },
        }
    }

    if rule != Some(GraphemeBreakRule::Break) {
        return Err(err!(
            "rule",
            match rule {
                Some(rule) => rule.to_string(),
                None => "None".to_owned(),
            }
        ));
    };

    if rule_code != GraphemeBreakTestRuleCode::GB03 {
        return Err(err!("code", rule_code));
    }

    Ok(chunks)
}

fn make_entry(
    rules: Vec<(GraphemeBreakRule, u32)>,
    desc: Vec<(GraphemeBreakRule, GraphemeBreakTestRuleCode, String)>,
    line_index: usize,
) -> Result<Vec<GraphemeBreakTestChunk>, ParserError> {
    macro_rules! err {
        () => {
            return Err(ParserError::InvalidSourceLine {
                source: NAME,
                line: line_index + 1,
            });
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

    Ok(entry)
}
