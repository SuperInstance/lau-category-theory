//! Finite categories as lookup tables, with checks of the category, functor,
//! naturality, monad and triangle laws.
//!
//! # Example
//!
//! ```
//! //! Basic example for `lau-category-theory`, from the README quick-start (verified as a doctest where the crate includes it).
//! #![allow(unused_variables, unused_mut)]
//!
//! use lau_category_theory::prelude::*;
//!
//! fn main() {
//!     let (a, b) = (Obj::new("A"), Obj::new("B"));
//!     let mut cat = FiniteCategory::new("arrow", vec![a.clone(), b.clone()]);
//!     cat.add_morphism("f", &a, &b);
//!     assert!(cat.is_valid_category());
//!     println!("lau-category-theory basic example ok");
//! }
//! ```
//!

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

pub mod adjunction;
pub mod agent_protocol;
pub mod category;
pub mod functor;
pub mod limits;
pub mod monad;
pub mod natural_transformation;
pub mod yoneda;

pub mod prelude {
    pub use crate::adjunction::*;
    pub use crate::agent_protocol::*;
    pub use crate::category::*;
    pub use crate::functor::*;
    pub use crate::limits::*;
    pub use crate::monad::*;
    pub use crate::natural_transformation::*;
    pub use crate::yoneda::*;
}
