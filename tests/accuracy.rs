//! Measures each function's error against an `f64` reference.
//!
//! Run with: `cargo test --test accuracy -- --nocapture`
//!
//! Integration test in `tests/accuracy.rs`: no changes to `src/lib.rs` are needed.

use embedded_trig_f32::*;

/// Maps `f` to an ordered integer scale (for counting ULPs).
fn ordered(f: f32) -> i32 {
    let b = f.to_bits() as i32;
    if b < 0 { i32::MIN.wrapping_sub(b) } else { b }
}

fn ulp_dist(a: f32, b: f32) -> u32 {
    (ordered(a) as i64 - ordered(b) as i64).unsigned_abs() as u32
}

/// Sweeps `[lo, hi]` at `n` points and prints the maximum absolute and ULP errors.
fn sweep(
    name: &str,
    lo: f32,
    hi: f32,
    n: u32,
    f: impl Fn(f32) -> Option<f32>,
    reference: impl Fn(f64) -> f64,
) {
    let (mut max_abs, mut at_abs) = (0.0f64, 0.0f32);
    let (mut max_ulp, mut at_ulp) = (0u32, 0.0f32);
    let mut skipped = 0u32;

    for i in 0..=n {
        let x = lo + (hi - lo) * (i as f32) / (n as f32);
        let Some(got) = f(x) else {
            skipped += 1;
            continue;
        };
        let want = reference(x as f64);
        let abs = (got as f64 - want).abs();
        if abs > max_abs {
            max_abs = abs;
            at_abs = x;
        }
        let ulp = ulp_dist(got, want as f32);
        if ulp > max_ulp {
            max_ulp = ulp;
            at_ulp = x;
        }
    }

    println!(
        "{name:<22} abs max = {max_abs:.3e} (x = {at_abs:>10.4})   ULP max = {max_ulp:>5} (x = {at_ulp:>10.4})   skipped = {skipped}"
    );
}

#[test]
fn accuracy_report() {
    println!();
    println!("── Error vs f64 (exact reference for the f32 input) ──");

    sweep("sin  [-100, 100]", -100.0, 100.0, 400_000, |x| Some(sin(x)), f64::sin);
    sweep("cos  [-100, 100]", -100.0, 100.0, 400_000, |x| Some(cos(x)), f64::cos);
    sweep("sin  [-8192, 8192]", -8192.0, 8192.0, 400_000, |x| Some(sin(x)), f64::sin);
    sweep("cos  [-8192, 8192]", -8192.0, 8192.0, 400_000, |x| Some(cos(x)), f64::cos);
    sweep("sincos.0 [-10, 10]", -10.0, 10.0, 200_000, |x| Some(sincos(x).0), f64::sin);
    sweep("sincos.1 [-10, 10]", -10.0, 10.0, 200_000, |x| Some(sincos(x).1), f64::cos);

    // tan / cot: stay away from poles so the absolute error remains meaningful.
    sweep("tan  [-1.4, 1.4]", -1.4, 1.4, 200_000, |x| tan(x).ok(), f64::tan);
    sweep("cot  [0.2, 2.9]", 0.2, 2.9, 200_000, |x| cot(x).ok(), |x| 1.0 / x.tan());

    sweep("atan [-50, 50]", -50.0, 50.0, 400_000, |x| Some(atan(x)), f64::atan);
    sweep("atan [-1, 1]", -1.0, 1.0, 200_000, |x| Some(atan(x)), f64::atan);

    sweep("asin [-1, 1]", -1.0, 1.0, 400_000, |x| asin(x).ok(), f64::asin);
    sweep("acos [-1, 1]", -1.0, 1.0, 400_000, |x| acos(x).ok(), f64::acos);
    sweep("asin [0.99, 1]", 0.99, 1.0, 100_000, |x| asin(x).ok(), f64::asin);
    sweep("acos [0.99, 1]", 0.99, 1.0, 100_000, |x| acos(x).ok(), f64::acos);

    // atan2: sweep the angle θ ∈ [-π, π] and reconstruct (y, x) = (sin θ, cos θ).
    sweep(
        "atan2 (angle -π..π)",
        -3.14,
        3.14,
        200_000,
        |t| {
            let (y, x) = ((t as f64).sin() as f32, (t as f64).cos() as f32);
            atan2(y, x).ok()
        },
        |t| {
            // Reference using the same (y, x) values rounded to f32.
            let (y, x) = ((t.sin() as f32) as f64, (t.cos() as f32) as f64);
            y.atan2(x)
        },
    );

    println!();
}