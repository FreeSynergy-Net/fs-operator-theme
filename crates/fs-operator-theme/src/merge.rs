//! The merge of the scene values: the theme, then the person, then the device; a value the one reader refuses is skipped and named.
//!
//! Pattern: Layered override (lowest first) + Report (the skipped list).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_engine_contract::{SceneCode, SceneRefusal, SceneToken, SceneTokenSet};

use crate::layers::Layers;
use crate::output::Skipped;

/// The scene tokens of the theme with the person's and then the device's values over them. Every value is checked one by one by the one
/// reader; a value it refuses (a bad value, an unknown word, a word the theme gives twice) is skipped and named, the lower value stays.
pub(crate) fn merge_scene(
    theme: &[(String, String)],
    layers: &Layers,
) -> Result<(SceneTokenSet, Vec<Skipped>), SceneRefusal> {
    let mut texts: BTreeMap<SceneToken, String> = BTreeMap::new();
    let mut skipped = Vec::new();
    let from_theme = theme.iter().map(|(w, t)| (w.as_str(), t.as_str(), true));
    let from_layers = layers
        .person
        .iter()
        .chain(layers.device.iter())
        .map(|(w, t)| (w, t, false));
    for (word, text, in_theme) in from_theme.chain(from_layers) {
        let checked =
            SceneTokenSet::from_pairs([(word, text)]).and_then(|_| SceneToken::parse(word));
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
    let merged = SceneTokenSet::from_pairs(texts.iter().map(|(t, v)| (t.word(), v.as_str())))?;
    Ok((merged, skipped))
}
