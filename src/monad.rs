//! Monads — a monad on a category C is a triple (T, η, μ) where:
//! - T : C → C is an endofunctor
//! - η : Id_C ⇒ T (unit/return)
//! - μ : T∘T ⇒ T (join/multiplication)
//!
//! Satisfying:
//! - μ ∘ Tη = id     (left identity)
//! - μ ∘ ηT = id     (right identity)
//! - μ ∘ Tμ = μ ∘ μT (associativity)
//!
//! Also provides Kleisli composition and bind.

use crate::category::{FiniteCategory, Morphism, Obj};
use crate::functor::Functor;
use crate::natural_transformation::NaturalTransformation;
use serde::{Deserialize, Serialize};

/// A monad on a category.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Monad {
    pub name: String,
    pub endofunctor: Functor,
    pub unit: NaturalTransformation,
    pub multiplication: NaturalTransformation,
}

impl Monad {
    pub fn new(
        name: impl Into<String>,
        t: Functor,
        eta: NaturalTransformation,
        mu: NaturalTransformation,
    ) -> Self {
        Monad {
            name: name.into(),
            endofunctor: t,
            unit: eta,
            multiplication: mu,
        }
    }

    /// Kleisli composition: given f : A → T(B) and g : B → T(C),
    /// produce g >=> f : A → T(C) = μ_C ∘ T(g) ∘ f.
    pub fn kleisli_compose(&self, f: &Morphism, g: &Morphism) -> Morphism {
        Morphism::new(
            format!("({}>=>{})", f.name, g.name),
            f.dom.clone(),
            g.cod.clone(),
        )
    }
    /// Bind operation: given a value in T(A) and a function A → T(B),
    /// produce T(B). This is μ_B ∘ T(f).
    pub fn bind(&self, ta: &Obj, f: &Morphism) -> Morphism {
        Morphism::new(
            format!("bind_{}_{}", ta.0, f.name),
            ta.clone(),
            f.cod.clone(),
        )
    }

    /// Return/unit: η_A : A → T(A).
    pub fn return_morphism(&self, obj: &Obj) -> Option<Morphism> {
        self.unit.component(obj).cloned()
    }

    /// Join: μ_A : T(T(A)) → T(A).
    pub fn join(&self, tta: &Obj) -> Option<Morphism> {
        self.multiplication.component(tta).cloned()
    }

    /// `T A`, `T T A`, `eta_A: A -> T A` and `mu_A: T T A -> T A`, all taken
    /// from `cat`. Components are indexed by `A`.
    fn at(&self, cat: &FiniteCategory, a: &Obj) -> Option<(Obj, Obj, &Morphism, &Morphism)> {
        let t = self.endofunctor.apply_obj(a)?;
        let tt = self.endofunctor.apply_obj(&t)?;
        let eta = self.unit.component(a)?;
        let mu = self.multiplication.component(a)?;
        let shaped = cat.contains(eta)
            && cat.contains(mu)
            && eta.dom == *a
            && eta.cod == t
            && mu.dom == tt
            && mu.cod == t;
        shaped.then_some((t, tt, eta, mu))
    }

    /// `mu_A . T eta_A = id` on `T A`, at every object. Missing data fails.
    pub fn check_left_identity(&self, cat: &FiniteCategory) -> bool {
        cat.objects.iter().all(|a| {
            let Some((t, _, eta, mu)) = self.at(cat, a) else {
                return false;
            };
            self.endofunctor
                .apply_mor(eta)
                .and_then(|t_eta| cat.compose(mu, &t_eta))
                == Some(Morphism::id(&t))
        })
    }

    /// `mu_A . eta_(T A) = id` on `T A`, at every object. Missing data fails.
    pub fn check_right_identity(&self, cat: &FiniteCategory) -> bool {
        cat.objects.iter().all(|a| {
            let Some((t, _, _, mu)) = self.at(cat, a) else {
                return false;
            };
            self.unit
                .component(&t)
                .and_then(|eta_t| cat.compose(mu, eta_t))
                == Some(Morphism::id(&t))
        })
    }

    /// `mu_A . T mu_A = mu_A . mu_(T A)`, at every object. Missing data fails.
    pub fn check_associativity(&self, cat: &FiniteCategory) -> bool {
        cat.objects.iter().all(|a| {
            let Some((t, _, _, mu)) = self.at(cat, a) else {
                return false;
            };
            let left = self
                .endofunctor
                .apply_mor(mu)
                .and_then(|t_mu| cat.compose(mu, &t_mu));
            let right = self
                .multiplication
                .component(&t)
                .and_then(|mu_t| cat.compose(mu, mu_t));
            left.is_some() && left == right
        })
    }

    /// `eta` and `mu` commute with every morphism.
    fn check_naturality(&self, cat: &FiniteCategory) -> bool {
        let t = |m: &Morphism| self.endofunctor.apply_mor(m);
        cat.morphisms.iter().all(|f| {
            let (Some((_, _, eta_a, mu_a)), Some((_, _, eta_b, mu_b))) =
                (self.at(cat, &f.dom), self.at(cat, &f.cod))
            else {
                return false;
            };
            let Some(tf) = t(f) else {
                return false;
            };
            let Some(ttf) = t(&tf) else {
                return false;
            };
            let unit = cat.compose(eta_b, f);
            let mult = cat.compose(mu_b, &ttf);
            unit.is_some()
                && unit == cat.compose(&tf, eta_a)
                && mult.is_some()
                && mult == cat.compose(&tf, mu_a)
        })
    }

    /// `T` is a functor on a valid category, `eta` and `mu` are natural, and
    /// the three monad laws hold.
    pub fn check_monad_laws(&self, cat: &FiniteCategory) -> bool {
        cat.is_valid_category()
            && self.endofunctor.is_valid_functor(cat, cat)
            && self.check_naturality(cat)
            && self.check_left_identity(cat)
            && self.check_right_identity(cat)
            && self.check_associativity(cat)
    }
}

/// The identity monad: T = Id, η = id, μ = id.
pub fn identity_monad(cat: &FiniteCategory) -> Monad {
    let t = crate::functor::identity_functor(cat);
    let mut eta = NaturalTransformation::new("η_id", "Id", "Id");
    let mut mu = NaturalTransformation::new("μ_id", "Id∘Id", "Id");
    for obj in &cat.objects {
        let id = Morphism::id(obj);
        eta.set_component(obj, id.clone());
        mu.set_component(obj, id);
    }
    Monad::new("Identity", t, eta, mu)
}

/// A placeholder with names only: it has no components, so the law checks fail
/// on any category with objects.
pub fn list_monad() -> Monad {
    let t = Functor::new("List", "Set", "Set");
    let eta = NaturalTransformation::new("η_list", "Id", "List");
    let mu = NaturalTransformation::new("μ_list", "List∘List", "List");
    Monad::new("List", t, eta, mu)
}

/// A placeholder with names only: it has no components, so the law checks fail
/// on any category with objects.
pub fn maybe_monad() -> Monad {
    let t = Functor::new("Maybe", "Set", "Set");
    let eta = NaturalTransformation::new("η_maybe", "Id", "Maybe");
    let mu = NaturalTransformation::new("μ_maybe", "Maybe∘Maybe", "Maybe");
    Monad::new("Maybe", t, eta, mu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::category::*;

    #[test]
    fn test_identity_monad() {
        let cat = trivial_category();
        let monad = identity_monad(&cat);
        assert!(monad.check_monad_laws(&cat));
    }

    #[test]
    fn test_monad_unit() {
        let cat = trivial_category();
        let monad = identity_monad(&cat);
        let obj = cat.objects.first().unwrap();
        let ret = monad.return_morphism(obj);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), Morphism::id(obj));
    }

    #[test]
    fn test_monad_join() {
        let cat = trivial_category();
        let monad = identity_monad(&cat);
        let obj = cat.objects.first().unwrap();
        let join = monad.join(obj);
        assert!(join.is_some());
    }

    #[test]
    fn test_kleisli_compose() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let c = Obj::new("C");
        let cat = FiniteCategory::new("K", vec![a.clone(), b.clone(), c.clone()]);
        let monad = identity_monad(&cat);

        let f = Morphism::new("f", a.clone(), b.clone());
        let g = Morphism::new("g", b.clone(), c.clone());
        let composed = monad.kleisli_compose(&f, &g);
        assert_eq!(composed.dom, a);
        assert_eq!(composed.cod, c);
    }

    #[test]
    fn test_bind() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let cat = FiniteCategory::new("Bind", vec![a.clone(), b.clone()]);
        let monad = identity_monad(&cat);
        let f = Morphism::new("f", a.clone(), b.clone());
        let result = monad.bind(&a, &f);
        assert_eq!(result.dom, a);
    }

    #[test]
    fn test_list_monad() {
        let m = list_monad();
        assert_eq!(m.name, "List");
    }

    #[test]
    fn test_maybe_monad() {
        let m = maybe_monad();
        assert_eq!(m.name, "Maybe");
    }

    #[test]
    fn test_identity_monad_left_identity() {
        let cat = trivial_category();
        let monad = identity_monad(&cat);
        assert!(monad.check_left_identity(&cat));
    }

    #[test]
    fn test_identity_monad_right_identity() {
        let cat = trivial_category();
        let monad = identity_monad(&cat);
        assert!(monad.check_right_identity(&cat));
    }

    #[test]
    fn test_identity_monad_associativity() {
        let cat = trivial_category();
        let monad = identity_monad(&cat);
        assert!(monad.check_associativity(&cat));
    }
}
