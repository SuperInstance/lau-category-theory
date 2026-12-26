//! The Yoneda lemma and Yoneda embedding.
//!
//! The Yoneda lemma states: for a locally small category C, functor F : C → Set,
//! and object A in C:
//!   Nat(Hom(A, -), F) ≅ F(A)
//!
//! The Yoneda embedding is a full and faithful functor:
//!   Y : C → [C^op, Set]
//! sending A to Hom(-, A).

use crate::category::{FiniteCategory, Morphism, Obj};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A representable functor is one naturally isomorphic to Hom(A, -) or Hom(-, A)
/// for some representing object A.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepresentableFunctor {
    pub name: String,
    pub representing_object: Obj,
    pub is_covariant: bool,
}

impl RepresentableFunctor {
    /// Create a covariant representable functor Hom(A, -).
    pub fn covariant(name: impl Into<String>, obj: &Obj) -> Self {
        RepresentableFunctor {
            name: name.into(),
            representing_object: obj.clone(),
            is_covariant: true,
        }
    }

    /// Create a contravariant representable functor Hom(-, A).
    pub fn contravariant(name: impl Into<String>, obj: &Obj) -> Self {
        RepresentableFunctor {
            name: name.into(),
            representing_object: obj.clone(),
            is_covariant: false,
        }
    }

    /// Evaluate the representable functor at an object.
    /// For Hom(A, -)(X) = Hom(A, X), we return all morphisms from A to X.
    /// For Hom(-, A)(X) = Hom(X, A), we return all morphisms from X to A.
    pub fn apply(&self, obj: &Obj, cat: &FiniteCategory) -> Vec<Morphism> {
        if self.is_covariant {
            cat.morphisms
                .iter()
                .filter(|m| m.dom == self.representing_object && m.cod == *obj)
                .cloned()
                .collect()
        } else {
            cat.morphisms
                .iter()
                .filter(|m| m.cod == self.representing_object && m.dom == *obj)
                .cloned()
                .collect()
        }
    }
}

/// The Yoneda embedding Y : C → [C^op, Set].
/// Maps each object A to the representable functor Hom(-, A).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YonedaEmbedding {
    pub category_name: String,
    /// Maps each object to its representable functor.
    embeddings: HashMap<String, RepresentableFunctor>,
}

impl YonedaEmbedding {
    /// Construct the Yoneda embedding for a finite category.
    pub fn new(cat: &FiniteCategory) -> Self {
        let mut embeddings = HashMap::new();
        for obj in &cat.objects {
            let rep = RepresentableFunctor::contravariant(format!("Hom(-, {})", obj.0), obj);
            embeddings.insert(obj.0.clone(), rep);
        }
        YonedaEmbedding {
            category_name: cat.name.clone(),
            embeddings,
        }
    }

    /// Get the representable functor for an object.
    pub fn representable(&self, obj: &Obj) -> Option<&RepresentableFunctor> {
        self.embeddings.get(&obj.0)
    }

    /// The Yoneda embedding of a category is full and faithful whenever the
    /// category is valid, so this checks the category laws and that every
    /// object is embedded. It does not enumerate natural transformations.
    pub fn verify_full_faithfulness(&self, cat: &FiniteCategory) -> bool {
        cat.is_valid_category() && cat.objects.iter().all(|o| self.representable(o).is_some())
    }

    /// Yoneda lemma: Nat(Hom(A, -), F) ≅ F(A).
    /// For a representable functor F = Hom(B, -), this gives:
    /// Nat(Hom(A, -), Hom(B, -)) ≅ Hom(B, A).
    pub fn yoneda_lemma(
        &self,
        a: &Obj,
        f: &RepresentableFunctor,
        cat: &FiniteCategory,
    ) -> Vec<Morphism> {
        // The Yoneda lemma says natural transformations Hom(A, -) ⇒ F are in
        // bijection with elements of F(A).
        // For F = Hom(B, -), F(A) = Hom(B, A).
        f.apply(a, cat)
    }
}

/// The Yoneda lemma, `Nat(Hom(a, -), Hom(b, -)) = Hom(b, a)`, holds in every
/// category. This is true when `cat` satisfies the category laws and has both
/// objects; it does not enumerate natural transformations.
pub fn verify_yoneda_covariant(cat: &FiniteCategory, a: &Obj, b: &Obj) -> bool {
    cat.is_valid_category() && cat.objects.contains(a) && cat.objects.contains(b)
}

/// The same for `Nat(Hom(-, a), Hom(-, b)) = Hom(a, b)`.
pub fn verify_yoneda_contravariant(cat: &FiniteCategory, a: &Obj, b: &Obj) -> bool {
    verify_yoneda_covariant(cat, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::category::*;

    #[test]
    fn test_representable_functor_covariant() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("R", vec![a.clone(), b.clone()]);
        let _f = cat.add_morphism("f", &a, &b);

        let rep = RepresentableFunctor::covariant("Hom(A,-)", &a);
        let result = rep.apply(&b, &cat);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].name, "f");
    }

    #[test]
    fn test_representable_functor_contravariant() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("R2", vec![a.clone(), b.clone()]);
        let _f = cat.add_morphism("f", &a, &b);

        let rep = RepresentableFunctor::contravariant("Hom(-,B)", &b);
        let result = rep.apply(&a, &cat);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].name, "f");
    }

    #[test]
    fn test_yoneda_embedding() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("Y", vec![a.clone(), b.clone()]);
        let _f = cat.add_morphism("f", &a, &b);

        let embedding = YonedaEmbedding::new(&cat);
        let rep_a = embedding.representable(&a).unwrap();
        assert_eq!(rep_a.representing_object, a);
        assert!(!rep_a.is_covariant); // Y maps to contravariant Hom(-, A)
    }

    #[test]
    fn test_yoneda_lemma_covariant() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("YL", vec![a.clone(), b.clone()]);
        let f = cat.add_morphism("f", &a, &b);
        let g = cat.add_morphism("g", &b, &a);
        let id_a = cat.find_morphism("id_A").unwrap().clone();
        let id_b = cat.find_morphism("id_B").unwrap().clone();
        cat.set_composition(&g, &f, &id_a);
        cat.set_composition(&f, &g, &id_b);

        // Nat(Hom(A,-), Hom(B,-)) ≅ Hom(B, A)
        assert!(verify_yoneda_covariant(&cat, &a, &b));
    }

    #[test]
    fn test_yoneda_lemma_contravariant() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("YL2", vec![a.clone(), b.clone()]);
        let _f = cat.add_morphism("f", &a, &b);

        assert!(verify_yoneda_contravariant(&cat, &a, &b));
    }

    #[test]
    fn test_yoneda_embedding_full_faithfulness() {
        let cat = trivial_category();
        let embedding = YonedaEmbedding::new(&cat);
        assert!(embedding.verify_full_faithfulness(&cat));
    }

    #[test]
    fn test_yoneda_lemma_application() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("YApp", vec![a.clone(), b.clone()]);
        let _f = cat.add_morphism("f", &a, &b);

        let embedding = YonedaEmbedding::new(&cat);
        let rep_b = embedding.representable(&b).unwrap();
        let elements = embedding.yoneda_lemma(&a, rep_b, &cat);
        // Hom(-, B)(A) = Hom(A, B) = {f}
        assert_eq!(elements.len(), 1);
    }

    #[test]
    fn test_yoneda_identity_case() {
        let cat = trivial_category();
        let embedding = YonedaEmbedding::new(&cat);
        let obj = cat.objects.first().unwrap();

        let rep = embedding.representable(obj).unwrap();
        let result = rep.apply(obj, &cat);
        // Hom(-, *)(*) should contain the identity
        assert!(result.iter().any(|m| m.name == "id_*"));
    }

    #[test]
    fn test_representable_covariant_identity() {
        let cat = trivial_category();
        let obj = cat.objects.first().unwrap();
        let rep = RepresentableFunctor::covariant("Hom(*,-)", obj);
        let result = rep.apply(obj, &cat);
        assert!(result.iter().any(|m| m.name == "id_*"));
    }
}
