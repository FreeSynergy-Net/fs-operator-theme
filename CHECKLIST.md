# fs-operator-theme: open cards

1. [ ] Pin `fs-core-operator` by the index when it is released (today by sha in `.fs/ci-patch.toml`; the repo is named `fs-operator` until C9 renames it).
2. [ ] Device over person: until the settings stack resolves device over person (the `place` card at the settings module) the operator sees the person value only, with no merge of its own (ruling 13249 M1).
3. [ ] The engines (`fs-engine-blinc`, `fs-engine-tui`) call this operator instead of `read_theme_css` of `fs-core-engine-theme`; the theme-reading half of that crate is then DELETED in the same wave (it keeps only `read_engine_profile`). Today both exist on unlanded heads.
4. [ ] Part rules with real selectors (descendants, pseudo-classes): not built; revisit as a wrapped, unchanged dependency behind this crate only if a later cut asks for them (ruling 13096).
5. [ ] `.fs-scene-<part>` rules (scene parts in the part-rule subset): not built.
6. [ ] A person-set or device-set 3d value skipped here gives one partial notice that names the key: the notice kind `engine-limited` is C2's; wire it when it exists.
7. [ ] `Outcome::no(by, code)` carries only a code word: the parameters of a refusal (`look` and `token` of `look-unsupported`) are lost. Carry them as message arguments when `Refusal` of `fs-core-operator` takes parameters (card at its owner, ruling 13267 K1).

