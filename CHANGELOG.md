# Changelog


## [0.3.1] - 2026-11-16
- Translate the README and changelog into English.

## [0.3.0] - 2026-10-11

### Added
- Add `atan(x)` (infallible: `atan(±∞) = ±π/2`, `atan(NaN) = NaN`).
- Add [`embedded-f32-sqrt`](https://crates.io/crates/embedded-f32-sqrt) `0.2` for square roots.
- Add the `consts::FRAC_PI_4` and `consts::FRAC_2_PI` constants.
- Add dense sweep tests against `f64` (sin, cos, atan, asin, acos, four quadrants, ±0, and large arguments).

### Changed
- **Accuracy**: replace the Bhaskara I approximation (error ~1.6·10⁻³) with quadrant-based argument reduction (Cody–Waite) and minimax polynomials, bringing the error to around 10⁻⁷.
- `sincos` now performs only one argument reduction; `sin` and `cos` each have a direct path (`cos(x) = sin(x + π/2)` is now finite).
- `atan2` uses a minimax polynomial with reduction to `[0, tan(π/8)]` and handles `±0.0` via `is_sign_negative()`.
- `asin` uses `(1-x)(1+x)` instead of `1-x²`; `acos` uses `atan2(sqrt(1-x²), x)` instead of `π/2 - asin(x)` (avoiding catastrophic cancellation near ±1).
- `tan` / `cot` detect poles using a threshold (`1e-7`) instead of `== 0.0`: `tan(PI/2)` now returns `Err(Undefined)`.
- `asin` / `acos` explicitly return `Err(NonFiniteValue)` for NaN / ±∞.
- Arguments where `|x| > 8192` are first reduced using `x % TAU` (bounded result, reduced precision).
- Mark `TrigError` as `#[non_exhaustive]`.
- Replace `#![warn(missing_docs)]` with `#![deny(missing_docs)]`.
- Add `#[inline]` to the entire public API.

### Removed
- Remove the `x.sqrt()` branch (ARM target + `vfp2`): `f32::sqrt` is not available in `core`. The README therefore no longer claims to use the `VSQRT` instruction or `target-feature` flags.
- The library is no longer "zero-dependency": it now depends on `embedded-f32-sqrt`.

### Documentation
- Rewrite the README to document actual accuracy and edge-case behavior, removing references to Bhaskara / McCutcheon and the 2·10⁻³ tolerance.

## [0.2.0] - 2026-07-20

### Added
- Add the `tan(x)` function with error handling for non-finite values and singularities.
- Add the `cot(x)` function for calculating the cotangent, with error handling.
- Add the `sincos(x)` function to compute sine and cosine simultaneously.
- Improve the public documentation with a more complete usage example.
- Update the crate metadata to reflect the new API.

### Improved
- Expand the README documentation to cover the new functions.
- Improve visibility into the library's capabilities for `no_std` embedded applications.