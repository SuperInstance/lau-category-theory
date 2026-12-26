//! Core category trait and implementations.
//!
//! A category consists of objects, morphisms between objects, an identity morphism
//! for each object, and associative composition of compatible morphisms.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

/// A label for an object in a category. We use string identifiers for simplicity
/// while remaining fully general.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Obj(pub String);

impl Obj {
    pub fn new(s: impl Into<String>) -> Self {
        Obj(s.into())
    }
}

impl std::fmt::Display for Obj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Obj({})", self.0)
    }
}

/// A morphism from one object to another, identified by name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Morphism {
    pub name: String,
    pub dom: Obj,
    pub cod: Obj,
}

impl Morphism {
    pub fn new(name: impl Into<String>, dom: Obj, cod: Obj) -> Self {
        Morphism {
            name: name.into(),
            dom,
            cod,
        }
    }

    /// Identity morphism for an object.
    pub fn id(obj: &Obj) -> Self {
        Morphism::new(format!("id_{}", obj.0), obj.clone(), obj.clone())
    }

    /// Check if this morphism can be composed with another on the right:
    /// `self ∘ other` is valid iff `self.dom == other.cod`.
    pub fn composable_with(&self, other: &Morphism) -> bool {
        self.dom == other.cod
    }
}

impl std::fmt::Display for Morphism {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} → {}", self.name, self.dom, self.cod)
    }
}

/// A concrete finite category defined by its objects, morphisms, and composition table.
/// JSON object keys must be strings, so the table is saved as a list of triples.
mod pairs {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::{BTreeMap, HashMap};

    type Table = HashMap<(String, String), String>;

    pub fn serialize<S: Serializer>(table: &Table, s: S) -> Result<S::Ok, S::Error> {
        let sorted: BTreeMap<_, _> = table.iter().collect();
        let list: Vec<_> = sorted.iter().map(|((a, b), c)| (a, b, c)).collect();
        list.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Table, D::Error> {
        let list = Vec::<(String, String, String)>::deserialize(d)?;
        let mut table = Table::new();
        for (a, b, c) in list {
            if table.insert((a, b), c).is_some() {
                return Err(serde::de::Error::custom("a composite is listed twice"));
            }
        }
        Ok(table)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiniteCategory {
    pub name: String,
    pub objects: Vec<Obj>,
    pub morphisms: Vec<Morphism>,
    /// Composition table: (f.name, g.name) → h means f ∘ g = h.
    /// The composite h must have dom = g.dom and cod = f.cod.
    #[serde(with = "pairs")]
    composition: HashMap<(String, String), String>,
}

impl FiniteCategory {
    pub fn new(name: impl Into<String>, objects: Vec<Obj>) -> Self {
        let morphisms: Vec<Morphism> = objects.iter().map(Morphism::id).collect();
        FiniteCategory {
            name: name.into(),
            objects,
            morphisms,
            composition: HashMap::new(),
        }
    }

    /// Add a morphism. Returns the added morphism handle.
    /// Add an object and its identity, if it is not there already.
    pub fn add_object(&mut self, obj: &Obj) {
        if !self.objects.contains(obj) {
            self.objects.push(obj.clone());
            self.morphisms.push(Morphism::id(obj));
        }
    }

    pub fn add_morphism(&mut self, name: impl Into<String>, dom: &Obj, cod: &Obj) -> Morphism {
        let m = Morphism::new(name, dom.clone(), cod.clone());
        if !self.morphisms.contains(&m) {
            self.morphisms.push(m.clone());
        }
        m
    }

    /// Define composition: `first ∘ second = result`.
    pub fn set_composition(
        &mut self,
        first: &Morphism,
        second: &Morphism,
        result: &Morphism,
    ) -> bool {
        if first.dom != second.cod || result.dom != second.dom || result.cod != first.cod {
            return false;
        }
        self.composition.insert(
            (first.name.clone(), second.name.clone()),
            result.name.clone(),
        );
        true
    }

    /// Compose two morphisms: `first ∘ second`.
    pub fn compose(&self, first: &Morphism, second: &Morphism) -> Option<Morphism> {
        if first.dom != second.cod {
            return None;
        }
        // Identity cases
        if first.dom == first.cod && first.name == format!("id_{}", first.dom.0) {
            return Some(second.clone());
        }
        if second.dom == second.cod && second.name == format!("id_{}", second.dom.0) {
            return Some(first.clone());
        }
        self.composition
            .get(&(first.name.clone(), second.name.clone()))
            .map(|name| Morphism::new(name, second.dom.clone(), first.cod.clone()))
    }

    /// Look up a morphism by name.
    pub fn find_morphism(&self, name: &str) -> Option<&Morphism> {
        self.morphisms.iter().find(|m| m.name == name)
    }

    /// Verify identity laws: `id ∘ f = f` and `f ∘ id = f` for all morphisms f.
    /// Morphisms by name, or `None` if a name is used twice, an end is not an
    /// object, an object is listed twice or an object has no identity.
    fn index(&self) -> Option<HashMap<&str, &Morphism>> {
        let objects: HashSet<&Obj> = self.objects.iter().collect();
        if objects.len() != self.objects.len() {
            return None;
        }
        let mut names = HashMap::new();
        for m in &self.morphisms {
            let ends_known = objects.contains(&m.dom) && objects.contains(&m.cod);
            if !ends_known || names.insert(m.name.as_str(), m).is_some() {
                return None;
            }
        }
        let identities = self
            .objects
            .iter()
            .all(|o| names.get(Morphism::id(o).name.as_str()) == Some(&&Morphism::id(o)));
        identities.then_some(names)
    }

    /// Whether `m` is one of this category's morphisms, with these ends.
    pub fn contains(&self, m: &Morphism) -> bool {
        self.morphisms.contains(m)
    }

    /// Every object has its identity, and composing with it changes nothing.
    pub fn check_identity_laws(&self) -> bool {
        self.index().is_some()
            && self.morphisms.iter().all(|m| {
                self.compose(&Morphism::id(&m.cod), m).as_ref() == Some(m)
                    && self.compose(m, &Morphism::id(&m.dom)).as_ref() == Some(m)
            })
    }

    /// Every composable pair has a composite in the category, and composition
    /// is associative. A missing composite is a failure.
    pub fn check_associativity(&self) -> bool {
        let Some(names) = self.index() else {
            return false;
        };
        let composite = |f: &Morphism, g: &Morphism| {
            self.compose(f, g)
                .filter(|c| names.get(c.name.as_str()) == Some(&c))
        };
        let mut into: HashMap<&Obj, Vec<&Morphism>> = HashMap::new();
        for m in &self.morphisms {
            into.entry(&m.cod).or_default().push(m);
        }
        let before = |m: &Morphism| into.get(&m.dom).cloned().unwrap_or_default();
        self.morphisms.iter().all(|f| {
            before(f).into_iter().all(|g| {
                let Some(fg) = composite(f, g) else {
                    return false;
                };
                before(g).into_iter().all(|h| {
                    let Some(gh) = composite(g, h) else {
                        return false;
                    };
                    matches!((composite(&fg, h), composite(f, &gh)), (Some(l), Some(r)) if l == r)
                })
            })
        })
    }

    pub fn is_valid_category(&self) -> bool {
        self.check_identity_laws() && self.check_associativity()
    }
}

/// The trivial category with one object and only the identity morphism.
pub fn trivial_category() -> FiniteCategory {
    let obj = Obj::new("*");
    FiniteCategory::new("Trivial", vec![obj])
}

/// Largest `n` accepted by [`finite_set_category`].
pub const MAX_FINITE_SET_CATEGORY: usize = 64;

/// The category with objects `Set0..=Set{n}` and exactly one arrow from each
/// object to each other one. Despite the name, this is not the category of
/// finite sets and functions. `None` if `n` is above
/// [`MAX_FINITE_SET_CATEGORY`].
pub fn finite_set_category(name: &str, n: usize) -> Option<FiniteCategory> {
    if n > MAX_FINITE_SET_CATEGORY {
        return None;
    }
    let objects: Vec<Obj> = (0..=n).map(|i| Obj::new(format!("Set{}", i))).collect();
    let mut cat = FiniteCategory::new(name, objects.clone());
    let mut arrows = Vec::new();
    for (i, dom) in objects.iter().enumerate() {
        let mut row = Vec::new();
        for (j, cod) in objects.iter().enumerate() {
            row.push(if i == j {
                Morphism::id(dom)
            } else {
                cat.add_morphism(format!("f_{}_{}", i, j), dom, cod)
            });
        }
        arrows.push(row);
    }
    for i in 0..=n {
        for j in 0..=n {
            for k in 0..=n {
                if i != j && j != k {
                    cat.set_composition(&arrows[j][k], &arrows[i][j], &arrows[i][k]);
                }
            }
        }
    }
    Some(cat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_morphism() {
        let obj = Obj::new("X");
        let id = Morphism::id(&obj);
        assert_eq!(id.dom, obj);
        assert_eq!(id.cod, obj);
        assert_eq!(id.name, "id_X");
    }

    #[test]
    fn test_composability() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let c = Obj::new("C");
        let f = Morphism::new("f", a.clone(), b.clone());
        let g = Morphism::new("g", b.clone(), c.clone());
        assert!(g.composable_with(&f));
        assert!(!f.composable_with(&g));
    }

    #[test]
    fn test_trivial_category() {
        let cat = trivial_category();
        assert_eq!(cat.objects.len(), 1);
        assert_eq!(cat.morphisms.len(), 1); // just identity
        assert!(cat.is_valid_category());
    }

    #[test]
    fn test_category_with_composition() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let c = Obj::new("C");
        let mut cat = FiniteCategory::new("ABC", vec![a.clone(), b.clone(), c.clone()]);

        let f = cat.add_morphism("f", &a, &b);
        let g = cat.add_morphism("g", &b, &c);
        let gf = cat.add_morphism("g∘f", &a, &c);

        cat.set_composition(&g, &f, &gf);

        let composed = cat.compose(&g, &f).unwrap();
        assert_eq!(composed.name, "g∘f");
        assert_eq!(composed.dom, a);
        assert_eq!(composed.cod, c);
    }

    #[test]
    fn test_identity_laws() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let mut cat = FiniteCategory::new("IdTest", vec![a.clone(), b.clone()]);
        let f = cat.add_morphism("f", &a, &b);

        let id_a = cat.find_morphism("id_A").unwrap().clone();
        let id_b = cat.find_morphism("id_B").unwrap().clone();

        // id_B ∘ f = f
        let comp1 = cat.compose(&id_b, &f).unwrap();
        assert_eq!(comp1, f);
        // f ∘ id_A = f
        let comp2 = cat.compose(&f, &id_a).unwrap();
        assert_eq!(comp2, f);

        assert!(cat.check_identity_laws());
    }

    #[test]
    fn test_associativity() {
        let a = Obj::new("A");
        let b = Obj::new("B");
        let c = Obj::new("C");
        let d = Obj::new("D");
        let mut cat = FiniteCategory::new(
            "AssocTest",
            vec![a.clone(), b.clone(), c.clone(), d.clone()],
        );

        let f = cat.add_morphism("f", &a, &b);
        let g = cat.add_morphism("g", &b, &c);
        let h = cat.add_morphism("h", &c, &d);

        let gf = cat.add_morphism("g∘f", &a, &c);
        let hg = cat.add_morphism("h∘g", &b, &d);
        let hgf = cat.add_morphism("h∘g∘f", &a, &d);

        cat.set_composition(&g, &f, &gf);
        cat.set_composition(&h, &g, &hg);
        cat.set_composition(&h, &gf, &hgf);
        cat.set_composition(&hg, &f, &hgf);

        assert!(cat.check_associativity());
        assert!(cat.is_valid_category());
    }

    #[test]
    fn test_display() {
        let obj = Obj::new("X");
        let m = Morphism::new("f", Obj::new("A"), obj);
        assert_eq!(format!("{}", m), "f: Obj(A) → Obj(X)");
    }
}
