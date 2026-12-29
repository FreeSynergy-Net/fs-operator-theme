//! Helpers of the tests: small stylesheet objects and an operator for an engine with or without `3d-scene`.

use fs_core_engine_contract::{EngineProfile, Token, TokenKind};
use fs_object_stylesheet::{Declaration, Limits, Property, Rule, Selector, Stylesheet};
use fs_operator_theme::ThemeOperator;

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

pub fn operator(three_d: bool) -> ThemeOperator {
    let capabilities = if three_d {
        vec![("3d-scene", "yes")]
    } else {
        vec![]
    };
    ThemeOperator::new(EngineProfile::from_pairs(capabilities, ["page", "ink"]).expect("a profile"))
}
