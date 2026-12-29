//! `fs-operator-theme`: the theme operator. A theme is a stylesheet OBJECT (read by `fs-format-css`, stored by the module that stores
//! themes); this operator takes it with the profile of an engine and the 3d settings and gives out the tokens, the scene tokens, the
//! part rules of the defined subset and the list of what it left out. It is the ONE place where the 3d values merge (theme `:root` under the
//! one resolved value of each 3d setting; an empty value is unset); an engine never reads settings and never parses CSS.
//!
//! Pattern: Operator (the base trait of `fs-core-operators`) + Report (left-out and skipped lists).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod merge;
mod operate;
mod output;
mod values;

pub use merge::SCENE_KEY_PREFIX;
pub use operate::{ThemeInput, ThemeOperator};
pub use output::{LeftOut, LeftOutWhy, PartRule, Skipped, ThemeOutput};
pub use values::{ALLOWED_PROPERTIES, ValueKind};
