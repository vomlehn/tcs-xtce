//! `tcsxtce_parse._native.handler`: reading XTCE with typed callbacks,
//! the Rust binding's `handler::Observer`, for Python, which
//! `tcsxtce_parse.handler` gives.
//!
//! A Python handler is any object. For each element type it may have a
//! method named as `Observer` names that type's callback, the type's
//! name in snake case (`parameter_type` for `ParameterType`), which is
//! called with each element of the type as it is made, children before
//! their parents, as an object of the class the tree uses. A method the
//! handler lacks is a type it ignores; an exception a method raises stops
//! the read and is raised from it. The Rust reader does the reading, and
//! `Observing` builds the tree, which the read gives too.

use pyo3::prelude::*;
use tcsxtce_parse::handler::{parse as read, Observing};

use crate::generated::OBSERVED;
use crate::{doc, error, ToPy};

/// The Rust binding's `handler::Observer` for a Python handler: the
/// generated `Observer` implementation calls `see` with each element and
/// its type's index in `OBSERVED`.
pub(crate) struct PyObserver<'py> {
    /// The handler's method for each element type, in the order of
    /// `OBSERVED`, or `None` for a type it has no method for.
    methods: Vec<Option<Bound<'py, PyAny>>>,
    /// The exception a method raised, which stopped the read.
    raised: Option<PyErr>,
}

impl<'py> PyObserver<'py> {
    /// Finds a handler's methods, once for the whole read.
    ///
    /// # Arguments
    ///
    /// * `handler` - The handler.
    ///
    /// # Returns
    ///
    /// The observer.
    ///
    /// # Errors
    ///
    /// The exception looking up a method raised, other than
    /// `AttributeError`, which means the handler has no such method.
    fn new(handler: &Bound<'py, PyAny>) -> PyResult<Self> {
        let methods = OBSERVED
            .iter()
            .map(|name| handler.getattr_opt(*name))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(Self {
            methods,
            raised: None,
        })
    }

    /// Gives an element to the handler's method for its type, if it has
    /// one.
    ///
    /// # Arguments
    ///
    /// * `i` - The index in `OBSERVED` of the element's type.
    /// * `v` - The element, just made.
    ///
    /// # Errors
    ///
    /// Fails, stopping the read, if the element can't be made a Python
    /// object or the method raises; the exception is kept for the read to
    /// raise.
    pub(crate) fn see<T: ToPy>(
        &mut self,
        i: usize,
        v: &T,
    ) -> tcsxtce_parse::Result<()> {
        let Some(m) = &self.methods[i] else {
            return Ok(());
        };
        match v.to_py(m.py()).and_then(|o| m.call1((o,))) {
            Ok(_) => Ok(()),
            Err(e) => {
                self.raised = Some(e);
                Err(tcsxtce_parse::Error::new(format!(
                    "the handler's {} raised an exception",
                    OBSERVED[i]
                )))
            }
        }
    }
}

/// Reads an XTCE document, calling a handler's method for each element it
/// has one for, as the element is made, and gives the document's tree.
///
/// # Arguments
///
/// * `py`      - The Python interpreter.
/// * `data`    - The XML of the whole document, as `str` or bytes-like
///               UTF-8 or UTF-16.
/// * `handler` - The handler: any object, whose methods are named as
///               `OBSERVED` names them.
///
/// # Returns
///
/// The root `SpaceSystem`, an object of the class the tree uses.
///
/// # Errors
///
/// `XtceError`, if the XML is malformed or isn't valid XTCE, and the
/// exception a method of the handler raised.
#[pyfunction]
fn parse<'py>(
    py: Python<'py>,
    data: &Bound<'py, PyAny>,
    handler: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let data = doc(data)?;
    let mut o = Observing(PyObserver::new(handler)?);
    match read(&data.bytes()?, &mut o) {
        Ok(root) => root.to_py(py),
        Err(e) => Err(o.0.raised.take().unwrap_or_else(|| error(e))),
    }
}

/// Makes the module `tcsxtce_parse._native.handler`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
///
/// # Returns
///
/// The module, with `parse` and `METHODS`, the names of the methods a
/// handler may have, as a tuple.
///
/// # Errors
///
/// Fails if `parse` or `METHODS` can't be added.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let m = PyModule::new(py, "handler")?;
    m.add_function(wrap_pyfunction!(parse, &m)?)?;
    m.add("METHODS", pyo3::types::PyTuple::new(py, OBSERVED)?)?;
    Ok(m)
}
