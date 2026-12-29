//! The theme operator: a stylesheet object and the 3d settings in; the tokens, the scene tokens, the part rules of the subset, the left-out
//! list, the skipped list and the record of the settings it read out. It is the ONE place where the 3d values merge: the theme's `:root`
//! under the one resolved value of each setting (the settings stack resolves person and device; an empty value is unset and the stylesheet
//! value stays); an engine never reads settings.
//!
//! Pattern: Operator (`fs-core-operator`; pure: the same input and the same settings give the same output) + Report (left-out and skipped lists, no guessing, no fallback colour).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::message_key;
use fs_core_engine_contract::{
    Capability, EngineProfile, SceneRefusal, SceneTokenSet, Shown, TokenSet,
};
use fs_core_operator::{Operator, OperatorSettings, Outcome, Record};
use fs_object_stylesheet::{AtRule, Declaration, Rule, Selector, Stylesheet};

use crate::merge::{Merged, merge_scene};
use crate::output::{LeftOut, LeftOutWhy, PartRule, ThemeOutput};
use crate::values::{allowed_kinds, value_in_subset};

/// The prefix of a token custom property.
const TOKEN_PREFIX: &str = "--fs-";
/// The prefix of a scene token custom property (the look of a 3D scene).
const SCENE_PREFIX: &str = "--fs-scene-";

/// What the theme operator judges: the name of the look and its stylesheet object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeInput {
    look: String,
    sheet: Stylesheet,
}

impl ThemeInput {
    /// The input for the look `look` with its stylesheet.
    #[must_use]
    pub fn new(look: &str, sheet: Stylesheet) -> Self {
        Self {
            look: look.to_owned(),
            sheet,
        }
    }
}

/// The theme operator of one engine, over the settings the host resolved.
#[derive(Clone, Debug)]
pub struct ThemeOperator<S: OperatorSettings> {
    profile: EngineProfile,
    settings: S,
}

impl<S: OperatorSettings> ThemeOperator<S> {
    /// The operator for the engine with `profile`; the 3d settings (`module.themes.3d.<scene token word>`, one resolved value each, empty
    /// is unset) are read through `settings`.
    #[must_use]
    pub fn new(profile: EngineProfile, settings: S) -> Self {
        Self { profile, settings }
    }

    fn operate(&self, input: &ThemeInput) -> Result<ThemeOutput, SceneRefusal> {
        let (look, sheet) = (input.look.as_str(), &input.sheet);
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
        let merged = if matches!(self.profile.resolve(Capability::ThreeDScene), Shown::As(_)) {
            merge_scene(&read.scene, &self.settings)?
        } else {
            // an engine without `3d-scene` never looks at a scene value: a bad one cannot refuse its UI look
            Merged {
                scene: SceneTokenSet::default(),
                skipped: Vec::new(),
                record: Record::default(),
            }
        };
        Ok(ThemeOutput {
            tokens,
            scene: merged.scene,
            rules: read.rules,
            left_out: read.left_out,
            skipped: merged.skipped,
            settings: merged.record,
        })
    }
}

impl<S: OperatorSettings> Operator for ThemeOperator<S> {
    type Input = ThemeInput;
    type Yes = ThemeOutput;

    fn name(&self) -> &'static str {
        "theme"
    }

    fn version(&self) -> u32 {
        1
    }

    /// Reads the sheet of the look and merges the 3d settings over its scene tokens. A refusal is `no` with the message key of its code:
    /// `token-unknown` for a `--fs-` property that is no token, `token-duplicate` for a UI token given twice, `token-value-bad` for a UI
    /// value not of its kind (the theme is refused whole), `look-unsupported` when a token the engine profile requires is missing. A bad
    /// scene value (of the theme or of a setting) is no refusal: it is skipped and listed in `skipped`.
    fn decide(&self, input: &ThemeInput) -> Outcome<ThemeOutput> {
        match self.operate(input) {
            Ok(output) => Outcome::Yes(output),
            Err(refusal) => Outcome::no(self.name(), &message_key(refusal.code())),
        }
    }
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
