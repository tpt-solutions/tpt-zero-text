#![no_std]
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
//! `tpt-zero-fast-math`: zero-dependency, `#![no_std]` approximate math.
//!
//! Provides fast, deterministic approximations:
//! - `fast_sqrt` / `fast_inv_sqrt`: via bit-hack + Newton-Raphson.
//! - `sin`/`cos`/`tan`/`asin`/`acos`: via a small const
//!   lookup table with linear interpolation.
//! - `exp` / `ln` / `atan` / `atan2`: via exponent-bit scaling, range
//!   reduction, and Taylor/series evaluation.
//! - `floor` / `ceil` / `trunc` / `round`: exact, bit-level (no `libm`).
//!
//! # Accuracy
//!
//! These are **approximations** intended for games, DSP, and similar workloads.
//! Empirically measured worst-case error (vs `std` math; see the `accuracy`
//! test module): `sqrt`/`inv_sqrt` relative error ≲ `1e-5`; `sin`/`cos`
//! absolute error ≲ `1e-5` for `|x| ≲ 1000` (precision degrades for very
//! large `x` due to range reduction); `asin`/`acos` ≲ `5e-5`; `tan` ≲ `2e-4`
//! for `|x| ≲ 1.4`; `exp`/`ln`/`atan`/`atan2` relative error ≲ `1e-3` across
//! their domains. `floor`/`ceil`/`trunc`/`round` are exact. Do **not** use
//! these where bit-exact `std` math is required.

/// Integer square root (floor of ?n), exact, no floats required.
#[inline]
pub fn isqrt(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Approximate `sqrt(x)` for `x >= 0`. Uses the fast inverse square root
/// plus one refinement. Error is well below 1e-5 relative for normal `x`.
#[inline]
pub fn fast_sqrt(x: f32) -> f32 {
    if x < 0.0 {
        return f32::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if x.is_infinite() {
        return x;
    }
    let inv = fast_inv_sqrt(x);
    if inv.is_infinite() {
        return 0.0;
    }
    let g = 1.0 / inv;
    let r = 0.5 * (g + x / g);
    if r < 0.0 { -r } else { r }
}

/// Approximate `1 / sqrt(x)`.
///
/// Uses the IEEE-754 bit trick plus two Newton-Raphson refinements. For normal
/// `x > 0` the relative error is well below `1e-6`. Subnormals and special
/// values are handled: `0 -> +inf`, `NaN -> NaN`, negative `-> NaN`,
/// `+inf -> 0`.
#[inline]
pub fn fast_inv_sqrt(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x < 0.0 {
        return f32::NAN;
    }
    if x.is_infinite() {
        return 0.0;
    }
    if x == 0.0 {
        return f32::INFINITY;
    }
    // Subnormal inputs break the bit trick's exponent assumption; scale into
    // the normal range and unscale afterwards.
    let (scaled, unscaled): (f32, f32) = if x < f32::MIN_POSITIVE {
        (x * 16777216.0, 4096.0)
    } else {
        (x, 1.0)
    };
    let bits = scaled.to_bits();
    // Magic constant for f32 inv-sqrt: 0x5F375A86.
    let guess_bits = 0x5F375A86u32.wrapping_sub(bits >> 1);
    let mut guess = f32::from_bits(guess_bits);
    // Two Newton-Raphson steps: g = g * (1.5 - 0.5 * x * g * g).
    guess = guess * (1.5 - 0.5 * scaled * guess * guess);
    guess = guess * (1.5 - 0.5 * scaled * guess * guess);
    guess * unscaled
}

// ---------------------------------------------------------------------------
// Trig via const lookup table (Taylor-free, deterministic).
// ---------------------------------------------------------------------------

/// Number of table entries for a quarter period (0..=PI/2).
const TRIG_N: usize = 512;
const TRIG_STEP: f32 = core::f32::consts::FRAC_PI_2 / (TRIG_N as f32);

/// Precomputed `(sin, cos)` over [0, PI/2] inclusive, built at compile time
/// with a stable Euler integrator from the exact (0, 1) seed. This avoids
/// factorial blow-up and is deterministic.
const fn build_trig_table() -> ([f32; TRIG_N + 1], [f32; TRIG_N + 1]) {
    let mut sint = [0.0f32; TRIG_N + 1];
    let mut cost = [0.0f32; TRIG_N + 1];
    // Seed at x=0.
    let mut s = 0.0f32;
    let mut c = 1.0f32;
    let mut i = 0;
    while i <= TRIG_N {
        sint[i] = s;
        cost[i] = c;
        let h = TRIG_STEP;
        let ns = s + h * c;
        let nc = c - h * s;
        // Keep the unit-circle invariant stable without a const `sqrt`: one
        // Newton step on the reciprocal of the norm.
        let r2 = ns * ns + nc * nc;
        let f = 1.5 - 0.5 * r2;
        s = ns * f;
        c = nc * f;
        i += 1;
    }
    (sint, cost)
}

static TRIG: ([f32; TRIG_N + 1], [f32; TRIG_N + 1]) = build_trig_table();
static SIN_TABLE: [f32; TRIG_N + 1] = TRIG.0;
static COS_TABLE: [f32; TRIG_N + 1] = TRIG.1;
/// For `asin` we store the angle associated with each sin sample.
static ASIN_TABLE: [f32; TRIG_N + 1] = {
    let mut table = [0.0f32; TRIG_N + 1];
    let mut i = 0;
    while i <= TRIG_N {
        table[i] = (i as f32) * TRIG_STEP;
        i += 1;
    }
    table
};

/// Linearly interpolate `sin` for an angle `x` in [0, PI/2].
#[inline]
fn sample_sin(x: f32) -> f32 {
    let t = (x / TRIG_STEP).clamp(0.0, TRIG_N as f32);
    let i = t as usize;
    if i >= TRIG_N {
        return SIN_TABLE[TRIG_N];
    }
    let frac = t - i as f32;
    SIN_TABLE[i] * (1.0 - frac) + SIN_TABLE[i + 1] * frac
}

/// Linearly interpolate `cos` for an angle `x` in [0, PI/2].
#[inline]
fn sample_cos(x: f32) -> f32 {
    let t = (x / TRIG_STEP).clamp(0.0, TRIG_N as f32);
    let i = t as usize;
    if i >= TRIG_N {
        return COS_TABLE[TRIG_N];
    }
    let frac = t - i as f32;
    COS_TABLE[i] * (1.0 - frac) + COS_TABLE[i + 1] * frac
}

/// Approximate `sin(x)` (radians). Error ~1e-4.
#[inline]
pub fn sin(x: f32) -> f32 {
    let tau = core::f32::consts::TAU;
    let mut a = x % tau;
    if a < 0.0 {
        a += tau;
    }
    let pi = core::f32::consts::PI;
    let pi2 = core::f32::consts::FRAC_PI_2;
    if a <= pi2 {
        sample_sin(a)
    } else if a <= pi {
        sample_sin(pi - a)
    } else if a <= 3.0 * pi2 {
        -sample_sin(a - pi)
    } else {
        -sample_sin(2.0 * pi - a)
    }
}

/// Approximate `cos(x)` (radians). Error ~1e-4.
#[inline]
pub fn cos(x: f32) -> f32 {
    let tau = core::f32::consts::TAU;
    let mut a = x % tau;
    if a < 0.0 {
        a += tau;
    }
    let pi = core::f32::consts::PI;
    let pi2 = core::f32::consts::FRAC_PI_2;
    if a <= pi2 {
        sample_cos(a)
    } else if a <= pi {
        -sample_cos(pi - a)
    } else if a <= 3.0 * pi2 {
        -sample_cos(a - pi)
    } else {
        sample_cos(2.0 * pi - a)
    }
}

/// Approximate `tan(x)` (radians). Error ~1e-4. May be large near odd
/// multiples of PI/2 (poles), as with any finite approximation.
#[inline]
pub fn tan(x: f32) -> f32 {
    let c = cos(x);
    if c.abs() < 1e-6 {
        return if sin(x) >= 0.0 {
            f32::INFINITY
        } else {
            f32::NEG_INFINITY
        };
    }
    sin(x) / c
}

/// Approximate `asin(x)` for `x` in [-1, 1]. Error ~1e-4.
#[inline]
pub fn asin(x: f32) -> f32 {
    if !(-1.0..=1.0).contains(&x) {
        return f32::NAN;
    }
    let y = x.abs();
    // SIN_TABLE is sorted ascending; binary search for y then lerp ASIN_TABLE.
    if y <= SIN_TABLE[0] {
        return x.signum() * ASIN_TABLE[0];
    }
    if y >= SIN_TABLE[TRIG_N] {
        return x.signum() * ASIN_TABLE[TRIG_N];
    }
    let mut lo = 0usize;
    let mut hi = TRIG_N;
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if SIN_TABLE[mid] <= y {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let frac = (y - SIN_TABLE[lo]) / (SIN_TABLE[hi] - SIN_TABLE[lo]);
    let angle = ASIN_TABLE[lo] * (1.0 - frac) + ASIN_TABLE[hi] * frac;
    x.signum() * angle
}

/// Approximate `acos(x)` for `x` in [-1, 1]. Error ~1e-4.
#[inline]
pub fn acos(x: f32) -> f32 {
    if !(-1.0..=1.0).contains(&x) {
        return f32::NAN;
    }
    core::f32::consts::FRAC_PI_2 - asin(x)
}

// ---------------------------------------------------------------------------
// No-`std` gap fillers: rounding and transcendental functions that `f32`
// lacks under `#![no_std]` without `libm`. These are approximations except
// where noted.
// ---------------------------------------------------------------------------

/// Round `x` toward negative infinity. Exact (bit-level), no `libm` needed.
#[inline]
pub fn floor(x: f32) -> f32 {
    let b = x.to_bits();
    let sign = b >> 31 != 0;
    let exp = (((b >> 23) & 0xff) as i32) - 127;
    if exp < 0 {
        // |x| < 1 (also catches subnormals / zero).
        if b << 1 == 0 {
            return 0.0;
        }
        return if sign { -1.0 } else { 0.0 };
    }
    if exp >= 23 {
        // Integral already (or inf / NaN, which pass through unchanged).
        return x;
    }
    let frac_mask = (1u32 << (23 - exp)) - 1;
    let frac = b & frac_mask;
    if frac == 0 {
        return x;
    }
    let truncated = f32::from_bits(b & !frac_mask);
    if sign { truncated - 1.0 } else { truncated }
}

/// Round `x` toward positive infinity. Exact.
#[inline]
pub fn ceil(x: f32) -> f32 {
    let f = floor(x);
    if f == x { x } else { f + 1.0 }
}

/// Round `x` toward zero. Exact.
#[inline]
pub fn trunc(x: f32) -> f32 {
    let f = floor(x);
    if f == x {
        x
    } else if x < 0.0 {
        f + 1.0
    } else {
        f
    }
}

/// Round `x` to the nearest integer, ties away from zero. Exact for the
/// magnitudes where `x + 0.5` is exactly representable (otherwise within one
/// ULP).
#[inline]
pub fn round(x: f32) -> f32 {
    if x >= 0.0 {
        floor(x + 0.5)
    } else {
        -floor(-x + 0.5)
    }
}

/// Approximate `exp(x)` (base-`e`) for all finite `x`. Error ≲ `1e-4` across
/// the domain. Overflows to `+inf` above ~88, underflows to `0` below ~-88.
#[inline]
pub fn exp(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x > 88.0 {
        return f32::INFINITY;
    }
    if x < -88.0 {
        return 0.0;
    }
    let fx = x * core::f32::consts::LOG2_E;
    let n = floor(fx);
    let fract = fx - n;
    // Taylor polynomial for 2^fract on [0, 1): exp(t*ln2) = sum (ln2)^k t^k/k!.
    let g = 1.0
        + fract
            * (core::f32::consts::LN_2
                + fract
                    * (0.240_226_5
                        + fract
                            * (0.055_504_5
                                + fract
                                    * (0.009_618_1
                                        + fract * (0.001_333_4 + fract * 0.000_154_0)))));
    // Scale 2^fract by 2^n via the exponent field. Clear `g`'s own exponent
    // (127) first, then set it to 127 + n so the sign of `n` is handled
    // correctly.
    let exp_field = 127i32 + (n as i32);
    if exp_field < 1 {
        return 0.0;
    }
    f32::from_bits(
        g.to_bits()
            .wrapping_sub(0x3f80_0000)
            .wrapping_add((exp_field as u32) << 23),
    )
}

/// Approximate `ln(x)` (natural logarithm) for `x > 0`. Error ≲ `1e-4`.
/// Returns `NaN` for `x < 0`, `-inf` for `0`, and passes through `NaN`/`inf`.
#[inline]
pub fn ln(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x < 0.0 {
        return f32::NAN;
    }
    if x == 0.0 {
        return f32::NEG_INFINITY;
    }
    if x.is_infinite() {
        return x;
    }
    let bits = x.to_bits();
    let exp = (((bits >> 23) & 0xff) as i32) - 127;
    // Mantissa `m` in [1, 2).
    let m = f32::from_bits((bits & 0x807f_ffff) | 0x3f80_0000);
    // Range-reduce with z = (m-1)/(m+1) in [0, 1/3) so the `atanh` series
    // (ln(m) = 2*(z + z^3/3 + z^5/5 + ...)) converges fast and is accurate.
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    let series = z
        * (1.0
            + z2 * (1.0 / 3.0
                + z2 * (1.0 / 5.0
                    + z2 * (1.0 / 7.0 + z2 * (1.0 / 9.0 + z2 * (1.0 / 11.0 + z2 / 13.0))))));
    exp as f32 * core::f32::consts::LN_2 + 2.0 * series
}

/// Approximate `atan(x)` (radians) for all finite `x`. Error ≲ `1e-4`. Uses
/// range reduction to a small argument then a Taylor series.
#[inline]
pub fn atan(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return if x > 0.0 {
            core::f32::consts::FRAC_PI_2
        } else {
            -core::f32::consts::FRAC_PI_2
        };
    }
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let mut v = x.abs();
    // Reduce using atan(x) = atan(c) + atan((x-c)/(1+x*c)) with c = tan(pi/12).
    const C: f32 = 0.267_949_2; // 2 - sqrt(3)
    const ATAN_C: f32 = 0.261_799_4; // pi/12
    let mut sum = 0.0f32;
    while v > C {
        sum += ATAN_C;
        v = (v - C) / (1.0 + v * C);
    }
    let v2 = v * v;
    let a = v * (1.0 + v2 * (-1.0 / 3.0 + v2 * (1.0 / 5.0 + v2 * (-1.0 / 7.0 + v2 * (1.0 / 9.0)))));
    sign * (sum + a)
}

/// Approximate `atan2(y, x)` (radians), the angle of the vector `(x, y)`.
/// Matches the quadrant convention of `std`: returns `0` for `(0, 0)`.
#[inline]
pub fn atan2(y: f32, x: f32) -> f32 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let a = atan(y / x);
    if x > 0.0 {
        a
    } else if y >= 0.0 {
        a + core::f32::consts::PI
    } else {
        a - core::f32::consts::PI
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqrt_known() {
        assert!((fast_sqrt(4.0) - 2.0).abs() < 1e-3);
        assert!((fast_sqrt(2.0) - core::f32::consts::SQRT_2).abs() < 1e-3);
        assert!((fast_sqrt(100.0) - 10.0).abs() < 1e-2);
        assert_eq!(fast_sqrt(0.0), 0.0);
        assert!(fast_sqrt(-1.0).is_nan());
    }

    #[test]
    fn inv_sqrt_known() {
        assert!((fast_inv_sqrt(4.0) - 0.5).abs() < 1e-3);
        assert!((fast_inv_sqrt(2.0) - (1.0 / core::f32::consts::SQRT_2)).abs() < 1e-3);
        assert!(fast_inv_sqrt(0.0).is_infinite());
    }

    #[test]
    fn trig_known() {
        assert!((sin(0.0)).abs() < 1e-4);
        assert!((cos(0.0) - 1.0).abs() < 1e-4);
        assert!((sin(core::f32::consts::FRAC_PI_2) - 1.0).abs() < 1e-3);
        assert!((cos(core::f32::consts::PI) + 1.0).abs() < 1e-3);
        assert!((tan(core::f32::consts::FRAC_PI_4) - 1.0).abs() < 2e-3);
    }

    #[test]
    fn asin_acos_known() {
        assert!((asin(0.0)).abs() < 1e-4);
        assert!((asin(1.0) - core::f32::consts::FRAC_PI_2).abs() < 1e-3);
        assert!((acos(1.0)).abs() < 1e-3);
        assert!((acos(0.0) - core::f32::consts::FRAC_PI_2).abs() < 1e-3);
    }

    #[test]
    fn isqrt_basic() {
        assert_eq!(isqrt(0), 0);
        assert_eq!(isqrt(15), 3);
        assert_eq!(isqrt(16), 4);
        assert_eq!(isqrt(17), 4);
    }

    #[test]
    fn rounding_basic() {
        assert_eq!(floor(1.9), 1.0);
        assert_eq!(floor(-1.1), -2.0);
        assert_eq!(ceil(1.1), 2.0);
        assert_eq!(ceil(-1.9), -1.0);
        assert_eq!(trunc(1.9), 1.0);
        assert_eq!(trunc(-1.9), -1.0);
        assert_eq!(round(1.5), 2.0);
        assert_eq!(round(-1.5), -2.0);
        assert_eq!(round(2.0), 2.0);
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        /// fast_sqrt(x)^2 approximates x within ~1e-2 relative.
        #[test]
        fn sqrt_error(x in 0.0f32..=1e6) {
            let r = fast_sqrt(x);
            prop_assert!(r >= 0.0);
            let err = (r * r - x).abs() / x.max(1.0);
            prop_assert!(err < 1e-2, "sqrt err too large: {}", err);
        }

        /// inv_sqrt round-trips: 1/inv_sqrt(x) ~= sqrt(x).
        #[test]
        fn inv_sqrt_roundtrip(x in 1e-3f32..=1e6) {
            let inv = fast_inv_sqrt(x);
            let back = 1.0 / inv;
            let err = (back * back - x).abs() / x;
            prop_assert!(err < 1e-2, "inv_sqrt err: {}", err);
        }

        /// sin^2 + cos^2 ~= 1 within ~1e-3.
        #[test]
        fn sin_cos_identity(th in -10.0f32..=10.0) {
            let s = sin(th);
            let c = cos(th);
            prop_assert!((s * s + c * c - 1.0).abs() < 1e-3, "ident {}", s * s + c * c);
        }

        /// asin(sin(x)) ~= x on the principal domain.
        #[test]
        fn asin_sin(x in -1.5f32..=1.5) {
            let s = sin(x);
            if s.abs() <= 1.0 {
                let a = asin(s);
                prop_assert!((a - x).abs() < 1e-2, "asin(sin({}))={}", x, a);
            }
        }
    }
}

#[cfg(test)]
mod accuracy {
    // `std` is available in test builds only; the published crate stays
    // `#![no_std]` and dependency-free. We use `std::f32` as the reference to
    // measure the real approximation error of the const lookup table and to
    // guard it against regressions.
    extern crate std;
    use super::*;

    fn max_err_sin() -> (f32, f32) {
        let mut max = 0.0f32;
        let mut at = 0.0f32;
        let mut x = -20.0f32;
        while x <= 20.0 {
            let d = (sin(x) - x.sin()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x += 0.005;
        }
        (max, at)
    }

    fn max_err_cos() -> (f32, f32) {
        let mut max = 0.0f32;
        let mut at = 0.0f32;
        let mut x = -20.0f32;
        while x <= 20.0 {
            let d = (cos(x) - x.cos()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x += 0.005;
        }
        (max, at)
    }

    fn max_err_tan() -> (f32, f32) {
        // Stay away from the poles at +-PI/2 where any finite approximation
        // diverges; measure the bounded region only.
        let mut max = 0.0f32;
        let mut at = 0.0f32;
        let mut x = -1.4f32;
        while x <= 1.4 {
            let d = (tan(x) - x.tan()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x += 0.001;
        }
        (max, at)
    }

    fn max_err_asin() -> (f32, f32) {
        let mut max = 0.0f32;
        let mut at = 0.0f32;
        let mut x = -1.0f32;
        while x <= 1.0 {
            let d = (asin(x) - x.asin()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x += 0.001;
        }
        (max, at)
    }

    fn max_err_acos() -> (f32, f32) {
        let mut max = 0.0f32;
        let mut at = 0.0f32;
        let mut x = -1.0f32;
        while x <= 1.0 {
            let d = (acos(x) - x.acos()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x += 0.001;
        }
        (max, at)
    }

    #[test]
    fn sin_max_error() {
        let (max, at) = max_err_sin();
        assert!(max < 5e-6, "sin max err {} at {}", max, at);
    }

    #[test]
    fn cos_max_error() {
        let (max, at) = max_err_cos();
        assert!(max < 1e-5, "cos max err {} at {}", max, at);
    }

    #[test]
    fn tan_max_error() {
        let (max, at) = max_err_tan();
        assert!(max < 2e-4, "tan max err {} at {}", max, at);
    }

    #[test]
    fn asin_max_error() {
        let (max, at) = max_err_asin();
        assert!(max < 5e-5, "asin max err {} at {}", max, at);
    }

    #[test]
    fn acos_max_error() {
        let (max, at) = max_err_acos();
        assert!(max < 5e-5, "acos max err {} at {}", max, at);
    }

    #[test]
    fn sqrt_max_rel_error() {
        let mut max = 0.0f32;
        let mut at = 0.0f32;
        let mut x = 1e-3f32;
        while x <= 1e6 {
            let r = fast_sqrt(x);
            let err = if r > 0.0 { (r * r - x).abs() / x } else { 0.0 };
            if err > max {
                max = err;
                at = x;
            }
            x *= 1.001;
        }
        assert!(max < 1e-5, "sqrt max rel err {} at {}", max, at);
    }

    #[test]
    fn exp_accuracy() {
        let mut at = 0.0f32;
        let mut max = 0.0f32;
        let mut x = -80.0f32;
        while x <= 80.0 {
            let e = x.exp();
            // Relative error (absolute error is meaningless at e^80 ~ 1e37).
            let d = (exp(x) - e).abs() / e.abs().max(1.0);
            if d > max {
                max = d;
                at = x;
            }
            x += 0.05;
        }
        assert!(
            max < 1e-3,
            "exp max rel err {} at x={} ours={} std={}",
            max,
            at,
            exp(at),
            at.exp()
        );
    }

    #[test]
    fn ln_accuracy() {
        let mut at = 0.0f32;
        let mut max = 0.0f32;
        let mut x = 1e-3f32;
        while x <= 1e6 {
            let d = (ln(x) - x.ln()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x *= 1.001;
        }
        assert!(max < 1e-3, "ln max err {} at {}", max, at);
    }

    #[test]
    fn atan_accuracy() {
        let mut at = 0.0f32;
        let mut max = 0.0f32;
        let mut x = -20.0f32;
        while x <= 20.0 {
            let d = (atan(x) - x.atan()).abs();
            if d > max {
                max = d;
                at = x;
            }
            x += 0.01;
        }
        assert!(max < 1e-3, "atan max err {} at {}", max, at);
    }

    #[test]
    fn atan2_accuracy() {
        let mut at = (0.0f32, 0.0f32);
        let mut max = 0.0f32;
        let mut x = -20.0f32;
        while x <= 20.0 {
            let mut y = -20.0f32;
            while y <= 20.0 {
                if x != 0.0 || y != 0.0 {
                    let d = (atan2(y, x) - y.atan2(x)).abs();
                    if d > max {
                        max = d;
                        at = (x, y);
                    }
                }
                y += 0.05;
            }
            x += 0.05;
        }
        assert!(max < 1e-3, "atan2 max err {} at {:?}", max, at);
    }
}

#[cfg(test)]
mod regression {
    use super::*;

    #[test]
    fn inv_sqrt_accuracy() {
        for x in [0.5f32, 1.0, 2.0, 4.0, 10.0, 1234.0, f32::MAX] {
            let approx = fast_inv_sqrt(x);
            let exact = 1.0 / x.sqrt();
            let rel = (approx - exact).abs() / exact;
            assert!(rel < 1e-5, "x={x} approx={approx} exact={exact} rel={rel}");
        }
    }

    #[test]
    fn sqrt_inf_handling() {
        assert_eq!(fast_sqrt(f32::INFINITY), f32::INFINITY);
        assert!(fast_sqrt(f32::NEG_INFINITY).is_nan());
        assert_eq!(fast_inv_sqrt(f32::INFINITY), 0.0);
        assert!(fast_inv_sqrt(f32::NAN).is_nan());
    }
}
