//! Proving-ground harness for `lau-category-theory`: runs the README quick-start workload
//! 20 times, asserting its checks every iteration, and prints a deterministic
//! iteration count plus measured wall time. Same count on every machine;
//! elapsed time is the measured part. See docs/THOR-PROVING-GROUND.md.
#![allow(unused_variables, unused_mut)]

use lau_category_theory::prelude::*;

fn main() {
    let iterations: u64 = 20;
    let start = std::time::Instant::now();
    let mut count_checksum: u64 = 0;
    for i in 0..iterations {
        count_checksum += i + 1;
        let (a, b) = (Obj::new("A"), Obj::new("B"));
        let mut cat = FiniteCategory::new("arrow", vec![a.clone(), b.clone()]);
        cat.add_morphism("f", &a, &b);
        assert!(cat.is_valid_category());
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "proving_ground crate=lau-category-theory iterations={iterations} count_checksum={count_checksum} elapsed_ms={elapsed_ms:.3}"
    );
}
