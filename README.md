# embedded-trig-f32

[![Crate](https://img.shields.io/badge/rust-no__std-orange.svg)]()
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)
[![docs.rs](https://docs.rs/embedded-trig-f32/badge.svg)](https://docs.rs/embedded-trig-f32)
[![Target](https://img.shields.io/badge/target-Cortex--M0%2B%20%7C%20M4F%20%7C%20M33%20%7C%20M7-green.svg)]()

**embedded-trig-f32** is a **pure Rust** library of `f32` trigonometric functions for `no_std` embedded systems. It uses neither `libm` nor `micromath`; its only dependency is the companion crate [`embedded-f32-sqrt`](https://crates.io/crates/embedded-f32-sqrt) for square roots.

Version 0.3 replaces the Bhaskara I approximation with **quadrant-based argument reduction** and **minimax polynomials**, reducing the error from ~1.6·10⁻³ to around 10⁻⁷. See the [CHANGELOG](CHANGELOG.md).

## 🚀 Highlights

* **Accurate**: Cody–Waite reduction (π/2 split into three constants) and Cephes-style minimax polynomials for `sin`, `cos`, and `atan`.
* **Efficient**: `sincos` performs just **one** argument reduction; `sin` and `cos` each have a direct path.
* **Single dependency**: `embedded-f32-sqrt` (Newton–Raphson, deterministic, no FPU required).
* **Safe**: `#![forbid(unsafe_code)]`, `Result<f32, TrigError>` for functions with undefined points, and explicit handling of NaN and ±∞.
* **Portable**: runs on Cortex-M0+ (without an FPU) as well as M4F / M33 / M7.

## 🛠 Installation

```toml
[dependencies]
embedded-trig-f32 = "0.4"
```

No special build options are required. For a target with an FPU (RP2350, STM32, etc.), simply use the corresponding `hard-float` target, such as `thumbv8m.main-none-eabihf` or `thumbv7em-none-eabihf`.

---

## 📖 Available functions

| Function      | Description                          | Return                   |
|---------------|--------------------------------------|--------------------------|
| `sin(x)`      | Sine (radians)                       | `f32`                    |
| `cos(x)`      | Cosine (radians)                     | `f32`                    |
| `sincos(x)`   | Sine and cosine (one reduction)      | `(f32, f32)`             |
| `tan(x)`      | Tangent                              | `Result<f32, TrigError>` |
| `cot(x)`      | Cotangent                            | `Result<f32, TrigError>` |
| `atan(x)`     | Arctangent, `[-π/2, π/2]`            | `f32`                    |
| `atan2(y, x)` | Two-argument arctangent, `[-π, π]`   | `Result<f32, TrigError>` |
| `asin(x)`     | Arcsine, `[-π/2, π/2]`               | `Result<f32, TrigError>` |
| `acos(x)`     | Arccosine, `[0, π]`                  | `Result<f32, TrigError>` |

### Edge-case behavior

* `sin`, `cos`, and `sincos` return `NaN` for non-finite inputs.
* `tan` / `cot` return `Err(Undefined)` near a pole (`|cos|` or `|sin|` < 1e-7), for example `tan(PI/2)` or `cot(0.0)`.
* `atan2(0.0, 0.0)` returns `Err(Undefined)` (the standard library returns 0). `atan2` handles `±0.0`: `atan2(-0.0, -1.0) = -π`.
* `asin` / `acos` return `Err(DomainError)` if `|x| > 1`, and `Err(NonFiniteValue)` for NaN / ±∞.
* `atan` is infallible: `atan(±∞) = ±π/2`, `atan(NaN) = NaN`.

---

## 💻 Usage example

```rust
use embedded_trig_f32::{atan2, sincos, tan, consts::PI};

fn example() {
    let angle = PI / 4.0; // 45°

    let (s, c) = sincos(angle);
    let t = tan(angle).unwrap_or(0.0);

    // Safe inverse calculation
    match atan2(s, c) {
        Ok(res) => {
            // res is close to PI/4
            let _ = (res, t);
        }
        Err(_e) => {
            // NaN, infinity, or an undefined point
        }
    }
}
```

---

## 🧪 Accuracy & tests

Error measured against an `f64` reference (sweeps of 100,000 to 400,000 points):

| Function            | Tested range    | Max. abs. error | Max. error (ULP) |
|---------------------|-----------------|-----------------|------------------|
| `sin`               | [-100, 100]     | 8.8·10⁻⁸        | 1                |
| `cos`               | [-100, 100]     | 8.9·10⁻⁸        | 1                |
| `sin` / `cos`       | [-8192, 8192]   | 9.0·10⁻⁸        | 45 (near zeros)  |
| `sincos`            | [-10, 10]       | 8.9·10⁻⁸        | 1                |
| `tan`               | [-1.4, 1.4]     | 7.3·10⁻⁷        | 3                |
| `cot`               | [0.2, 2.9]      | 6.5·10⁻⁷        | 3                |
| `atan`              | [-50, 50]       | 1.3·10⁻⁷        | 2                |
| `atan2`             | full circle     | 2.7·10⁻⁷        | 3                |
| `asin`              | [-1, 1]         | 1.6·10⁻⁷        | 4                |
| `acos`              | [-1, 1]         | 2.8·10⁻⁷        | 3                |

* The absolute error of `sin`/`cos` is on the order of `f32` precision itself (~6·10⁻⁸ for values near 1). The higher ULP count over [-8192, 8192] occurs only near the function's zeros, where the absolute error remains ~9·10⁻⁸.
* **Large arguments**: maximum accuracy for `|x| ≤ 8192`. Beyond that, the argument is first reduced using `x % TAU`: the result remains bounded in `[-1, 1]` but loses precision (an inherent limitation of `f32`).
* `tan` and `cot` amplify the error near their poles (normal mathematical behavior).

### Reproducing the measurements

```bash
cargo test                                  # tests unitaires et balayages
cargo test --test accuracy -- --nocapture   # rapport d'erreur par fonction
```

The tests run on the host machine with `std`; the library itself remains `no_std`.

---

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.