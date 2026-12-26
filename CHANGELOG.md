# Changelog

## 0.2.0

- Law checks fail when a composite, image or component is missing, instead of
  skipping it. Monad checks include naturality and index components by object.
- Yoneda and full-faithfulness checks no longer report false for valid
  categories or true for anything.
- `finite_set_category` defines its composites and returns `Option`.
- New objects get identities. Categories with composites can be saved and loaded.
- Bad arrows give `false` or `None` instead of panicking: `set_composition`,
  `map_mor`, `pair`, `copair`, `equalizer`, `compose_protocols`.
- Removed the unused `nalgebra` dependency.
