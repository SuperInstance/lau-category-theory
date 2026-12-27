# lau-category-theory

> Finite categories as lookup tables, with checks of the category, functor, naturality, monad and triangle laws. Limits and the named monads are formal placeholders; the Yoneda checks follow from the category laws.

## What This Does

Abstract category theory in Rust, for small finite categories you write out by hand: objects, arrows and a composition table. A law check is true only when every composite and component it needs is present and agrees. Part of the PLATO/LAU ecosystem.

What is simpler than the name suggests:

- `product`, `coproduct`, `equalizer`, `pullback`, `pushout` add a new object and arrows of the right shape. No universal property is checked.
- `list_monad`, `maybe_monad`, `free_forgetful_adjunction` carry names only; their law checks fail on any non-empty category.
- `verify_yoneda_*` and `verify_full_faithfulness` check the category laws (which imply the statements); they do not enumerate natural transformations.
- `finite_set_category` is one arrow between each pair of objects, not the category of finite sets.
- `kleisli_compose`, `bind` and `horizontal_compose` only build labelled names.

## The Key Idea

A category is a table, so its laws can be checked by trying every case. Types serialize with serde.

## Install

```bash
cargo add lau-category-theory
```

## Quick Start

See the API Reference below for complete usage. Key entry points:

```rust
use lau_category_theory::prelude::*;

let (a, b) = (Obj::new("A"), Obj::new("B"));
let mut cat = FiniteCategory::new("arrow", vec![a.clone(), b.clone()]);
cat.add_morphism("f", &a, &b);
assert!(cat.is_valid_category());
```

## API Reference

```text
pub struct Functor 
    pub fn new(name: impl Into<String>, source: impl Into<String>, target: impl Into<String>) -> Self 
    pub fn map_obj(&mut self, src: &Obj, tgt: &Obj) 
    pub fn map_mor(&mut self, src: &Morphism, tgt: &Morphism) 
    pub fn apply_obj(&self, obj: &Obj) -> Option<Obj> 
    pub fn apply_mor(&self, mor: &Morphism) -> Option<Morphism> 
    pub fn check_identity_law(&self, source: &FiniteCategory, target: &FiniteCategory) -> bool 
    pub fn check_composition_law(&self, source: &FiniteCategory, target: &FiniteCategory) -> bool 
    pub fn is_valid_functor(&self, source: &FiniteCategory, target: &FiniteCategory) -> bool 
pub struct ContravariantFunctor 
    pub fn new(name: impl Into<String>, source: impl Into<String>, target: impl Into<String>) -> Self 
    pub fn map_obj(&mut self, src: &Obj, tgt: &Obj) 
    pub fn map_mor(&mut self, src: &Morphism, tgt: &Morphism) -> bool
    pub fn apply_obj(&self, obj: &Obj) -> Option<Obj> 
    pub fn apply_mor(&self, mor: &Morphism) -> Option<&Morphism> 
    pub fn check_identity_law(&self, source: &FiniteCategory) -> bool 
pub fn identity_functor(cat: &FiniteCategory) -> Functor 
pub struct NaturalTransformation 
    pub fn new(name: impl Into<String>, source_fun: impl Into<String>, target_fun: impl Into<String>) -> Self 
    pub fn set_component(&mut self, obj: &Obj, component: Morphism) 
    pub fn component(&self, obj: &Obj) -> Option<&Morphism> 
    pub fn check_naturality(
    pub fn vertical_compose(
pub fn horizontal_compose(
pub struct Monad 
    pub fn new(
    pub fn kleisli_compose(
    pub fn bind(&self, ta: &Obj, f: &Morphism) -> Morphism 
    pub fn return_morphism(&self, obj: &Obj) -> Option<Morphism> 
    pub fn join(&self, tta: &Obj) -> Option<Morphism> 
    pub fn check_left_identity(&self, cat: &FiniteCategory) -> bool 
    pub fn check_right_identity(&self, cat: &FiniteCategory) -> bool 
    pub fn check_associativity(&self, cat: &FiniteCategory) -> bool 
    pub fn check_monad_laws(&self, cat: &FiniteCategory) -> bool 
pub fn identity_monad(cat: &FiniteCategory) -> Monad 
pub fn list_monad() -> Monad 
pub fn maybe_monad() -> Monad 
pub struct Agent 
    pub fn new(name: impl Into<String>, role: impl Into<String>) -> Self 
    pub fn to_obj(&self) -> Obj 
pub struct Protocol 
    pub fn new(
    pub fn to_morphism(&self) -> Morphism 
pub struct AgentCategory 
    pub fn new(name: impl Into<String>) -> Self 
    pub fn add_agent(&mut self, agent: Agent) 
    pub fn add_protocol(&mut self, protocol: Protocol) -> Morphism 
    pub fn compose_protocols(
    pub fn protocol_stack_monad(&self) -> Monad 
    pub fn parallel_compose(&mut self, a: &Agent, b: &Agent) -> Product 
    pub fn choice_compose(&mut self, a: &Agent, b: &Agent) -> Coproduct 
pub struct Product 
    pub fn new(object: Obj, proj1: Morphism, proj2: Morphism) -> Option<Self> 
    pub fn pair(&self, f: &Morphism, g: &Morphism) -> Option<Morphism> 
pub fn product(cat: &mut FiniteCategory, a: &Obj, b: &Obj) -> Product 
pub struct Coproduct 
    pub fn new(object: Obj, inj1: Morphism, inj2: Morphism) -> Option<Self> 
    pub fn copair(&self, f: &Morphism, g: &Morphism) -> Option<Morphism> 
pub fn coproduct(cat: &mut FiniteCategory, a: &Obj, b: &Obj) -> Coproduct 
pub struct Equalizer 
```

## How It Works

Read the source in `src/` for full implementation details. 

## The Math

The checks are exhaustive over the finite table, so they say something about that table only.

## Testing

Tests cover construction, saving and loading, and compare the category and functor checks with brute force on small monoids.

## Installation

```toml
[dependencies]
lau-category-theory = "0.2"
```

## Links

- API docs: https://docs.rs/lau-category-theory
- crates.io: https://crates.io/crates/lau-category-theory
- Sibling crate: [lau-hodge-theory](https://crates.io/crates/lau-hodge-theory)
- Sibling crate: [lau-algebraic-geometry](https://crates.io/crates/lau-algebraic-geometry)
- Sibling crate: [lau-dg-algebra](https://crates.io/crates/lau-dg-algebra)
- Sibling crate: [lau-game-theory-agents](https://crates.io/crates/lau-game-theory-agents)

## License

MIT
