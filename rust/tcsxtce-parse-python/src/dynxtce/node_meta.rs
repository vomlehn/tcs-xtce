//! What a mission's documents say of its containers and meta-commands
//! beyond how their packets are laid out, as Python data: a container's
//! checks and the values its included containers' ArgumentAssignments
//! assign, each a `dict` whose keys are the Rust codec's field names, as
//! `tcsxtce_parse.dynxtce` describes. A further field gets a further key,
//! so that what a program already reads doesn't change.

use pyo3::prelude::*;
use pyo3::types::PyDict;

use tcsxtce_parse::dynxtce::{CheckAlgorithm, CheckInfo, IncludedAssignment};

use super::py_slot;

/// Gives one of a container's checks as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `c`  - The check.
///
/// # Returns
///
/// Its `algorithm` (the element's name: `"Checksum"`, `"CRC"`, `"XOR"` or
/// `"Parity"`), `checksum` (a Checksum's name, such as `"sum8"`; `None`
/// for another kind), `reference` (`"start"` or `"end"`), `reflect_data`
/// and `reflect_remainder` (a CRC's, `False` when not given; `None` for
/// another kind) and `parameter` (the slot of the parameter its
/// parameterRef names, or `None`).
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
pub fn check<'py>(
    py: Python<'py>,
    c: &CheckInfo,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("algorithm", c.algorithm.element())?;
    let checksum = match c.algorithm {
        CheckAlgorithm::Checksum(name) => Some(name),
        _ => None,
    };
    d.set_item("checksum", checksum)?;
    d.set_item("reference", c.reference.as_str())?;
    d.set_item("reflect_data", c.reflect_data)?;
    d.set_item("reflect_remainder", c.reflect_remainder)?;
    d.set_item("parameter", c.parameter.map(py_slot))?;
    Ok(d)
}

/// Gives one of the values a meta-command's included containers'
/// ArgumentAssignments assign as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `a`  - The value.
///
/// # Returns
///
/// Its `argument` (its name through the includes), `by` (the qualified
/// name of the meta-command whose assignment it is), `value` (the
/// argumentValue, as written), `set_by` (`"application"` or `"codec"`)
/// and `slot` (the slot the application sets, or `None`).
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
pub fn included_assignment<'py>(
    py: Python<'py>,
    a: &IncludedAssignment,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("argument", &a.argument)?;
    d.set_item("by", &a.by)?;
    d.set_item("value", &a.value)?;
    d.set_item("set_by", a.set_by.as_str())?;
    d.set_item("slot", a.slot.map(py_slot))?;
    Ok(d)
}
