# Changelog

## Unreleased
- **First head: `ThemeOperator::operate`, `Layers`, `Layer`, `ThemeOutput`, `PartRule`, `LeftOut`, `LeftOutWhy`, `Skipped`, `ALLOWED_PROPERTIES`, `ValueKind`.** The extract half of the theme reader (the subset of part rules, the left-out list, the tokens and scene tokens of `:root`) now works on a stylesheet object instead of CSS text; the 3d layers (theme, person, device) merge here. A theme with a token twice is `token-duplicate`; a token the engine profile requires and the theme lacks is `look-unsupported`. At-rules and `!important` are left out with their reason. Written with AI help (Claude Sonnet 5.5).
