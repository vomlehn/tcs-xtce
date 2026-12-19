//! Reading back the canonical text generated `describe()` writes: the
//! `Scanner` generated `parse()` reads through, on [`tcsxtce::scan`],
//! which holds the grammar; this only turns Python's values into the Rust
//! scanner's, and its errors into `ScanError`.

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use tcsxtce::scan::{
    self, LabelEntry, ScanError as RustError, Scanner as Rust,
};

create_exception!(
    _native,
    ScanError,
    PyValueError,
    "A text is not one a generated describe() writes: the message says \
     what was expected, where, and what was found."
);

/// A label of an enumeration as generated Python lists them: the values
/// `lo` to `hi` are `name`.
struct PyLabel {
    /// The label.
    name: String,
    /// The first value it names here.
    lo: i64,
    /// The last value it names here.
    hi: i64,
}

impl LabelEntry for PyLabel {
    fn lo(&self) -> i64 {
        self.lo
    }

    fn hi(&self) -> i64 {
        self.hi
    }

    fn name(&self) -> &[u8] {
        self.name.as_bytes()
    }
}

/// Reads an enumeration's labels as generated Python lists them.
///
/// # Arguments
///
/// * `labels` - (label, first value, last value) for each.
///
/// # Returns
///
/// The labels.
///
/// # Errors
///
/// `TypeError` unless each is a string and two integers.
fn labels_of(labels: &Bound<'_, PyAny>) -> PyResult<Vec<PyLabel>> {
    labels
        .try_iter()?
        .map(|l| {
            let (name, lo, hi) = l?.extract::<(String, i64, i64)>()?;
            Ok(PyLabel { name, lo, hi })
        })
        .collect()
}

/// Turns the Rust scanner's error into `ScanError`.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// The exception.
fn raise(e: &RustError<'_>) -> PyErr {
    ScanError::new_err(e.to_string())
}

/// Reads the text a generated `describe()` writes, raising `ScanError`
/// at the first thing that isn't exactly what describe writes.
#[pyclass(module = "tcsxtce._native")]
pub struct Scanner {
    /// The text, as UTF-8.
    text: Vec<u8>,
    /// Where reading has got to, in bytes from the start.
    pos: usize,
}

impl Scanner {
    /// Runs a step of the Rust scanner.
    ///
    /// # Arguments
    ///
    /// * `op` - The step.
    ///
    /// # Returns
    ///
    /// What the step gives.
    ///
    /// # Errors
    ///
    /// `ScanError` if it meets an error.
    fn run<'n, T>(
        &mut self,
        op: impl for<'t> FnOnce(&mut Rust<'t, 'n>) -> T,
    ) -> PyResult<T> {
        let mut s = Rust::resume(&self.text, self.pos, None);
        let v = op(&mut s);
        if let Some(e) = s.error() {
            return Err(raise(e));
        }
        self.pos = s.pos();
        Ok(v)
    }
}

#[pymethods]
impl Scanner {
    /// Makes a scanner at the start of a text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, as describe() wrote it.
    ///
    /// # Returns
    ///
    /// The scanner.
    #[new]
    fn new(text: &str) -> Self {
        Self {
            text: text.as_bytes().to_vec(),
            pos: 0,
        }
    }

    /// Ends the scan: refuses text after the value.
    ///
    /// # Errors
    ///
    /// `ScanError` if any text is left.
    fn finish(&self) -> PyResult<()> {
        Rust::resume(&self.text, self.pos, None)
            .finish()
            .map_err(|e| raise(&e))
    }

    /// Reads an exact text, such as a packet's name and `{`.
    ///
    /// # Arguments
    ///
    /// * `lit`   - The text.
    /// * `field` - The field it begins or ends, or "".
    ///
    /// # Errors
    ///
    /// `ScanError` if it isn't there.
    fn lit(&mut self, lit: &str, field: &str) -> PyResult<()> {
        self.run(|s| {
            s.lit(lit, field);
        })
    }

    /// Reads `none`, an absent optional value's text, if it is there.
    ///
    /// # Returns
    ///
    /// True if it was read; false, reading nothing, if something else is.
    fn none(&mut self) -> PyResult<bool> {
        self.run(|s| s.none())
    }

    /// Reads an integer from `lo` to `hi`, as describe writes it.
    ///
    /// # Arguments
    ///
    /// * `field` - The field.
    /// * `lo`    - The least value the field holds.
    /// * `hi`    - The greatest.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// `ScanError` if it isn't one.
    fn int<'py>(
        &mut self,
        py: Python<'py>,
        field: &str,
        lo: i128,
        hi: u128,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (neg, m) =
            self.run(|s| s.integer(field, lo, hi))?.unwrap_or_default();
        whole(py, neg, m)
    }

    /// Reads a float as describe writes it.
    ///
    /// # Arguments
    ///
    /// * `field` - The field.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// `ScanError` if it isn't one.
    fn float(&mut self, field: &str) -> PyResult<f64> {
        self.run(|s| s.float(field))
    }

    /// Reads `true` or `false`.
    ///
    /// # Arguments
    ///
    /// * `field` - The field.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// `ScanError` if it is neither.
    fn boolean(&mut self, field: &str) -> PyResult<bool> {
        self.run(|s| s.boolean(field))
    }

    /// Reads a string in double quotes, as describe writes it.
    ///
    /// # Arguments
    ///
    /// * `field` - The field.
    ///
    /// # Returns
    ///
    /// The string.
    ///
    /// # Errors
    ///
    /// `ScanError` if it isn't one.
    fn string(&mut self, field: &str) -> PyResult<String> {
        self.run(|s| s.string(field))
    }

    /// Reads bytes as describe writes them, `0x` and two lower-case hex
    /// digits a byte.
    ///
    /// # Arguments
    ///
    /// * `field` - The field.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `ScanError` if they aren't.
    fn bytes<'py>(
        &mut self,
        py: Python<'py>,
        field: &str,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let b = self.run(|s| s.bytes(field))?;
        Ok(PyBytes::new(py, &b))
    }

    /// Steps through an array's elements, after its `[`: call it before
    /// each one, with how many have been read. It reads the `, ` before
    /// every element but the first, and the `]` at the end.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many elements have been read.
    /// * `field` - The field.
    ///
    /// # Returns
    ///
    /// True if an element follows; false at the `]`, which it has read.
    ///
    /// # Errors
    ///
    /// `ScanError` if neither `, ` nor `]` is there.
    fn next(&mut self, n: usize, field: &str) -> PyResult<bool> {
        self.run(|s| s.next(n, usize::MAX, field))
    }

    /// Reads a value of an enumeration: a label, with its value in
    /// parentheses where it names several, or a number from `lo` to `hi`
    /// no label names.
    ///
    /// # Arguments
    ///
    /// * `py`     - The interpreter, held.
    /// * `field`  - The field.
    /// * `ty`     - The enumeration's name.
    /// * `labels` - (label, first value, last value) for each label, in
    ///              the order the enumeration lists them.
    /// * `lo`     - The least number the field holds.
    /// * `hi`     - The greatest.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// `ScanError` if it is neither, or a number a label names.
    fn enumerated<'py>(
        &mut self,
        py: Python<'py>,
        field: &str,
        ty: &str,
        labels: &Bound<'py, PyAny>,
        lo: i128,
        hi: u128,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ls = labels_of(labels)?;
        let got = self.run(|s| match s.label(field, ty, &ls) {
            Some(v) => Some((v < 0, u128::from(v.unsigned_abs()))),
            None => s.integer(field, lo, hi),
        })?;
        let (neg, m) = got.unwrap_or_default();
        whole(py, neg, m)
    }

    /// Finds which packet of a kind the text describes, from the name
    /// before its `{`, without reading it.
    ///
    /// # Arguments
    ///
    /// * `kind`  - The kind's name.
    /// * `names` - The names of its packets.
    ///
    /// # Returns
    ///
    /// The index of the name.
    ///
    /// # Errors
    ///
    /// `ScanError` if it names none of them.
    fn packet(&mut self, kind: &str, names: Vec<String>) -> PyResult<usize> {
        let i =
            self.run(|s| s.packet(kind, names.iter().map(|n| n.as_bytes())))?;
        Ok(i.unwrap_or_default())
    }
}

/// Makes a Python integer of a sign and a magnitude.
///
/// # Arguments
///
/// * `py`  - The Python interpreter.
/// * `neg` - Whether it is negative.
/// * `m`   - Its magnitude, at most 2^127 when negative.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// Fails if Python can't make it.
fn whole(py: Python<'_>, neg: bool, m: u128) -> PyResult<Bound<'_, PyAny>> {
    let v = if neg {
        let Ok(v) = 0i128.wrapping_sub_unsigned(m).into_pyobject(py);
        v.into_any()
    } else {
        let Ok(v) = m.into_pyobject(py);
        v.into_any()
    };
    Ok(v)
}

/// Writes an enumeration value as every runtime describes it: its label;
/// its label and the value in parentheses where the label names several;
/// or its number.
///
/// # Arguments
///
/// * `v`      - The value, an integer.
/// * `labels` - (label, first value, last value) for each label.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// `TypeError` if the labels are malformed or `v` isn't an integer.
pub(crate) fn describe_enum(
    v: &Bound<'_, PyAny>,
    labels: &Bound<'_, PyAny>,
) -> PyResult<String> {
    let ls = labels_of(labels)?;
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = match (v.extract::<i128>(), v.extract::<u128>()) {
        (Ok(x), _) => scan::describe_enum(&ls, x, &mut out),
        (_, Ok(x)) => scan::describe_enum(&ls, x, &mut out),
        // Wider than any label: its number.
        _ => {
            out = v.str()?.to_string();
            Ok(())
        }
    };
    Ok(out)
}

/// Adds the class and the exception to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Scanner>()?;
    m.add("ScanError", m.py().get_type::<ScanError>())?;
    Ok(())
}
