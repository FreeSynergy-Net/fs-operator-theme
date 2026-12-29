//! Helpers of the tests: small stylesheet objects and an operator for an engine with or without `3d-scene`.

#![allow(
    dead_code,
    reason = "every test file takes its own part of the helpers"
)]

use fs_core_engine_contract::{EngineProfile, Token, TokenKind};
use fs_object_stylesheet::{Declaration, Limits, Property, Rule, Selector, Stylesheet};
use std::collections::BTreeMap;

use fs_core_operator::{Operator, OperatorSettings, Outcome, SettingValue};
use fs_operator_theme::{SCENE_KEY_PREFIX, ThemeInput, ThemeOperator, ThemeOutput};

pub fn declaration(property: &str, value: &str, important: bool) -> Declaration {
    let limits = Limits::default();
    Declaration::new(
        Property::new(property, &limits).expect("a property"),
        value,
        important,
        &limits,
    )
    .expect("a declaration")
}

pub fn style(selector: &str, declarations: Vec<Declaration>) -> Rule {
    Rule::Style {
        selector: Selector::new(selector, &Limits::default()).expect("a selector"),
        declarations,
    }
}

pub fn root(scene: &[(&str, &str)]) -> Rule {
    let mut declarations: Vec<Declaration> = Token::ALL
        .iter()
        .map(|t| {
            let value = if t.kind() == TokenKind::Length {
                "4px"
            } else {
                "#102030"
            };
            declaration(&format!("--fs-{}", t.word()), value, false)
        })
        .collect();
    for (word, value) in scene {
        declarations.push(declaration(&format!("--fs-scene-{word}"), value, false));
    }
    style(":root", declarations)
}

pub fn sheet(rules: Vec<Rule>) -> Stylesheet {
    Stylesheet::new(rules, &Limits::default()).expect("a sheet")
}

/// The settings of a test: the resolved value of each key (the settings stack is the host's; a test hands over the result).
pub struct Settings(BTreeMap<String, SettingValue>);

impl Settings {
    pub fn none() -> Self {
        Self(BTreeMap::new())
    }

    /// Text values of the 3d settings by scene token word.
    pub fn texts(pairs: &[(&str, &str)]) -> Self {
        Self(
            pairs
                .iter()
                .map(|(word, text)| {
                    (
                        format!("{SCENE_KEY_PREFIX}{word}"),
                        SettingValue::Text((*text).to_owned()),
                    )
                })
                .collect(),
        )
    }

    pub fn raw(key: &str, value: SettingValue) -> Self {
        Self(BTreeMap::from([(key.to_owned(), value)]))
    }
}

impl OperatorSettings for Settings {
    fn value(&self, key: &str) -> Option<SettingValue> {
        self.0.get(key).cloned()
    }
}

pub fn operator(three_d: bool, settings: Settings) -> ThemeOperator<Settings> {
    let capabilities = if three_d {
        vec![("3d-scene", "yes")]
    } else {
        vec![]
    };
    ThemeOperator::new(
        EngineProfile::from_pairs(capabilities, ["page", "ink"]).expect("a profile"),
        settings,
    )
}

/// The operator's answer for the look `night`.
pub fn decide(operator: &ThemeOperator<Settings>, sheet: Stylesheet) -> Outcome<ThemeOutput> {
    operator.decide(&ThemeInput::new("night", sheet))
}

/// The yes of the answer; a no, a nothing or a not-yet fails the test.
pub fn yes(outcome: Outcome<ThemeOutput>) -> ThemeOutput {
    match outcome {
        Outcome::Yes(output) => output,
        other => panic!("expected a yes: {:?}", other.forget()),
    }
}

/// The code of a no.
pub fn no_code(outcome: &Outcome<ThemeOutput>) -> String {
    match outcome {
        Outcome::No(refusal) => refusal.code.clone(),
        _ => panic!("expected a no"),
    }
}

/// The key of the words of a scene refusal (what a no carries).
pub fn key(code: fs_core_engine_contract::SceneCode) -> String {
    fs_core_code::message_key(code)
}
