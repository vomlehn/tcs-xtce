//! Calibrators, math operations, array elements and dynamic sizes, on
//! [`tcsxtce::packet`].

use core::ffi::{c_int, c_uint};

use safer_ffi::prelude::*;
use tcsxtce::packet::{self, MathOperator};

use crate::error::{give, status, xtce_pk_error, Name, FIELD};

/// A term of a polynomial calibrator.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_term {
    /// The term's coefficient.
    pub coefficient: f64,
    /// The power of the raw value it multiplies.
    pub exponent: c_int,
}

/// A point of a spline calibrator.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_point {
    /// The raw value.
    pub raw: f64,
    /// The calibrated value.
    pub calibrated: f64,
}

/// Gives a term's coefficient and exponent.
///
/// # Arguments
///
/// * `t` - The term.
///
/// # Returns
///
/// The coefficient and exponent.
fn term(t: &xtce_pk_term) -> (f64, i32) {
    (t.coefficient, t.exponent)
}

/// Gives a point's raw and calibrated values.
///
/// # Arguments
///
/// * `p` - The point.
///
/// # Returns
///
/// The raw and calibrated values.
fn point(p: &xtce_pk_point) -> (f64, f64) {
    (p.raw, p.calibrated)
}

/// Evaluates a polynomial calibrator.
///
/// # Arguments
///
/// * `x`     - The raw value.
/// * `terms` - The terms.
///
/// # Returns
///
/// The calibrated value.
#[ffi_export]
pub fn xtce_pk_polynomial(
    x: f64,
    terms: c_slice::Ref<'_, xtce_pk_term>,
) -> f64 {
    packet::polynomial_of(x, terms.as_slice(), term)
}

/// Evaluates a polynomial calibrator, as [`xtce_pk_polynomial`] does, but
/// with CORE-MATH's powers, correctly rounded: only with the coremath-c
/// feature.
///
/// # Arguments
///
/// * `x`     - The raw value.
/// * `terms` - The terms.
///
/// # Returns
///
/// The calibrated value.
#[cfg(feature = "coremath-c")]
#[ffi_export]
pub fn xtce_pk_correctly_rounded_polynomial(
    x: f64,
    terms: c_slice::Ref<'_, xtce_pk_term>,
) -> f64 {
    packet::correctly_rounded_polynomial_of(x, terms.as_slice(), term)
}

/// Inverts a linear polynomial calibrator.
///
/// # Arguments
///
/// * `y`         - The calibrated value.
/// * `intercept` - The calibrator's constant term.
/// * `slope`     - Its linear term's coefficient.
///
/// # Returns
///
/// The raw value.
#[ffi_export]
pub fn xtce_pk_polynomial_inverse(y: f64, intercept: f64, slope: f64) -> f64 {
    packet::polynomial_inverse(y, intercept, slope)
}

/// Interpolates linearly between two points.
///
/// # Arguments
///
/// * `x`  - Where.
/// * `x0` - The first point's x.
/// * `y0` - The first point's y.
/// * `x1` - The second point's x.
/// * `y1` - The second point's y.
///
/// # Returns
///
/// The y at `x` of the line through the points.
#[ffi_export]
pub fn xtce_pk_lerp(x: f64, x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    packet::lerp(x, (x0, y0), (x1, y1))
}

/// Evaluates a spline calibrator of order 0 or 1.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `p`           - The points, at least two, by increasing raw value.
/// * `order`       - The spline's order, 0 or 1.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `f`           - The field, for the error.
/// * `err`         - The error to fill in, or NULL.
/// * `out`         - Filled in with the calibrated value.
///
/// # Returns
///
/// 0, or `XTCE_PK_CALIBRATION` outside the points unless `extrapolate`.
#[ffi_export]
pub fn xtce_pk_spline(
    x: f64,
    p: c_slice::Ref<'_, xtce_pk_point>,
    order: c_uint,
    extrapolate: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let got =
        packet::spline_of(x, p.as_slice(), point, order, extrapolate, FIELD);
    give(err, got, f, out)
}

/// Evaluates a spline calibrator of order 0 or 1 as `xtce_pk_spline`
/// does, but where points share a raw value, the earliest of them gives
/// the value at that raw value, and the latest applies only above it
/// (`--resolve-open spline-point-order:step-above`).
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `p`           - The points, at least two, sorted stably by raw value.
/// * `order`       - The spline's order, 0 or 1.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `f`           - The field, for the error.
/// * `err`         - The error to fill in, or NULL.
/// * `out`         - Filled in with the calibrated value.
///
/// # Returns
///
/// 0, or `XTCE_PK_CALIBRATION` outside the points unless `extrapolate`.
#[ffi_export]
pub fn xtce_pk_spline_step_above(
    x: f64,
    p: c_slice::Ref<'_, xtce_pk_point>,
    order: c_uint,
    extrapolate: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let got = packet::spline_step_above_of(
        x,
        p.as_slice(),
        point,
        order,
        extrapolate,
        FIELD,
    );
    give(err, got, f, out)
}

/// Evaluates a spline calibrator whose segments have their own orders.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `p`           - The points, by increasing raw value.
/// * `orders`      - The order of the segment from each point.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `f`           - The field, for the error.
/// * `err`         - The error to fill in, or NULL.
/// * `out`         - Filled in with the calibrated value.
///
/// # Returns
///
/// 0, or `XTCE_PK_CALIBRATION` outside the points unless `extrapolate`.
#[ffi_export]
pub fn xtce_pk_spline_orders(
    x: f64,
    p: c_slice::Ref<'_, xtce_pk_point>,
    orders: c_slice::Ref<'_, c_uint>,
    extrapolate: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let got = packet::spline_orders_of(
        x,
        p.as_slice(),
        point,
        orders.as_slice(),
        extrapolate,
        FIELD,
    );
    give(err, got, f, out)
}

/// Gives a math operator: any other number is the exclusive or, as C's
/// `xtce_pk_math` takes it.
///
/// # Arguments
///
/// * `op` - An `XTCE_PK_OP_*` operator.
///
/// # Returns
///
/// The operator.
fn operator(op: c_int) -> MathOperator {
    use MathOperator::*;
    const OPS: [MathOperator; 47] = [
        Div, Mod, Pow, RevPow, Ln, Log10, Exp, Inv, Factorial, Tan, Cos, Sin,
        Atan, Atan2, Acos, Asin, Tanh, Cosh, Sinh, Atanh, Acosh, Asinh, Shl,
        Shr, BitAnd, BitOr, BitXor, BitNot, And, Or, Not, Abs, EuclidDiv,
        Trunc, Gt, Ge, Lt, Le, Eq, Ne, Min, Max, Rem, Add, Sub, Mul, EuclidMod,
    ];
    usize::try_from(op)
        .ok()
        .and_then(|i| OPS.get(i).copied())
        .unwrap_or(BitXor)
}

/// Truncates a double to a 64-bit integer.
///
/// # Arguments
///
/// * `x`   - The double.
/// * `out` - Filled in with `x` truncated.
///
/// # Returns
///
/// False, leaving `out` alone, if `x` is not finite or out of range.
#[ffi_export]
pub fn xtce_pk_to_i64(x: f64, out: &mut i64) -> bool {
    match packet::to_i64(x) {
        Some(i) => {
            *out = i;
            true
        }
        None => false,
    }
}

/// Applies a MathOperationCalibrator operator.
///
/// # Arguments
///
/// * `op` - An `XTCE_PK_OP_*` operator.
/// * `a`  - Its first operand, the top of the stack.
/// * `b`  - Its second operand, if it takes two.
///
/// # Returns
///
/// The result; NaN where the operator has none.
#[ffi_export]
pub fn xtce_pk_math(op: c_int, a: f64, b: f64) -> f64 {
    packet::math(operator(op), a, b)
}

/// Applies a MathOperationCalibrator operator, as [`xtce_pk_math`] does,
/// but fails where XTCE leaves the operation undefined, as
/// `--resolve-open undefined-arithmetic:runtime-error` asks.
///
/// # Arguments
///
/// * `op`  - An `XTCE_PK_OP_*` operator.
/// * `a`   - Its first operand, the top of the stack.
/// * `b`   - Its second operand, if it takes two.
/// * `f`   - The field or algorithm, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `out` - Filled in with the result.
///
/// # Returns
///
/// 0, or `XTCE_PK_UNDEFINED`.
#[ffi_export]
pub fn xtce_pk_math_defined(
    op: c_int,
    a: f64,
    b: f64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    give(err, packet::math_defined(operator(op), a, b, FIELD), f, out)
}

/// Applies a MathOperationCalibrator operator, as [`xtce_pk_math`] does,
/// but computing an elementary function with CORE-MATH, correctly rounded:
/// only with the coremath-c feature.
///
/// # Arguments
///
/// * `op` - An `XTCE_PK_OP_*` operator.
/// * `a`  - Its first operand, the top of the stack.
/// * `b`  - Its second operand, if it takes two.
///
/// # Returns
///
/// The result; NaN where the operator has none.
#[cfg(feature = "coremath-c")]
#[ffi_export]
pub fn xtce_pk_correctly_rounded(op: c_int, a: f64, b: f64) -> f64 {
    packet::correctly_rounded(operator(op), a, b)
}

/// Applies a MathOperationCalibrator operator, as
/// [`xtce_pk_correctly_rounded`] does, but fails where the operation is
/// undefined, as [`xtce_pk_math_defined`] does: only with the coremath-c
/// feature.
///
/// # Arguments
///
/// * `op`  - An `XTCE_PK_OP_*` operator.
/// * `a`   - Its first operand, the top of the stack.
/// * `b`   - Its second operand, if it takes two.
/// * `f`   - The field or algorithm, for the error.
/// * `err` - The error to fill in, or NULL.
/// * `out` - Filled in with the result.
///
/// # Returns
///
/// 0, or `XTCE_PK_UNDEFINED`.
#[cfg(feature = "coremath-c")]
#[ffi_export]
pub fn xtce_pk_correctly_rounded_defined(
    op: c_int,
    a: f64,
    b: f64,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let got = packet::correctly_rounded_defined(operator(op), a, b, FIELD);
    give(err, got, f, out)
}

/// Inverts a linear spline calibrator.
///
/// # Arguments
///
/// * `y`           - The calibrated value.
/// * `p`           - The points.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `f`           - The field, for the error.
/// * `err`         - The error to fill in, or NULL.
/// * `out`         - Filled in with the raw value.
///
/// # Returns
///
/// 0, or `XTCE_PK_CALIBRATION` outside the points unless `extrapolate`.
#[ffi_export]
pub fn xtce_pk_spline_inverse(
    y: f64,
    p: c_slice::Ref<'_, xtce_pk_point>,
    extrapolate: bool,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut f64,
) -> c_int {
    let got =
        packet::spline_inverse_of(y, p.as_slice(), point, extrapolate, FIELD);
    give(err, got, f, out)
}

/// Checks that an array whose count another field gives, and that has
/// `len` elements, has element `i`.
///
/// # Arguments
///
/// * `len` - The array's length.
/// * `i`   - The element's index.
/// * `f`   - The array, for the error.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE`.
#[ffi_export]
pub fn xtce_pk_element(
    len: usize,
    i: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    status(err, packet::element_index(len, i, FIELD), f)
}

/// Checks, when a command is encoded, that an array argument of `len`
/// elements, whose size is known only when the command is sent, holds the
/// element at place `i` that an ArgumentAssignment gives a value
/// (`--resolve-open assignment-variable-element:refuse-if-short`,
/// undefined 175).
///
/// # Arguments
///
/// * `len` - The array's length.
/// * `i`   - The element's place, counted from 0.
/// * `f`   - The array, for the error.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_SHORT_ARRAY`.
#[ffi_export]
pub fn xtce_pk_assigned_element(
    len: usize,
    i: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    status(err, packet::assigned_element(len, i, FIELD), f)
}

/// Checks that a multi-dimensional array of `len` elements has at least
/// `need` in a dimension of `len / per`.
///
/// # Arguments
///
/// * `len`  - The array's length.
/// * `per`  - What the dimension's size divides it by.
/// * `need` - The elements the dimension needs.
/// * `f`    - The array, for the error.
/// * `err`  - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE`.
#[ffi_export]
pub fn xtce_pk_element_at(
    len: usize,
    per: usize,
    need: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    status(err, packet::element_count(len, per, need, FIELD), f)
}

/// Measures an entry of `count` pieces, for a location from an end.
///
/// # Arguments
///
/// * `count` - How many pieces it has.
/// * `each`  - The bits of each piece.
/// * `gap`   - The bits between each two pieces.
///
/// # Returns
///
/// Its bits: none for no pieces.
#[ffi_export]
pub fn xtce_pk_span_bits(count: usize, each: usize, gap: usize) -> usize {
    packet::span_bits(count, each, gap)
}

/// Finds a size that a field's value gives through a linear adjustment.
///
/// # Arguments
///
/// * `x`         - The field's value.
/// * `slope`     - The adjustment's slope.
/// * `intercept` - Its intercept.
/// * `unit`      - The bits of each unit of the size.
/// * `max`       - The largest size allowed.
/// * `f`         - The sized entry, for the error.
/// * `err`       - The error to fill in, or NULL.
/// * `out`       - Filled in with the size, in units.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE` unless the size is a whole number of units
/// from 0 to `max`.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_dynamic_size(
    x: f64,
    slope: f64,
    intercept: f64,
    unit: c_uint,
    max: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut usize,
) -> c_int {
    let got = packet::dynamic_size(x, slope, intercept, unit, max, FIELD);
    give(err, got, f, out)
}

/// Checks that a count is not zero.
///
/// # Arguments
///
/// * `n`   - The count.
/// * `f`   - The counted entry, for the error.
/// * `err` - The error to fill in, or NULL.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE`.
#[ffi_export]
pub fn xtce_pk_positive(
    n: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    status(err, packet::positive(n, FIELD).map(|_| ()), f)
}

/// Finds the value of the field that gives an entry's size, from the
/// size, as decoding would read it back.
///
/// # Arguments
///
/// * `n`         - The entry's size, in its own units.
/// * `slope`     - The size's linear adjustment's slope.
/// * `intercept` - Its intercept.
/// * `unit`      - The bits of each unit of the size.
/// * `factor`    - What the field's units are multiples of.
/// * `f`         - The sizing field, for the error.
/// * `err`       - The error to fill in, or NULL.
/// * `out`       - Filled in with the field's value.
///
/// # Returns
///
/// 0, or `XTCE_PK_BAD_SIZE` if no field value gives the size exactly.
#[allow(clippy::too_many_arguments)] // a C function's arguments, flat
#[ffi_export]
pub fn xtce_pk_size_source(
    n: usize,
    slope: f64,
    intercept: f64,
    unit: c_uint,
    factor: usize,
    f: Name,
    err: Option<&mut xtce_pk_error>,
    out: &mut i64,
) -> c_int {
    let got = packet::size_source(n, slope, intercept, unit, factor, FIELD);
    give(err, got, f, out)
}
