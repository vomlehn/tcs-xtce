//! A meta-command's verifiers, significances, transmission constraints,
//! Interlock, parameters to set and alarm suspensions, as Python data:
//! each a
//! `dict` whose keys are the Rust codec's field names, and each of the
//! Rust codec's enums a `dict` whose `"kind"` names the variant, as
//! `tcsxtce_parse.dynxtce` describes.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use tcsxtce_parse::dynxtce::{
    AlarmSuspension, AlgorithmInput, Condition, Constraint, Duration,
    Interlock, Operand, ParamRef, ParameterToSet, Percent, Postfix, SetValue,
    Significance, Verifier, Window,
};

/// Gives a duration, read from its `xs:duration`, as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `d`  - The duration.
///
/// # Returns
///
/// Its `negative`, `years`, `months`, `days`, `hours`, `minutes`,
/// `seconds` and `nanoseconds`, and `fixed_nanoseconds`, its length, or
/// `None` where it has years, months or days, whose length XTCE leaves
/// open.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
fn duration<'py>(
    py: Python<'py>,
    d: &Duration,
) -> PyResult<Bound<'py, PyDict>> {
    let o = PyDict::new(py);
    o.set_item("negative", d.negative)?;
    o.set_item("years", d.years)?;
    o.set_item("months", d.months)?;
    o.set_item("days", d.days)?;
    o.set_item("hours", d.hours)?;
    o.set_item("minutes", d.minutes)?;
    o.set_item("seconds", d.seconds)?;
    o.set_item("nanoseconds", d.nanoseconds)?;
    o.set_item("fixed_nanoseconds", d.fixed_nanoseconds())?;
    Ok(o)
}

/// Gives a duration that may not be given, as a `dict` or `None`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `d`  - The duration, if given.
///
/// # Returns
///
/// Its `dict`, as [`duration`] gives it, or `None`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
fn maybe_duration<'py>(
    py: Python<'py>,
    d: Option<&Duration>,
) -> PyResult<Option<Bound<'py, PyDict>>> {
    d.map(|d| duration(py, d)).transpose()
}

/// Gives a reference to a parameter as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `p`  - The reference.
///
/// # Returns
///
/// Its `parameter`, `path`, `instance` and `calibrated`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
fn param<'py>(py: Python<'py>, p: &ParamRef) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("parameter", &p.parameter)?;
    d.set_item("path", &p.path)?;
    d.set_item("instance", p.instance)?;
    d.set_item("calibrated", p.calibrated)?;
    Ok(d)
}

/// Gives a reference to a parameter that may be absent.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `p`  - The reference, if there is one.
///
/// # Returns
///
/// It as `param` gives it, or `None`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
fn maybe_param<'py>(
    py: Python<'py>,
    p: Option<&ParamRef>,
) -> PyResult<Option<Bound<'py, PyDict>>> {
    p.map(|p| param(py, p)).transpose()
}

/// Gives the inputs of a custom algorithm as a `list` of `dict`s.
///
/// # Arguments
///
/// * `py`     - The Python interpreter.
/// * `inputs` - The inputs, as its InputSet gives them.
///
/// # Returns
///
/// One `dict` per input, in order, with its `kind` and `name`:
/// `parameter`, with `parameter` as `param` gives it; or `constant`, with
/// `value`, as written.
///
/// # Errors
///
/// Fails if Python can't make a `dict` or the `list`.
fn algorithm_inputs<'py>(
    py: Python<'py>,
    inputs: &[AlgorithmInput],
) -> PyResult<Bound<'py, PyList>> {
    let list = PyList::empty(py);
    for i in inputs {
        let d = PyDict::new(py);
        match i {
            AlgorithmInput::Parameter { name, parameter } => {
                d.set_item("kind", "parameter")?;
                d.set_item("name", name)?;
                d.set_item("parameter", param(py, parameter)?)?;
            }
            AlgorithmInput::Constant { name, value } => {
                d.set_item("kind", "constant")?;
                d.set_item("name", name)?;
                d.set_item("value", value)?;
            }
        }
        list.append(d)?;
    }
    Ok(list)
}

/// Gives a condition as a `dict`, with its children.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `c`  - The condition.
///
/// # Returns
///
/// Its `kind`: `compare`, with `left`, `op` and `right`, which is
/// `{"kind": "value", "value": ...}` or `{"kind": "parameter",
/// "parameter": ...}`; `all` or `any`, with `conditions`; `container`,
/// with `name`; `algorithm`, with `name` and `inputs`, as
/// `algorithm_inputs` gives them; or `change`, with `parameter` and
/// `delta`.
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
fn condition<'py>(
    py: Python<'py>,
    c: &Condition,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    match c {
        Condition::Compare { left, op, right } => {
            d.set_item("kind", "compare")?;
            d.set_item("left", param(py, left)?)?;
            d.set_item("op", op)?;
            let r = PyDict::new(py);
            match right {
                Operand::Value(v) => {
                    r.set_item("kind", "value")?;
                    r.set_item("value", v)?;
                }
                Operand::Parameter(p) => {
                    r.set_item("kind", "parameter")?;
                    r.set_item("parameter", param(py, p)?)?;
                }
            }
            d.set_item("right", r)?;
        }
        Condition::All(v) | Condition::Any(v) => {
            let kind = if matches!(c, Condition::All(_)) {
                "all"
            } else {
                "any"
            };
            d.set_item("kind", kind)?;
            let list = PyList::empty(py);
            for child in v {
                list.append(condition(py, child)?)?;
            }
            d.set_item("conditions", list)?;
        }
        Condition::Container(n) => {
            d.set_item("kind", "container")?;
            d.set_item("name", n)?;
        }
        Condition::Change { parameter, delta } => {
            d.set_item("kind", "change")?;
            d.set_item("parameter", param(py, parameter)?)?;
            d.set_item("delta", delta)?;
        }
        Condition::Algorithm { name, inputs } => {
            d.set_item("kind", "algorithm")?;
            d.set_item("name", name)?;
            d.set_item("inputs", algorithm_inputs(py, inputs)?)?;
        }
    }
    Ok(d)
}

/// Gives a verifier's window of checking as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `w`  - The window.
///
/// # Returns
///
/// Its `kind`: `times`, with `start` (`None` if not given), `stop` and
/// `relative_to`, the times as written, and `start_duration` (`None` if
/// not given) and `stop_duration`, the times read, as [`duration`] gives
/// them; or `algorithms`, with `start` and `stop`, the
/// algorithms' names, and `start_inputs` and `stop_inputs`, their inputs
/// as `algorithm_inputs` gives them.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
fn window<'py>(py: Python<'py>, w: &Window) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    match w {
        Window::Times {
            start,
            stop,
            relative_to,
        } => {
            d.set_item("kind", "times")?;
            d.set_item("start", start.as_ref().map(|s| &s.text))?;
            d.set_item("stop", &stop.text)?;
            d.set_item("relative_to", relative_to)?;
            d.set_item("start_duration", maybe_duration(py, start.as_ref())?)?;
            d.set_item("stop_duration", duration(py, stop)?)?;
        }
        Window::Algorithms {
            start,
            stop,
            start_inputs,
            stop_inputs,
        } => {
            d.set_item("kind", "algorithms")?;
            d.set_item("start", start)?;
            d.set_item("stop", stop)?;
            d.set_item("start_inputs", algorithm_inputs(py, start_inputs)?)?;
            d.set_item("stop_inputs", algorithm_inputs(py, stop_inputs)?)?;
        }
    }
    Ok(d)
}

/// Gives an execution verifier's PercentComplete as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `p`  - The percentage.
///
/// # Returns
///
/// Its `kind`: `fixed`, with `value`; or `parameter`, with `parameter`,
/// `slope` and `intercept`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
fn percent<'py>(py: Python<'py>, p: &Percent) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    match p {
        Percent::Fixed(v) => {
            d.set_item("kind", "fixed")?;
            d.set_item("value", v)?;
        }
        Percent::Parameter {
            parameter,
            slope,
            intercept,
        } => {
            d.set_item("kind", "parameter")?;
            d.set_item("parameter", param(py, parameter)?)?;
            d.set_item("slope", slope)?;
            d.set_item("intercept", intercept)?;
        }
    }
    Ok(d)
}

/// Gives a verifier as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `v`  - The verifier.
///
/// # Returns
///
/// Its `stage`, `name`, `by`, `condition`, `window`, `arguments` (a list
/// of (argument, value) tuples), `returns` and `percent` (each `None` if
/// not given).
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
pub fn verifier<'py>(
    py: Python<'py>,
    v: &Verifier,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("stage", &v.stage)?;
    d.set_item("name", &v.name)?;
    d.set_item("by", &v.by)?;
    d.set_item("condition", condition(py, &v.condition)?)?;
    d.set_item("window", window(py, &v.window)?)?;
    d.set_item("arguments", v.arguments.clone())?;
    d.set_item("returns", maybe_param(py, v.returns.as_ref())?)?;
    let p = v.percent.as_ref().map(|p| percent(py, p)).transpose()?;
    d.set_item("percent", p)?;
    Ok(d)
}

/// Gives a significance as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `s`  - The significance.
///
/// # Returns
///
/// Its `by`, `context` (its condition, or `None` for a default),
/// `reason` (`None` when not given), `level`, `at_risk` and
/// `confirm_required` (whether sending the command waits for someone to
/// confirm it, as `--resolve-open significance-confirm` reads it).
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
pub fn significance<'py>(
    py: Python<'py>,
    s: &Significance,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("by", &s.by)?;
    let c = s.context.as_ref().map(|c| condition(py, c)).transpose()?;
    d.set_item("context", c)?;
    d.set_item("reason", s.reason.as_deref())?;
    d.set_item("level", &s.level)?;
    d.set_item("at_risk", &s.at_risk)?;
    d.set_item("confirm_required", s.confirm_required)?;
    Ok(d)
}

/// Gives a transmission constraint as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `c`  - The constraint.
///
/// # Returns
///
/// Its `by`, `condition`, `arguments` (a list of (argument, value)
/// tuples), `time_out` (`None` if not given), as written, `suspendable`,
/// `time_out_duration`, the timeOut read, as [`duration`] gives it
/// (`None` if not given), and `send_when_true`, whether the command is
/// held until the condition is true rather than while it is
/// (`--resolve-open constraint-sense`).
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
pub fn constraint<'py>(
    py: Python<'py>,
    c: &Constraint,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("by", &c.by)?;
    d.set_item("condition", condition(py, &c.condition)?)?;
    d.set_item("arguments", c.arguments.clone())?;
    d.set_item("time_out", c.time_out.as_ref().map(|t| &t.text))?;
    d.set_item("suspendable", c.suspendable)?;
    d.set_item(
        "time_out_duration",
        maybe_duration(py, c.time_out.as_ref())?,
    )?;
    d.set_item("send_when_true", c.send_when_true)?;
    Ok(d)
}

/// Gives an Interlock as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `il` - The Interlock.
///
/// # Returns
///
/// Its `by`, `scope`, `wait_for`, `percent` (`None` if not given) and
/// `suspendable`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
pub fn interlock<'py>(
    py: Python<'py>,
    il: &Interlock,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("by", &il.by)?;
    d.set_item("scope", &il.scope)?;
    d.set_item("wait_for", &il.wait_for)?;
    d.set_item("percent", il.percent)?;
    d.set_item("suspendable", il.suspendable)?;
    Ok(d)
}

/// Gives an item of a derivation as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `p`  - The item.
///
/// # Returns
///
/// Its `kind`: `value`, with `value`; `this`; `operator`, with
/// `operator`; `parameter`, with `parameter`; or `argument`, with
/// `argument`.
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
fn postfix<'py>(py: Python<'py>, p: &Postfix) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    match p {
        Postfix::Value(v) => {
            d.set_item("kind", "value")?;
            d.set_item("value", v)?;
        }
        Postfix::This => d.set_item("kind", "this")?,
        Postfix::Operator(o) => {
            d.set_item("kind", "operator")?;
            d.set_item("operator", o)?;
        }
        Postfix::Parameter(r) => {
            d.set_item("kind", "parameter")?;
            d.set_item("parameter", param(py, r)?)?;
        }
        Postfix::Argument(a) => {
            d.set_item("kind", "argument")?;
            d.set_item("argument", a)?;
        }
    }
    Ok(d)
}

/// Gives a parameter to set as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `s`  - The parameter to set.
///
/// # Returns
///
/// Its `by`, `parameter`, `value`, `set_on`, `failed_when` and
/// `check_alarm`; `value` is `{"kind": "value", "value": ...}` for a
/// NewValue, or `{"kind": "derivation", "postfix": [...]}`, its items in
/// postfix order; `failed_when`, for a `set_on` of `failed`, is when it is
/// made, as `--resolve-open set-on-failed` and `set-on-failed-unverified`
/// read it: `"failed-verifier"`, `"any-failure"`, `"never"` or
/// `"at-release"`, and `None` for any other `set_on`.
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
pub fn parameter_to_set<'py>(
    py: Python<'py>,
    s: &ParameterToSet,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("by", &s.by)?;
    d.set_item("parameter", param(py, &s.parameter)?)?;
    let v = PyDict::new(py);
    match &s.value {
        SetValue::Value(x) => {
            v.set_item("kind", "value")?;
            v.set_item("value", x)?;
        }
        SetValue::Derivation(items) => {
            v.set_item("kind", "derivation")?;
            let list = PyList::empty(py);
            for p in items {
                list.append(postfix(py, p)?)?;
            }
            v.set_item("postfix", list)?;
        }
    }
    d.set_item("value", v)?;
    d.set_item("set_on", &s.set_on)?;
    d.set_item("failed_when", s.failed_when.map(|w| w.as_str()))?;
    d.set_item("check_alarm", s.check_alarm)?;
    Ok(d)
}

/// Gives an alarm suspension as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `a`  - The suspension.
///
/// # Returns
///
/// Its `by`, `parameter`, `time`, as written, `trigger_on`, and
/// `time_duration`, the time read, as [`duration`] gives it.
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
pub fn alarm_suspension<'py>(
    py: Python<'py>,
    a: &AlarmSuspension,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("by", &a.by)?;
    d.set_item("parameter", param(py, &a.parameter)?)?;
    d.set_item("time", &a.time.text)?;
    d.set_item("trigger_on", &a.trigger_on)?;
    d.set_item("time_duration", duration(py, &a.time)?)?;
    Ok(d)
}
