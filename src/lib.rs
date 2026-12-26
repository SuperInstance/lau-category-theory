//! Finite categories as lookup tables, with checks of the category, functor,
//! naturality, monad and triangle laws.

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
