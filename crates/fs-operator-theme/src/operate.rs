//! The theme operator: a stylesheet object, an engine profile and the 3d layers in; the tokens, the scene tokens, the part rules of the
//! subset and the left-out list out. It is the ONE place where the layers merge: the theme CSS `:root`, then the person's 3d values, then the
//! device's; an unset key falls through; an engine never reads settings.
//!
//! Pattern: Operator (pure: the same input gives the same output) + Report (left-out and skipped lists, no guessing, no fallback colour).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_engine_contract::{
    Capability, EngineProfile, SceneCode, SceneRefusal, SceneToken, SceneTokenSet, Shown, TokenSet,
};
use fs_object_stylesheet::{AtRule, Declaration, Rule, Selector, Stylesheet};

use crate::layers::Layers;
use crate::output::{LeftOut, LeftOutWhy, PartRule, Skipped, ThemeOutput};
use crate::values::{allowed_kinds, value_in_subset};

/// The prefix of a token custom property.
const TOKEN_PREFIX: &str = "--fs-";
/// The prefix of a scene token custom property (the look of a 3D scene).
const SCENE_PREFIX: &str = "--fs-scene-";

/// The theme operator of one engine.
#[derive(Clone, Debug)]
pub struct ThemeOperator {
    profile: EngineProfile,
}

impl ThemeOperator {
    /// The operator for the engine with `profile`.
    #[must_use]
    pub fn new(profile: EngineProfile) -> Self {
        Self { profile }
    }

    /// Operates: reads the sheet of the theme `look` and merges the `layers` over its scene tokens.
    ///
    /// # Errors
    /// `token-unknown` for a `--fs-` property that is no token, `token-duplicate` for a UI token given twice, `token-value-bad` for a UI value of the
    /// theme not of its kind (the theme is refused whole), `look-unsupported` (with `look` and `token`) when a token the
    /// engine profile requires is missing. A bad scene value (of the theme or of a layer) is no error: it is skipped and listed in `skipped`.
    pub fn operate(
        &self,
        look: &str,
        sheet: &Stylesheet,
        layers: &Layers,
    ) -> Result<ThemeOutput, SceneRefusal> {
        let mut read = Read::default();
        for rule in sheet.rules() {
            match rule {
                Rule::Style {
                    selector,
                    declarations,
                } => read.style_rule(selector, declarations),
                Rule::At(at) => read.at_rule(at),
            }
        }
        let tokens = TokenSet::from_pairs(read.ui.iter().map(|(w, v)| (w.as_str(), v.as_str())))?;
        self.profile.check_theme(look, &tokens)?;
        let (scene, skipped) =
            if matches!(self.profile.resolve(Capability::ThreeDScene), Shown::As(_)) {
                merge_scene(&read.scene, layers)?
            } else {
                // an engine without `3d-scene` never looks at a scene value: a bad one cannot refuse its UI look
                (SceneTokenSet::default(), Vec::new())
            };
        Ok(ThemeOutput {
            tokens,
            scene,
            rules: read.rules,
            left_out: read.left_out,
            skipped,
        })
    }
}

/// The scene tokens of the theme with the person's and then the device's values over them. Every value is checked one by one by the one
/// reader; a value it refuses (a bad value, an unknown word, a word the theme gives twice) is skipped and named, the lower value stays.
fn merge_scene(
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
        let taken = SceneTokenSet::from_pairs([(word, text)]).and_then(|_| SceneToken::parse(word));
        match taken {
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

#[derive(Default)]
struct Read {
    ui: Vec<(String, String)>,
    scene: Vec<(String, String)>,
    rules: Vec<PartRule>,
    left_out: Vec<LeftOut>,
}

impl Read {
    fn style_rule(&mut self, selector: &Selector, declarations: &[Declaration]) {
        if selector.is_root() {
            for declaration in declarations {
                self.root_declaration(declaration);
            }
        } else if let Some(class) = part_class(selector) {
            self.part_rule(selector, class, declarations);
        } else {
            self.left_out.push(LeftOut {
                what: selector.as_str().to_owned(),
                why: LeftOutWhy::SelectorNotInSubset,
            });
        }
    }

    fn root_declaration(&mut self, declaration: &Declaration) {
        let name = declaration.property().as_str();
        let value = declaration.value().to_owned();
        if let Some(word) = name.strip_prefix(SCENE_PREFIX) {
            self.scene.push((word.to_owned(), value));
        } else if let Some(word) = name.strip_prefix(TOKEN_PREFIX) {
            self.ui.push((word.to_owned(), value));
        } else {
            self.left_out.push(LeftOut {
                what: format!(":root {{ {name} }}"),
                why: LeftOutWhy::NotAToken,
            });
        }
    }

    fn part_rule(&mut self, selector: &Selector, class: String, declarations: &[Declaration]) {
        let mut kept = Vec::new();
        for declaration in declarations {
            let property = declaration.property().as_str();
            let value = declaration.value();
            let why = if allowed_kinds(property).is_none() {
                Some(LeftOutWhy::PropertyNotInSubset)
            } else if declaration.important() || !value_in_subset(property, value) {
                Some(LeftOutWhy::ValueNotInSubset)
            } else {
                None
            };
            match why {
                Some(why) => self.left_out.push(LeftOut {
                    what: format!("{} {{ {property} }}", selector.as_str()),
                    why,
                }),
                None => kept.push((property.to_owned(), value.to_owned())),
            }
        }
        self.rules.push(PartRule {
            class,
            declarations: kept,
        });
    }

    fn at_rule(&mut self, at: &AtRule) {
        self.left_out.push(LeftOut {
            what: format!("@{} {}", at.kind().name(), at.prelude())
                .trim_end()
                .to_owned(),
            why: LeftOutWhy::AtRuleNotInSubset,
        });
    }
}

/// The class of a selector that is exactly one `.fs-<block>-<part>` class.
fn part_class(selector: &Selector) -> Option<String> {
    let class = selector.single_class()?;
    let rest = class.strip_prefix("fs-")?;
    if rest.starts_with("scene-") {
        // a scene part rule has no subset yet: it is listed as left out, never taken as a UI part
        return None;
    }
    let kebab = |s: &str| {
        !s.is_empty()
            && s.split('-').all(|w| {
                !w.is_empty()
                    && w.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
    };
    (kebab(rest) && rest.contains('-')).then(|| class.to_owned())
}
