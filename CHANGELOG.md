# Changelog

## Unreleased
- **First head: `ThemeOperator::operate`, `Layers`, `Layer`, `ThemeOutput`, `PartRule`, `LeftOut`, `LeftOutWhy`, `Skipped`, `ALLOWED_PROPERTIES`, `ValueKind`.** The extract half of the theme reader (the subset of part rules, the left-out list, the tokens and scene tokens of `:root`) now works on a stylesheet object instead of CSS text; the 3d layers (theme, person, device) merge here. A theme with a token twice is `token-duplicate`; a token the engine profile requires and the theme lacks is `look-unsupported`. At-rules and `!important` are left out with their reason. Written with AI help (Claude Sonnet 5.5).
- **Scene values of the theme are checked only for an engine with `3d-scene`, one by one; a bad one (value, unknown word, a word twice) is skipped and named in `skipped`, never refuses the UI look (ruling 13089, row 13150). A `.fs-scene-<part>` rule is left out (`SelectorNotInSubset`) until scene rules exist.**
