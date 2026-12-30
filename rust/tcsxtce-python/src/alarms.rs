//! Alarms: ranges, enumeration and string alarms, alarm monitors, and
//! how every runtime describes alarms, MathAlgorithm outputs and
//! enumeration values.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyFloat, PyInt, PyString};

use tcsxtce::flat::algorithm;
use tcsxtce::packet as pk;

use crate::numbers::{number, rounding};
use crate::{bytes_of, hook_byte, packet_error, raise};

/// Gives a Python integer as an `i128`.
///
/// # Arguments
///
/// * `o` - The object.
///
/// # Returns
///
/// The integer, or `None` if `o` isn't one an `i128` holds.
fn small_int(o: &Bound<'_, PyAny>) -> Option<i128> {
    if o.is_instance_of::<PyInt>() {
        o.extract::<i128>().ok()
    } else {
        None
    }
}

/// Gives an optional bound of a range.
///
/// # Arguments
///
/// * `o`   - The bound, or None for none.
/// * `get` - Converts it.
///
/// # Returns
///
/// The bound, or `None` for none; `Some(None)` if `get` can't convert
/// it.
fn bound_of<T>(
    o: &Bound<'_, PyAny>,
    get: impl Fn(&Bound<'_, PyAny>) -> Option<T>,
) -> Option<Option<T>> {
    if o.is_none() {
        Some(None)
    } else {
        get(o).map(Some)
    }
}

/// Says whether a value lies in an alarm range: exactly when the value
/// and the bounds are integers, else as doubles.
///
/// # Arguments
///
/// * `x`       - The value.
/// * `lo`      - The low bound, or None for none.
/// * `lo_incl` - Whether the low bound is in the range.
/// * `hi`      - The high bound, or None for none.
/// * `hi_incl` - Whether the high bound is in the range.
///
/// # Returns
///
/// Whether it does.
///
/// # Errors
///
/// `TypeError` if a bound or the value isn't a number.
#[pyfunction]
fn in_band(
    x: &Bound<'_, PyAny>,
    lo: &Bound<'_, PyAny>,
    lo_incl: bool,
    hi: &Bound<'_, PyAny>,
    hi_incl: bool,
) -> PyResult<bool> {
    if let (Some(x), Some(lo), Some(hi)) = (
        small_int(x),
        bound_of(lo, small_int),
        bound_of(hi, small_int),
    ) {
        return Ok(pk::in_band(x, lo, lo_incl, hi, hi_incl));
    }
    let f = |o: &Bound<'_, PyAny>| number(o).ok();
    let (Some(lo), Some(hi)) = (bound_of(lo, f), bound_of(hi, f)) else {
        return Err(PyValueError::new_err("a bound that isn't a number"));
    };
    Ok(pk::in_band(number(x)?, lo, lo_incl, hi, hi_incl))
}

/// Gives the alarm level of an enumeration value.
///
/// # Arguments
///
/// * `x`       - The value.
/// * `labels`  - The (first value, last value, level) of each alarm.
/// * `default` - The level when none holds `x`.
///
/// # Returns
///
/// The level of the first in `labels` holding `x`, else `default`.
///
/// # Errors
///
/// `TypeError` if the labels aren't triples of integers.
#[pyfunction]
fn enum_alarm(
    x: &Bound<'_, PyAny>,
    labels: Vec<(i128, i128, u8)>,
    default: u8,
) -> PyResult<u8> {
    Ok(match small_int(x) {
        Some(x) => pk::enum_alarm(x, &labels, default),
        None => {
            let as_f = |v: i128| v as f64;
            let labels: Vec<(f64, f64, u8)> = labels
                .iter()
                .map(|&(lo, hi, l)| (as_f(lo), as_f(hi), l))
                .collect();
            pk::enum_alarm(number(x)?, &labels, default)
        }
    })
}

/// An automaton over UTF-8 bytes, as generated code gives it.
type Dfa = (Vec<u16>, Vec<(u8, u8, u16)>, Vec<bool>);

/// Runs an automaton over bytes.
///
/// # Arguments
///
/// * `dfa`  - `(starts, trans, accept)`, as the generator's `model.Dfa`
///            gives it.
/// * `data` - The bytes.
///
/// # Returns
///
/// Whether the automaton accepts `data`.
///
/// # Errors
///
/// `TypeError` if `data` isn't bytes-like or the automaton is malformed.
#[pyfunction]
fn dfa_match(dfa: Dfa, data: &Bound<'_, PyAny>) -> PyResult<bool> {
    Ok(pk::dfa_accepts(&dfa.0, &dfa.1, &dfa.2, &bytes_of(data)?))
}

/// Gives the alarm level of a string.
///
/// # Arguments
///
/// * `s`        - The string; its UTF-8 bytes are matched.
/// * `patterns` - The (automaton, level) of each alarm.
/// * `default`  - The level when it matches none.
///
/// # Returns
///
/// The level of the first in `patterns` it matches, else `default`.
///
/// # Errors
///
/// `TypeError` if the patterns are malformed.
#[pyfunction]
fn pattern_alarm(s: &str, patterns: Vec<(Dfa, u8)>, default: u8) -> u8 {
    patterns
        .iter()
        .find(|(d, _)| pk::dfa_accepts(&d.0, &d.1, &d.2, s.as_bytes()))
        .map_or(default, |p| p.1)
}

/// What an alarm monitor keeps for one parameter: the runtime's
/// `AlarmState`, keeping as many samples as it is made to.
#[pyclass(module = "tcsxtce._native", name = "AlarmState")]
pub(crate) struct AlarmState {
    /// The state.
    s: pk::AlarmStateIn<Vec<f64>>,
    /// How many samples it remembers.
    history: usize,
}

#[pymethods]
impl AlarmState {
    /// Makes the state of a parameter not in alarm, with no samples.
    ///
    /// # Arguments
    ///
    /// * `history` - How many samples to remember.
    ///
    /// # Returns
    ///
    /// The state.
    #[new]
    #[pyo3(signature = (history = 0))]
    fn new(history: usize) -> Self {
        Self {
            s: pk::AlarmStateIn::with_storage(
                vec![0.0; history],
                vec![0.0; history],
            ),
            history,
        }
    }

    /// How many samples it remembers.
    #[getter]
    fn history(&self) -> usize {
        self.history
    }

    /// The level last reported, 0 for none.
    #[getter]
    fn level(&self) -> u8 {
        self.s.level()
    }

    /// The samples in alarm in a row.
    #[getter]
    fn violations(&self) -> u32 {
        self.s.runs().0
    }

    /// The samples out of alarm in a row.
    #[getter]
    fn conformances(&self) -> u32 {
        self.s.runs().1
    }

    /// The values of the samples remembered, the oldest first.
    #[getter]
    fn values(&self) -> Vec<f64> {
        self.s.samples().map(|(x, _)| x).collect()
    }

    /// The times of the samples remembered, in seconds, the oldest first.
    #[getter]
    fn times(&self) -> Vec<f64> {
        self.s.samples().map(|(_, t)| t).collect()
    }

    /// Gives the level to report for a sample.
    ///
    /// # Arguments
    ///
    /// * `level`           - The sample's own level, 0 for none.
    /// * `min_violations`  - The samples in alarm in a row that raise it.
    /// * `min_conformance` - The samples out of alarm in a row that clear
    ///                       it.
    ///
    /// # Returns
    ///
    /// The level to report.
    fn update(
        &mut self,
        level: u8,
        min_violations: u32,
        min_conformance: u32,
    ) -> u8 {
        self.s.update(level, min_violations, min_conformance)
    }

    /// Gives the level to report for a sample, as `update` does, and
    /// remembers which of the alarm's definitions gave the sample its
    /// level when it is in alarm and the level reported is raised, for
    /// `--resolve-open context-held-alarm:alarm-state`.
    ///
    /// # Arguments
    ///
    /// * `level`           - The sample's own level, 0 for none.
    /// * `min_violations`  - The samples in alarm in a row that raise it.
    /// * `min_conformance` - The samples out of alarm in a row that clear
    ///                       it.
    /// * `arm`             - The definition that gave the sample its
    ///                       level: a ContextAlarm's place among the
    ///                       alarm's, from 0, or their count for the
    ///                       DefaultAlarm.
    ///
    /// # Returns
    ///
    /// The level to report.
    fn update_from(
        &mut self,
        level: u8,
        min_violations: u32,
        min_conformance: u32,
        arm: u32,
    ) -> u8 {
        self.s
            .update_from(level, min_violations, min_conformance, arm)
    }

    /// Says whether a definition of the alarm holds the alarm raised and
    /// still waits for in-limits samples: the level reported is raised,
    /// the last sample that set it came from that definition, and a
    /// sample in limits now would leave the run of samples out of alarm
    /// short of its minConformance.
    ///
    /// # Arguments
    ///
    /// * `arm`             - The definition: a ContextAlarm's place among
    ///                       the alarm's, from 0, or their count for the
    ///                       DefaultAlarm.
    /// * `min_conformance` - Its minConformance.
    ///
    /// # Returns
    ///
    /// Whether it holds the alarm.
    fn holds(&self, arm: u32, min_conformance: u32) -> bool {
        self.s.holds(arm, min_conformance)
    }

    /// Works out how much a sample changed, for a change range.
    ///
    /// # Arguments
    ///
    /// * `x`     - The sample's value.
    /// * `t`     - Its time, in seconds.
    /// * `k`     - How many samples before it to compare with.
    /// * `flags` - `CHANGE_*` flags, or'ed: per second, a percentage of
    ///             the earlier sample, how a span is used, and what a
    ///             percentage of an earlier sample of 0 or below is.
    ///
    /// # Returns
    ///
    /// `(DELTA_CHANGE, change)`, or why there is none, with 0.0:
    /// `DELTA_UNKNOWN`, no time between the samples; `DELTA_WAIT`, not
    /// enough earlier samples yet; `DELTA_PERCENT_OF_ZERO`, a percentage
    /// of a sample of 0; `DELTA_SKIP`, a sample between those judged.
    fn change(&self, x: f64, t: f64, k: usize, flags: u32) -> (i32, f64) {
        let rule = pk::ChangeRule::from_flags(k, flags);
        self.s.change(x, t, rule).code()
    }

    /// Remembers a sample, for change ranges, forgetting the oldest
    /// beyond `history`.
    ///
    /// # Arguments
    ///
    /// * `x` - The sample's value.
    /// * `t` - Its time, in seconds.
    fn push(&mut self, x: f64, t: f64) {
        self.s.push(x, t);
    }
}

/// Gives an alarm level from Python's: an `AlarmLevel`, or its number.
///
/// # Arguments
///
/// * `level` - The level, or None when the field is absent.
///
/// # Returns
///
/// The level, or `None` for None.
///
/// # Errors
///
/// `TypeError` if it isn't an integer.
fn level_of(level: &Bound<'_, PyAny>) -> PyResult<Option<pk::AlarmLevel>> {
    if level.is_none() {
        return Ok(None);
    }
    Ok(Some(pk::AlarmLevel::from_index(level.extract::<u8>()?)))
}

/// Writes alarms as every runtime describes them.
///
/// # Arguments
///
/// * `alarms` - Each alarm's (name, level), the level None when the
///              value is absent.
///
/// # Returns
///
/// `name=level` for each, separated by `, `.
///
/// # Errors
///
/// `TypeError` if they aren't pairs of a name and a level.
#[pyfunction]
fn describe_alarms(alarms: &Bound<'_, PyAny>) -> PyResult<String> {
    let mut items = Vec::new();
    for a in alarms.try_iter()? {
        let (name, level) = a?.extract::<(String, Bound<'_, PyAny>)>()?;
        items.push((name, level_of(&level)?));
    }
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ =
        pk::write_alarms(items.iter().map(|(n, l)| (n.as_str(), *l)), &mut out);
    Ok(out)
}

/// Writes an alarm's name: its pattern with each `[]` holding the next of
/// its indices.
///
/// # Arguments
///
/// * `pattern` - The value's name, `[]` where each index goes.
/// * `index`   - The indices.
///
/// # Returns
///
/// The name, such as `grid[2][5]`.
#[pyfunction]
fn alarm_name(pattern: &str, index: Vec<u32>) -> String {
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = pk::write_alarm_name(&mut out, pattern, &index);
    out
}

/// Gives the indices of an element of an array, as XTCE numbers them:
/// each dimension's from its StartingIndex, the last dimension's
/// changing fastest.
///
/// # Arguments
///
/// * `i`      - The element's place among the array's elements.
/// * `len`    - How many elements the array holds.
/// * `sizes`  - Each dimension's size, 0 for the one whose size varies.
/// * `starts` - Each dimension's StartingIndex.
///
/// # Returns
///
/// The indices, one for each dimension.
#[pyfunction]
fn alarm_index(
    i: usize,
    len: usize,
    sizes: Vec<u32>,
    starts: Vec<u32>,
) -> Vec<u32> {
    let mut out = vec![0; sizes.len()];
    pk::alarm_index(i, len, &sizes, &starts, &mut out);
    out
}

/// Writes fields' validity as every runtime describes it.
///
/// # Arguments
///
/// * `items` - Each field's (name, validity), the validity None when it
///             can't be told.
///
/// # Returns
///
/// `field=valid`, `field=invalid` or `field=none` for each, separated by
/// `, `.
#[pyfunction]
fn describe_validity(items: Vec<(String, Option<bool>)>) -> String {
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = pk::write_validity(
        items.iter().map(|(n, v)| (n.as_str(), *v)),
        &mut out,
    );
    out
}

/// Gives a Python value of an algorithm's output as the Rust runtime
/// holds it.
///
/// # Arguments
///
/// * `v` - None, a float, an int, a bool, an enumeration's label (a str),
///         or the `PacketError` of an output that failed.
///
/// # Returns
///
/// The output, an enumeration's with its label alone, as describing it
/// needs.
///
/// # Errors
///
/// `TypeError` if it is none of those.
fn derived_of<'a>(v: &'a Bound<'_, PyAny>) -> PyResult<pk::Derived<'a>> {
    if v.is_none() {
        return Ok(pk::Derived::Absent);
    }
    if let Ok(b) = v.cast::<PyBool>() {
        return Ok(pk::Derived::Bool(b.is_true()));
    }
    if let Some(i) = small_int(v) {
        return Ok(pk::Derived::Int(i));
    }
    if let Ok(x) = v.cast::<PyFloat>() {
        return Ok(pk::Derived::Float(x.value()));
    }
    if let Ok(s) = v.cast::<PyString>() {
        return Ok(pk::Derived::Enum(0, s.to_str()?));
    }
    if let Ok(k) = v.getattr("kind") {
        if let Some(e) = pk::OutputError::from_kind(k.extract::<&str>()?) {
            return Ok(pk::Derived::Failed(e));
        }
    }
    Err(PyTypeError::new_err(format!(
        "an algorithm's output is None, a float, an int, a bool, a label or \
         the PacketError of one that failed, not {}",
        v.repr()?
    )))
}

/// Gives the Python value of an algorithm's output.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `d`    - The output.
/// * `name` - Its name, which the `PacketError` of one that failed names.
///
/// # Returns
///
/// None, a float, an int, an enumeration's label, a bool, or, for one that
/// failed, the `PacketError` that says why, returned, not raised.
///
/// # Errors
///
/// What making the `PacketError` raised.
fn derived_py<'py>(
    py: Python<'py>,
    d: pk::Derived<'_>,
    name: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    Ok(match d {
        pk::Derived::Float(x) => x.into_pyobject(py)?.into_any(),
        pk::Derived::Int(i) => i.into_pyobject(py)?.into_any(),
        pk::Derived::Enum(_, l) => PyString::new(py, l).into_any(),
        pk::Derived::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        pk::Derived::Failed(e) => {
            raise(e.kind(), name).value(py).clone().into_any()
        }
        _ => py.None().into_bound(py),
    })
}

/// Makes what an algorithm gave a double, as every output of a float
/// parameter is, and every output under `--resolve-open
/// algorithm-output:double`.
///
/// # Arguments
///
/// * `x` - What it gave, a number, or None when the output has none.
///
/// # Returns
///
/// The float, or None when `x` is None.
#[pyfunction]
fn derive_float(x: Option<f64>) -> Option<f64> {
    x
}

/// Makes the double an algorithm gave an integer of its parameter's type,
/// as `--resolve-open algorithm-output:typed` does.
///
/// # Arguments
///
/// * `x`    - The double, or None when the output has none.
/// * `lo`   - The type's least integer, as the least float not below it.
/// * `hi`   - Its greatest, as the greatest float not above it.
/// * `mode` - How the double is rounded: `ROUND_HALF_AWAY`,
///            `ROUND_HALF_UP`, `ROUND_TRUNC` or `ROUND_HALF_EVEN`.
/// * `name` - The output's name.
///
/// # Returns
///
/// The int; None when `x` is None; or the `PacketError` `OutOfRange`,
/// returned, not raised, when the rounded value is outside the range.
///
/// # Errors
///
/// `ValueError` for an unknown mode.
#[pyfunction]
fn derive_int<'py>(
    x: Option<f64>,
    lo: f64,
    hi: f64,
    mode: u8,
    name: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let d = pk::derive_int(x, lo, hi, rounding(mode)?);
    derived_py(name.py(), d, name)
}

/// Makes the double an algorithm gave a value of its enumerated
/// parameter's type, as `--resolve-open algorithm-output:typed` does.
///
/// # Arguments
///
/// * `x`      - The double, or None when the output has none.
/// * `mode`   - How the double is rounded: `ROUND_HALF_AWAY`,
///              `ROUND_HALF_UP`, `ROUND_TRUNC` or `ROUND_HALF_EVEN`.
/// * `labels` - The (label, first value, last value) of each label, in
///              the order the enumeration lists them.
/// * `name`   - The output's name.
///
/// # Returns
///
/// The label; None when `x` is None; or the `PacketError` `InvalidValue`,
/// returned, not raised, when no label lists the rounded value.
///
/// # Errors
///
/// `ValueError` for an unknown mode; `TypeError` if the labels aren't
/// triples of a name and two integers.
#[pyfunction]
fn derive_enum<'py>(
    x: Option<f64>,
    mode: u8,
    labels: Vec<(String, i64, i64)>,
    name: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let ls = labels.iter().map(|(l, lo, hi)| (*lo, *hi, l.as_str()));
    let d = pk::derive_enum(x, rounding(mode)?, ls);
    derived_py(name.py(), d, name)
}

/// Makes the double an algorithm gave a boolean, as `--resolve-open
/// algorithm-output:typed` does: true for any value but 0.
///
/// # Arguments
///
/// * `x`    - The double, or None when the output has none.
/// * `name` - The output's name.
///
/// # Returns
///
/// The bool; None when `x` is None; or the `PacketError` `InvalidValue`,
/// returned, not raised, when `x` is NaN.
#[pyfunction]
fn derive_bool<'py>(
    x: Option<f64>,
    name: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    derived_py(name.py(), pk::derive_bool(x), name)
}

/// Makes the double an algorithm gave its output, as `then` does, after
/// calibrating it, under `--resolve-open algorithm-output-value:raw`,
/// which takes it as the output parameter's raw value (undefined 100).
///
/// # Arguments
///
/// * `x`    - The double, or None when the output has none.
/// * `cal`  - Calibrates a double, raising `PacketError` when it can't.
/// * `then` - Makes the calibrated double, or None, the output, as
///            `derive_float`, `derive_int`, `derive_enum` or `derive_bool`
///            does.
/// * `name` - The output's name.
///
/// # Returns
///
/// What `then` makes of the calibrated value; `then(None)` when `x` is
/// None; the `PacketError` `Undefined` `cal` raised, returned, not
/// raised; or the `PacketError` `Calibration`, returned, when `cal` raises
/// another `PacketError`.
///
/// # Errors
///
/// What `then` raises, and what `cal` raises that isn't a `PacketError`.
#[pyfunction]
fn derive_calibrated<'py>(
    x: Option<f64>,
    cal: &Bound<'py, PyAny>,
    then: &Bound<'py, PyAny>,
    name: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = name.py();
    let Some(x) = x else {
        return then.call1((py.None(),));
    };
    match cal.call1((x,)) {
        Ok(y) => then.call1((y,)),
        Err(e) => {
            let class = py.import("tcsxtce.packet")?.getattr("PacketError")?;
            let v = e.value(py);
            // An operation XTCE leaves undefined (undefined 47) fails the
            // output with the error it raised, which names it.
            if v.is_instance(&class)?
                && v.getattr("kind")?.extract::<String>()? == "Undefined"
            {
                Ok(v.clone().into_any())
            } else if v.is_instance(&class)? {
                let failed = pk::Derived::Failed(pk::OutputError::Calibration);
                derived_py(py, failed, name)
            } else {
                Err(e)
            }
        }
    }
}

/// Writes algorithm outputs as every runtime describes them.
///
/// # Arguments
///
/// * `outputs` - Each output's (name, value): the value None when it is
///               absent, a float, an int, a bool, an enumeration's label,
///               or the `PacketError` of one that failed.
///
/// # Returns
///
/// `name=value` for each, separated by `, `.
///
/// # Errors
///
/// `TypeError` if they aren't pairs of a name and an output's value.
#[pyfunction]
fn describe_outputs(
    outputs: Vec<(String, Bound<'_, PyAny>)>,
) -> PyResult<String> {
    let mut vals = Vec::with_capacity(outputs.len());
    for (n, v) in &outputs {
        vals.push((n.as_str(), derived_of(v)?));
    }
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = pk::write_outputs(vals, &mut out);
    Ok(out)
}

/// Finds an enumeration value's label.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `labels` - The (label, first value, last value) of each label.
///
/// # Returns
///
/// The first label whose range holds `v`, or None.
///
/// # Errors
///
/// `TypeError` if the labels aren't triples of a name and two numbers.
#[pyfunction]
fn find_label<'py>(
    v: &Bound<'py, PyAny>,
    labels: &Bound<'py, PyAny>,
) -> PyResult<Option<Bound<'py, PyString>>> {
    for l in labels.try_iter()? {
        let (label, lo, hi) = l?.extract::<(
            Bound<'py, PyString>,
            Bound<'py, PyAny>,
            Bound<'py, PyAny>,
        )>()?;
        if in_band(v, &lo, true, &hi, true)? {
            return Ok(Some(label));
        }
    }
    Ok(None)
}

/// Writes an enumeration value as every runtime describes it.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `labels` - The (label, first value, last value) of each label.
///
/// # Returns
///
/// Its label; its label and the value in parentheses where the label
/// names several values; or its number if it has none.
///
/// # Errors
///
/// `TypeError` if the labels are malformed or `v` isn't an integer.
#[pyfunction]
fn describe_enum(
    v: &Bound<'_, PyAny>,
    labels: &Bound<'_, PyAny>,
) -> PyResult<String> {
    let v = v.py().get_type::<PyInt>().call1((v,))?;
    crate::scan::describe_enum(&v, labels)
}

/// Checks what the function of a custom alarm algorithm gave, through
/// the runtime's checks, `pk::hook_byte` and `pk::alarm_level`.
///
/// # Arguments
///
/// * `field`     - The name of the value whose alarm it is, a Python
///                 string.
/// * `algorithm` - The algorithm's name, a Python string.
/// * `answer`    - What the function gave: a level, or None if it can't
///                 give one.
///
/// # Returns
///
/// The level, 0 (normal) to 5 (severe).
///
/// # Errors
///
/// `PacketError` `AlarmFailed`, naming the value and the algorithm, for
/// None, and `AlarmLevel`, naming them and the level, for a level above
/// 5; `ValueError` for an integer below 0 or above 255, and the
/// conversion's error for an answer that isn't an integer.
#[pyfunction]
fn custom_alarm_level(
    field: &Bound<'_, PyAny>,
    algorithm: &Bound<'_, PyAny>,
    answer: &Bound<'_, PyAny>,
) -> PyResult<u8> {
    let py = field.py();
    if answer.is_none() {
        let what = [field.clone(), algorithm.clone()];
        return Err(packet_error(py, "AlarmFailed", &what));
    }
    let level = hook_byte(pk::HookAnswer::AlarmLevel, answer.extract()?)?;
    // The names are given to the exception; the runtime's are unused.
    pk::alarm_level("", "", level).map_err(|e| {
        let what = [
            field.clone(),
            algorithm.clone(),
            PyInt::new(py, level).into_any(),
        ];
        packet_error(py, e.kind(), &what)
    })
}

/// Adds the functions and classes to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<AlarmState>()?;
    m.add("CHANGE_PER_SECOND", algorithm::CHANGE_PER_SECOND)?;
    m.add("CHANGE_PERCENT", algorithm::CHANGE_PERCENT)?;
    m.add("CHANGE_PER_SAMPLE", algorithm::CHANGE_PER_SAMPLE)?;
    m.add("CHANGE_DECIMATE", algorithm::CHANGE_DECIMATE)?;
    m.add("CHANGE_ZERO_NO_ALARM", algorithm::CHANGE_ZERO_NO_ALARM)?;
    m.add("CHANGE_ZERO_INFINITE", algorithm::CHANGE_ZERO_INFINITE)?;
    m.add("CHANGE_NEGATIVE_SIGNED", algorithm::CHANGE_NEGATIVE_SIGNED)?;
    m.add("DELTA_CHANGE", algorithm::DELTA_CHANGE)?;
    m.add("DELTA_UNKNOWN", algorithm::DELTA_UNKNOWN)?;
    m.add("DELTA_WAIT", algorithm::DELTA_WAIT)?;
    m.add("DELTA_SKIP", algorithm::DELTA_SKIP)?;
    m.add("DELTA_PERCENT_OF_ZERO", algorithm::DELTA_PERCENT_OF_ZERO)?;
    m.add_function(wrap_pyfunction!(in_band, m)?)?;
    m.add_function(wrap_pyfunction!(custom_alarm_level, m)?)?;
    m.add_function(wrap_pyfunction!(enum_alarm, m)?)?;
    m.add_function(wrap_pyfunction!(dfa_match, m)?)?;
    m.add_function(wrap_pyfunction!(pattern_alarm, m)?)?;
    m.add_function(wrap_pyfunction!(describe_alarms, m)?)?;
    m.add_function(wrap_pyfunction!(alarm_name, m)?)?;
    m.add_function(wrap_pyfunction!(alarm_index, m)?)?;
    m.add_function(wrap_pyfunction!(describe_outputs, m)?)?;
    m.add_function(wrap_pyfunction!(derive_float, m)?)?;
    m.add_function(wrap_pyfunction!(derive_int, m)?)?;
    m.add_function(wrap_pyfunction!(derive_enum, m)?)?;
    m.add_function(wrap_pyfunction!(derive_bool, m)?)?;
    m.add_function(wrap_pyfunction!(derive_calibrated, m)?)?;
    m.add_function(wrap_pyfunction!(describe_validity, m)?)?;
    m.add_function(wrap_pyfunction!(find_label, m)?)?;
    m.add_function(wrap_pyfunction!(describe_enum, m)?)?;
    Ok(())
}
