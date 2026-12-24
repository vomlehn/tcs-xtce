//! What a mission's documents say about an item beyond how it is laid
//! out, as Python data: the Units of a slot's type, what a SpaceSystem
//! says of itself, an item's AncillaryData, a parameter's
//! ParameterProperties, an algorithm's thread and AlgorithmText and a
//! string type's characterWidth, each a `dict` whose keys are the Rust
//! codec's field names, or a plain value, as `tcsxtce_parse.dynxtce`
//! describes. A further property of an item gets
//! a `Mission` method of its own, and a further field of one a further
//! key, so that what a program already reads doesn't change.

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3::IntoPyObjectExt;

use tcsxtce_parse::dynxtce::{
    AlgorithmInfo, AncillaryData, CharacterWidth, DataSource, ItemKind,
    ParameterProperties, SpaceSystemInfo, SystemType, Unit, UnitForm,
};

/// The message of a value of a kind this bridge doesn't know, which only
/// a codec newer than the bridge could give.
const NEWER: &str = "a value of a kind this bridge doesn't know: rebuild \
                     the tcsxtce_parse extension module with the codec it \
                     is used with";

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

/// Gives the kind of item a name names: the name of an
/// [`ItemKind`] variant, such as `"ParameterType"`.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// The kind.
///
/// # Errors
///
/// `ValueError`, naming the kinds, for a name that isn't one.
pub fn item_kind(name: &str) -> PyResult<ItemKind> {
    ItemKind::ALL
        .iter()
        .find(|k| format!("{k:?}") == name)
        .copied()
        .ok_or_else(|| {
            let all: Vec<String> =
                ItemKind::ALL.iter().map(|k| format!("{k:?}")).collect();
            PyValueError::new_err(format!(
                "{name:?} isn't a kind of item: give one of {}",
                all.join(", ")
            ))
        })
}

/// Gives what a SpaceSystem says of itself as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `i`  - The information.
///
/// # Returns
///
/// Its `classification` (`None` without a Header), `system_type`
/// (`"asset"`, `"assetGroup"`, `"assetComponent"` or `"unknown"`, as the
/// schema spells it) and `asset_type`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`, or for a systemType this
/// bridge doesn't know.
pub fn space_system<'py>(
    py: Python<'py>,
    i: &SpaceSystemInfo,
) -> PyResult<Bound<'py, PyDict>> {
    let system_type = match i.system_type {
        SystemType::Asset => "asset",
        SystemType::AssetGroup => "assetGroup",
        SystemType::AssetComponent => "assetComponent",
        SystemType::Unknown => "unknown",
        _ => return Err(PyRuntimeError::new_err(NEWER)),
    };
    let d = PyDict::new(py);
    d.set_item("classification", i.classification.as_deref())?;
    d.set_item("system_type", system_type)?;
    d.set_item("asset_type", &i.asset_type)?;
    Ok(d)
}

/// Gives an AncillaryData as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `a`  - The AncillaryData.
///
/// # Returns
///
/// Its `name`, `value`, `mime_type` (`"text/plain"` when not given) and
/// `href` (`None` when not given).
///
/// # Errors
///
/// Fails if Python can't make the `dict`.
pub fn ancillary<'py>(
    py: Python<'py>,
    a: &AncillaryData,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("name", &a.name)?;
    d.set_item("value", &a.value)?;
    d.set_item("mime_type", &a.mime_type)?;
    d.set_item("href", a.href.as_deref())?;
    Ok(d)
}

/// Gives a parameter's ParameterProperties as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `p`  - The properties.
///
/// # Returns
///
/// Their `data_source` (`None` when not given, else as the schema
/// spells it, such as `"telemetered"`), `read_only` and `persistence`.
///
/// # Errors
///
/// Fails if Python can't make the `dict`, or for a dataSource this
/// bridge doesn't know.
pub fn parameter_properties<'py>(
    py: Python<'py>,
    p: &ParameterProperties,
) -> PyResult<Bound<'py, PyDict>> {
    let source = match p.data_source {
        None => None,
        Some(DataSource::Telemetered) => Some("telemetered"),
        Some(DataSource::Derived) => Some("derived"),
        Some(DataSource::Constant) => Some("constant"),
        Some(DataSource::Local) => Some("local"),
        Some(DataSource::Ground) => Some("ground"),
        Some(_) => return Err(PyRuntimeError::new_err(NEWER)),
    };
    let d = PyDict::new(py);
    d.set_item("data_source", source)?;
    d.set_item("read_only", p.read_only)?;
    d.set_item("persistence", p.persistence)?;
    Ok(d)
}

/// Gives what an algorithm says of itself as a `dict`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `a`  - The information.
///
/// # Returns
///
/// Its `thread` (`None` for a MathAlgorithm) and `text`: `None` without
/// an AlgorithmText, else a `dict` of its `language` and `text`.
///
/// # Errors
///
/// Fails if Python can't make a `dict`.
pub fn algorithm<'py>(
    py: Python<'py>,
    a: &AlgorithmInfo,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("thread", a.thread)?;
    match &a.text {
        None => d.set_item("text", py.None())?,
        Some(t) => {
            let td = PyDict::new(py);
            td.set_item("language", &t.language)?;
            td.set_item("text", &t.text)?;
            d.set_item("text", td)?;
        }
    }
    Ok(d)
}

/// Gives a string type's characterWidth as Python reports it.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `w`  - The width, as the codec reports it.
///
/// # Returns
///
/// The width in bits, an `int`; `"unicode"`; or `None`.
///
/// # Errors
///
/// `RuntimeError` for a width this bridge doesn't know.
pub fn character_width(
    py: Python<'_>,
    w: Option<CharacterWidth>,
) -> PyResult<Bound<'_, PyAny>> {
    match w {
        None => Ok(py.None().into_bound(py)),
        Some(CharacterWidth::Bits(b)) => b.into_bound_py_any(py),
        Some(CharacterWidth::Unicode) => "unicode".into_bound_py_any(py),
        Some(_) => Err(PyRuntimeError::new_err(NEWER)),
    }
}
