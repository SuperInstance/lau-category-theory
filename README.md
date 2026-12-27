# lau-category-theory

Finite categories as lookup tables — objects, named arrows, and a
composition table you fill in by hand — with exhaustive checks of the
category, functor, naturality, monad, and triangle laws over that table.
Limits and the named monads are formal placeholders, stated as such
below; the Yoneda checks follow from the category laws.

## Why it exists

Can a small category be *checked*, rather than merely asserted? If the
category is finite and written out as a table, every law is a finite case
split: identity and associativity either hold for every composable pair
and triple in the table, or they do not. This crate is that table and
those checks, for teaching, for agent-protocol modelling (agents as
objects, protocols as arrows), and for pinning small categorical
constructions in tests.

Negative space: it is not a computer-algebra system, proof assistant, or
category-theory library in the large. There are no infinite categories,
no limits computed by universal property, no Kan extensions, and no
diagram chasing beyond the named checks. Objects and arrows are
identified by name strings; two arrows with the same name are the same
arrow as far as lookup is concerned. If you need categories of types
with functions as arrows, use a typed functional encoding in your own
code; if you need proof, use a proof assistant.

## Theory

A **category** here is a finite set of objects `Obj(String)`, a finite set
of morphisms (name, domain, codomain), identity morphisms `id_A` added
for each object, and a partial composition table. `compose(f, g)` is mathematical composition
`f ∘ g` — `g` first, then `f` — and returns `Option<Morphism>`:
`None` when the pair is not
composable or the table has no entry. The laws checked are exactly:

- **Identity:** for every morphism `f : A → B` in the table,
  `f ∘ id_A = f` and `id_B ∘ f = f`, with the composites present
  in the table.
- **Associativity:** for every composable triple, both bracketings are
  present in the table and equal.

`is_valid_category()` is the conjunction. A check is true only when every
composite and component it needs is present and agrees — a missing table
entry makes the check false, never vacuously true. That convention is
the crate's central design decision: absence of evidence is failure.

A **functor** is two lookup maps (objects, morphisms) between named
source and target categories; `is_valid_functor` checks identity and
composition preservation over the source table. A **natural
transformation** is a component morphism per object; `check_naturality`
checks every naturality square the tables support. A **monad** is an
endofunctor with unit and multiplication components; the three monad
laws are checked componentwise. **Adjunctions** check the two triangle
identities componentwise. In each case the check is exhaustive over the
finite table and says something about that table only.

What is simpler than the name suggests (verified against the source):

- `product`, `coproduct`, `equalizer`, `pullback`, `pushout` add a new
  object and arrows of the right shape. No universal property is
  checked, so the result is a cone/cocone shape, not a proven limit.
- `list_monad`, `maybe_monad`, and `free_forgetful_adjunction` carry
  names only; their law checks fail on any non-empty category. They are
  placeholders that fail honestly rather than passing vacuously.
- `verify_yoneda_*` and `verify_full_faithfulness` check the category
  laws (which imply the statements for a valid category); they do not
  enumerate natural transformations, so they are not an independent
  verification of the Yoneda lemma.
- `finite_set_category(name, n)` is the indiscrete category on `n + 1`
  objects `Set0..=Set{n}` — exactly one arrow between each pair — not
  the category of finite sets and functions. `n` is capped
  (`MAX_FINITE_SET_CATEGORY = 64`; larger returns `None`).
- `kleisli_compose`, `bind`, and `horizontal_compose` only build
  labelled names; they do not compose in a category.

## Worked example

The walking arrow category: two objects, one non-identity arrow. The
table has 3 morphisms (`id_A`, `id_B`, `f`) and the law checks split
over every composable pair and triple among them.

```rust
use lau_category_theory::prelude::*;

let (a, b) = (Obj::new("A"), Obj::new("B"));
let mut cat = FiniteCategory::new("arrow", vec![a.clone(), b.clone()]);
cat.add_morphism("f", &a, &b);
assert!(cat.is_valid_category());

// Composition is mathematical order: compose(f, g) = f ∘ g (g first).
let f = cat.find_morphism("f").unwrap().clone();
let id_b = cat.find_morphism("id_B").unwrap().clone();
assert_eq!(cat.compose(&id_b, &f), Some(f.clone()));
// f ∘ f is not composable (codomain B ≠ domain A):
assert_eq!(cat.compose(&f, &f), None);

// The identity functor passes the functor laws on this table:
let id = identity_functor(&cat);
assert!(id.is_valid_functor(&cat, &cat));
```

A one-object category is a monoid; the test suite compares the category
and functor checks against brute force on small monoids, which is the
strongest correctness evidence in the crate: the checker and an
independent enumeration agree on those tables.

## API guide

Install:

```toml
[dependencies]
lau-category-theory = "0.2.2"
```

Modules (all re-exported by `prelude`): `category` (`Obj`, `Morphism`,
`FiniteCategory`, `trivial_category`, `finite_set_category`),
`functor` (`Functor`, `ContravariantFunctor`, `identity_functor`),
`natural_transformation` (`NaturalTransformation`, `horizontal_compose`),
`monad` (`Monad`, `identity_monad`, `list_monad`, `maybe_monad`),
`adjunction`, `limits` (`Product`, `Coproduct`, `Equalizer`, and the
shape-adding constructors), `yoneda`, and `agent_protocol` (`Agent`,
`Protocol`, `AgentCategory` — agents as objects, protocols as arrows,
with `parallel_compose`/`choice_compose` returning the product/coproduct
shapes above). Types serialize with `serde`. Exact signatures are on
docs.rs; the failure convention is uniform: lookups and compositions
return `Option`, law checks return `bool`, and a missing entry is
`None`/`false`, never a panic, in library paths.

Complexity: identity checking is O(m) and associativity O(m³) naive case
split over m morphisms in the worst case, with hash-map table lookups.
This is a small-table tool; hundreds of morphisms make associativity
checking the bottleneck.

## Limitations

- Name identity: objects and morphisms are strings. Renaming collisions
  are the caller's problem; there is no freshness or scoping.
- Limits/colimits are shapes, not universal constructions (above).
- Named monads and the free–forgetful adjunction are placeholders whose
  law checks fail on non-empty categories.
- Yoneda/full-faithfulness checks reduce to the category laws.
- No infinite or large categories; no proof production — a `true` check
  is a boolean, not a certificate.
- `kleisli_compose`/`bind`/`horizontal_compose` build names only.

## Not this? Look next

- Need algebraic structures with operations and equations (groups, rings)
  rather than categories? A one-object category here is a monoid table;
  for richer algebra see sibling crates such as
  [lau-dg-algebra](https://crates.io/crates/lau-dg-algebra).
- Need geometry/topology-flavoured LAU material? See
  [lau-hodge-theory](https://crates.io/crates/lau-hodge-theory) and
  [lau-algebraic-geometry](https://crates.io/crates/lau-algebraic-geometry);
  this crate has no spaces, sheaves, or cohomology.
- Need agent protocols executed, not modelled? `agent_protocol` builds
  the category; it runs no protocol. Execution belongs to a runtime
  such as [plato-kernel](https://crates.io/crates/plato-kernel).

## Goes with

Recipe: build a `FiniteCategory` table (by hand, or via `AgentCategory`
from agents/protocols) → `is_valid_category()` as a gate → functors and
natural transformations between validated tables → `serde` JSON as the
handoff format to other tools. The shared types are `Obj`, `Morphism`,
and the composition table; there is no other wire format.

## Help improve / expand

- Check the universal property for `product` on finite tables (existence
  and uniqueness of the mediating arrow for every cone in the table);
  done when a cone shape that is not a product fails the new check in a
  test.
- Replace `list_monad`/`maybe_monad` placeholders with real finite
  versions on a finite-set-like table, or delete them; a named
  placeholder that always fails is a routing trap.
- Enumerate natural transformations between representable functors for
  the Yoneda check on small tables, so it verifies the lemma rather
  than restating the category laws.

## References

- Mac Lane, S., *Categories for the Working Mathematician*, 2nd ed.,
  Springer, 1998 — definitions and law statements.
- Awodey, S., *Category Theory*, 2nd ed., Oxford University Press,
  2010 — finite examples and the walking-arrow category.

## License

MIT
