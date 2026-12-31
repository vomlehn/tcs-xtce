//! `tcsxtce_parse._native.dynxtce`: the run-time codec,
//! `tcsxtce_parse::dynxtce`, for Python, which `tcsxtce_parse.dynxtce`
//! gives. A thin layer that does nothing the Rust codec doesn't: values
//! pass as Python's own, the functions a mission's algorithms need are any
//! Python callable, and failures are raised.

use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use pyo3::create_exception;
use pyo3::exceptions::{
    PyException, PyLookupError, PyRuntimeError, PyTypeError, PyValueError,
};
use pyo3::prelude::*;
use pyo3::sync::MutexExt;
use pyo3::types::{PyBytes, PyDict, PyList};

use tcsxtce_parse::dynxtce as xd;
use tcsxtce_parse::packet::{self, HookAnswer};
use tcsxtce_parse::setting::{render, Mention, Role, Setting, Spelling};
use xd::{Algorithm, Datum};

mod commanding;
mod cvt;
mod metadata;
mod node_meta;

create_exception!(
    dynxtce,
    PacketError,
    PyException,
    "A packet that doesn't decode or encode."
);
create_exception!(
    dynxtce,
    UnsupportedError,
    PacketError,
    "A packet that uses what the codec doesn't run yet."
);
create_exception!(
    dynxtce,
    InvalidError,
    PyValueError,
    "Documents with an issue in them, which no option skips."
);
create_exception!(
    dynxtce,
    SetError,
    PyValueError,
    "A value that can't be given to a slot."
);

thread_local! {
    /// The first exception a Python function supplied for an algorithm
    /// raised during the codec's current call, raised when it returns.
    static PENDING: RefCell<Option<PyErr>> = const { RefCell::new(None) };
}

/// Keeps an exception a supplied function raised, to raise later.
///
/// # Arguments
///
/// * `e` - The exception.
fn keep(e: PyErr) {
    PENDING.with(|p| {
        let mut p = p.borrow_mut();
        if p.is_none() {
            *p = Some(e);
        }
    });
}

/// Raises an exception a supplied function raised, if one did.
///
/// # Returns
///
/// Nothing.
///
/// # Errors
///
/// The exception.
fn raise_kept() -> PyResult<()> {
    match PENDING.with(|p| p.borrow_mut().take()) {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Gives the Python exception of a failure to pack or unpack.
///
/// # Arguments
///
/// * `m` - The mission, which names the error's field.
/// * `e` - The failure.
///
/// # Returns
///
/// The exception, or the one a supplied function raised if one did.
fn run_error(m: &xd::Mission, e: xd::RunError) -> PyErr {
    run_error_in(m, e, None)
}

/// Gives the Python exception of a failure to pack or unpack, its message
/// showing a string or binary value it is about from where it is kept.
///
/// # Arguments
///
/// * `m`    - The mission, which names the error's field.
/// * `e`    - The failure.
/// * `from` - The store packing read or the scratch unpacking filled.
///
/// # Returns
///
/// The exception, or the one a supplied function raised if one did.
fn run_error_in(
    m: &xd::Mission,
    e: xd::RunError,
    from: Option<xd::Source<'_>>,
) -> PyErr {
    if let Some(k) = PENDING.with(|p| p.borrow_mut().take()) {
        return k;
    }
    match e {
        xd::RunError::Unsupported(w) => UnsupportedError::new_err(
            m.reason_as(w, Spelling::Python).to_string(),
        ),
        xd::RunError::Foreign => {
            PyValueError::new_err("a handle of another mission")
        }
        e => PacketError::new_err(match from {
            Some(from) => m.describe_in_as(&e, from, Spelling::Python),
            None => m.describe_as(&e, Spelling::Python),
        }),
    }
}

/// Gives the Python value of an algorithm's output.
///
/// # Arguments
///
/// * `py`   - The Python interpreter.
/// * `name` - The output's name, which the error of one that failed names.
/// * `d`    - The output.
///
/// # Returns
///
/// None, a float, an int, an enumeration's label, a bool, or, for one
/// that failed, the `PacketError` that says why.
///
/// # Errors
///
/// Fails only if Python can't make the value.
fn output_py<'py>(
    py: Python<'py>,
    name: &str,
    d: xd::Derived<'_>,
) -> PyResult<Bound<'py, PyAny>> {
    use xd::{Derived as D, OutputError as E};
    Ok(match d {
        D::Float(x) => x.into_pyobject(py)?.into_any(),
        D::Int(i) => i.into_pyobject(py)?.into_any(),
        D::Enum(_, l) => l.into_pyobject(py)?.into_any(),
        D::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        D::Failed(e) => {
            let why = match e {
                E::InvalidValue => {
                    ", rounded, is one that no label of its output parameter's \
                     enumeration lists"
                }
                E::Calibration => {
                    " is one its output parameter type's calibrator gives \
                     no value for"
                }
                E::Undefined => {
                    " is computed with an operation XTCE leaves undefined, \
                     such as / by 0 (undefined 47); --resolve-open \
                     undefined-arithmetic:float-result gives the \
                     floating-point result instead"
                }
                _ => {
                    ", rounded, is outside the range of its output parameter's \
                     integer type"
                }
            };
            let m = format!(
                "algorithm output {name}: the algorithm's value{why} ({})",
                e.kind()
            );
            PacketError::new_err(m).value(py).clone().into_any()
        }
        _ => py.None().into_bound(py),
    })
}

/// Gives the Python exception of a value that couldn't be set or
/// encoded: the one an application's function raised, if it raised one.
///
/// # Arguments
///
/// * `e` - The codec's error.
///
/// # Returns
///
/// The exception.
fn set_error(e: xd::SetError) -> PyErr {
    if let Some(k) = PENDING.with(|p| p.borrow_mut().take()) {
        return k;
    }
    match e {
        xd::SetError::Foreign => {
            PyValueError::new_err("a handle of another mission")
        }
        e => SetError::new_err(e.to_string()),
    }
}

/// Gives the Python exception of a lookup that found nothing.
///
/// # Arguments
///
/// * `e` - The failure.
///
/// # Returns
///
/// A `LookupError`.
fn lookup_error(e: xd::LookupError) -> PyErr {
    PyLookupError::new_err(e.render(Spelling::Python))
}

/// One thing reading a mission found wrong, and where it is: an item of
/// the `issues` of the exception reading raises.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    /// The document it is in, by its place in the order given, from 0,
    /// or `None` for an issue in no one document.
    #[pyo3(get)]
    document: Option<usize>,
    /// The name of the file it is in: the document's own, or that of a
    /// file an `xi:include` put in place; `None` with no document.
    #[pyo3(get)]
    name: Option<String>,
    /// The line it is on, from 1, or `None` where it isn't on one.
    #[pyo3(get)]
    line: Option<usize>,
    /// The column, from 1, counted in characters, or `None` where it
    /// isn't on a line.
    #[pyo3(get)]
    column: Option<usize>,
    /// What is wrong, without where, naming each setting by this
    /// bridge's argument, such as `resolve_open=["xinclude:xml"]`.
    #[pyo3(get)]
    message: String,
    /// The settings the message names, in its order, each a tuple:
    /// `"relaxes"` for one that would relax the refusal, or `"in-force"`
    /// for one whose reading led to it; the setting, as `Mission`'s
    /// argument (`resolve_open`, `match_implementation`, `leap_seconds`)
    /// or the Rust library's (`allow_behaviour`); and its value, such as
    /// `"xinclude:xml"`, or `None` where the message gives none.
    #[pyo3(get)]
    settings: Vec<(&'static str, &'static str, Option<String>)>,
    /// What it says, with where: `NAME: LINE:COLUMN: MESSAGE`.
    text: String,
}

#[pymethods]
impl Issue {
    /// Gives what the issue says, with where it is.
    ///
    /// # Returns
    ///
    /// `NAME: LINE:COLUMN: MESSAGE`, with as much of the place as is
    /// known.
    fn __str__(&self) -> String {
        self.text.clone()
    }

    /// Gives the issue as Python writes it back.
    ///
    /// # Returns
    ///
    /// `Issue(...)` with its fields.
    fn __repr__(&self) -> String {
        format!(
            "Issue(document={}, name={}, line={}, column={}, message={:?})",
            opt(self.document),
            self.name
                .as_deref()
                .map_or("None".into(), |n| format!("{n:?}")),
            opt(self.line),
            opt(self.column),
            self.message
        )
    }
}

/// Writes a number that may be absent as Python does.
///
/// # Arguments
///
/// * `n` - The number, or `None`.
///
/// # Returns
///
/// It, or `None`.
fn opt(n: Option<usize>) -> String {
    n.map_or_else(|| "None".to_string(), |n| n.to_string())
}

/// Gives an issue to Python.
///
/// # Arguments
///
/// * `i` - The issue.
///
/// # Returns
///
/// It.
fn py_issue(i: &xd::Issue) -> Issue {
    let at = i.location.as_ref();
    let pos = at.and_then(|l| l.position);
    Issue {
        document: at.map(|l| l.document),
        name: at.map(|l| l.name.as_str().to_string()),
        line: pos.map(|p| p.line),
        // A column of 0 is a line alone: no column, None to Python.
        column: pos.and_then(|p| (p.column > 0).then_some(p.column)),
        message: render(&i.message, Spelling::Python),
        settings: i.settings().map(py_setting).collect(),
        text: i.render(Spelling::Python),
    }
}

/// Gives a setting an issue names to Python, as [`Issue`]'s `settings`
/// holds it.
///
/// # Arguments
///
/// * `m` - The setting, and what part it has.
///
/// # Returns
///
/// Its part, its name and its value.
fn py_setting(m: Mention<'_>) -> (&'static str, &'static str, Option<String>) {
    let role = match m.role {
        Role::Relaxes => "relaxes",
        _ => "in-force",
    };
    let (name, value) = match m.setting {
        Setting::AllowBehaviour { kind } => {
            ("allow_behaviour", kind.map(|k| k.name().to_string()))
        }
        Setting::DynamicAllocations => ("dynamic_allocations", None),
        Setting::HistoryDepth => ("history_depth", None),
        Setting::LeapSeconds => ("leap_seconds", None),
        Setting::SchemaDir => ("schema_dir", None),
        Setting::SessionRoom => ("session_room", None),
        Setting::MatchImplementation {
            departure,
            implementation,
        } => (
            "match_implementation",
            departure
                .zip(implementation)
                .map(|(d, i)| format!("{d}:{i}")),
        ),
        Setting::ResolveOpen { issue, reading } => (
            "resolve_open",
            issue.zip(reading).map(|(i, r)| format!("{i}:{r}")),
        ),
        // A setting added later, which this bridge doesn't name yet.
        _ => ("unknown", None),
    };
    (role, name, value)
}

/// Raises why a mission can't be read, with where: `InvalidError` for an
/// issue in the documents, `ValueError` for the rest, either carrying
/// `document`, `name`, `line` and `column`, its first issue's, and
/// `issues`, a list of every [`Issue`].
///
/// # Arguments
///
/// * `py` - The Python interpreter.
/// * `e`  - Why.
///
/// # Returns
///
/// The exception, to raise.
fn read_error(py: Python<'_>, e: &xd::Error) -> PyErr {
    let err = match e {
        xd::Error::Invalid(_) => {
            InvalidError::new_err(e.render(Spelling::Python))
        }
        _ => PyValueError::new_err(e.render(Spelling::Python)),
    };
    let issues: Vec<Issue> = e.issues().iter().map(py_issue).collect();
    let first = issues.first().cloned();
    let v = err.value(py);
    let set = || -> PyResult<()> {
        v.setattr("document", first.as_ref().and_then(|i| i.document))?;
        v.setattr("name", first.as_ref().and_then(|i| i.name.clone()))?;
        v.setattr("line", first.as_ref().and_then(|i| i.line))?;
        v.setattr("column", first.as_ref().and_then(|i| i.column))?;
        v.setattr("issues", issues)?;
        Ok(())
    };
    match set() {
        Ok(()) => err,
        Err(other) => other,
    }
}

/// A SpaceSystem of a mission.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Space {
    /// The mission's number.
    mission: u64,
    /// Its place in the mission's list.
    index: usize,
}

/// A container or meta-command of a mission.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Node {
    /// The mission's number.
    mission: u64,
    /// Its place in the mission's list.
    index: usize,
}

/// A BlockMetaCommand of a mission.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Block {
    /// The mission's number.
    mission: u64,
    /// Its place in the mission's list of blocks.
    index: usize,
}

/// A named item of a mission, as `Mission.item` looks one up.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Item {
    /// The mission's number.
    mission: u64,
    /// Its place in the mission's list of items.
    index: usize,
}

/// One scalar value of a mission.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Slot {
    /// The mission's number.
    mission: u64,
    /// Its place in the mission's list.
    index: usize,
}

/// A type of a mission: one of the types its slots have.
#[pyclass(frozen, eq, hash, module = "tcsxtce_parse.dynxtce")]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Type {
    /// The mission's number.
    mission: u64,
    /// Its place in the mission's list.
    index: usize,
}

/// Gives a SpaceSystem's Python handle.
///
/// # Arguments
///
/// * `h` - The Rust handle.
///
/// # Returns
///
/// The Python handle.
fn py_space(h: xd::SpaceSystemId) -> Space {
    let (mission, index) = xd::Mission::space_system_raw(h);
    Space { mission, index }
}

/// Gives a node's Python handle.
///
/// # Arguments
///
/// * `h` - The Rust handle.
///
/// # Returns
///
/// The Python handle.
fn py_node(h: xd::NodeId) -> Node {
    let (mission, index) = xd::Mission::node_raw(h);
    Node { mission, index }
}

/// Gives an item's Python handle.
///
/// # Arguments
///
/// * `h` - The Rust handle.
///
/// # Returns
///
/// The Python handle.
fn py_item(h: xd::ItemId) -> Item {
    let (mission, index) = xd::Mission::item_raw(h);
    Item { mission, index }
}

/// Gives a block's Python handle.
///
/// # Arguments
///
/// * `h` - The Rust handle.
///
/// # Returns
///
/// The Python handle.
fn py_block(h: xd::BlockId) -> Block {
    let (mission, index) = xd::Mission::block_raw(h);
    Block { mission, index }
}

/// Gives a slot's Python handle.
///
/// # Arguments
///
/// * `h` - The Rust handle.
///
/// # Returns
///
/// The Python handle.
fn py_slot(h: xd::SlotId) -> Slot {
    let (mission, index) = xd::Mission::slot_raw(h);
    Slot { mission, index }
}

/// The message for a handle that isn't the mission's.
const FOREIGN: &str = "a handle of another mission";

/// The message for storage `value_space` made for another type, or for
/// another mission's.
const WRONG_SPACE: &str = "storage made for another type or mission";

/// A mission, read and resolved, and what it is asked.
#[pyclass(module = "tcsxtce_parse.dynxtce")]
pub struct Mission {
    /// The mission, shared with the streams made from it, each of which
    /// holds it while it lives.
    m: Arc<xd::Mission>,
}

impl Mission {
    /// Unpacks or classifies a packet, reading a current value table.
    ///
    /// # Arguments
    ///
    /// * `node`     - The container or meta-command.
    /// * `data`     - The packet.
    /// * `cvt`      - The table.
    /// * `scratch`  - Where its values go.
    /// * `classify` - Whether to classify rather than unpack.
    ///
    /// # Returns
    ///
    /// The concrete node it is.
    ///
    /// # Errors
    ///
    /// As `unpack_with`'s and `classify_with`'s.
    fn decode_with(
        &self,
        node: &Node,
        data: &[u8],
        cvt: &cvt::Cvt,
        scratch: &mut Scratch,
        classify: bool,
    ) -> PyResult<Node> {
        let n = self.node(node)?;
        let read = cvt.t.read().map_err(|e| cvt::cvt_error(&cvt.m, &e))?;
        let got = if classify {
            self.m.classify_with(n, data, &read, &mut scratch.s)
        } else {
            self.m.unpack_with(n, data, &read, &mut scratch.s)
        };
        let got = got.map_err(|e| {
            let from = xd::Source::Scratch(&scratch.s);
            run_error_in(&self.m, e, Some(from))
        })?;
        raise_kept()?;
        Ok(py_node(got))
    }

    /// Gives the Rust handle of a SpaceSystem.
    ///
    /// # Arguments
    ///
    /// * `h` - The Python handle.
    ///
    /// # Returns
    ///
    /// The Rust handle.
    ///
    /// # Errors
    ///
    /// `ValueError`, if it isn't the mission's.
    fn space(&self, h: &Space) -> PyResult<xd::SpaceSystemId> {
        self.m
            .space_system_from_raw(h.mission, h.index)
            .ok_or_else(|| PyValueError::new_err(FOREIGN))
    }

    /// Gives the Rust handle of a node.
    ///
    /// # Arguments
    ///
    /// * `h` - The Python handle.
    ///
    /// # Returns
    ///
    /// The Rust handle.
    ///
    /// # Errors
    ///
    /// `ValueError`, if it isn't the mission's.
    fn node(&self, h: &Node) -> PyResult<xd::NodeId> {
        self.m
            .node_from_raw(h.mission, h.index)
            .ok_or_else(|| PyValueError::new_err(FOREIGN))
    }

    /// Gives the Rust handle of a block.
    ///
    /// # Arguments
    ///
    /// * `h` - The Python handle.
    ///
    /// # Returns
    ///
    /// The Rust handle.
    ///
    /// # Errors
    ///
    /// `ValueError`, if it isn't the mission's.
    fn block_id(&self, h: &Block) -> PyResult<xd::BlockId> {
        self.m
            .block_from_raw(h.mission, h.index)
            .ok_or_else(|| PyValueError::new_err(FOREIGN))
    }

    /// Gives the Rust handle of an item.
    ///
    /// # Arguments
    ///
    /// * `h` - The Python handle.
    ///
    /// # Returns
    ///
    /// The Rust handle.
    ///
    /// # Errors
    ///
    /// `ValueError`, if it isn't the mission's.
    fn item_id(&self, h: &Item) -> PyResult<xd::ItemId> {
        self.m
            .item_from_raw(h.mission, h.index)
            .ok_or_else(|| PyValueError::new_err(FOREIGN))
    }

    /// Gives the Rust handle of a slot.
    ///
    /// # Arguments
    ///
    /// * `h` - The Python handle.
    ///
    /// # Returns
    ///
    /// The Rust handle.
    ///
    /// # Errors
    ///
    /// `ValueError`, if it isn't the mission's.
    fn slot(&self, h: &Slot) -> PyResult<xd::SlotId> {
        self.m
            .slot_from_raw(h.mission, h.index)
            .ok_or_else(|| PyValueError::new_err(FOREIGN))
    }

    /// Gives the type of a slot, or the type a handle stands for.
    ///
    /// # Arguments
    ///
    /// * `h` - A `Slot` or a `Type`.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle; `TypeError`, for
    /// anything else.
    fn type_of(&self, h: &Bound<'_, PyAny>) -> PyResult<xd::Type> {
        if let Ok(s) = h.cast::<Slot>() {
            return Ok(self.m.slot_type(self.slot(s.get())?));
        }
        if let Ok(t) = h.cast::<Type>() {
            let t = t.get();
            return self
                .m
                .type_from_raw(t.mission, t.index)
                .map(|t| self.m.type_of(t))
                .ok_or_else(|| PyValueError::new_err(FOREIGN));
        }
        Err(PyTypeError::new_err("a Slot or Type"))
    }

    /// Calls a function with storage for encoding or decoding values of a
    /// type: the storage given, locked while the function runs, or, if
    /// none is given, storage made for the call.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `ty`    - The type.
    /// * `space` - Storage `value_space` made, or `None`.
    /// * `f`     - The function.
    ///
    /// # Returns
    ///
    /// What the function gives.
    ///
    /// # Errors
    ///
    /// The function's, or `RuntimeError` if the storage given was left
    /// unusable.
    fn with_space<R>(
        &self,
        py: Python<'_>,
        ty: &xd::Type,
        space: Option<&ValueSpace>,
        f: impl FnOnce(&mut xd::ValueSpace) -> PyResult<R>,
    ) -> PyResult<R> {
        match space {
            Some(s) => f(&mut *s.lock(py)?),
            None => f(&mut self.m.value_space(ty)),
        }
    }

    /// Gives a run of slots as a list.
    ///
    /// # Arguments
    ///
    /// * `s` - The slots.
    ///
    /// # Returns
    ///
    /// Each slot's handle.
    fn slot_list(s: xd::Slots) -> Vec<Slot> {
        s.iter().map(py_slot).collect()
    }
}

/// Calls a Python function the application supplied for an algorithm,
/// keeping any exception it raises.
///
/// # Arguments
///
/// * `f`    - The function.
/// * `call` - Calls it and converts what it gives.
///
/// # Returns
///
/// What it gives, or `None` if it raised.
fn attach<T>(
    f: &Py<PyAny>,
    call: impl FnOnce(&Bound<'_, PyAny>) -> PyResult<T>,
) -> Option<T> {
    Python::attach(|py| match call(f.bind(py)) {
        Ok(x) => Some(x),
        Err(e) => {
            keep(e);
            None
        }
    })
}

/// Gives a custom algorithm's inputs as the keyword arguments of its
/// Python function.
///
/// # Arguments
///
/// * `py` - The interpreter.
/// * `x`  - The inputs.
///
/// # Returns
///
/// Each input by its identifier, as [`xd::Inputs::ident`] gives it,
/// and as [`py_input`] gives it.
///
/// # Errors
///
/// Fails if Python can't make a value.
fn py_inputs<'py>(
    py: Python<'py>,
    x: &xd::Inputs<'_>,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for i in 0..x.len() {
        let key = x.ident(i).unwrap_or_default();
        d.set_item(key, py_input(py, x.view(i))?)?;
    }
    Ok(d)
}

/// Gives one of a custom algorithm's inputs, or an element or member of
/// one, as Python holds it.
///
/// # Arguments
///
/// * `py` - The interpreter.
/// * `v`  - The value, or `None` if it is absent.
///
/// # Returns
///
/// `None` for an absent value, a list for an array, a dict by member
/// name for an aggregate (an absent member is left out), and otherwise
/// what [`to_py`] gives, an enumeration's value as its label.
///
/// # Errors
///
/// Fails if Python can't make a value.
fn py_input(
    py: Python<'_>,
    v: Option<xd::InputView<'_>>,
) -> PyResult<Py<PyAny>> {
    let Some(v) = v else {
        return Ok(py.None());
    };
    if let Some(d) = v.datum() {
        return to_py(py, d, v.label());
    }
    // An aggregate has a member: XTCE's MemberList needs one.
    if v.member_name(0).is_some() {
        let d = PyDict::new(py);
        for k in 0..v.len() {
            if let (Some(n), Some(m)) = (v.member_name(k), v.child(k)) {
                d.set_item(n, py_input(py, Some(m))?)?;
            }
        }
        return Ok(d.into_any().unbind());
    }
    let l = PyList::empty(py);
    for k in 0..v.len() {
        l.append(py_input(py, v.child(k))?)?;
    }
    Ok(l.into_any().unbind())
}

/// Makes the codec's closure for a Python function supplied for an
/// algorithm of a kind.
///
/// # Arguments
///
/// * `kind`  - The kind of function the algorithm needs.
/// * `f`     - The Python function.
/// * `given` - Whether it is given the algorithm's inputs: always for a
///             criterion, CustomAlgorithm or alarm; for the others, when
///             the algorithm's InputSet has inputs.
///
/// # Returns
///
/// The codec's algorithm.
///
/// # Errors
///
/// `ValueError`, for a kind the codec has none of.
fn algorithm(kind: &str, f: Py<PyAny>, given: bool) -> PyResult<Algorithm> {
    Ok(match kind {
        // None, or an exception (kept to raise), is a function that can't
        // answer: a failure the codec reports, never a false.
        "criterion" => Algorithm::criterion(move |x| {
            attach(&f, |g| call_opt::<bool>(g, Some(x), ())).flatten()
        }),
        "algorithm" => Algorithm::outputs(move |x, out| {
            let got = attach(&f, |g| {
                let r = g.call((), Some(&py_inputs(g.py(), x)?))?;
                if r.is_none() {
                    return Ok(None);
                }
                r.extract::<Vec<f64>>().map(Some)
            });
            match got.flatten() {
                Some(v) => {
                    for (o, y) in out.iter_mut().zip(v) {
                        *o = y;
                    }
                    true
                }
                None => false,
            }
        }),
        "alarm" => Algorithm::alarm(move |x| {
            attach(&f, |g| {
                let got = call_opt::<i64>(g, Some(x), ())?;
                got.map(|v| hook_byte(HookAnswer::AlarmLevel, v))
                    .transpose()
            })
            .flatten()
        }),
        // The others are given the inputs as keyword arguments too,
        // when their algorithm has some.
        "checksum" if given => Algorithm::checksum_in(move |x, d, s, e| {
            checksum(&f, Some(x), d, s, e)
        }),
        "checksum" => {
            Algorithm::checksum(move |d, s, e| checksum(&f, None, d, s, e))
        }
        "binary_from" if given => Algorithm::binary_from_in(move |x, b, o| {
            binary_from(&f, Some(x), b, o)
        }),
        "binary_from" => {
            Algorithm::binary_from(move |b, o| binary_from(&f, None, b, o))
        }
        "binary_to" if given => {
            Algorithm::binary_to_in(move |x, b, o| binary_to(&f, Some(x), b, o))
        }
        "binary_to" => {
            Algorithm::binary_to(move |b, o| binary_to(&f, None, b, o))
        }
        "time_from" if given => {
            Algorithm::time_from_in(move |x, b| time_from(&f, Some(x), b))
        }
        "time_from" => Algorithm::time_from(move |b| time_from(&f, None, b)),
        "time_to" if given => {
            Algorithm::time_to_in(move |x, s, o| time_to(&f, Some(x), s, o))
        }
        "time_to" => Algorithm::time_to(move |s, o| time_to(&f, None, s, o)),
        "stream_decode" if given => {
            Algorithm::stream_decode_in(move |x, b, emit| {
                stream_decode(&f, Some(x), b, emit)
            })
        }
        "stream_decode" => Algorithm::stream_decode(move |b, emit| {
            stream_decode(&f, None, b, emit)
        }),
        "bit_invert" if given => {
            Algorithm::bit_invert_in(move |x, b| bit_invert(&f, Some(x), b))
        }
        "bit_invert" => Algorithm::bit_invert(move |b| bit_invert(&f, None, b)),
        k => {
            return Err(PyValueError::new_err(format!(
                "no algorithms of kind {k}"
            )))
        }
    })
}

/// Calls a Python function supplied for an algorithm, with the inputs of
/// one that has them as keyword arguments.
///
/// # Arguments
///
/// * `g`    - The function.
/// * `x`    - The algorithm's inputs, or `None` for one without.
/// * `args` - What it is given first.
///
/// # Returns
///
/// What it returns.
///
/// # Errors
///
/// What it raises, or a failure making the inputs.
fn call_with<'py>(
    g: &Bound<'py, PyAny>,
    x: Option<&xd::Inputs<'_>>,
    args: impl pyo3::call::PyCallArgs<'py>,
) -> PyResult<Bound<'py, PyAny>> {
    match x {
        Some(x) => g.call(args, Some(&py_inputs(g.py(), x)?)),
        None => g.call1(args),
    }
}

/// Calls a Python function supplied for an algorithm, as [`call_with`]
/// does, for what it returns unless it returns None.
///
/// # Arguments
///
/// * `g`    - The function.
/// * `x`    - The algorithm's inputs, or `None` for one without.
/// * `args` - What it is given first.
///
/// # Returns
///
/// What it returns, or `None` if it returned None.
///
/// # Errors
///
/// What it raises, a failure making the inputs, or what it returns not
/// being a `T`.
fn call_opt<'py, T: for<'a> FromPyObject<'a, 'py>>(
    g: &Bound<'py, PyAny>,
    x: Option<&xd::Inputs<'_>>,
    args: impl pyo3::call::PyCallArgs<'py>,
) -> PyResult<Option<T>> {
    let r = call_with(g, x, args)?;
    if r.is_none() {
        return Ok(None);
    }
    r.extract::<T>().map(Some).map_err(Into::into)
}

/// Puts the bytes a Python transform made where the runtime wants them,
/// when they fit; the runtime refuses more than fit.
///
/// # Arguments
///
/// * `made` - The bytes.
/// * `out`  - Where they go.
///
/// # Returns
///
/// How many it made.
fn put_made(made: &[u8], out: &mut [u8]) -> usize {
    if made.len() <= out.len() {
        out[..made.len()].copy_from_slice(made);
    }
    made.len()
}

/// Calls a Python custom checksum.
///
/// # Arguments
///
/// * `f` - The function.
/// * `x` - Its algorithm's inputs, or `None` for one without.
/// * `d` - The packet's bytes.
/// * `s` - The first bit it covers.
/// * `e` - The bit after the last.
///
/// # Returns
///
/// The checksum, or `None` if the function returned None, saying it
/// can't compute it, or raised, its exception kept to raise.
fn checksum(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    d: &[u8],
    s: usize,
    e: usize,
) -> Option<u64> {
    attach(f, |g| {
        call_opt::<u64>(g, x, (PyBytes::new(g.py(), d), s, e))
    })
    .flatten()
}

/// Calls a Python FromBinaryTransformAlgorithm of binary data.
///
/// # Arguments
///
/// * `f`   - The function.
/// * `x`   - Its algorithm's inputs, or `None` for one without.
/// * `b`   - The bytes offered.
/// * `out` - Where the bytes it makes go.
///
/// # Returns
///
/// The bytes it took and those it made, or `None` if it gave none.
fn binary_from(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    b: &[u8],
    out: &mut [u8],
) -> Option<(usize, usize)> {
    let got = attach(f, |g| {
        call_opt::<(usize, Vec<u8>)>(g, x, (PyBytes::new(g.py(), b),))
    });
    let (took, made) = got.flatten()?;
    Some((took, put_made(&made, out)))
}

/// Calls a Python ToBinaryTransformAlgorithm of binary data.
///
/// # Arguments
///
/// * `f`   - The function.
/// * `x`   - Its algorithm's inputs, or `None` for one without.
/// * `b`   - The bytes to encode.
/// * `out` - Where the bytes it makes go.
///
/// # Returns
///
/// The bytes it made, or `None` if it gave none.
fn binary_to(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    b: &[u8],
    out: &mut [u8],
) -> Option<usize> {
    let got =
        attach(f, |g| call_opt::<Vec<u8>>(g, x, (PyBytes::new(g.py(), b),)));
    Some(put_made(&got.flatten()?, out))
}

/// Calls a Python function that decodes a time of a custom encoding.
///
/// # Arguments
///
/// * `f` - The function.
/// * `x` - Its algorithm's inputs, or `None` for one without.
/// * `b` - The bytes offered.
///
/// # Returns
///
/// The bytes it took and the seconds, or `None` if it gave none.
fn time_from(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    b: &[u8],
) -> Option<(usize, f64)> {
    attach(f, |g| {
        call_opt::<(usize, f64)>(g, x, (PyBytes::new(g.py(), b),))
    })
    .flatten()
}

/// Calls a Python function that encodes a time of a custom encoding.
///
/// # Arguments
///
/// * `f`   - The function.
/// * `x`   - Its algorithm's inputs, or `None` for one without.
/// * `s`   - The seconds.
/// * `out` - Where the bytes it makes go.
///
/// # Returns
///
/// The bytes it made, or `None` if it gave none.
fn time_to(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    s: f64,
    out: &mut [u8],
) -> Option<usize> {
    let got = attach(f, |g| call_opt::<Vec<u8>>(g, x, (s,)));
    Some(put_made(&got.flatten()?, out))
}

/// Calls a Python CustomStream's DecodingAlgorithm.
///
/// # Arguments
///
/// * `f`    - The function.
/// * `x`    - Its algorithm's Constants, or `None` for one without.
/// * `b`    - The bytes to decode.
/// * `emit` - Given each piece it decodes.
///
/// # Returns
///
/// True, or false if the function returned None, saying it can't decode
/// the bytes, or raised, its exception kept to raise from the push.
fn stream_decode(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    b: &[u8],
    emit: &mut dyn FnMut(&[u8]),
) -> bool {
    let got = attach(f, |g| {
        let r = call_with(g, x, (PyBytes::new(g.py(), b),))?;
        if r.is_none() {
            return Ok(None);
        }
        if let Ok(one) = r.extract::<Vec<u8>>() {
            return Ok(Some(vec![one]));
        }
        r.extract::<Vec<Vec<u8>>>().map(Some)
    });
    let Some(pieces) = got.flatten() else {
        return false;
    };
    for piece in pieces {
        emit(&piece);
    }
    true
}

/// Calls a Python InvertAlgorithm.
///
/// # Arguments
///
/// * `f`   - The function.
/// * `x`   - Its algorithm's Constants, or `None` for one without.
/// * `bit` - The decoded bit, under `--resolve-open
///           invert-target:decoded-bits`, or the level of the line, under
///           `levels`.
///
/// # Returns
///
/// The bit, or the level, it stands for, which the stream refuses if it
/// is neither 0 nor 1; `None` if the function returned `None`, saying it
/// can't say, or raised, its exception kept to raise from the push. An
/// integer too large or too small for a byte is kept as a `ValueError`.
fn bit_invert(
    f: &Py<PyAny>,
    x: Option<&xd::Inputs<'_>>,
    bit: u8,
) -> Option<u8> {
    attach(f, |g| {
        let got = call_with(g, x, (bit,))?;
        if got.is_none() {
            return Ok(None);
        }
        hook_byte(HookAnswer::Invert { given: bit }, got.extract()?).map(Some)
    })
    .flatten()
}

/// Takes an integer a Python function answered as the byte the runtime
/// takes, through the runtime's own check, `packet::hook_byte`.
///
/// # Arguments
///
/// * `of`     - What the function was asked.
/// * `answer` - What it answered.
///
/// # Returns
///
/// The byte.
///
/// # Errors
///
/// `ValueError`, with the runtime's message, for an answer below 0 or
/// above 255.
fn hook_byte(of: HookAnswer, answer: i64) -> PyResult<u8> {
    packet::hook_byte(of, answer)
        .map_err(|w| PyValueError::new_err(w.to_string()))
}

/// Gives a datum as a Python value.
///
/// # Arguments
///
/// * `py`    - The Python interpreter.
/// * `d`     - The datum.
/// * `label` - For an enumeration's value, its label, as
///             `xd::Type::label` gives it.
///
/// # Returns
///
/// An `int`, `float`, `bool`, `str` or `bytes`: an enumeration's value
/// is its label, or its number if no label lists it (which decoding
/// gives only with `--resolve-open unlisted-enum:accept`), a wide
/// integer is an int, and a time is its seconds.
///
/// # Errors
///
/// Fails if Python can't make the value, or the value is of a kind this
/// interface doesn't know.
fn to_py(
    py: Python<'_>,
    d: Datum<'_>,
    label: Option<&str>,
) -> PyResult<Py<PyAny>> {
    use pyo3::IntoPyObjectExt;
    match d {
        Datum::Enum(i) => match label {
            Some(l) => l.into_py_any(py),
            None => i.into_py_any(py),
        },
        Datum::Int(i) => i.into_py_any(py),
        Datum::UInt(u) => u.into_py_any(py),
        Datum::Big(w) => {
            let text = xd::to_big(w).to_string();
            Ok(py.get_type::<pyo3::types::PyInt>().call1((text,))?.unbind())
        }
        Datum::Float(x) | Datum::Time(x) => x.into_py_any(py),
        Datum::Bool(b) => b.into_py_any(py),
        Datum::Str(s) => s.into_py_any(py),
        Datum::Binary(b) => Ok(PyBytes::new(py, b).into_any().unbind()),
        // A kind of value newer than this interface.
        _ => Err(pyo3::exceptions::PyTypeError::new_err(
            "a kind of value this interface doesn't know",
        )),
    }
}

/// The current value of every slot of a mission.
#[pyclass(module = "tcsxtce_parse.dynxtce")]
pub struct Store {
    /// The store.
    s: xd::Store,
    /// Where packing puts its bytes, kept from one packing to the next.
    out: tcsxtce_parse::buffer::Buffer,
    /// The mission, which checks the slots given.
    mission: Py<Mission>,
}

/// A packet decoded and not yet committed.
#[pyclass(module = "tcsxtce_parse.dynxtce")]
pub struct Scratch {
    /// The scratch.
    s: xd::Scratch,
}

/// The alarm state that change ranges and minimum violations count.
#[pyclass(module = "tcsxtce_parse.dynxtce")]
pub struct Monitor {
    /// The monitor.
    m: xd::Monitor,
}

/// What `Store.get_raw` gives for a slot that holds an engineering value
/// whose raw value only encoding works out, a calibrated value's or a
/// time's, set with `Store.set` or holding its initialValue: it has no
/// raw value until a packet holding it is unpacked into the store, or
/// `Store.set_raw` gives it one. The Rust store's
/// `RawValue::NotYetEncoded`. Not a fault, so not an exception: the module's
/// one instance, `NOT_YET_ENCODED`, which is false, as `None` is.
#[pyclass(frozen, module = "tcsxtce_parse.dynxtce")]
pub struct NotYetEncoded;

#[pymethods]
impl NotYetEncoded {
    /// Gives its name.
    ///
    /// # Returns
    ///
    /// `NOT_YET_ENCODED`.
    fn __repr__(&self) -> &'static str {
        "NOT_YET_ENCODED"
    }

    /// Says it is false, as `None`, for no raw value, is.
    ///
    /// # Returns
    ///
    /// False.
    fn __bool__(&self) -> bool {
        false
    }
}

/// The one instance of [`NotYetEncoded`], the module's `NOT_YET_ENCODED`.
static NOT_YET_ENCODED: pyo3::sync::PyOnceLock<Py<NotYetEncoded>> =
    pyo3::sync::PyOnceLock::new();

/// Gives the one instance of [`NotYetEncoded`].
///
/// # Arguments
///
/// * `py` - The Python interpreter.
///
/// # Returns
///
/// It.
///
/// # Errors
///
/// Fails if Python can't make it.
fn not_yet_encoded(py: Python<'_>) -> PyResult<Py<NotYetEncoded>> {
    let u =
        NOT_YET_ENCODED.get_or_try_init(py, || Py::new(py, NotYetEncoded))?;
    Ok(u.clone_ref(py))
}

/// Where a FixedFrameStream's synchronizer stands between the bytes
/// pushed to it, as `Deframer.status` gives it: the runtime's
/// `SyncStatus`, as `tcsxtce.packet.SyncStatus` gives it too.
#[pyclass(frozen, module = "tcsxtce_parse.dynxtce")]
pub struct SyncStatus {
    /// The status.
    s: tcsxtce_parse::packet::SyncStatus,
}

#[pymethods]
impl SyncStatus {
    /// Gives the state it is in, as XTCE's `SyncStrategyType` names it.
    ///
    /// # Returns
    ///
    /// `"Search"`, `"Verify"`, `"Lock"` or `"Check"`.
    #[getter]
    fn state(&self) -> &'static str {
        self.s.state.name()
    }

    /// Gives, in Verify or Check, the good patterns in a row found so
    /// far in that state, not counting the one Search found.
    ///
    /// # Returns
    ///
    /// The count; 0 in Search and Lock.
    #[getter]
    fn good(&self) -> u32 {
        self.s.good
    }

    /// Gives whether AutoInvert has inverted the stream.
    ///
    /// # Returns
    ///
    /// Whether it has.
    #[getter]
    fn inverted(&self) -> bool {
        self.s.inverted
    }

    /// Gives how many times it has entered each state; starting in
    /// Search isn't counted.
    ///
    /// # Returns
    ///
    /// The counts for Search, Verify, Lock and Check, in that order.
    #[getter]
    fn entered(&self) -> (u64, u64, u64, u64) {
        let [a, b, c, d] = self.s.entered;
        (a, b, c, d)
    }

    /// Gives the status as text.
    ///
    /// # Returns
    ///
    /// Its fields, as a constructor's call would give them.
    fn __repr__(&self) -> String {
        let s = &self.s;
        format!(
            "SyncStatus(state='{}', good={}, inverted={}, entered={:?})",
            s.state.name(),
            s.good,
            if s.inverted { "True" } else { "False" },
            self.entered()
        )
    }
}

/// A stream's frame synchronizer, which keeps its mission alive.
#[pyclass(module = "tcsxtce_parse.dynxtce")]
pub struct Deframer {
    /// The synchronizer, with the share of the mission it borrows.
    d: xd::OwnedDeframer,
}

/// Storage for encoding and decoding values of one type, made once by
/// `Mission.value_space` and given to `Mission.encode` and
/// `Mission.decode` as `space`, so that they don't make their own each
/// time. Threads may share it: one call at a time uses it, and the
/// others wait.
#[pyclass(frozen, module = "tcsxtce_parse.dynxtce")]
pub struct ValueSpace {
    /// The storage, locked by the call using it.
    s: Mutex<xd::ValueSpace>,
}

impl ValueSpace {
    /// Locks the storage for a call, letting other Python threads run
    /// while it waits for another call to finish with it.
    ///
    /// # Arguments
    ///
    /// * `py` - The Python interpreter.
    ///
    /// # Returns
    ///
    /// The storage, locked.
    ///
    /// # Errors
    ///
    /// `RuntimeError`, if a call that used it panicked, which may have
    /// left it inconsistent.
    fn lock(
        &self,
        py: Python<'_>,
    ) -> PyResult<std::sync::MutexGuard<'_, xd::ValueSpace>> {
        self.s.lock_py_attached(py).map_err(|_| {
            PyRuntimeError::new_err("a ValueSpace a failed call left unusable")
        })
    }
}

#[pymethods]
impl Deframer {
    /// Takes a stream's next bytes.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `data` - The bytes, in the order they arrive.
    ///
    /// # Returns
    ///
    /// The frames they complete, each as bytes.
    ///
    /// # Errors
    ///
    /// What a supplied function raised; `PacketError`, naming the
    /// stream and its InvertAlgorithm, when the InvertAlgorithm of the
    /// stream, or of one its input comes from, returns None or answers
    /// neither 0 nor 1; `PacketError` `FrameOutsideLock`, naming the
    /// stream and the state, when under `--resolve-open
    /// frames-given:reject` the bytes complete a frame of one of them
    /// whose pattern was found outside Lock; `PacketError`
    /// `FrameTooLong`, naming the stream, when under `--resolve-open
    /// frame-too-long:reject` they complete a frame of one of them longer
    /// than the largest container it holds; or `PacketError`
    /// `DecodeFailed`, naming the stream and its DecodingAlgorithm, when
    /// the DecodingAlgorithm of such a CustomStream returns None, saying
    /// it can't decode the bytes it was given. Each leaves the stream as
    /// it was before the call: none of the bytes are taken, and they may
    /// be pushed again.
    fn push<'py>(
        &mut self,
        py: Python<'py>,
        data: &[u8],
    ) -> PyResult<Bound<'py, PyList>> {
        let mut frames = Vec::new();
        // A function that raised leaves the stream as it was before the
        // call, rather than with the state its stand-in left.
        let got = self.d.push_or_restore(
            data,
            |f| frames.push(f.to_vec()),
            || PENDING.with(|p| p.borrow().is_some()),
        );
        raise_kept()?;
        if let Err(e) = got {
            return Err(PacketError::new_err(
                self.d.describe(&e, Spelling::Python),
            ));
        }
        let list = PyList::empty(py);
        for f in frames {
            list.append(PyBytes::new(py, &f))?;
        }
        Ok(list)
    }

    /// Gives where the synchronizer of the stream, or of one its input
    /// comes from, stands: its state, how far Verify or Check has got,
    /// whether AutoInvert has inverted the stream, and how many times it
    /// has entered each state.
    ///
    /// # Arguments
    ///
    /// * `depth` - Which stream: 0 for this one, 1 for the one its input
    ///             comes from, 2 for that one's, and so on.
    ///
    /// # Returns
    ///
    /// The status, or None where there is no stream that deep or it has
    /// no sync states (a VariableFrameStream or a CustomStream).
    #[pyo3(signature = (depth = 0))]
    fn status(&self, depth: usize) -> Option<SyncStatus> {
        self.d.sync_status(depth).map(|s| SyncStatus { s })
    }
}

#[pymethods]
impl Mission {
    /// Reads and resolves a mission from its documents.
    ///
    /// # Arguments
    ///
    /// * `py`                   - The Python interpreter.
    /// * `docs`                 - Each document's text, as `bytes` or
    ///                            `str`, in the order they build on one
    ///                            another.
    /// * `resolve_open`         - `--resolve-open` values, each a
    ///                            comma-separated list of
    ///                            `issue:resolution`, read in order, the
    ///                            last for an issue winning; an empty
    ///                            value or item is refused; or `None` for
    ///                            the defaults.
    /// * `match_implementation` - `--match-implementation` values, each a
    ///                            comma-separated list of
    ///                            `departure:implementation`, or `None` for
    ///                            none; keyword-only.
    /// * `allow_behaviour`      - `--allow-behaviour` values, each a
    ///                            comma-separated list of kinds of
    ///                            behaviour, or `all`, or `None` for none;
    ///                            keyword-only.
    /// * `dynamic_allocations`  - Whether values whose size has no largest
    ///                            value may make the core codec allocate
    ///                            while it runs; keyword-only.
    /// * `leap_seconds`         - The text of a leap-seconds.list, as the
    ///                            IERS, NIST and IANA publish it, to convert
    ///                            dates and times written for times counted
    ///                            from the TAI, GPS or J2000 epochs with, or
    ///                            `None` for the table built in;
    ///                            keyword-only.
    /// * `names`                - The name messages give each document,
    ///                            such as its file's path, one for each,
    ///                            in the same order, or `None` to name
    ///                            them `document 1` and so on;
    ///                            keyword-only.
    /// * `schema_dir`           - A directory to look for OMG's XTCE 1.3
    ///                            schema in first, as `xtce-1.3.xsd`, which
    ///                            each document is checked against, as
    ///                            `--schema-dir` names one, or `None` to
    ///                            look only in the user's data directory
    ///                            and a checkout's `references/`;
    ///                            keyword-only.
    /// * `session_room`         - The room, in bytes, of each session
    ///                            variable's string or binary value that
    ///                            its type doesn't bound, a `dict` by its
    ///                            parameter's path, such as `/S/Name`, or
    ///                            `None` for none: such a value takes its
    ///                            room, in order, from its type's
    ///                            SizeRangeInCharacters `maxInclusive`
    ///                            under `--resolve-open
    ///                            size-range:characters`, four bytes a
    ///                            character; from the room given here; or,
    ///                            with `dynamic_allocations`, from nothing.
    ///                            Without any, the mission is refused,
    ///                            naming each such parameter; keyword-only.
    /// * `history_depth`        - The most values before the latest a
    ///                            condition may read from a current value
    ///                            table by a negative `instance`, 1024 by
    ///                            default; a document that reaches
    ///                            further is refused; keyword-only.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// `InvalidError`, a `ValueError`, if the documents have an issue in
    /// them; `ValueError`, if a document can't be read or resolved
    /// otherwise, either carrying `document`, `name`, `line`, `column` and
    /// `issues`; `ValueError`, if the names aren't one for each document
    /// or the leap-seconds.list isn't usable.
    #[new]
    #[pyo3(signature = (docs, resolve_open = None, *,
                        match_implementation = None,
                        allow_behaviour = None,
                        dynamic_allocations = false, leap_seconds = None,
                        names = None, schema_dir = None,
                        session_room = None,
                        history_depth = xd::HISTORY_DEPTH))]
    // Python's keyword arguments, flat: each is part of the Python API.
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        docs: Vec<Bound<'_, PyAny>>,
        resolve_open: Option<Vec<String>>,
        match_implementation: Option<Vec<String>>,
        allow_behaviour: Option<Vec<String>>,
        dynamic_allocations: bool,
        leap_seconds: Option<String>,
        names: Option<Vec<String>>,
        schema_dir: Option<std::path::PathBuf>,
        session_room: Option<std::collections::BTreeMap<String, usize>>,
        history_depth: u32,
    ) -> PyResult<Self> {
        let mut resolve = xd::Resolutions::parse(
            resolve_open.iter().flatten().map(String::as_str),
        )
        .map_err(|e| PyValueError::new_err(e.render(Spelling::Python)))?;
        resolve.set_schema_dir(schema_dir);
        resolve
            .match_implementations(
                match_implementation.iter().flatten().map(String::as_str),
            )
            .map_err(|e| PyValueError::new_err(e.render(Spelling::Python)))?;
        let allow_behaviour = tcsxtce_parse::behaviour::Allowed::parse(
            allow_behaviour.iter().flatten().map(String::as_str),
        )
        .map_err(|e| PyValueError::new_err(e.render(Spelling::Python)))?;
        let mut texts: Vec<Vec<u8>> = Vec::new();
        for d in &docs {
            if let Ok(s) = d.extract::<String>() {
                texts.push(tcsxtce_parse::xml::declared_bytes(&s).into_owned());
            } else {
                texts.push(d.extract::<Vec<u8>>()?);
            }
        }
        let leap_seconds = match leap_seconds {
            None => tcsxtce_parse::leap::LeapTable::default(),
            Some(t) => {
                tcsxtce_parse::leap::LeapTable::from_list(&t).map_err(|e| {
                    PyValueError::new_err(format!(
                        "not a usable leap-seconds.list: {e}"
                    ))
                })?
            }
        };
        let opts = xd::Options {
            resolve,
            dynamic_allocations,
            leap_seconds,
            // This library is built with the behaviour feature, which
            // evaluates every kind whatever is allowed; the kinds are
            // kept for a build without it.
            allow_behaviour,
            session_room: session_room.unwrap_or_default(),
            history_depth,
        };
        let names: Vec<xd::DocumentName> = match names {
            None => (0..texts.len()).map(xd::DocumentName::numbered).collect(),
            Some(n) if n.len() == texts.len() => {
                n.iter().map(|n| xd::DocumentName::new(n)).collect()
            }
            Some(n) => {
                return Err(PyValueError::new_err(format!(
                    "{} names were given for {} documents: give one name \
                     for each document, in the same order, or none",
                    n.len(),
                    texts.len()
                )))
            }
        };
        let docs = names.into_iter().zip(texts.iter().map(|t| &t[..]));
        let m = xd::Mission::read_from_opts(docs, &opts)
            .map_err(|e| read_error(py, &e))?;
        Ok(Mission { m: Arc::new(m) })
    }

    /// Gives the mission's top SpaceSystem.
    ///
    /// # Returns
    ///
    /// Its handle.
    #[getter]
    fn top(&self) -> Space {
        py_space(self.m.top())
    }

    /// Gives the mission's digest, as xtce-digest computes it.
    ///
    /// # Arguments
    ///
    /// * `py` - The Python interpreter.
    ///
    /// # Returns
    ///
    /// Its 32 bytes.
    fn digest<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.m.digest())
    }

    /// Looks a SpaceSystem up from a base.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn space_system(&self, base: &Space, path: &str) -> PyResult<Space> {
        let b = self.space(base)?;
        self.m
            .space_system(b, path)
            .map(py_space)
            .map_err(lookup_error)
    }

    /// Looks a container up from a base.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn container(&self, base: &Space, path: &str) -> PyResult<Node> {
        let b = self.space(base)?;
        self.m.container(b, path).map(py_node).map_err(lookup_error)
    }

    /// Looks a meta-command up from a base.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn meta_command(&self, base: &Space, path: &str) -> PyResult<Node> {
        let b = self.space(base)?;
        self.m
            .meta_command(b, path)
            .map(py_node)
            .map_err(lookup_error)
    }

    /// Looks a parameter, or a scalar member or element of one, up.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path, such as `Probes[1].Id`.
    ///
    /// # Returns
    ///
    /// Its slot.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none, or it isn't a scalar.
    fn parameter(&self, base: &Space, path: &str) -> PyResult<Slot> {
        let b = self.space(base)?;
        self.m.parameter(b, path).map(py_slot).map_err(lookup_error)
    }

    /// Looks the slots of a parameter, or of a member or element of one,
    /// up.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// Its slots, in order.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn parameter_slots(&self, base: &Space, path: &str) -> PyResult<Vec<Slot>> {
        let b = self.space(base)?;
        self.m
            .parameter_slots(b, path)
            .map(Self::slot_list)
            .map_err(lookup_error)
    }

    /// Looks an argument of a meta-command up.
    ///
    /// # Arguments
    ///
    /// * `cmd`  - The meta-command.
    /// * `name` - The argument's name.
    ///
    /// # Returns
    ///
    /// Its slot.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn argument(&self, cmd: &Node, name: &str) -> PyResult<Slot> {
        let n = self.node(cmd)?;
        self.m.argument(n, name).map(py_slot).map_err(lookup_error)
    }

    /// Looks the slots of an argument up.
    ///
    /// # Arguments
    ///
    /// * `cmd`  - The meta-command.
    /// * `name` - The argument's name.
    ///
    /// # Returns
    ///
    /// Its slots, in order.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn argument_slots(&self, cmd: &Node, name: &str) -> PyResult<Vec<Slot>> {
        let n = self.node(cmd)?;
        self.m
            .argument_slots(n, name)
            .map(Self::slot_list)
            .map_err(lookup_error)
    }

    /// Looks an entry of a container or meta-command up.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    /// * `name` - The entry's name.
    ///
    /// # Returns
    ///
    /// Its slot.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn entry(&self, node: &Node, name: &str) -> PyResult<Slot> {
        let n = self.node(node)?;
        self.m.entry(n, name).map(py_slot).map_err(lookup_error)
    }

    /// Looks the slots of an entry up.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    /// * `name` - The entry's name.
    ///
    /// # Returns
    ///
    /// Its slots, in order.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none.
    fn entry_slots(&self, node: &Node, name: &str) -> PyResult<Vec<Slot>> {
        let n = self.node(node)?;
        self.m
            .entry_slots(n, name)
            .map(Self::slot_list)
            .map_err(lookup_error)
    }

    /// Gives the absolute path of a SpaceSystem, node or slot.
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// The path.
    ///
    /// # Errors
    ///
    /// `TypeError`, for anything else; `ValueError`, for another
    /// mission's handle.
    fn path_of(&self, h: &Bound<'_, PyAny>) -> PyResult<String> {
        if let Ok(s) = h.cast::<Space>() {
            return Ok(self.m.path_of_space_system(self.space(s.get())?));
        }
        if let Ok(n) = h.cast::<Node>() {
            return Ok(self.m.path_of_node(self.node(n.get())?).to_string());
        }
        if let Ok(s) = h.cast::<Slot>() {
            return Ok(self.m.path_of_slot(self.slot(s.get())?).to_string());
        }
        Err(PyTypeError::new_err("a Space, Node or Slot"))
    }

    /// Gives the Units of a slot's type's UnitSet, in document order:
    /// for a parameter or argument its type's, for a member or element
    /// its own type's, as inherited from a base type, as `--resolve-open
    /// base-type-merge` reads it (contradictory 9), with the schema's
    /// defaults for the attributes not given.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// Each Unit, as a `dict` that `tcsxtce_parse.dynxtce` describes;
    /// none for a type with no UnitSet or a time.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot; fails if Python can't
    /// make a `dict`.
    fn units<'py>(
        &self,
        py: Python<'py>,
        slot: &Slot,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let s = self.slot(slot)?;
        self.m
            .units(s)
            .iter()
            .map(|u| metadata::unit(py, u))
            .collect()
    }

    /// Gives what a SpaceSystem says of itself: its Header's
    /// classification and its systemType and assetType, with the XTCE 1.3
    /// schema's defaults for those not given.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `space` - The SpaceSystem.
    ///
    /// # Returns
    ///
    /// A `dict` that `tcsxtce_parse.dynxtce` describes, or `None` for the
    /// top, which is no SpaceSystem of the documents.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's SpaceSystem; fails if Python
    /// can't make a `dict`.
    fn space_system_info<'py>(
        &self,
        py: Python<'py>,
        space: &Space,
    ) -> PyResult<Option<Bound<'py, PyDict>>> {
        let s = self.space(space)?;
        self.m
            .space_system_info(s)
            .map(|i| metadata::space_system(py, i))
            .transpose()
    }

    /// Looks a named item up from a base: by its absolute path, or one
    /// relative to the base.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `kind` - What kind of item it is, as `tcsxtce_parse.dynxtce`
    ///            lists them, such as `"Parameter"`.
    /// * `path` - The item's path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's base or a kind that isn't
    /// one; `LookupError`, if no item of the kind has the path.
    fn item(&self, base: &Space, kind: &str, path: &str) -> PyResult<Item> {
        let b = self.space(base)?;
        let k = metadata::item_kind(kind)?;
        self.m.item(b, k, path).map(py_item).map_err(lookup_error)
    }

    /// Gives the AncillaryData of an item's AncillaryDataSet, in
    /// document order; a type's as inherited from its base type, as
    /// `--resolve-open base-type-merge` reads it (contradictory 9); a
    /// container's, command container's or meta-command's its own and
    /// then each base's, nearest first (incomplete 33).
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `item` - The item.
    ///
    /// # Returns
    ///
    /// Each AncillaryData, as a `dict` that `tcsxtce_parse.dynxtce`
    /// describes; none for an item with no AncillaryDataSet.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's item; fails if Python can't
    /// make a `dict`.
    fn ancillary_data<'py>(
        &self,
        py: Python<'py>,
        item: &Item,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let i = self.item_id(item)?;
        self.m
            .ancillary_data(i)
            .iter()
            .map(|a| metadata::ancillary(py, a))
            .collect()
    }

    /// Gives a parameter's ParameterProperties, with the schemas'
    /// defaults for the attributes not given.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `item` - The parameter.
    ///
    /// # Returns
    ///
    /// A `dict` that `tcsxtce_parse.dynxtce` describes, or `None` where
    /// the parameter gives no ParameterProperties.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's item or one that isn't a
    /// parameter; fails if Python can't make a `dict`.
    fn parameter_properties<'py>(
        &self,
        py: Python<'py>,
        item: &Item,
    ) -> PyResult<Option<Bound<'py, PyDict>>> {
        let i = self.item_id(item)?;
        if self.m.item_kind(i) != xd::ItemKind::Parameter {
            return Err(PyValueError::new_err(format!(
                "{} isn't a parameter, the only kind of item with \
                 ParameterProperties",
                self.m.path_of_item(i)
            )));
        }
        self.m
            .parameter_properties(i)
            .map(|p| metadata::parameter_properties(py, p))
            .transpose()
    }

    /// Gives what an algorithm of an AlgorithmSet says of itself, with
    /// the schemas' defaults.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `item` - The algorithm.
    ///
    /// # Returns
    ///
    /// A `dict` that `tcsxtce_parse.dynxtce` describes.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's item or one that isn't an
    /// algorithm; fails if Python can't make a `dict`.
    fn algorithm_info<'py>(
        &self,
        py: Python<'py>,
        item: &Item,
    ) -> PyResult<Bound<'py, PyDict>> {
        let i = self.item_id(item)?;
        let a = self.m.algorithm_info(i).ok_or_else(|| {
            PyValueError::new_err(format!(
                "{} isn't an algorithm of an AlgorithmSet",
                self.m.path_of_item(i)
            ))
        })?;
        metadata::algorithm(py, a)
    }

    /// Gives the own sizeInBits of a slot's integer type, as inherited
    /// from its base type, 32 where not given: the type's, not its
    /// encoding's.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The size.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot or one whose type isn't
    /// an integer type.
    fn integer_size(&self, slot: &Slot) -> PyResult<i64> {
        let s = self.slot(slot)?;
        self.m.integer_size_in_bits(s).ok_or_else(|| {
            PyValueError::new_err(format!(
                "{}: its type isn't an integer type, the only kind with a \
                 sizeInBits of its own",
                self.m.path_of_slot(s)
            ))
        })
    }

    /// Gives the characterWidth of a slot's string type, as inherited
    /// from its base type; where the type gives none, all of Unicode, as
    /// the Green Book says (660.1-G-2, 4.3.2.4.2.5; incomplete 32).
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The width in bits, an `int`, or `"unicode"`.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot or one whose type isn't
    /// a string type.
    fn character_width<'py>(
        &self,
        py: Python<'py>,
        slot: &Slot,
    ) -> PyResult<Bound<'py, PyAny>> {
        let s = self.slot(slot)?;
        let w = self.m.character_width(s).map_err(|e| {
            PyValueError::new_err(format!(
                "{}: {}",
                self.m.path_of_slot(s),
                e.render(Spelling::Python)
            ))
        })?;
        metadata::character_width(py, w)
    }

    /// Gives the type of a slot.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// Its type, the same handle for every slot of that type.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot.
    fn slot_type(&self, slot: &Slot) -> PyResult<Type> {
        let id = self.m.slot_type(self.slot(slot)?).id();
        let (mission, index) = xd::Mission::type_raw(id);
        Ok(Type { mission, index })
    }

    /// Gives the kind of a type, or of a slot's type.
    ///
    /// # Arguments
    ///
    /// * `h` - The `Type`, or the `Slot`.
    ///
    /// # Returns
    ///
    /// `int`, `float`, `enum`, `bool`, `string` or `binary`.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn kind(&self, h: &Bound<'_, PyAny>) -> PyResult<String> {
        Ok(self.type_of(h)?.kind().to_string())
    }

    /// Says whether a type, or a slot's type, is a time, and which kind.
    ///
    /// # Arguments
    ///
    /// * `h` - The `Type`, or the `Slot`.
    ///
    /// # Returns
    ///
    /// `absolute` or `relative`, or `None` for anything else.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn time(&self, h: &Bound<'_, PyAny>) -> PyResult<Option<&'static str>> {
        Ok(self.type_of(h)?.time())
    }

    /// Gives an enumeration type's labels, or an enumeration slot's.
    ///
    /// # Arguments
    ///
    /// * `h` - The `Type`, or the `Slot`.
    ///
    /// # Returns
    ///
    /// Each label and its value; empty for another kind.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn labels(&self, h: &Bound<'_, PyAny>) -> PyResult<Vec<(String, i64)>> {
        let t = self.type_of(h)?;
        Ok(t.labels()
            .into_iter()
            .map(|(l, v)| (l.to_string(), v))
            .collect())
    }

    /// Says whether a type, or a slot's type, is calibrated.
    ///
    /// # Arguments
    ///
    /// * `h` - The `Type`, or the `Slot`.
    ///
    /// # Returns
    ///
    /// Whether it has a calibrator.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn calibrated(&self, h: &Bound<'_, PyAny>) -> PyResult<bool> {
        Ok(self.type_of(h)?.calibrated())
    }

    /// Gives an integer type's smallest and largest valid values, or an
    /// integer slot's.
    ///
    /// # Arguments
    ///
    /// * `h` - The `Type`, or the `Slot`.
    ///
    /// # Returns
    ///
    /// The range, or `None` if the type gives none.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn valid_range(
        &self,
        h: &Bound<'_, PyAny>,
    ) -> PyResult<Option<(i64, i64)>> {
        Ok(self.type_of(h)?.valid_range())
    }

    /// Shows a value as text, as the ToString's NumberFormat of a type,
    /// or of a slot's type, asks.
    ///
    /// # Arguments
    ///
    /// * `h`     - The `Type`, or the `Slot`.
    /// * `value` - The value: an int or a float.
    ///
    /// # Returns
    ///
    /// The text.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle or a type without a
    /// ToString; `TypeError`, for a value that isn't an int or a float;
    /// `PacketError`, where the NumberFormat can't show the value.
    fn format(
        &self,
        h: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<String> {
        let t = self.type_of(h)?;
        let (mut wide, mut text, mut data) = (None, String::new(), Vec::new());
        let d = datum(&t, value, true, &mut wide, &mut text, &mut data)
            .map_err(|_| PyTypeError::new_err("an int or a float"))?;
        // Room for most values; more where the format asks for many
        // digits, up to 16 MiB.
        let mut out = vec![0u8; 64];
        loop {
            match t.format(d, &mut out) {
                Ok(n) => {
                    out.truncate(n);
                    return String::from_utf8(out).map_err(|_| {
                        PyValueError::new_err("the text isn't UTF-8: a bug")
                    });
                }
                Err(xd::FormatError::Packet(
                    tcsxtce_parse::packet::PacketError::NoSpace { .. },
                )) if out.len() < 1 << 24 => out.resize(out.len() * 4, 0),
                Err(e @ xd::FormatError::Packet(_)) => {
                    return Err(PacketError::new_err(e.to_string()))
                }
                Err(xd::FormatError::NotNumber) => {
                    return Err(PyTypeError::new_err("an int or a float"))
                }
                Err(e) => return Err(PyValueError::new_err(e.to_string())),
            }
        }
    }

    /// Looks a ParameterType up by its own path, whether or not a
    /// parameter has it.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Errors
    ///
    /// `LookupError`, if no ParameterType has the path.
    fn parameter_type(&self, base: &Space, path: &str) -> PyResult<Type> {
        let t = self
            .m
            .parameter_type(self.space(base)?, path)
            .map_err(lookup_error)?;
        let (mission, index) = xd::Mission::type_raw(t.id());
        Ok(Type { mission, index })
    }

    /// Looks an ArgumentType up by its own path, whether or not an
    /// argument has it.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Errors
    ///
    /// `LookupError`, if no ArgumentType has the path.
    fn argument_type(&self, base: &Space, path: &str) -> PyResult<Type> {
        let t = self
            .m
            .argument_type(self.space(base)?, path)
            .map_err(lookup_error)?;
        let (mission, index) = xd::Mission::type_raw(t.id());
        Ok(Type { mission, index })
    }

    /// Gives how many scalar values a value of a type is: 1 for a scalar,
    /// an aggregate's members, nested ones flattened, and an array's
    /// elements.
    ///
    /// # Arguments
    ///
    /// * `t` - The `Type`, or a `Slot` for its type.
    ///
    /// # Returns
    ///
    /// The number, or `None` if it isn't fixed.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn value_count(&self, t: &Bound<'_, PyAny>) -> PyResult<Option<usize>> {
        Ok(self.m.value_count(&self.type_of(t)?))
    }

    /// Lists the scalar values a value of a type is, in the order
    /// `encode` takes them and `decode` gives them.
    ///
    /// # Arguments
    ///
    /// * `t` - The `Type`, or a `Slot` for its type.
    ///
    /// # Returns
    ///
    /// Each one's path within the value, such as `[1].Gains[0]`, empty for
    /// a scalar type, and its type; `None` if the number isn't fixed.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn value_types(
        &self,
        t: &Bound<'_, PyAny>,
    ) -> PyResult<Option<Vec<(String, Type)>>> {
        let all = self.m.value_types(&self.type_of(t)?);
        Ok(all.map(|v| {
            v.into_iter()
                .map(|(p, t)| {
                    let (mission, index) = xd::Mission::type_raw(t.id());
                    (p, Type { mission, index })
                })
                .collect()
        }))
    }

    /// Gives the most bytes a value of a type encodes into.
    ///
    /// # Arguments
    ///
    /// * `t` - The `Type`, or a `Slot` for its type.
    ///
    /// # Returns
    ///
    /// The bytes, or `None` if nothing bounds them.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn max_encoded_bytes(
        &self,
        t: &Bound<'_, PyAny>,
    ) -> PyResult<Option<usize>> {
        Ok(self.m.max_encoded_bytes(&self.type_of(t)?))
    }

    /// Makes storage for encoding and decoding values of a type, to give
    /// `encode` and `decode` as `space` each time rather than have them
    /// make it on every call.
    ///
    /// # Arguments
    ///
    /// * `t` - The `Type`, or a `Slot` for its type.
    ///
    /// # Returns
    ///
    /// The storage.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's handle.
    fn value_space(&self, t: &Bound<'_, PyAny>) -> PyResult<ValueSpace> {
        let ty = self.type_of(t)?;
        Ok(ValueSpace {
            s: Mutex::new(self.m.value_space(&ty)),
        })
    }

    /// Encodes a value of a type, outside any container: its scalars
    /// checked as `Store.set` checks them, then written bit after bit,
    /// padded with zero bits at the end to whole bytes.
    ///
    /// # Arguments
    ///
    /// * `py`     - The Python interpreter.
    /// * `t`      - The `Type`, or a `Slot` for its type.
    /// * `values` - Its scalars, in the order `value_types` lists them; an
    ///              enumeration's may be labels.
    /// * `space`  - Storage `value_space` made for the type, or `None` to
    ///              make it for this call.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `TypeError`, for a value of another kind; `SetError`, for values
    /// the type doesn't take, or the wrong number of them; `ValueError`,
    /// for another mission's handle, or storage made for another type.
    #[pyo3(signature = (t, values, *, space = None))]
    fn encode(
        &self,
        py: Python<'_>,
        t: &Bound<'_, PyAny>,
        values: Vec<Bound<'_, PyAny>>,
        space: Option<&ValueSpace>,
    ) -> PyResult<Vec<u8>> {
        let ty = self.type_of(t)?;
        let scalars = self.m.value_types(&ty).unwrap_or_default();
        if scalars.len() != values.len() {
            return Err(set_error(xd::SetError::Count {
                want: scalars.len(),
            }));
        }
        let mut room: Vec<(Option<xd::WideInt>, String, Vec<u8>)> = values
            .iter()
            .map(|_| (None, String::new(), Vec::new()))
            .collect();
        let mut ds = Vec::with_capacity(values.len());
        for ((v, (_, st)), (w, text, data)) in
            values.iter().zip(&scalars).zip(room.iter_mut())
        {
            ds.push(datum(st, v, false, w, text, data)?);
        }
        let mut out = vec![0u8; self.m.max_encoded_bytes(&ty).unwrap_or(0) + 8];
        self.with_space(py, &ty, space, |space| loop {
            match self.m.encode(&ty, &ds, space, &mut out) {
                Ok(n) => {
                    out.truncate(n);
                    return Ok(());
                }
                Err(xd::SetError::Short { need }) => out.resize(need, 0),
                // The type is the mission's, so it is the storage that
                // isn't.
                Err(xd::SetError::Foreign) => {
                    return Err(PyValueError::new_err(WRONG_SPACE))
                }
                Err(e) => return Err(set_error(e)),
            }
        })?;
        Ok(out)
    }

    /// Decodes a value of a type, outside any container, as unpacking
    /// decodes a field of the type.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `t`     - The `Type`, or a `Slot` for its type.
    /// * `data`  - The bytes, the value first.
    /// * `space` - Storage `value_space` made for the type, or `None` to
    ///             make it for this call.
    ///
    /// # Returns
    ///
    /// The scalars, in the order `value_types` lists them, an
    /// enumeration's as its label, and how many bytes the value took.
    ///
    /// # Errors
    ///
    /// `PacketError`, if the bytes don't decode as the type, such as an
    /// enumeration's value that no label lists or a value outside its
    /// type's valid ranges, unless `--resolve-open` accepts them
    /// (`unlisted-enum:accept`, `valid-range:accept`); `ValueError`, for
    /// another mission's handle, or storage made for another type.
    #[pyo3(signature = (t, data, *, space = None))]
    fn decode(
        &self,
        py: Python<'_>,
        t: &Bound<'_, PyAny>,
        data: &[u8],
        space: Option<&ValueSpace>,
    ) -> PyResult<(Vec<Py<PyAny>>, usize)> {
        let ty = self.type_of(t)?;
        let mut out = Vec::new();
        let mut failed = None;
        let (used, _) = self.with_space(py, &ty, space, |space| {
            let mut each = |_, d, label: Option<&str>| {
                if failed.is_none() {
                    match to_py(py, d, label) {
                        Ok(v) => out.push(v),
                        Err(e) => failed = Some(e),
                    }
                }
            };
            // The type is the mission's, so a foreign failure is the
            // storage's.
            self.m
                .decode_each(&ty, data, space, &mut each)
                .map_err(|e| match e {
                    xd::RunError::Foreign => PyValueError::new_err(WRONG_SPACE),
                    e => run_error(&self.m, e),
                })
        })?;
        if let Some(e) = failed {
            return Err(e);
        }
        Ok((out, used))
    }

    /// Says whether a container or meta-command is abstract.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    ///
    /// # Returns
    ///
    /// Whether it is.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node.
    fn is_abstract(&self, node: &Node) -> PyResult<bool> {
        Ok(self.m.is_abstract(self.node(node)?))
    }

    /// Gives the value a slot of a node must hold: the constant an
    /// argument assignment or an `==` restriction criterion gives it,
    /// whether packing writes that value or checks it.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The container or meta-command.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The value, as `Store.get` gives it, or `None` if nothing fixes
    /// the slot.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node or slot; fails if Python
    /// can't make the value.
    fn required(
        &self,
        py: Python<'_>,
        node: &Node,
        slot: &Slot,
    ) -> PyResult<Option<Py<PyAny>>> {
        let (n, h) = (self.node(node)?, self.slot(slot)?);
        match self.m.required(n, h) {
            Some(d @ Datum::Enum(v)) => {
                let ty = self.m.slot_type(h);
                to_py(py, d, ty.label(v)).map(Some)
            }
            Some(d) => to_py(py, d, None).map(Some),
            None => Ok(None),
        }
    }

    /// Lists what the mission's packets use that the codec doesn't run
    /// yet.
    ///
    /// # Returns
    ///
    /// One line for each such container or meta-command.
    fn unsupported(&self) -> Vec<String> {
        self.m.unsupported()
    }

    /// Lists the string and binary slots with no maximum size of their
    /// own.
    ///
    /// # Returns
    ///
    /// The slots.
    fn unbounded(&self) -> Vec<Slot> {
        self.m.unbounded().iter().map(|&s| py_slot(s)).collect()
    }

    /// Lists the algorithms whose functions the application supplies.
    ///
    /// # Returns
    ///
    /// Each one's name, the kind of function it needs, and whether one is
    /// set.
    fn algorithms(&self) -> Vec<(String, String, bool)> {
        self.m
            .algorithms()
            .into_iter()
            .map(|(n, k, s)| (n.to_string(), k.to_string(), s))
            .collect()
    }

    /// Gives a meta-command's significances in force, as data, as the
    /// Element Description's Table 4-20 gives them: its
    /// DefaultSignificance, else its nearest base's, then each
    /// ContextSignificance, its own and then each base's in turn, each
    /// marked with the meta-command that gives it. Which holds is the
    /// application's to decide.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each significance, as a `dict` that `tcsxtce_parse.dynxtce`
    /// describes; none for a container.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn significance<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .significance(n)
            .iter()
            .map(|s| commanding::significance(py, s))
            .collect()
    }

    /// Gives the significance a meta-command has when no context's holds,
    /// as the Green Book reads inheritance: its own DefaultSignificance,
    /// else its nearest base's.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// The significance, as `significance` gives each, or `None` if
    /// neither it nor a base gives one.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn default_significance<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Option<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .default_significance(n)
            .map(|s| commanding::significance(py, s))
            .transpose()
    }

    /// Gives the significances a meta-command has when no context's
    /// holds: at most one, the one `default_significance` gives, as the
    /// Element Description's Table 4-20 settles inheritance (incomplete
    /// 27). It stays for programs written when `--resolve-open
    /// significance-inheritance:additive` could give more than one.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each significance, as `significance` gives each; none for a
    /// container or a meta-command that has none.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn default_significances<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .default_significances(n)
            .map(|s| commanding::significance(py, s))
            .collect()
    }

    /// Gives a meta-command's verifiers, as data: its bases' combined with
    /// its own as `--resolve-open verifier-inheritance` reads them, in the
    /// schema's order of stages. Evaluating them is the application's.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each verifier, as a `dict` that `tcsxtce_parse.dynxtce` describes;
    /// none for a container.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn verifiers<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .verifiers(n)
            .iter()
            .map(|v| commanding::verifier(py, v))
            .collect()
    }

    /// Gives a meta-command's transmission constraints, as data: its own
    /// and its bases', in the order `--resolve-open sending-inheritance`
    /// reads (contradictory 90). Checking them before sending the command
    /// is the application's.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each constraint, as a `dict` that `tcsxtce_parse.dynxtce`
    /// describes; none for a container.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn constraints<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .constraints(n)
            .iter()
            .map(|c| commanding::constraint(py, c))
            .collect()
    }

    /// Gives a meta-command's Interlock, as data: its own, or its nearest
    /// base's. Holding back the next command is the application's.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// The Interlock, as a `dict` that `tcsxtce_parse.dynxtce` describes,
    /// or `None` if neither it nor a base gives one.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn interlock<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Option<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .interlock(n)
            .map(|il| commanding::interlock(py, il))
            .transpose()
    }

    /// Gives a meta-command's parameters to set, as data: its bases'
    /// combined with its own as `--resolve-open
    /// parameter-to-set-inheritance` reads them. Setting them is the
    /// application's.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each parameter to set, as a `dict` that `tcsxtce_parse.dynxtce`
    /// describes; none for a container.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn parameters_to_set<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .parameters_to_set(n)
            .iter()
            .map(|s| commanding::parameter_to_set(py, s))
            .collect()
    }

    /// Gives the parameters whose alarms a meta-command suspends, as data:
    /// its own first, each replacing a base's for the same parameter.
    /// Suspending them is the application's.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each suspension, as a `dict` that `tcsxtce_parse.dynxtce`
    /// describes; none for a container.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn alarm_suspensions<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .alarm_suspensions(n)
            .iter()
            .map(|a| commanding::alarm_suspension(py, a))
            .collect()
    }

    /// Gives the checks a container's BinaryEncoding gives in its
    /// ErrorDetectCorrect, as the document writes them with the schema's
    /// defaults filled in: those of the container itself, or of a
    /// meta-command's CommandContainer, whether or not they are computed
    /// and verified (under `--resolve-open check-location:ignore` one with
    /// no parameterRef is neither; undefined 104).
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The container or meta-command.
    ///
    /// # Returns
    ///
    /// Each check, in document order, as a `dict` that
    /// `tcsxtce_parse.dynxtce` describes; none for a container that gives
    /// none.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn container_checks<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .container_checks(n)
            .iter()
            .map(|c| node_meta::check(py, c))
            .collect()
    }

    /// Gives the values the ArgumentAssignments of the containers a
    /// meta-command includes assign, one for each copy of each argument
    /// assigned, in the order of its entries, as `--resolve-open
    /// included-assignment` reads them (undefined 39).
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `node` - The meta-command.
    ///
    /// # Returns
    ///
    /// Each value, as a `dict` that `tcsxtce_parse.dynxtce` describes;
    /// none for a container.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's node; fails if Python can't
    /// make a `dict`.
    fn included_assignments<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let n = self.node(node)?;
        self.m
            .included_assignments(n)
            .iter()
            .map(|a| node_meta::included_assignment(py, a))
            .collect()
    }

    /// Looks a BlockMetaCommand up from a base, as `meta_command` looks a
    /// meta-command up.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none; `ValueError`, for another
    /// mission's base.
    fn block(&self, base: &Space, path: &str) -> PyResult<Block> {
        let b = self.space(base)?;
        self.m.block(b, path).map(py_block).map_err(lookup_error)
    }

    /// Gives a BlockMetaCommand's path.
    ///
    /// # Arguments
    ///
    /// * `block` - The block.
    ///
    /// # Returns
    ///
    /// Its path, such as `/Sat/Sub/Seq`.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's block.
    fn block_path(&self, block: &Block) -> PyResult<String> {
        Ok(self.m.block_path(self.block_id(block)?).to_string())
    }

    /// Gives a BlockMetaCommand's steps, as data, in the order they are
    /// sent. Sending them is the application's.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `block` - The block.
    ///
    /// # Returns
    ///
    /// Each step, as a `dict` that `tcsxtce_parse.dynxtce` describes.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's block; fails if Python can't
    /// make a `dict`.
    fn block_steps<'py>(
        &self,
        py: Python<'py>,
        block: &Block,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let b = self.block_id(block)?;
        self.m
            .block_steps(b)
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let d = PyDict::new(py);
                let c = py_node(self.m.block_step_command(b, i));
                d.set_item("command", c)?;
                d.set_item("arguments", s.arguments.clone())?;
                Ok(d)
            })
            .collect()
    }

    /// Packs a BlockMetaCommand's packets, as `--resolve-open
    /// block-packets` reads a block (ambiguous 110): one for each step
    /// under `per-step`, one joining them all under `joined`. Each step's
    /// arguments are given its values, read from their text, and the
    /// others what the meta-command gives them.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `block` - The block.
    ///
    /// # Returns
    ///
    /// The packets, in the order they are sent.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's block or a step's value that
    /// its argument can't take, naming the step; `PacketError` or
    /// `UnsupportedError`, as `pack` raises them, or what a supplied
    /// function raised.
    fn pack_block<'py>(
        &self,
        py: Python<'py>,
        block: &Block,
    ) -> PyResult<Vec<Bound<'py, PyBytes>>> {
        let b = self.block_id(block)?;
        let mut packets = Vec::new();
        self.m.pack_block(b, |p| packets.push(p.to_vec())).map_err(
            |e| match *e.error {
                xd::BlockFault::Run(r) => run_error(&self.m, r),
                xd::BlockFault::Value { error: v, .. } => {
                    PyValueError::new_err(format!(
                        "BlockMetaCommand {}, step {}: {v}",
                        self.m.block_path(b),
                        e.step + 1
                    ))
                }
                // A kind of failure added later, in words.
                f => PyValueError::new_err(format!("{f:?}")),
            },
        )?;
        raise_kept()?;
        Ok(packets.iter().map(|p| PyBytes::new(py, p)).collect())
    }

    /// Supplies the function for one of the mission's algorithms. It is
    /// called with Python values, as `tcsxtce_parse.dynxtce` describes; an
    /// exception it raises is raised from the call of the codec that
    /// called it. It replaces any function supplied before, for every
    /// scratch and store of the mission: `alarms`, `monitor_alarms`,
    /// `validity`, `derived` and `set_alarms` call the function in force
    /// when they are called, even for a packet unpacked, or values set,
    /// before it was supplied.
    ///
    /// # Arguments
    ///
    /// * `name` - The algorithm's name, as `algorithms` lists it.
    /// * `f`    - The function.
    /// * `kind` - The kind of function, for an algorithm used in more than
    ///            one way; `None` to take the one way it is used.
    ///
    /// # Errors
    ///
    /// `LookupError`, if the mission has no such algorithm;
    /// `RuntimeError`, while a stream made from the mission exists, which
    /// shares it.
    #[pyo3(signature = (name, f, kind=None))]
    fn set_algorithm(
        &mut self,
        name: &str,
        f: Py<PyAny>,
        kind: Option<&str>,
    ) -> PyResult<()> {
        let kinds: Vec<String> = self
            .m
            .algorithms()
            .into_iter()
            .filter(|a| a.0 == name)
            .map(|a| a.1.to_string())
            .collect();
        let kind = match (kind, kinds.as_slice()) {
            (Some(k), _) => k.to_string(),
            (None, [k]) => k.clone(),
            (None, []) => {
                return Err(PyLookupError::new_err(format!(
                    "no algorithm {name}"
                )))
            }
            (None, _) => {
                return Err(PyValueError::new_err(format!(
                    "{name} is used as {}: give the kind",
                    kinds.join(" and ")
                )))
            }
        };
        let given = self.m.algorithm_takes_inputs(name, &kind);
        let a = algorithm(&kind, f, given.unwrap_or(false))?;
        let Some(m) = Arc::get_mut(&mut self.m) else {
            return Err(pyo3::exceptions::PyRuntimeError::new_err(
                "the mission's streams must be gone before its algorithms \
                 are set",
            ));
        };
        m.set_algorithm(name, a).map_err(lookup_error)
    }

    /// Makes a store for the mission's slots, none with a value.
    ///
    /// # Arguments
    ///
    /// * `slf` - The mission.
    ///
    /// # Returns
    ///
    /// The store.
    fn store(slf: Bound<'_, Self>) -> Store {
        let s = slf.borrow().m.store();
        Store {
            s,
            out: tcsxtce_parse::buffer::Buffer::with_capacity(4096),
            mission: slf.unbind(),
        }
    }

    /// Makes a scratch to unpack packets into.
    ///
    /// # Returns
    ///
    /// The scratch.
    fn scratch(&self) -> Scratch {
        Scratch {
            s: self.m.scratch(),
        }
    }

    /// Makes an alarm monitor with no samples.
    ///
    /// # Returns
    ///
    /// The monitor.
    fn monitor(&self) -> Monitor {
        Monitor {
            m: self.m.monitor(),
        }
    }

    /// Unpacks a packet into a scratch; for an abstract node, the packet
    /// is classified as the first derived from it whose criteria match.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `data`    - The packet.
    /// * `scratch` - Where its values go.
    ///
    /// # Returns
    ///
    /// The concrete node it is.
    ///
    /// # Errors
    ///
    /// `PacketError` or `UnsupportedError`, or what a supplied function
    /// raised.
    fn unpack(
        &self,
        node: &Node,
        data: &[u8],
        scratch: &mut Scratch,
    ) -> PyResult<Node> {
        let n = self.node(node)?;
        let got = self.m.unpack(n, data, &mut scratch.s).map_err(|e| {
            let from = xd::Source::Scratch(&scratch.s);
            run_error_in(&self.m, e, Some(from))
        })?;
        raise_kept()?;
        Ok(py_node(got))
    }

    /// Recognises and unpacks a packet into a scratch from a node,
    /// abstract or not: the first derived from it whose criteria match,
    /// or the node itself where none does, as `Mission::classify` gives
    /// it.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command to start from.
    /// * `data`    - The packet.
    /// * `scratch` - Where its values go.
    ///
    /// # Returns
    ///
    /// The concrete node it is.
    ///
    /// # Errors
    ///
    /// `PacketError` or `UnsupportedError`, or what a supplied function
    /// raised.
    fn classify(
        &self,
        node: &Node,
        data: &[u8],
        scratch: &mut Scratch,
    ) -> PyResult<Node> {
        let n = self.node(node)?;
        let got = self.m.classify(n, data, &mut scratch.s).map_err(|e| {
            let from = xd::Source::Scratch(&scratch.s);
            run_error_in(&self.m, e, Some(from))
        })?;
        raise_kept()?;
        Ok(py_node(got))
    }

    /// Gives the containers a packet of a container also is, under
    /// `--resolve-open non-abstract-base:both`: the bases it derives from
    /// that aren't abstract, nearest first.
    ///
    /// # Arguments
    ///
    /// * `node` - The container.
    ///
    /// # Returns
    ///
    /// The containers, none under the other readings.
    ///
    /// # Errors
    ///
    /// `ValueError` for another mission's node.
    fn also(&self, node: &Node) -> PyResult<Vec<Node>> {
        let n = self.node(node)?;
        Ok(self.m.also(n).map(py_node).collect())
    }

    /// Measures a packet from its first bytes, as `Mission::measure` does.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `data`    - The bytes so far.
    /// * `scratch` - Storage for decoding; what it held is cleared.
    ///
    /// # Returns
    ///
    /// `("need", n)` if at least `n` more bytes are needed,
    /// `("length", n)` if the packet is `n` bytes long, or `("not", 0)`
    /// if the bytes can't start such a packet.
    ///
    /// # Errors
    ///
    /// `UnsupportedError`, or `ValueError` for another mission's node or
    /// scratch.
    fn measure(
        &self,
        node: &Node,
        data: &[u8],
        scratch: &mut Scratch,
    ) -> PyResult<(&'static str, usize)> {
        let n = self.node(node)?;
        let got = self
            .m
            .measure(n, data, &mut scratch.s)
            .map_err(|e| run_error(&self.m, e))?;
        Ok(match got {
            xd::Measured::Need(k) => ("need", k),
            xd::Measured::Length(k) => ("length", k),
            // A measure newer than this interface: none it can give.
            xd::Measured::Not | _ => ("not", 0),
        })
    }

    /// Packs a packet of a concrete node from a store's current values.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `node`  - The container or meta-command.
    /// * `store` - The current values.
    ///
    /// # Returns
    ///
    /// The packet.
    ///
    /// # Errors
    ///
    /// `PacketError` or `UnsupportedError`, or what a supplied function
    /// raised.
    fn pack<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
        store: &mut Store,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let n = self.node(node)?;
        let b = self.m.pack(n, &store.s, &mut store.out).map_err(|e| {
            run_error_in(&self.m, e, Some(xd::Source::Store(&store.s)))
        })?;
        let b = PyBytes::new(py, b);
        raise_kept()?;
        Ok(b)
    }

    /// Makes a current value table (CVT) for the mission, with an entry
    /// for every slot, each holding its initialValue where it has one.
    ///
    /// # Returns
    ///
    /// The table.
    ///
    /// # Errors
    ///
    /// `ValueError` for a table the mission can't make.
    fn cvt(&self) -> PyResult<cvt::Cvt> {
        let t = self.m.cvt().map_err(|e| cvt::cvt_error(&self.m, &e))?;
        Ok(cvt::Cvt {
            t,
            m: Arc::clone(&self.m),
        })
    }

    /// Makes a current value table from a save of one, as `Cvt.save`
    /// gave it: each saved entry with its value, raw value and record, of
    /// origin `"restore"`; every other entry as `cvt` makes it.
    ///
    /// # Arguments
    ///
    /// * `save` - The save.
    ///
    /// # Returns
    ///
    /// The table.
    ///
    /// # Errors
    ///
    /// `ValueError` for bytes that aren't a save, a save of another
    /// version of the format, of another mission, naming both digests,
    /// or of the mission read with other `--resolve-open` readings,
    /// naming the point and both readings; `SetError` for a saved value
    /// its slot refuses.
    fn cvt_restored(&self, save: &[u8]) -> PyResult<cvt::Cvt> {
        let t = self
            .m
            .cvt_restored(save)
            .map_err(|e| cvt::cvt_error(&self.m, &e))?;
        Ok(cvt::Cvt {
            t,
            m: Arc::clone(&self.m),
        })
    }

    /// Unpacks a packet as `unpack` does, reading each value a condition
    /// of it reads that the packet doesn't hold from a current value
    /// table, as one state of the table.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `data`    - The packet.
    /// * `cvt`     - The table.
    /// * `scratch` - Where its values go.
    ///
    /// # Returns
    ///
    /// The concrete node it is.
    ///
    /// # Errors
    ///
    /// As `unpack`'s; `RuntimeError` for a poisoned table.
    fn unpack_with(
        &self,
        node: &Node,
        data: &[u8],
        cvt: &cvt::Cvt,
        scratch: &mut Scratch,
    ) -> PyResult<Node> {
        self.decode_with(node, data, cvt, scratch, false)
    }

    /// Recognises and unpacks a packet as `classify` does, reading each
    /// value a condition of it reads that the packet doesn't hold from a
    /// current value table, as one state of the table.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command to start from.
    /// * `data`    - The packet.
    /// * `cvt`     - The table.
    /// * `scratch` - Where its values go.
    ///
    /// # Returns
    ///
    /// The concrete node it is.
    ///
    /// # Errors
    ///
    /// As `classify`'s; `RuntimeError` for a poisoned table.
    fn classify_with(
        &self,
        node: &Node,
        data: &[u8],
        cvt: &cvt::Cvt,
        scratch: &mut Scratch,
    ) -> PyResult<Node> {
        self.decode_with(node, data, cvt, scratch, true)
    }

    /// Measures a packet as `measure` does, reading each value a condition
    /// of it reads that the packet doesn't hold from a current value
    /// table, as one state of the table.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `data`    - The bytes so far.
    /// * `cvt`     - The table.
    /// * `scratch` - Storage for decoding; what it held is cleared.
    ///
    /// # Returns
    ///
    /// As `measure` gives it.
    ///
    /// # Errors
    ///
    /// As `measure`'s; `RuntimeError` for a poisoned table.
    fn measure_with(
        &self,
        node: &Node,
        data: &[u8],
        cvt: &cvt::Cvt,
        scratch: &mut Scratch,
    ) -> PyResult<(&'static str, usize)> {
        let n = self.node(node)?;
        let read = cvt.t.read().map_err(|e| cvt::cvt_error(&cvt.m, &e))?;
        let got = self
            .m
            .measure_with(n, data, &read, &mut scratch.s)
            .map_err(|e| run_error(&self.m, e))?;
        Ok(match got {
            xd::Measured::Need(k) => ("need", k),
            xd::Measured::Length(k) => ("length", k),
            // A measure newer than this interface: none it can give.
            xd::Measured::Not | _ => ("not", 0),
        })
    }

    /// Packs a packet as `pack` does, reading each value a condition of
    /// it reads that the packet doesn't carry from a current value table,
    /// as one state of the table.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `node`  - The container or meta-command.
    /// * `store` - The current values.
    /// * `cvt`   - The table.
    ///
    /// # Returns
    ///
    /// The packet.
    ///
    /// # Errors
    ///
    /// As `pack`'s; `RuntimeError` for a poisoned table.
    fn pack_with<'py>(
        &self,
        py: Python<'py>,
        node: &Node,
        store: &mut Store,
        cvt: &cvt::Cvt,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let n = self.node(node)?;
        let read = cvt.t.read().map_err(|e| cvt::cvt_error(&cvt.m, &e))?;
        let b = self
            .m
            .pack_with(n, &store.s, &read, &mut store.out)
            .map_err(|e| {
                run_error_in(&self.m, e, Some(xd::Source::Store(&store.s)))
            })?;
        let b = PyBytes::new(py, b);
        raise_kept()?;
        Ok(b)
    }

    /// Gives the alarm level of each value with an alarm of the packet
    /// last unpacked into a scratch, on that packet alone: one for each
    /// such value in no array, and one for each element decoded of an
    /// array.
    ///
    /// # Arguments
    ///
    /// * `py`      - The Python interpreter.
    /// * `scratch` - What unpacking gave.
    ///
    /// # Returns
    ///
    /// Each value's name from XTCE names with its indices, such as
    /// `Grid[2][5]` or `Recs[3].Temp`, and its level, such as `warning`,
    /// or `None` when the value is absent or not valid.
    ///
    /// # Errors
    ///
    /// What a supplied function raised; `PacketError` when the function
    /// of a custom alarm algorithm reports that it can't give a level
    /// (`AlarmFailed`) or gives one above 5 (`AlarmLevel`), or that of a
    /// custom algorithm in an alarm's context or condition, or in a
    /// ValidityCondition the alarm reads, can't say whether it holds
    /// (`CriterionFailed`): the first, when more than one fails. That
    /// value has no level, while the others are still judged; the
    /// exception's attribute `levels` holds what would have been
    /// returned.
    fn alarms(
        &self,
        py: Python<'_>,
        scratch: &Scratch,
    ) -> PyResult<Vec<(String, Option<&'static str>)>> {
        let mut v = Vec::new();
        let got = self.m.alarms(&scratch.s, |n, ix, l| {
            v.push((alarm_name(n, ix), l.map(|l| l.name())))
        });
        raise_kept()?;
        levels_or(py, got, v, |e| run_error(&self.m, e))
    }

    /// Gives the alarm level of each value the program has set in a store
    /// for a container or meta-command whose type is a parameter type a
    /// CommandMetaData defines, as `--resolve-open
    /// command-alarm-check:on-set` checks it when it is set (undefined
    /// 153), and as `alarms` gives a decoded packet's.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `node`  - The container or meta-command.
    /// * `store` - The values set.
    ///
    /// # Returns
    ///
    /// As `alarms`.
    ///
    /// # Errors
    ///
    /// `UnsupportedError` under any other reading of
    /// `command-alarm-check`, naming the reading in force and `on-set`;
    /// `PacketError` if a value set is of another shape than its field;
    /// what a supplied function raised; and the failures of custom
    /// algorithms' functions, as for `alarms`.
    fn set_alarms(
        &self,
        py: Python<'_>,
        node: &Node,
        store: &Store,
    ) -> PyResult<Vec<(String, Option<&'static str>)>> {
        let n = self.node(node)?;
        let mut v = Vec::new();
        let got = self.m.set_alarms(n, &store.s, |name, ix, l| {
            v.push((alarm_name(name, ix), l.map(|l| l.name())))
        });
        raise_kept()?;
        levels_or(py, got, v, |e| {
            run_error_in(&self.m, e, Some(xd::Source::Store(&store.s)))
        })
    }

    /// Gives the alarm levels of the packet last unpacked into a scratch,
    /// counting the earlier samples a monitor keeps.
    ///
    /// # Arguments
    ///
    /// * `py`      - The Python interpreter.
    /// * `scratch` - What unpacking gave.
    /// * `monitor` - The alarm monitor.
    /// * `t`       - The packet's time, in seconds.
    ///
    /// # Returns
    ///
    /// As `alarms`.
    ///
    /// # Errors
    ///
    /// What a supplied function raised, which leaves the monitor as it
    /// was before the call; `PacketError` when a change
    /// range's change is a percentage of a sample of 0, which can't be
    /// judged under `resolve_open=["percent-change-baseline-zero:error"]`,
    /// naming the value (the first, when more than one can't be judged),
    /// or the failures of custom algorithms' functions, as for `alarms`.
    /// Its attribute `levels` holds what would have been returned: every
    /// value's name and level, `None` for each that can't be judged, the
    /// others judged as ever.
    fn monitor_alarms(
        &self,
        py: Python<'_>,
        scratch: &Scratch,
        monitor: &mut Monitor,
        t: f64,
    ) -> PyResult<Vec<(String, Option<&'static str>)>> {
        let mut v = Vec::new();
        // A custom alarm's function that raises leaves the monitor as it
        // was before the call, rather than with the level 0 that stood in
        // for its answer counted in its history.
        let before = monitor.m.clone();
        let got =
            self.m
                .monitor_alarms(&scratch.s, &mut monitor.m, t, |n, ix, l| {
                    v.push((alarm_name(n, ix), l.map(|l| l.name())))
                });
        // What a supplied function raised comes first.
        if let Err(e) = raise_kept() {
            monitor.m = before;
            return Err(e);
        }
        levels_or(py, got, v, |e| run_error(&self.m, e))
    }

    /// Gives whether the ValidityCondition of each field of the packet
    /// last unpacked into a scratch holds, for each field whose parameter
    /// has one.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    ///
    /// # Returns
    ///
    /// Each field's XTCE name (not generated code's identifier) and
    /// whether its condition holds, `None` when the field or a value the
    /// condition reads is absent.
    ///
    /// # Errors
    ///
    /// What a supplied function raised; `PacketError` `CriterionFailed`,
    /// naming the algorithm, when the function of a custom algorithm in a
    /// condition returns None, saying it can't say whether it holds.
    fn validity(
        &self,
        scratch: &Scratch,
    ) -> PyResult<Vec<(String, Option<bool>)>> {
        let mut v = Vec::new();
        self.m
            .validity(&scratch.s, |n, x| v.push((n.to_string(), x)))
            .map_err(|e| run_error(&self.m, e))?;
        raise_kept()?;
        Ok(v)
    }

    /// Gives the outputs of the MathAlgorithms and CustomAlgorithms the
    /// packet last unpacked into a scratch triggers.
    ///
    /// # Arguments
    ///
    /// * `py`      - The Python interpreter.
    /// * `scratch` - What unpacking gave.
    ///
    /// # Returns
    ///
    /// Each output parameter's XTCE name (not generated code's
    /// identifier) and value: None when it has none; a float; or,
    /// under `--resolve-open algorithm-output:typed`, an int, an
    /// enumeration's label, a bool, or the `PacketError` that says why the
    /// algorithm's value isn't one of its parameter's type, returned, not
    /// raised.
    ///
    /// # Errors
    ///
    /// What a supplied function raised; `PacketError` `CriterionFailed`,
    /// naming the algorithm, when, under `validity-effect:withhold`, the
    /// function of a custom algorithm in the ValidityCondition of a value
    /// an algorithm reads returns None, saying it can't say whether it
    /// holds.
    fn derived<'py>(
        &self,
        py: Python<'py>,
        scratch: &Scratch,
    ) -> PyResult<Vec<(String, Bound<'py, PyAny>)>> {
        let mut v = Vec::new();
        let mut bad = None;
        self.m
            .derived(&scratch.s, |n, x| match output_py(py, n, x) {
                Ok(o) => v.push((n.to_string(), o)),
                Err(e) => bad = bad.take().or(Some(e)),
            })
            .map_err(|e| run_error(&self.m, e))?;
        raise_kept()?;
        if let Some(e) = bad {
            return Err(e);
        }
        Ok(v)
    }

    /// Lists the mission's streams.
    ///
    /// # Returns
    ///
    /// Each one's qualified name.
    fn streams(&self) -> Vec<String> {
        self.m.streams()
    }

    /// Makes a stream's frame synchronizer, which keeps the mission alive.
    ///
    /// # Arguments
    ///
    /// * `path` - The stream's qualified name.
    ///
    /// # Returns
    ///
    /// The stream, which holds a share of the mission.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is none or a function it needs isn't set.
    fn stream(&self, path: &str) -> PyResult<Deframer> {
        let d = self.m.owned_stream(path).map_err(lookup_error)?;
        Ok(Deframer { d })
    }

    /// Gives the container each frame of a stream is.
    ///
    /// # Arguments
    ///
    /// * `path` - The stream's qualified name.
    ///
    /// # Returns
    ///
    /// The container, or `None` for a CustomStream.
    ///
    /// # Errors
    ///
    /// `LookupError`, if there is no such stream.
    fn stream_container(&self, path: &str) -> PyResult<Option<Node>> {
        self.m
            .stream_container(path)
            .map(|n| n.map(py_node))
            .map_err(lookup_error)
    }
}

/// Gives an integer too wide for an `i128` as a datum.
///
/// # Arguments
///
/// * `wide` - Where the integer goes.
/// * `b`    - Its bytes: two's complement, least significant first.
///
/// # Returns
///
/// The datum, borrowing `wide`.
///
/// # Errors
///
/// `SetError`, if neither an `i128` nor a `u128` holds it.
fn wide_datum<'a>(
    wide: &'a mut Option<xd::WideInt>,
    b: &[u8],
) -> PyResult<Datum<'a>> {
    let w = xd::from_le_bytes(b).ok_or_else(|| {
        SetError::new_err(
            "an integer that neither an i128 nor a u128 holds: \
             tcs-xtce's integers are at most 128 bits",
        )
    })?;
    Ok(Datum::Big(wide.insert(w)))
}

/// Gives a Python value as the datum a slot or value of a type takes.
///
/// # Arguments
///
/// * `t`    - The type.
/// * `v`    - The value.
/// * `raw`  - Whether it is a raw value, which an integer or float
///            encoding takes, or text for a boolean held as text.
/// * `wide` - Where a wide integer goes.
/// * `text` - Where a string goes.
/// * `data` - Where bytes go.
///
/// # Returns
///
/// The datum.
///
/// # Errors
///
/// `TypeError`, if the value is of no kind the type takes.
fn datum<'a>(
    t: &xd::Type,
    v: &Bound<'_, PyAny>,
    raw: bool,
    wide: &'a mut Option<xd::WideInt>,
    text: &'a mut String,
    data: &'a mut Vec<u8>,
) -> PyResult<Datum<'a>> {
    // A boolean under boolean-value:string takes a str, as a string does.
    let want = if t.model().bool_text {
        "string"
    } else {
        t.kind()
    };
    let bad = || PyTypeError::new_err(format!("a {want} value"));
    let int = |v: &Bound<'_, PyAny>| -> PyResult<Result<i128, Vec<u8>>> {
        if let Ok(i) = v.extract::<i128>() {
            return Ok(Ok(i));
        }
        // Anything but an int, such as a str, is the wrong kind, not an
        // int too wide for an i128.
        if !v.is_instance_of::<pyo3::types::PyInt>() {
            return Err(PyTypeError::new_err(format!("a {want} value")));
        }
        let bits: usize = v.call_method0("bit_length")?.extract()?;
        let n = bits / 8 + 1;
        // `signed` is keyword-only.
        let kw = PyDict::new(v.py());
        kw.set_item("signed", true)?;
        let b: Vec<u8> = v
            .call_method("to_bytes", (n, "little"), Some(&kw))?
            .extract()?;
        Ok(Err(b))
    };
    if raw {
        // A boolean held as text: its text.
        if let Ok(s) = v.extract::<String>() {
            *text = s;
            return Ok(Datum::Str(text));
        }
        if let Ok(x) = v.extract::<f64>() {
            if v.is_instance_of::<pyo3::types::PyFloat>() {
                return Ok(Datum::Float(x));
            }
        }
        return match int(v)? {
            Ok(i) => Ok(Datum::Int(i)),
            Err(b) => wide_datum(wide, &b),
        };
    }
    match t.kind() {
        // Under --resolve-open boolean-value:string (ambiguous 22) a
        // boolean's value is the text of its oneStringValue or
        // zeroStringValue, as the slot takes it.
        "bool" if t.model().bool_text => {
            *text = v.extract::<String>().map_err(|_| bad())?;
            Ok(Datum::Str(text))
        }
        "bool" => v.extract::<bool>().map(Datum::Bool).map_err(|_| bad()),
        "string" => {
            *text = v.extract::<String>().map_err(|_| bad())?;
            Ok(Datum::Str(text))
        }
        "binary" => {
            *data = v.extract::<Vec<u8>>().map_err(|_| bad())?;
            Ok(Datum::Binary(data))
        }
        "enum" => {
            if let Ok(label) = v.extract::<String>() {
                return t
                    .labels()
                    .into_iter()
                    .find(|(l, _)| *l == label)
                    .map(|(_, x)| Datum::Enum(x as i128))
                    .ok_or_else(|| {
                        SetError::new_err(format!("no label {label}"))
                    });
            }
            match int(v)? {
                Ok(i) => Ok(Datum::Enum(i)),
                Err(_) => Err(bad()),
            }
        }
        "float" => {
            let x = v.extract::<f64>().map_err(|_| bad())?;
            Ok(if t.time().is_some() {
                Datum::Time(x)
            } else {
                Datum::Float(x)
            })
        }
        _ => match int(v)? {
            Ok(i) => Ok(Datum::Int(i)),
            Err(b) => wide_datum(wide, &b),
        },
    }
}

#[pymethods]
impl Store {
    /// Gives a slot's current value.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The value, an enumeration's as its label (or its number if no
    /// label lists it), or `None` if nothing has set it.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot; fails if Python can't
    /// make the value.
    fn get(&self, py: Python<'_>, slot: &Slot) -> PyResult<Option<Py<PyAny>>> {
        let mission = self.mission.borrow(py);
        let h = mission.slot(slot)?;
        match self.s.get(h) {
            Some(d @ Datum::Enum(v)) => {
                let ty = mission.m.slot_type(h);
                to_py(py, d, ty.label(v)).map(Some)
            }
            Some(d) => to_py(py, d, None).map(Some),
            None => Ok(None),
        }
    }

    /// Gives a slot's raw value, as Rust's `Store::get_raw` does: before
    /// its calibrator, a time's as the count its integer or float
    /// encoding holds, not its seconds, and an enumeration's as its
    /// number, not its label.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The value; `None` if nothing has set it; or `NOT_YET_ENCODED` for a
    /// calibrated value or a time set with `set`, or holding its
    /// initialValue, which has none until a packet holding it is
    /// unpacked into the store or `set_raw` gives it one.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot; fails if Python can't
    /// make the value.
    fn get_raw(
        &self,
        py: Python<'_>,
        slot: &Slot,
    ) -> PyResult<Option<Py<PyAny>>> {
        let h = self.mission.borrow(py).slot(slot)?;
        match self.s.get_raw(h) {
            xd::RawValue::NotYetEncoded => {
                Ok(Some(not_yet_encoded(py)?.into_any()))
            }
            r => match r.value() {
                Some(Datum::Enum(v)) => {
                    to_py(py, Datum::Int(v), None).map(Some)
                }
                Some(d) => to_py(py, d, None).map(Some),
                None => Ok(None),
            },
        }
    }

    /// Gives a slot a value, checked against its type: an int, float,
    /// bool, str or bytes as the slot's kind takes, an enumeration's
    /// value or label, a time's seconds, or, for a boolean under
    /// `--resolve-open boolean-value:string`, the str of its
    /// oneStringValue or zeroStringValue.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot.
    /// * `value` - The value.
    ///
    /// # Errors
    ///
    /// `TypeError`, for a value of another kind; `SetError`, for one the
    /// slot doesn't take.
    fn set(&mut self, slot: &Slot, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let mission = self.mission.borrow(value.py());
        let h = mission.slot(slot)?;
        let (mut w, mut t, mut b) = (None, String::new(), Vec::new());
        let ty = mission.m.slot_type(h);
        let d = datum(&ty, value, false, &mut w, &mut t, &mut b)?;
        self.s
            .set(h, d)
            .map_err(|e| SetError::new_err(mission.m.describe_set(&e, h)))
    }

    /// Gives a slot a raw value, which packing writes as it is, not
    /// calibrated. It is checked against its encoding and, unless
    /// `skip_raw_range_check(True)` turned that off, against its type's
    /// valid ranges, as Rust's `Store::set_raw` says: those that apply
    /// to the raw value now, those that apply to the calibrated value
    /// when the packet is packed.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot.
    /// * `value` - The raw value: an int, a float for a float
    ///             encoding, or a str for a boolean held as text; a
    ///             time's count, not its seconds.
    ///
    /// # Errors
    ///
    /// `TypeError` or `SetError`, such as for a value outside the valid
    /// ranges.
    fn set_raw(
        &mut self,
        slot: &Slot,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let mission = self.mission.borrow(value.py());
        let h = mission.slot(slot)?;
        let (mut w, mut t, mut b) = (None, String::new(), Vec::new());
        let ty = mission.m.slot_type(h);
        let d = datum(&ty, value, true, &mut w, &mut t, &mut b)?;
        self.s
            .set_raw(h, d)
            .map_err(|e| SetError::new_err(mission.m.describe_set(&e, h)))
    }

    /// Says whether raw values given with `set_raw` are checked against
    /// their types' valid ranges, when set and when packed. The check is
    /// made by default; skipping it is the only way to send a raw value
    /// outside them. The check against the encoding is made all the same.
    ///
    /// # Arguments
    ///
    /// * `skip` - True to skip the check, False to make it again.
    fn skip_raw_range_check(&mut self, skip: bool) {
        self.s.skip_raw_range_check(skip);
    }

    /// Says whether the check of raw values against their valid ranges
    /// is skipped.
    ///
    /// # Returns
    ///
    /// True if it is.
    fn skips_raw_range_check(&self) -> bool {
        self.s.skips_raw_range_check()
    }

    /// Takes a slot's value away.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `slot` - The slot.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's slot.
    fn clear(&mut self, py: Python<'_>, slot: &Slot) -> PyResult<()> {
        let h = self.mission.borrow(py).slot(slot)?;
        self.s.clear(h);
        Ok(())
    }

    /// Makes the values a scratch holds the current ones.
    ///
    /// # Arguments
    ///
    /// * `py`      - The Python interpreter.
    /// * `scratch` - What unpacking gave.
    ///
    /// # Errors
    ///
    /// `ValueError`, for another mission's scratch; `SetError`, naming
    /// the parameter, where the packet holds more than one value of it
    /// under `--resolve-open instance-zero:reject`.
    fn commit(&mut self, py: Python<'_>, scratch: &Scratch) -> PyResult<()> {
        match self.s.commit(&scratch.s) {
            Ok(()) => Ok(()),
            Err(e @ xd::SetError::HeldTwice { slot }) => {
                let m = self.mission.borrow(py);
                let at = m.m.path_of_slot(slot);
                Err(SetError::new_err(format!("{at}: {e}")))
            }
            Err(e) => Err(PyValueError::new_err(e.to_string())),
        }
    }
}

/// Makes the module `tcsxtce_parse._native.dynxtce`.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
///
/// # Returns
///
/// The module.
///
/// # Errors
///
/// Fails if a class can't be added.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let m = PyModule::new(py, "dynxtce")?;
    m.add_class::<Mission>()?;
    m.add_class::<Store>()?;
    m.add_class::<cvt::Cvt>()?;
    m.add_class::<cvt::Entry>()?;
    m.add_class::<Scratch>()?;
    m.add_class::<Monitor>()?;
    m.add_class::<Deframer>()?;
    m.add_class::<SyncStatus>()?;
    m.add_class::<ValueSpace>()?;
    m.add_class::<Space>()?;
    m.add_class::<Node>()?;
    m.add_class::<Block>()?;
    m.add_class::<Item>()?;
    m.add_class::<Slot>()?;
    m.add_class::<Type>()?;
    m.add_class::<Issue>()?;
    m.add_class::<NotYetEncoded>()?;
    m.add("NOT_YET_ENCODED", not_yet_encoded(py)?)?;
    m.add("PacketError", py.get_type::<PacketError>())?;
    m.add("UnsupportedError", py.get_type::<UnsupportedError>())?;
    m.add("InvalidError", py.get_type::<InvalidError>())?;
    m.add("SetError", py.get_type::<SetError>())?;
    Ok(m)
}

/// Gives the levels an alarm call gave, or its failure, with the
/// levels on the exception.
///
/// # Arguments
///
/// * `py`     - The Python interpreter.
/// * `got`    - What the call returned.
/// * `levels` - The levels it gave.
/// * `raised` - Gives the exception of a failure.
///
/// # Returns
///
/// The levels.
///
/// # Errors
///
/// The call's failure; a `PacketError` holds the levels in its
/// attribute `levels`.
fn levels_or(
    py: Python<'_>,
    got: Result<(), xd::RunError>,
    levels: Vec<(String, Option<&'static str>)>,
    raised: impl FnOnce(xd::RunError) -> PyErr,
) -> PyResult<Vec<(String, Option<&'static str>)>> {
    let Err(e) = got else {
        return Ok(levels);
    };
    let packet = matches!(e, xd::RunError::Packet(_));
    let err = raised(e);
    if packet {
        err.value(py).setattr("levels", levels)?;
    }
    Err(err)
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
/// The name, such as `Grid[2][5]`.
fn alarm_name(pattern: &str, index: &[u32]) -> String {
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = tcsxtce_parse::packet::write_alarm_name(&mut out, pattern, index);
    out
}
