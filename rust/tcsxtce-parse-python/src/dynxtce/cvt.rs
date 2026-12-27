//! The current value table (CVT), `tcsxtce_parse::dynxtce::Cvt`, for
//! Python: the `Cvt` and `Entry` classes, and what the `Mission` methods
//! that make a table and decode or encode reading one do
//! (`docs/cvt-design.rst`). A thin layer that does nothing the Rust table
//! doesn't: values pass as Python's own, as `Store.get` gives them, and a
//! table's refusals are raised as the module's other failures are.

use std::sync::Arc;

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use tcsxtce_parse::dynxtce as xd;
use tcsxtce_parse::setting::Spelling;
use xd::{CvtError, CvtLook, Datum};

use super::{
    datum, not_yet_encoded, py_node, to_py, Node, PacketError, Scratch,
    SetError, Slot, UnsupportedError, FOREIGN,
};

/// A current value table: the latest value of every slot of a mission,
/// with what recorded it and when. Any number of threads may use it at
/// once.
#[pyclass(frozen, module = "tcsxtce_parse.dynxtce")]
pub struct Cvt {
    /// The table.
    pub(super) t: xd::Cvt,
    /// Its mission, which checks the handles given and names its slots
    /// in messages.
    pub(super) m: Arc<xd::Mission>,
}

/// One slot's entry, read from a table: its value, raw value and record,
/// as one state of the table.
#[pyclass(frozen, get_all, module = "tcsxtce_parse.dynxtce")]
pub struct Entry {
    /// The engineering (calibrated) value, as `Store.get` gives it;
    /// `None` while the state is `"unset"`.
    value: Option<Py<PyAny>>,
    /// The raw value, as `Store.get_raw` gives it: `None` if there is
    /// none, `NOT_YET_ENCODED` for one only encoding works out.
    raw: Option<Py<PyAny>>,
    /// Whether the slot holds a value, and of which kind: `"unset"`,
    /// `"initial"` (its initialValue) or `"recorded"`.
    state: &'static str,
    /// What recorded the value: `None` unless the state is `"recorded"`,
    /// else `"packet"`, `"data_source"`, `"operator"` or `"restore"`.
    origin: Option<&'static str>,
    /// The container or meta-command of a packet's value; `None`
    /// otherwise.
    node: Option<Node>,
    /// The time the value was recorded with, in the nanoseconds from an
    /// epoch the program chose that it gave; `None` unless the state is
    /// `"recorded"`.
    time: Option<i64>,
    /// What the value's ValidityCondition gave: `"unjudged"`, `"valid"`
    /// or `"invalid"`.
    validity: &'static str,
    /// How many values the slot has recorded: 0 while it is unset or
    /// holds its initialValue, one more with each value recorded.
    sequence: u64,
}

/// Gives the Python exception of a table's refusal, its message naming
/// the slot it is about.
///
/// # Arguments
///
/// * `m` - The table's mission.
/// * `e` - The refusal.
///
/// # Returns
///
/// `ValueError` for a handle of another mission, a scratch with no
/// packet, an earlier value the table doesn't keep, or bytes that aren't
/// a save of the mission's table; `SetError` for a value, origin or
/// `readOnly` slot a set can't take; `PacketError` for a packet the
/// table refuses to record, `UnsupportedError` where recording it is not
/// yet supported; `RuntimeError` for a poisoned table.
pub(super) fn cvt_error(m: &xd::Mission, e: &CvtError) -> PyErr {
    let mut text = String::new();
    // Writing to a String can't fail.
    let _ = m.write_cvt_error_as(e, Spelling::Python, &mut text);
    match e {
        CvtError::Foreign => PyValueError::new_err(FOREIGN),
        CvtError::Set { .. }
        | CvtError::Origin { .. }
        | CvtError::ReadOnly { .. } => SetError::new_err(text),
        CvtError::HeldTwice { unbuilt: true, .. } => {
            UnsupportedError::new_err(text)
        }
        CvtError::HeldTwice { .. } => PacketError::new_err(text),
        CvtError::Poisoned => PyRuntimeError::new_err(text),
        _ => PyValueError::new_err(text),
    }
}

/// Gives the Rust handle of a slot of a table's mission.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The Python handle.
///
/// # Returns
///
/// The Rust handle.
///
/// # Errors
///
/// `ValueError`, if it isn't the mission's.
fn slot_of(m: &xd::Mission, h: &Slot) -> PyResult<xd::SlotId> {
    m.slot_from_raw(h.mission, h.index)
        .ok_or_else(|| PyValueError::new_err(FOREIGN))
}

/// Gives a value of a slot as Python's, an enumeration's as its label.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `m`  - The mission.
/// * `h`  - The slot.
/// * `d`  - The value.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// Fails if Python can't make it.
fn value_py(
    py: Python<'_>,
    m: &xd::Mission,
    h: xd::SlotId,
    d: Datum<'_>,
) -> PyResult<Py<PyAny>> {
    match d {
        Datum::Enum(v) => to_py(py, d, m.slot_type(h).label(v)),
        d => to_py(py, d, None),
    }
}

/// Gives an entry as Python's.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `m`  - The mission.
/// * `h`  - The slot.
/// * `e`  - The entry.
///
/// # Returns
///
/// The entry.
///
/// # Errors
///
/// Fails if Python can't make a value.
fn entry_py(
    py: Python<'_>,
    m: &xd::Mission,
    h: xd::SlotId,
    e: &xd::Entry<'_>,
) -> PyResult<Entry> {
    let value = e.value.map(|d| value_py(py, m, h, d)).transpose()?;
    let raw = match e.raw {
        xd::RawValue::NotYetEncoded => Some(not_yet_encoded(py)?.into_any()),
        r => match r.value() {
            // The raw value of an enumeration is its number.
            Some(Datum::Enum(v)) => Some(to_py(py, Datum::Int(v), None)?),
            Some(d) => Some(to_py(py, d, None)?),
            None => None,
        },
    };
    let (origin, node) = match e.origin {
        Some(xd::Origin::Packet(n)) => (Some("packet"), Some(py_node(n))),
        Some(xd::Origin::DataSource) => (Some("data_source"), None),
        Some(xd::Origin::Operator) => (Some("operator"), None),
        Some(xd::Origin::Restore) => (Some("restore"), None),
        // None, or an origin newer than this interface.
        _ => (None, None),
    };
    Ok(Entry {
        value,
        raw,
        state: match e.state {
            xd::State::Initial => "initial",
            xd::State::Recorded => "recorded",
            _ => "unset",
        },
        origin,
        node,
        time: e.time.map(|xd::Time(t)| t),
        validity: match e.validity {
            xd::Validity::Valid => "valid",
            xd::Validity::Invalid => "invalid",
            _ => "unjudged",
        },
        sequence: e.sequence,
    })
}

#[pymethods]
impl Entry {
    /// Shows the entry, for debugging.
    ///
    /// # Arguments
    ///
    /// * `py` - The Python interpreter.
    ///
    /// # Returns
    ///
    /// Its fields, as a constructor's keywords would give them.
    ///
    /// # Errors
    ///
    /// Fails if Python can't show a value.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let show = |v: &Option<Py<PyAny>>| -> PyResult<String> {
            match v {
                Some(v) => Ok(v.bind(py).repr()?.to_string()),
                None => Ok("None".to_owned()),
            }
        };
        Ok(format!(
            "Entry(value={}, raw={}, state={:?}, origin={:?}, time={:?}, \
             validity={:?}, sequence={})",
            show(&self.value)?,
            show(&self.raw)?,
            self.state,
            self.origin,
            self.time,
            self.validity,
            self.sequence
        ))
    }
}

#[pymethods]
impl Cvt {
    /// Gives a slot's entry, as one state of the table.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The entry.
    ///
    /// # Errors
    ///
    /// `ValueError` for another mission's slot; `RuntimeError` for a
    /// poisoned table.
    fn entry(&self, py: Python<'_>, slot: &Slot) -> PyResult<Entry> {
        let h = slot_of(&self.m, slot)?;
        let read = self.t.read().map_err(|e| cvt_error(&self.m, &e))?;
        let e = read.entry(h).map_err(|e| cvt_error(&self.m, &e))?;
        entry_py(py, &self.m, h, &e)
    }

    /// Gives a value recorded before a slot's latest, from the slot's ring
    /// of earlier values: what a negative instance reads.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    /// * `back` - How many values before the latest: 1 for the one
    ///            before it.
    ///
    /// # Returns
    ///
    /// The entry; one in state `"unset"` while fewer values than that have
    /// come.
    ///
    /// # Errors
    ///
    /// `ValueError` for another mission's slot, or for more values back
    /// than the table keeps of the slot, or 0.
    fn earlier(
        &self,
        py: Python<'_>,
        slot: &Slot,
        back: u32,
    ) -> PyResult<Entry> {
        let h = slot_of(&self.m, slot)?;
        let read = self.t.read().map_err(|e| cvt_error(&self.m, &e))?;
        let e = read.earlier(h, back).map_err(|e| cvt_error(&self.m, &e))?;
        entry_py(py, &self.m, h, &e)
    }

    /// Records the values of the packet last unpacked into a scratch, all
    /// at once: each slot the packet set gets the packet's value, origin
    /// `"packet"`, the time given, and one more in its sequence.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    /// * `time`    - The time to record the values with, in nanoseconds
    ///               from an epoch the program chooses.
    ///
    /// # Errors
    ///
    /// `ValueError` for another mission's scratch or one with no packet
    /// decoded whole; `PacketError` or `UnsupportedError` for a packet
    /// holding a parameter conditions read from the table more than once.
    /// The table is unchanged after an error.
    fn commit(&self, scratch: &Scratch, time: i64) -> PyResult<()> {
        self.t
            .commit(&scratch.s, xd::Time(time))
            .map_err(|e| cvt_error(&self.m, &e))
    }

    /// Records a value the program gives for a slot: the value, the
    /// origin and time given, and one more in its sequence. Its raw value
    /// is as `Store.set` leaves it: the value itself where its type has
    /// no calibrator, and none until something encodes it for a
    /// calibrated value or a time.
    ///
    /// # Arguments
    ///
    /// * `slot`   - The slot.
    /// * `value`  - The value, as `Store.set` takes it.
    /// * `time`   - The time to record it with.
    /// * `origin` - What gives it: `"operator"` or `"data_source"`, the
    ///              one that may set a `readOnly` parameter.
    ///
    /// # Errors
    ///
    /// `ValueError` for another mission's slot or an origin that is
    /// neither; `TypeError` for a value of another kind; `SetError` for a
    /// value the slot can't hold, or a `readOnly` parameter set as an
    /// operator. The table is unchanged after an error.
    #[pyo3(signature = (slot, value, time, origin = "operator"))]
    fn set(
        &self,
        slot: &Slot,
        value: &Bound<'_, PyAny>,
        time: i64,
        origin: &str,
    ) -> PyResult<()> {
        let h = slot_of(&self.m, slot)?;
        let by = match origin {
            "data_source" => xd::Origin::DataSource,
            "operator" => xd::Origin::Operator,
            other => {
                return Err(PyValueError::new_err(format!(
                    "origin {other:?} isn't one a value can be set with: \
                     give \"operator\" or \"data_source\""
                )))
            }
        };
        let (mut w, mut t, mut b) = (None, String::new(), Vec::new());
        let ty = self.m.slot_type(h);
        let d = datum(&ty, value, false, &mut w, &mut t, &mut b)?;
        self.t
            .set(h, d, xd::Time(time), by)
            .map_err(|e| cvt_error(&self.m, &e))
    }

    /// Gives the most bytes a save of the table takes.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn save_size(&self) -> usize {
        self.t.save_size()
    }

    /// Saves the table's persistent values, as one state of the table,
    /// for `Mission.cvt_restored` to read back: every entry of a
    /// parameter whose `persistence` isn't false, with its record, and the
    /// mission's digest.
    ///
    /// # Arguments
    ///
    /// * `py` - The Python interpreter.
    ///
    /// # Returns
    ///
    /// The save.
    ///
    /// # Errors
    ///
    /// `RuntimeError` for a poisoned table.
    fn save<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let mut buf = vec![0u8; self.t.save_size()];
        let n = self
            .t
            .save_into(&mut buf)
            .map_err(|e| cvt_error(&self.m, &e))?;
        Ok(PyBytes::new(py, &buf[..n]))
    }
}
