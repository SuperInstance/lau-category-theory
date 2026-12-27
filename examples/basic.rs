//! Basic example for `lau-category-theory`, from the README quick-start (verified as a doctest where the crate includes it).
#![allow(unused_variables, unused_mut)]

use lau_category_theory::prelude::*;

fn main() {
    let (a, b) = (Obj::new("A"), Obj::new("B"));
    let mut cat = FiniteCategory::new("arrow", vec![a.clone(), b.clone()]);
    cat.add_morphism("f", &a, &b);
    assert!(cat.is_valid_category());
    println!("lau-category-theory basic example ok");
}
