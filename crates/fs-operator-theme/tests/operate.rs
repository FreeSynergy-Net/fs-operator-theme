//! Tests: the operator takes the `:root` tokens and the part rules of the subset, reports what it leaves out, and refuses a theme with a missing
//! required token or an unknown one.
//!
//! Pattern: Table of cases - each test builds one small stylesheet object.

mod common;

use common::{declaration, operator, root, sheet, style};
use fs_core_engine_contract::{SceneCode, Token, TokenKind};
use fs_object_stylesheet::{AtBody, AtKind, AtRule, Declaration, Limits, Rule};
use fs_operator_theme::{Layers, LeftOutWhy};

#[test]
fn a_theme_gives_its_tokens_its_part_rules_and_what_it_leaves_out() {
    let sheet = sheet(vec![
        root(&[]),
        style(
            ".fs-grid-row",
            vec![
                declaration("background", "var(--fs-surface)", false),
                declaration("gap", "2px", false),
                declaration("color", "url(x.png)", false),
                declaration("padding", "4px", true),
            ],
        ),
        style(
            ".fs-item-disabled .fs-item-label",
            vec![declaration("color", "#888888", false)],
        ),
        Rule::At(
            AtRule::new(
                AtKind::Media,
                "(min-width: 600px)",
                AtBody::Rules(vec![]),
                &Limits::default(),
            )
            .expect("an at-rule"),
        ),
    ]);
    let out = operator(false)
        .operate("night", &sheet, &Layers::default())
        .expect("a theme");
    assert_eq!(out.tokens.missing().len(), 0);
    assert_eq!(out.rules.len(), 1);
    assert_eq!(out.rules[0].class, "fs-grid-row");
    assert_eq!(
        out.rules[0].declarations,
        [("background".to_owned(), "var(--fs-surface)".to_owned())]
    );
    let left: Vec<(&str, LeftOutWhy)> = out
        .left_out
        .iter()
        .map(|l| (l.what.as_str(), l.why))
        .collect();
    assert_eq!(
        left,
        [
            (".fs-grid-row { gap }", LeftOutWhy::PropertyNotInSubset),
            (".fs-grid-row { color }", LeftOutWhy::ValueNotInSubset),
            (".fs-grid-row { padding }", LeftOutWhy::ValueNotInSubset),
            (
                ".fs-item-disabled .fs-item-label",
                LeftOutWhy::SelectorNotInSubset
            ),
            ("@media (min-width: 600px)", LeftOutWhy::AtRuleNotInSubset),
        ]
    );
}

#[test]
fn a_missing_required_token_refuses_the_look_and_an_unknown_token_refuses_the_theme() {
    let mut declarations: Vec<Declaration> = Token::ALL
        .iter()
        .filter(|t| t.word() != "page")
        .map(|t| {
            declaration(
                &format!("--fs-{}", t.word()),
                if t.kind() == TokenKind::Length {
                    "4px"
                } else {
                    "#102030"
                },
                false,
            )
        })
        .collect();
    let refused = operator(false)
        .operate(
            "night",
            &sheet(vec![style(":root", declarations.clone())]),
            &Layers::default(),
        )
        .expect_err("page is required");
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
    declarations.push(declaration("--fs-sparkle", "#000000", false));
    let refused = operator(false)
        .operate(
            "night",
            &sheet(vec![style(":root", declarations)]),
            &Layers::default(),
        )
        .expect_err("an unknown token");
    assert_eq!(refused.code(), SceneCode::TokenUnknown);
}
