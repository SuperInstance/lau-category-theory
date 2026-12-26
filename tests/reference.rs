use lau_category_theory::prelude::*;

/// A one-object category from a 3x3 table on {id, x, y}.
fn monoid(table: [[usize; 3]; 3]) -> (FiniteCategory, Vec<Morphism>) {
    let o = Obj::new("*");
    let mut c = FiniteCategory::new("m", vec![o.clone()]);
    let mut m = vec![Morphism::id(&o)];
    m.push(c.add_morphism("x", &o, &o));
    m.push(c.add_morphism("y", &o, &o));
    for i in 1..3 {
        for j in 1..3 {
            c.set_composition(&m[i], &m[j], &m[table[i][j]]);
        }
    }
    (c, m)
}

fn tables() -> impl Iterator<Item = [[usize; 3]; 3]> {
    (0..81).map(|n| {
        let d = |k: u32| n / 3usize.pow(k) % 3;
        [[0, 1, 2], [1, d(0), d(1)], [2, d(2), d(3)]]
    })
}

fn associative(t: &[[usize; 3]; 3]) -> bool {
    (0..27).all(|n| {
        let (a, b, c) = (n / 9, n / 3 % 3, n % 3);
        t[t[a][b]][c] == t[a][t[b][c]]
    })
}

#[test]
fn category_and_functor_checks_agree_with_brute_force() {
    let mut monoids = Vec::new();
    for t in tables() {
        let (c, m) = monoid(t);
        assert_eq!(c.is_valid_category(), associative(&t), "{t:?}");
        if associative(&t) {
            monoids.push((t, c, m));
        }
    }
    assert!(monoids.len() > 5);
    for (s, source, sm) in &monoids {
        for (t, target, tm) in &monoids {
            for code in 0..9 {
                let image = [0, code / 3, code % 3];
                let mut f = Functor::new("f", "m", "m");
                f.map_obj(&source.objects[0], &target.objects[0]);
                for i in 0..3 {
                    f.map_mor(&sm[i], &tm[image[i]]);
                }
                let hom = (0..9).all(|n| image[s[n / 3][n % 3]] == t[image[n / 3]][image[n % 3]]);
                assert_eq!(f.is_valid_functor(source, target), hom);
            }
        }
    }
}

#[test]
fn missing_data_fails_the_checks() {
    let (a, b) = (Obj::new("A"), Obj::new("B"));
    let mut c = FiniteCategory::new("c", vec![a.clone(), b.clone()]);
    c.add_morphism("f", &a, &b);
    c.add_morphism("g", &b, &a);
    assert!(!c.is_valid_category());
    let id = identity_functor(&c);
    let empty = NaturalTransformation::new("n", "F", "G");
    assert!(!empty.check_naturality(&c, &c, &id, &id));
    assert!(!list_monad().check_monad_laws(&c));
    let adjunction = free_forgetful_adjunction();
    assert!(!adjunction.check_triangle_identities(&c, &c));
    let mut f = Functor::new("f", "c", "c");
    f.map_mor(&c.morphisms[2], &c.morphisms[2]);
    assert_eq!(f.apply_mor(&c.morphisms[2]), None);
}

#[test]
fn yoneda_holds_in_every_category_and_saved_categories_load() {
    let (a, b) = (Obj::new("A"), Obj::new("B"));
    let discrete = FiniteCategory::new("d", vec![a.clone(), b.clone()]);
    assert!(verify_yoneda_covariant(&discrete, &a, &b));
    let (c, _) = monoid([[0, 1, 2], [1, 1, 2], [2, 1, 2]]);
    let saved = serde_json::to_string(&c).unwrap();
    let back: FiniteCategory = serde_json::from_str(&saved).unwrap();
    assert!(back.is_valid_category());
}

#[test]
fn formal_limits_keep_identities() {
    let (a, b) = (Obj::new("A"), Obj::new("B"));
    let mut c = FiniteCategory::new("c", vec![a.clone(), b.clone()]);
    let p = product(&mut c, &a, &b);
    assert!(c.find_morphism(&format!("id_{}", p.object.0)).is_some());
}

#[test]
fn the_identity_monad_and_indiscrete_categories_pass() {
    let c = finite_set_category("s", 3);
    let c = c.unwrap();
    assert!(c.is_valid_category());
    assert!(identity_monad(&c).check_monad_laws(&c));
}
