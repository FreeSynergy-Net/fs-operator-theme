//! The merge of the scene values: the theme's `:root`, then the one resolved value of each 3d setting; a value the one reader refuses is
//! skipped and named. An empty value is unset and leaves the value of the theme.
//!
//! Pattern: Layered override (the stylesheet under the resolved setting) + Report (the skipped list).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_engine_contract::{SceneCode, SceneRefusal, SceneToken, SceneTokenSet};
use fs_core_operator::{OperatorSettings, Reading, Record, SettingValue};

use crate::output::Skipped;

/// The start of the key of a 3d setting: the key of a scene token is this + its word. The module that stores themes declares the settings
/// under the same prefix (its test holds the two equal).
pub const SCENE_KEY_PREFIX: &str = "module.themes.3d.";

/// The scene values after the merge, what was skipped and the settings the merge read.
pub(crate) struct Merged {
    pub scene: SceneTokenSet,
    pub skipped: Vec<Skipped>,
    pub record: Record,
}

/// One scene value of the theme or of a setting: checked one by one by the one reader; a value it refuses (a bad value, an unknown word, a
/// word the theme gives twice) is skipped and named, the lower value stays.
fn take(
    texts: &mut BTreeMap<SceneToken, String>,
    skipped: &mut Vec<Skipped>,
    word: &str,
    text: &str,
    in_theme: bool,
) {
    let checked = SceneTokenSet::from_pairs([(word, text)]).and_then(|_| SceneToken::parse(word));
    match checked {
        Ok(token) if in_theme && texts.contains_key(&token) => skipped.push(Skipped {
            word: word.to_owned(),
            code: SceneCode::TokenDuplicate,
        }),
        Ok(token) => {
            texts.insert(token, text.to_owned());
        }
        Err(refusal) => skipped.push(Skipped {
            word: word.to_owned(),
            code: refusal.code(),
        }),
    }
}

/// The scene tokens of the theme with the resolved value of each 3d setting over them.
pub(crate) fn merge_scene<S: OperatorSettings + ?Sized>(
    theme: &[(String, String)],
    settings: &S,
) -> Result<Merged, SceneRefusal> {
    let mut texts: BTreeMap<SceneToken, String> = BTreeMap::new();
    let mut skipped = Vec::new();
    for (word, text) in theme {
        take(&mut texts, &mut skipped, word, text, true);
    }
    let mut reading = Reading::new(settings);
    for token in SceneToken::ALL {
        let key = format!("{SCENE_KEY_PREFIX}{}", token.word());
        match reading.get(&key) {
            Some(SettingValue::Text(text)) if !text.trim().is_empty() => {
                take(&mut texts, &mut skipped, token.word(), text.trim(), false);
            }
            // an empty text is unset; the key is in the record either way
            Some(SettingValue::Text(_)) | None => {}
            Some(_) => skipped.push(Skipped {
                word: token.word().to_owned(),
                code: SceneCode::TokenValueBad,
            }),
        }
    }
    let scene = SceneTokenSet::from_pairs(texts.iter().map(|(t, v)| (t.word(), v.as_str())))?;
    Ok(Merged {
        scene,
        skipped,
        record: reading.into_record(),
    })
}
