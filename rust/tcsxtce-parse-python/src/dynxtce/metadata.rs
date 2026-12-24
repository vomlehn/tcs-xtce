//! What a mission's documents say about an item beyond how it is laid
//! out, as Python data: so far the Units of a slot's type, each a `dict`
//! whose keys are the Rust codec's field names, as
//! `tcsxtce_parse.dynxtce` describes. A further property of an item gets
//! a `Mission` method of its own, and a further field of one a further
//! key, so that what a program already reads doesn't change.

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use tcsxtce_parse::dynxtce::{Unit, UnitForm};

/// Gives a Unit's form as the schema spells it.
///
/// # Arguments
///
/// * `f` - The form.
///
/// # Returns
///
/// `"calibrated"`, `"uncalibrated"` or `"raw"`.
///
/// # Errors
///
/// `RuntimeError` for a form this bridge doesn't know, which only a
/// codec newer than the bridge could give.
fn form(f: UnitForm) -> PyResult<&'static str> {
    Ok(match f {
        UnitForm::Calibrated => "calibrated",
        UnitForm::Uncalibrated => "uncalibrated",
        UnitForm::Raw => "raw",
        _ => {
            return Err(PyRuntimeError::new_err(
                "a Unit form this bridge doesn't know: rebuild the \
                 tcsxtce_parse extension module with the codec it is \
                 used with",
            ))
        }
    })
}

/// Gives a Unit as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `u`  - The Unit.
///
/// # Returns
///
/// Its `text`, `power` (a `float`, 1.0 when not given), `factor` (a
/// `str`, `"1"` when not given), `form` (`"calibrated"` when not given)
/// and `description` (`None` when not given).
///
/// # Errors
///
/// Fails if Python can't make the `dict`, or for a form this bridge
/// doesn't know.
pub fn unit<'py>(py: Python<'py>, u: &Unit) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("text", &u.text)?;
    d.set_item("power", u.power)?;
    d.set_item("factor", &u.factor)?;
    d.set_item("form", form(u.form)?)?;
    d.set_item("description", u.description.as_deref())?;
    Ok(d)
}
