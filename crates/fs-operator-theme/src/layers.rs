//! The 3d settings layers over a theme: the person's values and the device's values, each only what is SET.
//!
//! Pattern: Value Object (a layer is a list of `(scene token word, text)`; an empty text is unset). The settings module hands the values of
//! the group `3d`; this crate never reads a store.
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The set values of one layer: `(scene token word, the CSS value text of the token)`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layer(Vec<(String, String)>);

impl Layer {
    /// A layer from its pairs; a pair with an empty text is unset and is not kept.
    #[must_use]
    pub fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        Self(
            pairs
                .into_iter()
                .filter(|(_, text)| !text.trim().is_empty())
                .map(|(word, text)| (word.to_owned(), text.trim().to_owned()))
                .collect(),
        )
    }

    /// The pairs in the order given.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(w, t)| (w.as_str(), t.as_str()))
    }
}

/// The layers above the theme, lowest first: the person's, then the device's. An unset key falls through to the layer below.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layers {
    /// The person's values.
    pub person: Layer,
    /// The device's values (they win over the person's).
    pub device: Layer,
}
