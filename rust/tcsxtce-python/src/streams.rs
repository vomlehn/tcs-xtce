//! Frame synchronizers: the runtime's `FrameSync` and `FlagSync`, sized
//! when they are made.

use std::cell::RefCell;
use std::sync::Mutex;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyInt, PyList, PyString};

use tcsxtce::packet as pk;

use crate::{bytes_of, hook_byte, packet_error, Kept};

/// The sync patterns and masks of the synchronizers made so far, each
/// kept once for as long as the program runs, so that a synchronizer
/// can borrow its own as the runtime's do: a mission has a few.
static PATTERNS: Mutex<Vec<&'static [u8]>> = Mutex::new(Vec::new());

/// Gives the kept copy of a pattern or mask, keeping it the first time.
///
/// # Arguments
///
/// * `b` - Its bytes.
///
/// # Returns
///
/// The kept copy.
fn kept_pattern(b: Vec<u8>) -> &'static [u8] {
    // A panic while the table was held leaves it whole.
    let mut t = PATTERNS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&p) = t.iter().find(|&&p| p == b.as_slice()) {
        return p;
    }
    let p: &'static [u8] = Box::leak(b.into_boxed_slice());
    t.push(p);
    p
}

/// Gives a pattern or mask's bytes, right aligned, as the runtime takes
/// them.
///
/// # Arguments
///
/// * `v`    - The pattern or mask, an integer.
/// * `bits` - The pattern's size in bits.
///
/// # Returns
///
/// The kept copy of its bytes, most significant first.
///
/// # Errors
///
/// `OverflowError` if it has more bits, `TypeError` if it isn't an
/// integer.
fn pattern_of(v: &Bound<'_, PyAny>, bits: u32) -> PyResult<&'static [u8]> {
    let n = bits.div_ceil(8).max(1) as usize;
    let b = v.call_method1("to_bytes", (n, "big"))?;
    Ok(kept_pattern(b.cast::<PyBytes>()?.as_bytes().to_vec()))
}

/// Looks up a PCM type by its XTCE name.
///
/// # Arguments
///
/// * `pcm` - The name.
///
/// # Returns
///
/// The PCM type.
///
/// # Errors
///
/// `ValueError` for a name that isn't one.
fn pcm_of(pcm: &str) -> PyResult<pk::Pcm> {
    pk::Pcm::from_name(pcm).ok_or_else(|| {
        PyValueError::new_err(format!("{pcm:?} is not a PCM type"))
    })
}

/// Calls a Python InvertAlgorithm.
///
/// # Arguments
///
/// * `f` - The function.
/// * `b` - The bit, or the level.
///
/// # Returns
///
/// What it answers, which the synchronizer refuses if it is neither 0
/// nor 1, or `None` if it returned `None`, saying it can't say.
///
/// # Errors
///
/// What it raises, and `ValueError` for an integer too large or too
/// small for a byte.
fn call_invert(f: &Bound<'_, PyAny>, b: u8) -> PyResult<Option<u8>> {
    let got = f.call1((b,))?;
    if got.is_none() {
        return Ok(None);
    }
    hook_byte(pk::HookAnswer::Invert { given: b }, got.extract()?).map(Some)
}

/// Gives the frames a synchronizer finds as a Python list, running it
/// with an InvertAlgorithm of Python's.
///
/// # Arguments
///
/// * `py`     - The Python interpreter.
/// * `invert` - The InvertAlgorithm, or None to complement bits.
/// * `names`  - The stream's name and its InvertAlgorithm's, for the
///              error when the algorithm fails.
/// * `run`    - Runs the synchronizer, with the InvertAlgorithm and what
///              takes each frame.
///
/// # Returns
///
/// The frames, each as bytes.
///
/// # Errors
///
/// What the InvertAlgorithm raises, `PacketError` of kind
/// `InvertFailed` or `InvertAnswer` when it returns None or answers
/// neither 0 nor 1, or of kind `FrameOutsideLock`, naming the state in
/// place of the algorithm, when the synchronizer refuses a frame found
/// outside Lock, or of kind `FrameTooLong` when it refuses a frame too
/// long.
fn frames<'py>(
    py: Python<'py>,
    invert: Option<&Bound<'py, PyAny>>,
    names: (&str, &str),
    run: impl FnOnce(
        Option<&dyn Fn(u8) -> Option<u8>>,
        &mut dyn FnMut(&[u8]),
    ) -> Result<(), pk::SyncError>,
) -> PyResult<Bound<'py, PyList>> {
    let out = PyList::empty(py);
    let mut failed = None;
    // Local to this call: the InvertAlgorithm is called through `Fn`.
    let kept = RefCell::new(Kept::default());
    let inv = |b: u8| -> Option<u8> {
        let f = invert.expect("called only with an InvertAlgorithm");
        kept.borrow_mut().keep(call_invert(f, b)).flatten()
    };
    let mut add = |frame: &[u8]| {
        if let Err(e) = out.append(PyBytes::new(py, frame)) {
            failed.get_or_insert(e);
        }
    };
    let inv: Option<&dyn Fn(u8) -> Option<u8>> = invert.map(|_| &inv as _);
    let got = run(inv, &mut add);
    kept.into_inner().raise()?;
    if let Err(e) = got {
        let (given, answer) = e.numbers();
        let what = [
            PyString::new(py, names.0).into_any(),
            PyString::new(py, e.second(names.1)).into_any(),
            PyInt::new(py, given).into_any(),
            PyInt::new(py, answer).into_any(),
        ];
        return Err(packet_error(py, e.kind(), &what));
    }
    match failed {
        Some(e) => Err(e),
        None => Ok(out),
    }
}

/// Where a FixedFrameStream's synchronizer stands between the bytes
/// pushed to it: the runtime's `SyncStatus`.
#[pyclass(frozen, module = "tcsxtce._native", name = "SyncStatus")]
pub(crate) struct SyncStatus {
    /// The status.
    s: pk::SyncStatus,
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

/// Finds the frames of a FixedFrameStream in a stream of bytes: the
/// runtime's `FrameSync`, which `tcsxtce.packet.FrameSync` holds.
#[pyclass(module = "tcsxtce._native", name = "FrameSync")]
pub(crate) struct FrameSync {
    /// The synchronizer.
    s: pk::FrameSyncIn<'static, Vec<u8>, Vec<u8>>,
    /// The stream's qualified name, for its errors.
    stream: String,
    /// Its InvertAlgorithm's name, for its errors, or empty.
    inverter: String,
}

#[pymethods]
impl FrameSync {
    /// Makes a synchronizer in Search.
    ///
    /// # Arguments
    ///
    /// * `frame_bits`    - The frame's length in bits.
    /// * `pattern`       - The sync pattern.
    /// * `mask`          - The pattern's bits that must match, as set bits.
    /// * `pattern_bits`  - The pattern's length in bits.
    /// * `location`      - Where the pattern is, in bits from the frame's
    ///                     start.
    /// * `max_errors`    - The most bits of the pattern that may be wrong.
    /// * `aperture`      - How many bits a pattern may be from where it
    ///                     should.
    /// * `verify`        - The patterns in a row after Search's that lock
    ///                     the stream; 0 locks on Search's.
    /// * `check`         - The patterns in a row that lock again from
    ///                     Check.
    /// * `invert_after`  - The bits searched without a pattern that invert
    ///                     the stream, or 0 never to invert it so.
    /// * `pcm`           - The stream's PCM type.
    /// * `inverted`      - Whether the stream is inverted.
    /// * `invert_fails`  - The times Verify fails, since the stream was
    ///                     last locked or inverted, that invert it, or 0
    ///                     never to invert it so.
    /// * `invert_revert` - Whether losing the lock undoes the inversion.
    /// * `invert_bits`   - Whether `inverted` and AutoInvert complement
    ///                     the decoded bits (`--resolve-open
    ///                     invert-target:decoded-bits`), not invert the
    ///                     levels before decoding (`levels`).
    /// * `invert_start`  - Whether inverting the levels inverts an NRZ-M
    ///                     or NRZ-S stream's starting level too
    ///                     (`--resolve-open
    ///                     start-level:before-inversion`), not leaves it
    ///                     as it is after the inversion
    ///                     (`after-inversion`).
    /// * `start_one`     - Whether an NRZ-M or NRZ-S stream's starting
    ///                     level is 1 (`--resolve-open
    ///                     start-level-value:one`), not 0 (`zero`).
    /// * `check_relock`  - With a `check` of 0, whether Check goes back to
    ///                     Lock at the time of the miss that took the
    ///                     stream there (`--resolve-open
    ///                     check-zero:relock-at-once`), not on to Search
    ///                     (`search-at-once`).
    /// * `check_within`  - Whether Check goes back to Lock at one good
    ///                     pattern within `check` frames of the miss that
    ///                     took the stream there (`--resolve-open
    ///                     sync-check:within-frames`), not needs `check`
    ///                     good patterns in a row (`consecutive`).
    /// * `frames_given`  - Which frames are given (`--resolve-open
    ///                     frames-given`): `"reject"`, `"locked-only"` or
    ///                     `"from-locking-frame"`.
    /// * `stream`        - The stream's qualified name, which its errors
    ///                     give.
    /// * `inverter`      - Its InvertAlgorithm's name, which its errors
    ///                     give, or empty for none.
    ///
    /// # Returns
    ///
    /// The synchronizer.
    ///
    /// # Errors
    ///
    /// `ValueError` for a PCM type or a `frames_given` there is none of,
    /// and `OverflowError` for a pattern or mask of more bits than
    /// `pattern_bits`.
    #[new]
    #[pyo3(signature = (frame_bits, pattern, mask, pattern_bits, location,
                        max_errors, aperture, verify, check, invert_after,
                        pcm = "NRZL", inverted = false, invert_fails = 0,
                        invert_revert = false, invert_bits = false,
                        invert_start = false, start_one = false,
                        check_relock = false, check_within = false,
                        frames_given = "reject",
                        stream = String::new(), inverter = String::new()))]
    #[allow(clippy::too_many_arguments)] // Python's keyword arguments
    fn new(
        frame_bits: usize,
        pattern: &Bound<'_, PyAny>,
        mask: &Bound<'_, PyAny>,
        pattern_bits: u32,
        location: usize,
        max_errors: u32,
        aperture: usize,
        verify: u32,
        check: u32,
        invert_after: u64,
        pcm: &str,
        inverted: bool,
        invert_fails: u32,
        invert_revert: bool,
        invert_bits: bool,
        invert_start: bool,
        start_one: bool,
        check_relock: bool,
        check_within: bool,
        frames_given: &str,
        stream: String,
        inverter: String,
    ) -> PyResult<Self> {
        let Some(frames_given) = pk::FramesGiven::named(frames_given) else {
            return Err(PyValueError::new_err(format!(
                "frames_given {frames_given:?} is no reading of \
                 --resolve-open frames-given: give \"reject\", \
                 \"locked-only\" or \"from-locking-frame\""
            )));
        };
        let spec = pk::FrameSpec {
            frame_bits,
            pattern: pattern_of(pattern, pattern_bits)?,
            mask: pattern_of(mask, pattern_bits)?,
            pattern_bits,
            location,
            max_errors,
            aperture,
            verify,
            check,
            check_relock,
            check_within,
            frames_given,
            invert_after,
            invert_fails,
            invert_revert,
            pcm: pcm_of(pcm)?,
            inverted,
            invert_bits,
            invert_start,
            start_one,
        };
        let bits = vec![0u8; spec.kept_bits()];
        let frame = vec![0u8; frame_bits.div_ceil(8)];
        Ok(Self {
            s: pk::FrameSyncIn::with_storage(spec, bits, frame),
            stream,
            inverter,
        })
    }

    /// Finds the frames that the next bytes of the stream complete.
    ///
    /// # Arguments
    ///
    /// * `data`   - The bytes.
    /// * `invert` - What a bit is once AutoInvert has inverted the
    ///              stream, in place of its complement, or what a level
    ///              is, in place of its inversion, when `invert_bits` is
    ///              false; or None.
    ///
    /// # Returns
    ///
    /// The frames, each as bytes (its bits padded with zeros).
    ///
    /// # Errors
    ///
    /// `TypeError` if `data` isn't bytes-like, what `invert` raises,
    /// `PacketError` of kind `InvertFailed` or `InvertAnswer`, naming the
    /// stream and its InvertAlgorithm, when `invert` returns None or
    /// answers neither 0 nor 1, and of kind `FrameOutsideLock`, naming the
    /// stream and the state, when under `frames_given="reject"` the bytes
    /// complete a frame whose pattern was found outside Lock; either stops
    /// the synchronizer: the rest of the bytes are not taken.
    #[pyo3(signature = (data, invert = None))]
    fn push<'py>(
        &mut self,
        data: &Bound<'py, PyAny>,
        invert: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyList>> {
        let d = bytes_of(data)?;
        let invert = invert.filter(|f| !f.is_none());
        let names = (self.stream.as_str(), self.inverter.as_str());
        let s = &mut self.s;
        frames(data.py(), invert, names, |inv, add| match inv {
            Some(inv) => s.push_inverting(&d, Some(&inv), add),
            None => s.push_inverting(&d, None::<&pk::BitInvert>, add),
        })
    }

    /// Gives where the synchronizer stands: its state, how far Verify or
    /// Check has got, whether AutoInvert has inverted the stream, and how
    /// many times it has entered each state.
    ///
    /// # Returns
    ///
    /// Its status.
    fn status(&self) -> SyncStatus {
        SyncStatus { s: self.s.status() }
    }
}

/// Finds the frames of a VariableFrameStream in a stream of bytes: the
/// runtime's `FlagSync`, which `tcsxtce.packet.FlagSync` holds.
#[pyclass(module = "tcsxtce._native", name = "FlagSync")]
pub(crate) struct FlagSync {
    /// The synchronizer.
    s: pk::FlagSyncIn<Vec<u8>, Vec<u8>>,
    /// The stream's qualified name, for its errors.
    stream: String,
}

#[pymethods]
impl FlagSync {
    /// Makes a synchronizer hunting for a flag.
    ///
    /// # Arguments
    ///
    /// * `flag_bits`    - The flag's run of bits.
    /// * `flag_ones`    - Whether the run is of ones, else zeros.
    /// * `max_bits`     - The most bits a frame may have.
    /// * `pcm`          - The stream's PCM type.
    /// * `inverted`     - Whether the stream is inverted.
    /// * `invert_bits`  - Whether `inverted` complements the decoded bits
    ///                    (`--resolve-open invert-target:decoded-bits`),
    ///                    not inverts the levels before decoding
    ///                    (`levels`).
    /// * `invert_start` - Whether inverting the levels inverts an NRZ-M or
    ///                    NRZ-S stream's starting level too
    ///                    (`--resolve-open start-level:before-inversion`),
    ///                    not leaves it as it is after the inversion
    ///                    (`after-inversion`).
    /// * `start_one`    - Whether an NRZ-M or NRZ-S stream's starting
    ///                    level is 1 (`--resolve-open
    ///                    start-level-value:one`), not 0 (`zero`).
    /// * `too_long`     - What is done with a frame of more than
    ///                    `max_bits` (`--resolve-open frame-too-long`):
    ///                    `reject` or `truncate`.
    /// * `stream`       - The stream's qualified name, which an error
    ///                    names.
    ///
    /// # Returns
    ///
    /// The synchronizer.
    ///
    /// # Errors
    ///
    /// `ValueError` for a PCM type or a `too_long` there is none of, or a
    /// flag of fewer than 2 bits.
    #[new]
    #[pyo3(signature = (flag_bits, flag_ones, max_bits, pcm = "NRZL",
                        inverted = false, invert_bits = false,
                        invert_start = false, start_one = false,
                        too_long = "reject", stream = String::new()))]
    #[allow(clippy::too_many_arguments)] // Python's keyword arguments
    fn new(
        flag_bits: u32,
        flag_ones: bool,
        max_bits: usize,
        pcm: &str,
        inverted: bool,
        invert_bits: bool,
        invert_start: bool,
        start_one: bool,
        too_long: &str,
        stream: String,
    ) -> PyResult<Self> {
        if flag_bits < 2 {
            return Err(PyValueError::new_err("a flag of fewer than 2 bits"));
        }
        let Some(too_long) = pk::LongFrames::named(too_long) else {
            return Err(PyValueError::new_err(format!(
                "too_long {too_long:?} is no reading of --resolve-open \
                 frame-too-long: give \"reject\" or \"truncate\""
            )));
        };
        let spec = pk::FlagSpec {
            flag_bits,
            flag_ones,
            max_bits,
            pcm: pcm_of(pcm)?,
            inverted,
            invert_bits,
            invert_start,
            start_one,
            too_long,
        };
        let bits = vec![0u8; spec.kept_bits()];
        let frame = vec![0u8; (max_bits + 8) / 8];
        Ok(Self {
            s: pk::FlagSyncIn::with_storage(spec, bits, frame),
            stream,
        })
    }

    /// Finds the frames that the next bytes of the stream complete.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The frames, each as bytes (its bits padded with zeros).
    ///
    /// # Errors
    ///
    /// `TypeError` if `data` isn't bytes-like; `PacketError` of kind
    /// `FrameTooLong`, naming the stream, when under `too_long="reject"`
    /// the bytes complete a frame of more than `max_bits`, which stops the
    /// synchronizer: the rest of the bytes are not taken.
    fn push<'py>(
        &mut self,
        data: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyList>> {
        let d = bytes_of(data)?;
        let s = &mut self.s;
        frames(data.py(), None, (self.stream.as_str(), ""), |_, add| {
            s.push(&d, add)
        })
    }
}

/// Adds the synchronizers to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<SyncStatus>()?;
    m.add_class::<FrameSync>()?;
    m.add_class::<FlagSync>()?;
    Ok(())
}
