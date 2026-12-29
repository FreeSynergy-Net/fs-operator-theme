//! `fs-operator-theme`: the theme operator. A theme is a stylesheet OBJECT (read by `fs-format-css`, stored by the module that stores
//! themes); this operator takes it with the profile of an engine and the 3d settings layers and gives out the tokens, the scene tokens, the
//! part rules of the defined subset and the list of what it left out. It is the ONE place where the 3d layers merge (theme `:root`, person,
//! device; an unset key falls through); an engine never reads settings and never parses CSS.
//!
//! Pattern: Operator (pure) + Report (left-out and skipped lists). The base trait of operators (`fs-operator`) is taken up when its first
//! head is indexed; until then the operator is a plain type with the one method `operate`.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod layers;
mod merge;
mod operate;
mod output;
mod values;

pub use layers::{Layer, Layers};
pub use operate::ThemeOperator;
pub use output::{LeftOut, LeftOutWhy, PartRule, Skipped, ThemeOutput};
pub use values::{ALLOWED_PROPERTIES, ValueKind};
