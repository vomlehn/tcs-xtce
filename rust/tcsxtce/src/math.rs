//! The floating-point functions the runtime calls. Core has none of them
//! without the standard library, so they come from crates, and are the
//! same with the standard library and without it, on every target, and in
//! every language, since C, C++ and Python call this runtime too.
//!
//! The elementary functions -- powers, logarithms, the trigonometric and
//! hyperbolic functions -- come from one of two libraries, which the code
//! generated from a document chooses by `--resolve-open
//! calibration-precision`: libm's, a port of musl's to Rust, by default;
//! or, with `calibration-precision:correctly-rounded`, CORE-MATH's, which
//! are correctly rounded and are compiled from C, and so are there only
//! with the coremath-c feature. libm's rounding, which is exact, is used
//! either way.

pub use libm::{floor, round, roundeven, trunc};

/// The elementary functions of one library, which a calibrator computes
/// with.
pub struct Library {
    /// x raised to the power y.
    pub pow: fn(f64, f64) -> f64,
    /// The natural logarithm.
    pub log: fn(f64) -> f64,
    /// The base-10 logarithm.
    pub log10: fn(f64) -> f64,
    /// e raised to the power x.
    pub exp: fn(f64) -> f64,
    /// The tangent.
    pub tan: fn(f64) -> f64,
    /// The cosine.
    pub cos: fn(f64) -> f64,
    /// The sine.
    pub sin: fn(f64) -> f64,
    /// The arctangent.
    pub atan: fn(f64) -> f64,
    /// The arctangent of y/x, in the quadrant of (x, y).
    pub atan2: fn(f64, f64) -> f64,
    /// The arccosine.
    pub acos: fn(f64) -> f64,
    /// The arcsine.
    pub asin: fn(f64) -> f64,
    /// The hyperbolic tangent.
    pub tanh: fn(f64) -> f64,
    /// The hyperbolic cosine.
    pub cosh: fn(f64) -> f64,
    /// The hyperbolic sine.
    pub sinh: fn(f64) -> f64,
    /// The inverse hyperbolic tangent.
    pub atanh: fn(f64) -> f64,
    /// The inverse hyperbolic cosine.
    pub acosh: fn(f64) -> f64,
    /// The inverse hyperbolic sine.
    pub asinh: fn(f64) -> f64,
}

/// libm's elementary functions, the default.
pub const LIBM: Library = Library {
    pow: libm::pow,
    log: libm::log,
    log10: libm::log10,
    exp: libm::exp,
    tan: libm::tan,
    cos: libm::cos,
    sin: libm::sin,
    atan: libm::atan,
    atan2: libm::atan2,
    acos: libm::acos,
    asin: libm::asin,
    tanh: libm::tanh,
    cosh: libm::cosh,
    sinh: libm::sinh,
    atanh: libm::atanh,
    acosh: libm::acosh,
    asinh: libm::asinh,
};

/// CORE-MATH's elementary functions, correctly rounded.
#[cfg(feature = "coremath-c")]
pub const CORE_MATH: Library = Library {
    pow: core_math::pow,
    log: core_math::log,
    log10: core_math::log10,
    exp: core_math::exp,
    tan: core_math::tan,
    cos: core_math::cos,
    sin: core_math::sin,
    atan: core_math::atan,
    atan2: core_math::atan2,
    acos: core_math::acos,
    asin: core_math::asin,
    tanh: core_math::tanh,
    cosh: core_math::cosh,
    sinh: core_math::sinh,
    atanh: core_math::atanh,
    acosh: core_math::acosh,
    asinh: core_math::asinh,
};

/// The fractional part of a number, with its sign.
///
/// # Arguments
///
/// * `x` - The number.
///
/// # Returns
///
/// `x` less its integer part, which `trunc` gives.
pub fn fract(x: f64) -> f64 {
    x - trunc(x)
}
