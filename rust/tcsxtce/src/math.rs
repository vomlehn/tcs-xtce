//! The floating-point functions the runtime calls. Core has none of them
//! without the standard library, so they come from crates, and are the
//! same with the standard library and without it: CORE-MATH's, which are
//! correctly rounded, and libm's rounding, which is exact. A value is so
//! calibrated alike on every target, and in every language, since C, C++
//! and Python call this runtime too.

pub use core_math::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cos, cosh, exp, log, log10,
    pow, sin, sinh, tan, tanh,
};
pub use libm::{floor, round, trunc};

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
