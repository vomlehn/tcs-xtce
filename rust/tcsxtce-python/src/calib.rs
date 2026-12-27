//! Calibrators, MathOperation operators, and sizes and counts that other
//! fields give.

use pyo3::exceptions::{PyValueError, PyZeroDivisionError};
use pyo3::prelude::*;
use pyo3::types::PyString;

use tcsxtce::packet as pk;

use crate::numbers::number;
use crate::{packet_error, raise, OrRaise, F};

/// Reads a calibrator's points, checking it has some.
///
/// # Arguments
///
/// * `points` - The (raw, calibrated) points, in order of raw value.
///
/// # Returns
///
/// The points.
///
/// # Errors
///
/// `ValueError` if there are none, `TypeError` if they aren't pairs of
/// numbers.
fn points_of(points: &Bound<'_, PyAny>) -> PyResult<Vec<(f64, f64)>> {
    let p = points.extract::<Vec<(f64, f64)>>()?;
    if p.is_empty() {
        return Err(PyValueError::new_err("a spline with no points"));
    }
    Ok(p)
}

/// Evaluates a PolynomialCalibrator.
///
/// # Arguments
///
/// * `x`     - The raw value.
/// * `terms` - The terms' (coefficient, exponent) pairs.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `TypeError` if the terms aren't pairs of numbers.
#[pyfunction]
fn polynomial(x: &Bound<'_, PyAny>, terms: Vec<(f64, i32)>) -> PyResult<f64> {
    Ok(pk::polynomial(number(x)?, &terms))
}

/// Evaluates a PolynomialCalibrator, as `polynomial` does, but with
/// CORE-MATH's powers, correctly rounded: only with the coremath-c feature.
///
/// # Arguments
///
/// * `x`     - The raw value, a number.
/// * `terms` - The (coefficient, exponent) terms.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `TypeError` if the terms aren't pairs of numbers.
#[cfg(feature = "coremath-c")]
#[pyfunction]
fn correctly_rounded_polynomial(
    x: &Bound<'_, PyAny>,
    terms: Vec<(f64, i32)>,
) -> PyResult<f64> {
    Ok(pk::correctly_rounded_polynomial(number(x)?, &terms))
}

/// Inverts a linear PolynomialCalibrator, for encoding.
///
/// # Arguments
///
/// * `y`         - The calibrated value.
/// * `intercept` - The constant term.
/// * `slope`     - The linear term.
///
/// # Returns
///
/// The raw value.
#[pyfunction]
fn polynomial_inverse(y: f64, intercept: f64, slope: f64) -> f64 {
    pk::polynomial_inverse(y, intercept, slope)
}

/// Evaluates a SplineCalibrator of order 0 or 1.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, in order of raw value.
/// * `order`       - 0 for steps, 1 for straight lines between the points.
/// * `extrapolate` - Whether to extend the first and last segments past
///                   the points.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `PacketError` `Calibration` if `x` is outside the points and
/// `extrapolate` is False.
#[pyfunction]
fn spline(
    x: &Bound<'_, PyAny>,
    points: &Bound<'_, PyAny>,
    order: u32,
    extrapolate: bool,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let p = points_of(points)?;
    if order != 0 && extrapolate && p.len() < 2 {
        return Err(PyValueError::new_err("a line through one point"));
    }
    pk::spline(number(x)?, &p, order, extrapolate, F).or_raise(field)
}

/// Evaluates a SplineCalibrator of order 0 or 1 as `spline` does, but
/// where points share a raw value, the earliest of them gives the value at
/// that raw value, and the latest applies only above it (`--resolve-open
/// spline-point-order:step-above`).
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, sorted stably by raw
///                   value.
/// * `order`       - 0 for steps, 1 for straight lines between the points.
/// * `extrapolate` - Whether to extend the first and last segments past
///                   the points.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `PacketError` `Calibration` if `x` is outside the points and
/// `extrapolate` is False.
#[pyfunction]
fn spline_step_above(
    x: &Bound<'_, PyAny>,
    points: &Bound<'_, PyAny>,
    order: u32,
    extrapolate: bool,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let p = points_of(points)?;
    if order != 0 && extrapolate && p.len() < 2 {
        return Err(PyValueError::new_err("a line through one point"));
    }
    pk::spline_step_above(number(x)?, &p, order, extrapolate, F).or_raise(field)
}

/// Evaluates a spline whose segments have their own orders.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, in order of raw value.
/// * `orders`      - Each segment's order.
/// * `extrapolate` - Whether values outside the points are allowed.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `PacketError` `Calibration` if `x` is outside the points and
/// `extrapolate` is False.
#[pyfunction]
fn spline_orders(
    x: &Bound<'_, PyAny>,
    points: &Bound<'_, PyAny>,
    orders: Vec<u32>,
    extrapolate: bool,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let p = points_of(points)?;
    if orders.len() + 1 < p.len() || orders.is_empty() {
        return Err(PyValueError::new_err("a spline segment with no order"));
    }
    pk::spline_orders(number(x)?, &p, &orders, extrapolate, F).or_raise(field)
}

/// Inverts a linear SplineCalibrator, for encoding.
///
/// # Arguments
///
/// * `y`           - The calibrated value.
/// * `points`      - The (raw, calibrated) points, in order of raw value.
/// * `extrapolate` - Whether to extend the first and last segments past
///                   the points.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// `PacketError` `Calibration` if no segment spans `y` and
/// `extrapolate` is False.
#[pyfunction]
fn spline_inverse(
    y: f64,
    points: &Bound<'_, PyAny>,
    extrapolate: bool,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let p = points_of(points)?;
    if p.len() < 2 {
        return Err(PyValueError::new_err("a line through one point"));
    }
    pk::spline_inverse(y, &p, extrapolate, F).or_raise(field)
}

/// Applies a MathOperationCalibrator operator, as every runtime does.
///
/// # Arguments
///
/// * `op` - The operator, as the XTCE schema names it.
/// * `a`  - The first operand.
/// * `b`  - The second operand, ignored by unary operators.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `ValueError` for an operator there is none of.
#[pyfunction]
#[pyo3(signature = (op, a, b = 0.0))]
fn math_op(op: &str, a: f64, b: f64) -> PyResult<f64> {
    let op = pk::MathOperator::from_name(op).ok_or_else(|| {
        PyValueError::new_err(format!("{op:?} is not an operator"))
    })?;
    Ok(pk::math(op, a, b))
}

/// Gives the result of an operation, or raises `PacketError` `Undefined`
/// naming the field and the operation where it is undefined.
///
/// # Arguments
///
/// * `got`   - What the runtime gave.
/// * `field` - The field's or algorithm's name, a Python string.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `PacketError` `Undefined`, where the operation is undefined.
fn defined_or_raise(
    got: pk::Result<f64>,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    match got {
        Ok(r) => Ok(r),
        Err(pk::PacketError::Undefined { operation, .. }) => {
            let py = field.py();
            let what = [field.clone(), PyString::new(py, operation).into_any()];
            Err(packet_error(py, "Undefined", &what))
        }
        Err(e) => Err(raise(e.kind(), field)),
    }
}

/// Looks up an operator by its XTCE symbol.
///
/// # Arguments
///
/// * `op` - The symbol.
///
/// # Returns
///
/// The operator.
///
/// # Errors
///
/// `ValueError` for a symbol that is no operator.
fn operator(op: &str) -> PyResult<pk::MathOperator> {
    pk::MathOperator::from_name(op).ok_or_else(|| {
        PyValueError::new_err(format!("{op:?} is not an operator"))
    })
}

/// Applies a MathOperationCalibrator operator, as `math_op` does, but
/// raises where XTCE leaves the operation undefined, such as `/` by 0, as
/// `--resolve-open undefined-arithmetic:runtime-error` asks.
///
/// # Arguments
///
/// * `op`    - The operator, as the XTCE schema names it.
/// * `a`     - The first operand.
/// * `b`     - The second operand, 0.0 for one that takes one.
/// * `field` - The field's or algorithm's name, for the error.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `ValueError` for an operator there is none of; `PacketError`
/// `Undefined` where the operation is undefined.
#[pyfunction]
fn math_defined_op(
    op: &str,
    a: f64,
    b: f64,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    defined_or_raise(pk::math_defined(operator(op)?, a, b, F), field)
}

/// Applies a MathOperationCalibrator operator, as `math_defined_op` does,
/// but computing an elementary function with CORE-MATH, correctly rounded:
/// only with the coremath-c feature.
///
/// # Arguments
///
/// * `op`    - The operator's XTCE symbol.
/// * `a`     - The first operand.
/// * `b`     - The second operand, 0.0 for one that takes one.
/// * `field` - The field's or algorithm's name, for the error.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `ValueError` if `op` is not an operator; `PacketError` `Undefined`
/// where the operation is undefined.
#[cfg(feature = "coremath-c")]
#[pyfunction]
fn correctly_rounded_defined_op(
    op: &str,
    a: f64,
    b: f64,
    field: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let got = pk::correctly_rounded_defined(operator(op)?, a, b, F);
    defined_or_raise(got, field)
}

/// Applies a MathOperationCalibrator operator, as `math_op` does, but
/// computing an elementary function with CORE-MATH, correctly rounded:
/// only with the coremath-c feature.
///
/// # Arguments
///
/// * `op` - The operator's XTCE symbol.
/// * `a`  - The first operand.
/// * `b`  - The second operand, ignored by unary operators.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `ValueError` if `op` is not an operator.
#[cfg(feature = "coremath-c")]
#[pyfunction]
#[pyo3(signature = (op, a, b = 0.0))]
fn correctly_rounded_op(op: &str, a: f64, b: f64) -> PyResult<f64> {
    let op = pk::MathOperator::from_name(op).ok_or_else(|| {
        PyValueError::new_err(format!("{op:?} is not an operator"))
    })?;
    Ok(pk::correctly_rounded(op, a, b))
}

/// Measures an entry of a number of pieces, for a location from an end.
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
#[pyfunction]
fn span_bits(count: usize, each: usize, gap: usize) -> usize {
    pk::span_bits(count, each, gap)
}

/// Computes a size or count that another field gives (an XTCE
/// DynamicValue): `(slope * x + intercept) / unit`.
///
/// # Arguments
///
/// * `x`         - The value of the field that gives it.
/// * `slope`     - The linear adjustment's slope.
/// * `intercept` - Its intercept.
/// * `unit`      - 8 for a size in bits used in whole bytes, else 1.
/// * `max_`      - The largest size or count allowed.
/// * `field`     - The sized field's name, for errors.
///
/// # Returns
///
/// The size or count.
///
/// # Errors
///
/// `PacketError` `BadSize` unless the result is a whole number from 0
/// to `max_`.
#[pyfunction]
fn dynamic_size(
    x: &Bound<'_, PyAny>,
    slope: f64,
    intercept: f64,
    unit: u32,
    max_: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    pk::dynamic_size(number(x)?, slope, intercept, unit, max_, F)
        .or_raise(field)
}

/// Computes the value of the field that gives a size or count.
///
/// # Arguments
///
/// * `n`         - The size or count.
/// * `slope`     - The linear adjustment's slope.
/// * `intercept` - Its intercept.
/// * `unit`      - 8 for a size in bits used in whole bytes, else 1.
/// * `factor`    - What the size or count is multiplied by.
/// * `field`     - The sized value's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `PacketError` `BadSize` when no whole number gives exactly `n`, and
/// `ZeroDivisionError` for a factor of 0.
#[pyfunction]
fn size_source(
    n: usize,
    slope: f64,
    intercept: f64,
    unit: u32,
    factor: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<i64> {
    if factor == 0 {
        return Err(PyZeroDivisionError::new_err("a factor of 0"));
    }
    pk::size_source(n, slope, intercept, unit, factor, F).or_raise(field)
}

/// Gives an element of an array whose count another field gives.
///
/// # Arguments
///
/// * `v`     - The array.
/// * `i`     - The element's index.
/// * `field` - The field the count is for, for errors.
///
/// # Returns
///
/// The element.
///
/// # Errors
///
/// `PacketError` `BadSize` if `v` has no element `i`.
#[pyfunction]
fn element<'py>(
    v: &Bound<'py, PyAny>,
    i: usize,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    if i >= v.len()? {
        return Err(raise("BadSize", field));
    }
    v.get_item(i)
}

/// Checks, when a command is encoded, that an array argument whose size
/// is known only when the command is sent holds the element at place `i`
/// that an ArgumentAssignment gives a value (`--resolve-open
/// assignment-variable-element:refuse-if-short`, undefined 175).
///
/// # Arguments
///
/// * `v`     - The array.
/// * `i`     - The element's place, counted from 0.
/// * `field` - The array's name, for errors.
///
/// # Errors
///
/// `PacketError` `ShortArray`, naming the array, the place and its
/// length, if `v` has no element `i`.
#[pyfunction]
fn assigned_element(
    v: &Bound<'_, PyAny>,
    i: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<()> {
    pk::assigned_element(v.len()?, i, F).or_raise(field)
}

/// Gets an element of a multi-dimensional array whose count varies in a
/// dimension after the first, which has `len(v) / per` elements, `d`.
///
/// # Arguments
///
/// * `v`      - The array's elements, flattened.
/// * `i`      - The part of the element's index that doesn't depend on
///              `d`.
/// * `stride` - What `d` is multiplied by in the index.
/// * `per`    - The number of elements per element of that dimension.
/// * `need`   - The least `d` that has the element.
/// * `field`  - The array's name, for errors.
///
/// # Returns
///
/// Element `i + stride * d` of `v`.
///
/// # Errors
///
/// `PacketError` `BadSize` unless `v` has it and `d` is at least
/// `need`.
#[pyfunction]
fn element_at<'py>(
    v: &Bound<'py, PyAny>,
    i: usize,
    stride: usize,
    per: usize,
    need: usize,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let d = v.len()?.checked_div(per).unwrap_or(0);
    let at = i + stride * d;
    if d < need || at >= v.len()? {
        return Err(raise("BadSize", field));
    }
    v.get_item(at)
}

/// Checks a RepeatEntry count, which XTCE says "must be positive".
///
/// # Arguments
///
/// * `n`     - The count.
/// * `field` - The repeated field's name, for errors.
///
/// # Returns
///
/// `n`.
///
/// # Errors
///
/// `PacketError` `BadSize` if `n` is 0.
#[pyfunction]
fn positive(n: usize, field: &Bound<'_, PyAny>) -> PyResult<usize> {
    pk::positive(n, F).or_raise(field)
}

/// Checks that a value has a number of elements or bytes.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `n`     - How many it must have.
/// * `field` - Its name, for errors.
///
/// # Errors
///
/// `PacketError` `BadSize` unless it has `n`.
#[pyfunction]
fn check_size(
    v: &Bound<'_, PyAny>,
    n: usize,
    field: &Bound<'_, PyAny>,
) -> PyResult<()> {
    if v.len()? != n {
        return Err(raise("BadSize", field));
    }
    Ok(())
}

/// Gives a value just decoded, or refuses it, so that a generated
/// decoder can check a value within the expression that reads it.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `ok`    - Whether its type allows it.
/// * `kind`  - The kind of `PacketError` that refuses it.
/// * `field` - Its name, for errors.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `PacketError` of `kind` unless `ok`.
#[pyfunction]
fn allowed<'py>(
    v: Bound<'py, PyAny>,
    ok: bool,
    kind: &str,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    if !ok {
        return Err(raise(kind, field));
    }
    Ok(v)
}

/// Adds the functions to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(allowed, m)?)?;
    m.add_function(wrap_pyfunction!(polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(polynomial_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(spline, m)?)?;
    m.add_function(wrap_pyfunction!(spline_orders, m)?)?;
    m.add_function(wrap_pyfunction!(spline_step_above, m)?)?;
    m.add_function(wrap_pyfunction!(spline_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(math_op, m)?)?;
    m.add_function(wrap_pyfunction!(math_defined_op, m)?)?;
    #[cfg(feature = "coremath-c")]
    {
        m.add_function(wrap_pyfunction!(correctly_rounded_op, m)?)?;
        m.add_function(wrap_pyfunction!(correctly_rounded_defined_op, m)?)?;
        m.add_function(wrap_pyfunction!(correctly_rounded_polynomial, m)?)?;
    }
    m.add_function(wrap_pyfunction!(span_bits, m)?)?;
    m.add_function(wrap_pyfunction!(dynamic_size, m)?)?;
    m.add_function(wrap_pyfunction!(size_source, m)?)?;
    m.add_function(wrap_pyfunction!(element, m)?)?;
    m.add_function(wrap_pyfunction!(assigned_element, m)?)?;
    m.add_function(wrap_pyfunction!(element_at, m)?)?;
    m.add_function(wrap_pyfunction!(positive, m)?)?;
    m.add_function(wrap_pyfunction!(check_size, m)?)?;
    Ok(())
}
