//! What the theme operator gives out: the tokens, the scene tokens, the part rules of the subset, what it left out and what it skipped.
//!
//! Pattern: Value Object + Report (a left-out list and a skipped list instead of a guess).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{SceneCode, SceneTokenSet, TokenSet};
use fs_core_operator::Record;

/// One rule of the defined subset: a part class and its declarations in the order written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRule {
    /// The class without the dot (`fs-<block>-<part>`).
    pub class: String,
    /// The `(property, value)` pairs that are in [`ALLOWED_PROPERTIES`](crate::ALLOWED_PROPERTIES).
    pub declarations: Vec<(String, String)>,
}

/// Why something was left out of the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LeftOutWhy {
    /// The selector is not one `.fs-<block>-<part>` class (a descendant, a pseudo-class, an element, a list).
    SelectorNotInSubset,
    /// The property is not in [`ALLOWED_PROPERTIES`](crate::ALLOWED_PROPERTIES).
    PropertyNotInSubset,
    /// The value of an allowed property is not `var(--fs-<token>)`, a colour, a length in pixels, a number or one of the keywords, or it
    /// carries `!important`.
    ValueNotInSubset,
    /// A declaration of the `:root` block that is not a `--fs-` token (a theme may not carry other custom properties there).
    NotAToken,
    /// An at-rule (`@media`, `@font-face`, `@keyframes`, `@property`, `@supports`): the subset has no at-rule.
    AtRuleNotInSubset,
}

/// One thing the operator did not take: the selector (or `selector { property }`) as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// What was left out, as written.
    pub what: String,
    /// Why.
    pub why: LeftOutWhy,
}

/// One value of a 3d setting that was skipped: its key word and the reason (the code of the refusal of the one reader of values).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skipped {
    /// The scene token word of the setting (`camera-fov`).
    pub word: String,
    /// Why the value was not taken.
    pub code: SceneCode,
}

/// What the theme operator gives out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeOutput {
    /// The tokens.
    pub tokens: TokenSet,
    /// The scene tokens after the merge (theme, then the resolved settings); empty for an engine without `3d-scene`.
    pub scene: SceneTokenSet,
    /// The part rules of the subset.
    pub rules: Vec<PartRule>,
    /// What was left out of the theme; an engine with no CSS shows one partial notice for a non-empty list.
    pub left_out: Vec<LeftOut>,
    /// The values of the 3d settings that were not taken (one partial notice names the keys).
    pub skipped: Vec<Skipped>,
    /// The values of the 3d settings the operator read (the key and the value only), kept for a replay.
    pub settings: Record,
}
