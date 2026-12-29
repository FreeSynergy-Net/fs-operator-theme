//! Tests: the operator takes the `:root` tokens and the part rules of the subset, reports what it leaves out, merges the 3d layers (theme,
//! person, device; an unset key falls through) and skips a bad layer value with its key.
//!
//! Pattern: Table of cases - each test builds one small stylesheet object.

use fs_core_engine_contract::{
    EngineProfile, PostEffect, SceneCode, SceneToken, Token, TokenKind, TokenValue,
};
use fs_object_stylesheet::{
    AtBody, AtKind, AtRule, Declaration, Limits, Property, Rule, Selector, Stylesheet,
};
use fs_operator_theme::{Layer, Layers, LeftOutWhy, ThemeOperator};

fn declaration(property: &str, value: &str, important: bool) -> Declaration {
    let limits = Limits::default();
    Declaration::new(
        Property::new(property, &limits).expect("a property"),
        value,
        important,
        &limits,
    )
    .expect("a declaration")
}

fn style(selector: &str, declarations: Vec<Declaration>) -> Rule {
    Rule::Style {
        selector: Selector::new(selector, &Limits::default()).expect("a selector"),
        declarations,
    }
}

fn root(scene: &[(&str, &str)]) -> Rule {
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

fn sheet(rules: Vec<Rule>) -> Stylesheet {
    Stylesheet::new(rules, &Limits::default()).expect("a sheet")
}

fn operator(three_d: bool) -> ThemeOperator {
    let capabilities = if three_d {
        vec![("3d-scene", "yes")]
    } else {
        vec![]
    };
    ThemeOperator::new(EngineProfile::from_pairs(capabilities, ["page", "ink"]).expect("a profile"))
}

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

#[test]
fn a_scene_token_given_twice_in_the_theme_is_skipped_and_named() {
    let rules = vec![root(&[
        ("background", "#000000"),
        ("background", "#ffffff"),
    ])];
    let out = operator(true)
        .operate("night", &sheet(rules), &Layers::default())
        .expect("a bad scene value does not refuse the look");
    assert_eq!(out.skipped.len(), 1);
    assert_eq!(out.skipped[0].code, SceneCode::TokenDuplicate);
}

#[test]
fn the_layers_merge_theme_then_person_then_device_and_an_unset_key_falls_through() {
    let sheet = sheet(vec![root(&[
        ("camera-fov", "60deg"),
        ("post-effect", "bloom"),
        ("material-roughness", "0.5"),
    ])]);
    let layers = Layers {
        person: Layer::from_pairs([
            ("camera-fov", "45deg"),
            ("post-effect", ""),
            ("material-roughness", "0.2"),
        ]),
        device: Layer::from_pairs([("material-roughness", "0.9")]),
    };
    let out = operator(true)
        .operate("night", &sheet, &layers)
        .expect("merged");
    assert_eq!(
        out.scene.get(SceneToken::CameraFov).map(TokenValue::text),
        Some("45deg".to_owned())
    );
    assert_eq!(
        out.scene.get(SceneToken::PostEffect),
        Some(TokenValue::Word(PostEffect::Bloom))
    );
    assert_eq!(
        out.scene
            .get(SceneToken::MaterialRoughness)
            .map(TokenValue::text),
        Some("0.9".to_owned())
    );
    assert!(out.skipped.is_empty(), "nothing bad: {:?}", out.skipped);
}

#[test]
fn a_bad_layer_value_is_skipped_with_its_key_and_the_lower_layer_stays() {
    let sheet = sheet(vec![root(&[("camera-fov", "60deg")])]);
    let layers = Layers {
        person: Layer::from_pairs([
            ("camera-fov", "wide"),
            ("light-pitch", "95deg"),
            ("sparkle", "1"),
        ]),
        device: Layer::default(),
    };
    let out = operator(true)
        .operate("night", &sheet, &layers)
        .expect("merged");
    assert_eq!(
        out.scene.get(SceneToken::CameraFov).map(TokenValue::text),
        Some("60deg".to_owned())
    );
    assert_eq!(out.scene.get(SceneToken::LightPitch), None);
    let skipped: Vec<(&str, SceneCode)> = out
        .skipped
        .iter()
        .map(|s| (s.word.as_str(), s.code))
        .collect();
    assert_eq!(
        skipped,
        [
            ("camera-fov", SceneCode::TokenValueBad),
            ("light-pitch", SceneCode::TokenValueBad),
            ("sparkle", SceneCode::TokenUnknown),
        ]
    );
}

#[test]
fn an_engine_without_3d_scene_never_gets_the_scene_set() {
    let sheet = sheet(vec![root(&[("camera-fov", "60deg")])]);
    let layers = Layers {
        person: Layer::from_pairs([("camera-fov", "45deg")]),
        device: Layer::default(),
    };
    let out = operator(false)
        .operate("night", &sheet, &layers)
        .expect("a theme");
    assert_eq!(out.scene.iter().count(), 0);
    assert!(out.skipped.is_empty());
}

#[test]
fn a_bad_scene_value_of_the_theme_never_refuses_the_ui_look_on_any_engine() {
    let rules = vec![root(&[("camera-fov", "wide"), ("sparkle", "1")])];
    for three_d in [false, true] {
        let out = operator(three_d)
            .operate("night", &sheet(rules.clone()), &Layers::default())
            .expect("the UI look stands");
        assert_eq!(out.tokens.missing().len(), 0);
        assert_eq!(out.skipped.len(), if three_d { 2 } else { 0 });
        assert_eq!(out.scene.iter().count(), 0);
    }
}

#[test]
fn a_scene_part_rule_is_left_out_not_a_ui_part_rule() {
    let sheet = sheet(vec![
        root(&[]),
        style(
            ".fs-scene-ground",
            vec![declaration("color", "#000000", false)],
        ),
    ]);
    let out = operator(true)
        .operate("night", &sheet, &Layers::default())
        .expect("a theme");
    assert!(out.rules.is_empty());
    assert_eq!(out.left_out.len(), 1);
    assert_eq!(out.left_out[0].why, LeftOutWhy::SelectorNotInSubset);
}
