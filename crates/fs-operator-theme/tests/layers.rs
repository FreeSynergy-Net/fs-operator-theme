//! Tests: the 3d layers merge theme, person, device; an unset key falls through; a bad scene value is skipped and named and never refuses
//! the UI look; scene part rules are left out.
//!
//! Pattern: Table of cases - each test builds one small stylesheet object.

mod common;

use common::{declaration, operator, root, sheet, style};
use fs_core_engine_contract::{PostEffect, SceneCode, SceneToken, TokenValue};
use fs_operator_theme::{Layer, Layers, LeftOutWhy};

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
    assert_eq!(out.skipped.len(), 0);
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
    assert_eq!(out.rules.len(), 0);
    assert_eq!(out.left_out.len(), 1);
    assert_eq!(out.left_out[0].why, LeftOutWhy::SelectorNotInSubset);
}
