//! The values of the theme subset: which kinds of word each allowed property takes, kept as data, and the check of one value.
//!
//! Pattern: Table (the property table is data) + Value check (a word has ONE kind; a property takes some kinds).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{Token as ThemeToken, TokenKind};

/// What one word of a value is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    /// A colour: `#rgb`..`#rrggbbaa`, or `var(--fs-<token>)` of a colour token.
    Colour,
    /// A length in pixels, or `var(--fs-<token>)` of a length token.
    Length,
    /// A number.
    Number,
    /// One of the keywords.
    Keyword,
}

use ValueKind::{Colour as C, Keyword as K, Length as L, Number as N};

/// The properties a part rule may carry and the kinds of word each takes, kept as data. Layout (width, gap, alignment, overflow) is the
/// drawer's, never a theme's.
pub const ALLOWED_PROPERTIES: [(&str, &[ValueKind]); 13] = [
    ("color", &[C, K]),
    ("background", &[C, K]),
    ("border", &[C, L, K]),
    ("border-top", &[C, L, K]),
    ("border-bottom", &[C, L, K]),
    ("border-left", &[C, L, K]),
    ("border-right", &[C, L, K]),
    ("border-radius", &[L]),
    ("padding", &[L]),
    ("font-size", &[L]),
    ("font-weight", &[N, K]),
    ("text-decoration", &[K]),
    ("opacity", &[N]),
];

/// The words a part-rule value may use besides tokens, lengths, colours and numbers.
const KEYWORDS: [&str; 9] = [
    "none",
    "solid",
    "transparent",
    "bold",
    "normal",
    "underline",
    "line-through",
    "inherit",
    "currentcolor",
];

/// The kinds of word the property takes, when it is allowed.
#[must_use]
pub fn allowed_kinds(property: &str) -> Option<&'static [ValueKind]> {
    ALLOWED_PROPERTIES
        .iter()
        .find(|(name, _)| *name == property)
        .map(|(_, kinds)| *kinds)
}

/// The kind of one word of a value, when it is of the subset.
fn word_kind(word: &str) -> Option<ValueKind> {
    if let Some(token) = word
        .strip_prefix("var(--fs-")
        .and_then(|w| w.strip_suffix(')'))
    {
        return ThemeToken::parse(token).ok().and_then(|t| match t.kind() {
            TokenKind::Colour => Some(ValueKind::Colour),
            TokenKind::Length => Some(ValueKind::Length),
            _ => None,
        });
    }
    if KEYWORDS.contains(&word) {
        return Some(ValueKind::Keyword);
    }
    if word.strip_suffix("px").is_some_and(is_number) {
        return Some(ValueKind::Length);
    }
    if is_number(word) {
        return Some(ValueKind::Number);
    }
    word.strip_prefix('#')
        .filter(|hex| {
            matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
        })
        .map(|_| ValueKind::Colour)
}

/// Is every word of the value of a kind the property takes?
#[must_use]
pub fn value_in_subset(property: &str, value: &str) -> bool {
    let Some(kinds) = allowed_kinds(property) else {
        return false;
    };
    !value.is_empty()
        && value
            .split_whitespace()
            .all(|word| word_kind(word).is_some_and(|k| kinds.contains(&k)))
}

fn is_number(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && text.bytes().filter(|b| *b == b'.').count() <= 1
}
