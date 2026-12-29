# fs-operator-theme: open cards

1. [ ] Take up the base trait of `fs-operator` when its first head is indexed (`ThemeOperator` becomes an implementation; no wrapper left).
2. [ ] The engines (`fs-engine-blinc`, `fs-engine-tui`) call this operator instead of `read_theme_css` of `fs-core-engine-theme`; the theme-reading half of that crate is then DELETED in the same wave (it keeps only `read_engine_profile`). Today both exist on unlanded heads.
3. [ ] Part rules with real selectors (descendants, pseudo-classes): not built; revisit as a wrapped, unchanged dependency behind this crate only if a later cut asks for them (ruling 13096).
4. [ ] `.fs-scene-<part>` rules (scene parts in the part-rule subset): not built.
5. [ ] A person-set or device-set 3d value skipped here gives one partial notice that names the key: the notice kind `engine-limited` is C2's; wire it when it exists.
