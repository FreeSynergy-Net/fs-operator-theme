# fs-operator-theme

The theme operator of FreeSynergy. A theme is a stylesheet object (`fs-object-stylesheet`, read from CSS by `fs-format-css`, stored by `fs-module-themes`). This operator takes the stylesheet, the profile of an engine and the 3d settings layers, and gives out the tokens, the scene tokens, the part rules of the defined subset and the list of what it left out or skipped.

It is the one place where the 3d layers merge: the theme's `:root`, then the person's values, then the device's. An unset (empty) key falls through to the layer below. A value that the one reader of token values refuses is skipped and named. An engine never reads settings and never parses CSS.

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
