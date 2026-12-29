//! Tests: the 3d settings merge under the stylesheet value (one resolved value per key, an empty value is unset and leaves the value of the
//! theme); a bad scene value is skipped and named and never refuses the UI look; the Record holds the keys read; scene part rules are left
//! out.
//!
//! Pattern: Table of cases - each test builds one small stylesheet object and one settings stub.

mod common;

use common::{Settings, decide, declaration, operator, root, sheet, style, yes};
use fs_core_engine_contract::{PostEffect, SceneCode, SceneToken, TokenValue};
use fs_core_operator::{OperatorSettings, SettingValue};
use fs_operator_theme::{LeftOutWhy, SCENE_KEY_PREFIX};

#[test]
fn a_scene_token_given_twice_in_the_theme_is_skipped_and_named() {
    let rules = vec![root(&[
        ("background", "#000000"),
        ("background", "#ffffff"),
    ])];
    let out = yes(decide(&operator(true, Settings::none()), sheet(rules)));
    assert_eq!(out.skipped.len(), 1);
    assert_eq!(out.skipped[0].code, SceneCode::TokenDuplicate);
}

#[test]
fn a_setting_wins_over_the_theme_and_an_empty_value_leaves_the_stylesheet_value() {
    let sheet = sheet(vec![root(&[
        ("camera-fov", "60deg"),
        ("post-effect", "bloom"),
        ("material-roughness", "0.5"),
    ])]);
    let settings = Settings::texts(&[
        ("camera-fov", "45deg"),
        ("post-effect", ""),
        ("material-roughness", "0.2"),
    ]);
    let out = yes(decide(&operator(true, settings), sheet));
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
        Some("0.2".to_owned())
    );
    assert_eq!(out.skipped.len(), 0, "nothing bad: {:?}", out.skipped);
}

#[test]
fn a_bad_setting_is_skipped_with_its_key_and_the_theme_value_stays() {
    let sheet = sheet(vec![root(&[("camera-fov", "60deg")])]);
    let settings = Settings::texts(&[("camera-fov", "wide"), ("light-pitch", "95deg")]);
    let out = yes(decide(&operator(true, settings), sheet));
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
            // the order of the scene token table
            ("light-pitch", SceneCode::TokenValueBad),
            ("camera-fov", SceneCode::TokenValueBad),
        ]
    );
}

#[test]
fn a_setting_of_the_wrong_kind_is_skipped() {
    let key = format!("{SCENE_KEY_PREFIX}camera-fov");
    let settings = Settings::raw(&key, SettingValue::Number(45));
    let out = yes(decide(
        &operator(true, settings),
        sheet(vec![root(&[("camera-fov", "60deg")])]),
    ));
    assert_eq!(out.skipped.len(), 1);
    assert_eq!(out.skipped[0].word, "camera-fov");
    assert_eq!(
        out.scene.get(SceneToken::CameraFov).map(TokenValue::text),
        Some("60deg".to_owned())
    );
}

#[test]
fn the_record_holds_the_keys_and_the_values_read_and_nothing_else() {
    let settings = Settings::texts(&[("camera-fov", "45deg")]);
    let out = yes(decide(
        &operator(true, settings),
        sheet(vec![root(&[("camera-fov", "60deg")])]),
    ));
    let key = format!("{SCENE_KEY_PREFIX}camera-fov");
    assert_eq!(
        out.settings.get(&key),
        Some(&SettingValue::Text("45deg".to_owned()))
    );
    assert_eq!(
        out.settings.value(&key),
        Some(SettingValue::Text("45deg".to_owned()))
    );
    assert_eq!(out.settings.len(), 1, "only the keys that held a value");
}

#[test]
fn an_engine_without_3d_scene_never_gets_the_scene_set_and_reads_no_setting() {
    let settings = Settings::texts(&[("camera-fov", "45deg")]);
    let out = yes(decide(
        &operator(false, settings),
        sheet(vec![root(&[("camera-fov", "60deg")])]),
    ));
    assert_eq!(out.scene.iter().count(), 0);
    assert_eq!(out.skipped.len(), 0);
    assert_eq!(out.settings.len(), 0);
}

#[test]
fn a_bad_scene_value_of_the_theme_never_refuses_the_ui_look_on_any_engine() {
    let rules = vec![root(&[("camera-fov", "wide"), ("sparkle", "1")])];
    for three_d in [false, true] {
        let out = yes(decide(
            &operator(three_d, Settings::none()),
            sheet(rules.clone()),
        ));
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
    let out = yes(decide(&operator(true, Settings::none()), sheet));
    assert_eq!(out.rules.len(), 0);
    assert_eq!(out.left_out.len(), 1);
    assert_eq!(out.left_out[0].why, LeftOutWhy::SelectorNotInSubset);
}
