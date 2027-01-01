//! Streams: line codes and frame synchronizers, on
//! [`tcsxtce::flat::stream`].

use core::ffi::{c_int, c_uint, c_void};

use safer_ffi::prelude::*;
use tcsxtce::flat::stream::{
    kept_bit, pattern_at, pcm_of, FlagState, Flags, FrameState, Frames,
    FramesGiven, Invert, Line, LongFrames, SyncError, SyncStatus, SEARCH,
};
use tcsxtce::packet::{FlagSpec, FrameSpec};

use crate::error::{record_sync, xtce_pk_error, Name, XTCE_PK_OK};

/// Decodes the levels of a PCM stream into data bits: its line code and
/// state.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_line {
    /// The line code, `XTCE_PK_NRZL` to `XTCE_PK_BIPHASE_S`.
    pub pcm: c_int,
    /// Whether the stream is inverted.
    pub inverted: bool,
    /// What `inverted` and AutoInvert invert, as `--resolve-open
    /// invert-target` reads it: the decoded bits when true
    /// (`decoded-bits`), the levels before decoding when false
    /// (`levels`).
    pub invert_bits: bool,
    /// Whether inverting the levels inverts an NRZ-M or NRZ-S stream's
    /// starting level too, as `--resolve-open
    /// start-level:before-inversion` reads it, not leaves it as it is
    /// after the inversion (`after-inversion`).
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1, as
    /// `--resolve-open start-level-value:one` reads it, not 0 (`zero`).
    pub start_one: bool,
    /// The level before, for NRZ-M and NRZ-S, after any inversion of the
    /// levels.
    pub prev: u8,
    /// A bi-phase bit's first half, or `XTCE_PK_NO_BIT`.
    pub half: u8,
}

impl From<Line> for xtce_pk_line {
    fn from(l: Line) -> Self {
        Self {
            pcm: l.pcm,
            inverted: l.inverted,
            invert_bits: l.invert_bits,
            invert_start: l.invert_start,
            start_one: l.start_one,
            prev: l.prev,
            half: l.half,
        }
    }
}

impl From<xtce_pk_line> for Line {
    fn from(l: xtce_pk_line) -> Self {
        Self {
            pcm: l.pcm,
            inverted: l.inverted,
            invert_bits: l.invert_bits,
            invert_start: l.invert_start,
            start_one: l.start_one,
            prev: l.prev,
            half: l.half,
        }
    }
}

/// Called with each frame found: what the application gave, then the
/// frame's bits, padded with zeros, in bytes, and how many bytes there
/// are.
pub type xtce_pk_frame_fn =
    Option<extern "C" fn(*mut c_void, *const u8, usize)>;

/// An InvertAlgorithm: given a bit, or a level under `--resolve-open
/// invert-target:levels`, puts into `*out` what it is once AutoInvert has
/// inverted the stream, 0 or 1, and returns true, or returns false if it
/// can't say.  False stops the synchronizer with an error, as does an
/// answer that is neither 0 nor 1.
pub type xtce_pk_invert_fn = Option<extern "C" fn(u8, *mut u8) -> bool>;

/// An InvertAlgorithm, as `xtce_pk_invert_fn`, given first the `ctx` its
/// call was given, such as the algorithm's inputs.
pub type xtce_pk_invert_ctx_fn =
    Option<extern "C" fn(*const c_void, u8, *mut u8) -> bool>;

/// Makes a Rust callback of a C frame callback.
///
/// # Arguments
///
/// * `f`   - The C callback, or NULL to call nothing.
/// * `ctx` - What to pass it.
///
/// # Returns
///
/// A function that gives `f` each frame.
fn frames_to(f: xtce_pk_frame_fn, ctx: *mut c_void) -> impl FnMut(&[u8]) {
    move |frame: &[u8]| {
        if let Some(f) = f {
            f(ctx, frame.as_ptr(), frame.len());
        }
    }
}

/// Makes a Rust InvertAlgorithm of a C one.
///
/// # Arguments
///
/// * `f` - The C function, or NULL.
///
/// # Returns
///
/// A function that calls `f`, giving its answer, or `None` if it
/// returns false; or `None` for NULL.
fn inverter(f: xtce_pk_invert_fn) -> Option<impl Fn(u8) -> Option<u8> + Sync> {
    f.map(|f| {
        move |b| {
            let mut out = 0u8;
            f(b, &mut out).then_some(out)
        }
    })
}

/// The parameters of a FixedFrameStream, as generated code lays them out.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_frame_spec<'a> {
    /// The frame's size in bits.
    pub frame_bits: usize,
    /// The sync pattern's `pattern_bits` bits, right-aligned in
    /// `(pattern_bits + 7) / 8` bytes, most significant first; read only
    /// through the synchronizer's copy of the pointer and the length.
    pub pattern: Option<&'a u8>,
    /// The mask of the pattern's bits compared, laid out as `pattern`.
    pub mask: Option<&'a u8>,
    /// The pattern's size in bits.
    pub pattern_bits: c_uint,
    /// Where the pattern is in the frame, in bits from its start.
    pub location: usize,
    /// How many of the pattern's bits may be wrong.
    pub max_errors: c_uint,
    /// How many bits from where it should be a pattern may be found.
    pub aperture: usize,
    /// How many frames in a row Verify needs after the one Search found;
    /// 0 locks on that one.
    pub verify: c_uint,
    /// How many frames in a row Check needs.
    pub check: c_uint,
    /// With a `check` of 0, whether Check goes back to Lock at the time of
    /// the miss that took the stream there (`--resolve-open
    /// check-zero:relock-at-once`), not on to Search (`search-at-once`).
    pub check_relock: bool,
    /// Whether Check goes back to Lock at one good pattern found within
    /// `check` frames of the miss that took the stream there, and on to
    /// Search after `check` frames without one (`--resolve-open
    /// sync-check:within-frames`), not needs `check` good patterns in a
    /// row (`consecutive`).
    pub check_within: bool,
    /// Which frames are given, as `--resolve-open frames-given` reads it:
    /// `XTCE_PK_FRAMES_REJECT`, `XTCE_PK_FRAMES_LOCKED_ONLY` or
    /// `XTCE_PK_FRAMES_FROM_LOCKING`; any other code is read as
    /// `XTCE_PK_FRAMES_REJECT`.
    pub frames_given: c_int,
    /// How many bits Search passes before it inverts the stream; 0 never.
    pub invert_after: u64,
    /// The line code, `XTCE_PK_NRZL` to `XTCE_PK_BIPHASE_S`.
    pub pcm: c_int,
    /// Whether the stream is inverted.
    pub inverted: bool,
    /// How many times Verify fails, since the stream was last locked or
    /// inverted, before AutoInvert inverts it; 0 never.
    pub invert_fails: c_uint,
    /// Whether losing the lock undoes AutoInvert's inversion.
    pub invert_revert: bool,
    /// What `inverted` and AutoInvert invert, as `--resolve-open
    /// invert-target` reads it: the decoded bits when true
    /// (`decoded-bits`), the levels before decoding when false
    /// (`levels`).
    pub invert_bits: bool,
    /// Whether inverting the levels inverts an NRZ-M or NRZ-S stream's
    /// starting level too (`--resolve-open
    /// start-level:before-inversion`), not leaves it as it is after the
    /// inversion (`after-inversion`).
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1
    /// (`--resolve-open start-level-value:one`), not 0 (`zero`).
    pub start_one: bool,
    /// The stream's qualified name, a string constant, which an error of
    /// its InvertAlgorithm names; or NULL.
    pub stream: Name,
    /// The name of the stream's InvertAlgorithm, a string constant, or
    /// NULL for none.
    pub inverter: Name,
}

/// Finds the frames of a FixedFrameStream; see
/// [`tcsxtce::flat::stream::Frames`].  C code sets only `invert`; the
/// other fields are the library's.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_frame_sync<'a> {
    /// The stream's parameters.
    pub spec: &'a xtce_pk_frame_spec<'a>,
    /// The spec's pattern, with its length.
    pub pattern: c_slice::Ref<'a, u8>,
    /// The spec's mask, with its length.
    pub mask: c_slice::Ref<'a, u8>,
    /// The line decoder.
    pub line: xtce_pk_line,
    /// The bits kept, one per byte; its size is the most it keeps.
    pub bits: c_slice::Mut<'a, u8>,
    /// How many bits are kept.
    pub len: usize,
    /// The first kept bit's position in the whole stream.
    pub base: usize,
    /// `XTCE_PK_SEARCH`, `XTCE_PK_VERIFY`, `XTCE_PK_LOCK` or
    /// `XTCE_PK_CHECK`.
    pub state: c_int,
    /// Where Search looks next, in bits of the stream.
    pub pos: usize,
    /// Where the frame that started Verify starts.
    pub first: usize,
    /// Where the current frame starts.
    pub cur: usize,
    /// Whether the current frame's pattern was found.
    pub cur_good: bool,
    /// Whether the current frame is given once the place of the pattern
    /// after it has come, as the spec's `frames_given` says.
    pub cur_given: bool,
    /// The state the current frame's pattern was found in,
    /// `XTCE_PK_SEARCH` to `XTCE_PK_CHECK`.
    pub cur_from: c_int,
    /// Where the last frame whose pattern was found starts.
    pub last: usize,
    /// How many patterns in a row have been found, in Verify or Check.
    pub good: c_uint,
    /// How many bits Search has passed since it inverted the stream.
    pub searched: u64,
    /// How many times Verify has failed since the stream was last locked
    /// or inverted.
    pub fails: c_uint,
    /// In Check under the spec's `check_within`, the frames passed there
    /// without a good pattern, the miss that took it there not counted.
    pub missed: c_uint,
    /// 1 if AutoInvert has inverted the stream, else 0.
    pub flip: u8,
    /// How many times it has entered each state, indexed by
    /// `XTCE_PK_SEARCH` to `XTCE_PK_CHECK`; starting in Search isn't
    /// counted.
    pub entered: [u64; 4],
    /// An InvertAlgorithm: what a bit is once AutoInvert has inverted the
    /// stream, in place of its complement, or what a level is, in place
    /// of its inversion, when the spec's `invert_bits` is false (NULL for
    /// the complement or the inversion).
    pub invert: xtce_pk_invert_fn,
    /// Where a frame's bytes are built.
    pub frame: c_slice::Mut<'a, u8>,
}

impl<'a> xtce_pk_frame_sync<'a> {
    /// Gives the spec as the Rust runtime takes it.
    ///
    /// # Returns
    ///
    /// The spec, with the pattern and mask this holds.
    fn rust_spec(&self) -> FrameSpec<'a> {
        let sp = self.spec;
        FrameSpec {
            frame_bits: sp.frame_bits,
            pattern: self.pattern.as_slice(),
            mask: self.mask.as_slice(),
            pattern_bits: sp.pattern_bits,
            location: sp.location,
            max_errors: sp.max_errors,
            aperture: sp.aperture,
            verify: sp.verify,
            check: sp.check,
            check_relock: sp.check_relock,
            check_within: sp.check_within,
            frames_given: FramesGiven::of(sp.frames_given)
                .unwrap_or(FramesGiven::Reject),
            invert_after: sp.invert_after,
            invert_fails: sp.invert_fails,
            invert_revert: sp.invert_revert,
            pcm: pcm_of(sp.pcm),
            inverted: sp.inverted,
            invert_bits: sp.invert_bits,
            invert_start: sp.invert_start,
            start_one: sp.start_one,
        }
    }

    /// Gives the state as the Rust runtime holds it.
    ///
    /// # Returns
    ///
    /// The state.
    fn rust_state(&self) -> FrameState {
        FrameState {
            line: self.line.into(),
            len: self.len,
            base: self.base,
            state: self.state,
            pos: self.pos,
            first: self.first,
            cur: self.cur,
            cur_good: self.cur_good,
            cur_given: self.cur_given,
            cur_from: self.cur_from,
            last: self.last,
            good: self.good,
            searched: self.searched,
            fails: self.fails,
            missed: self.missed,
            flip: self.flip,
            entered: self.entered,
        }
    }

    /// Keeps a state the Rust runtime gave.
    ///
    /// # Arguments
    ///
    /// * `st` - The state.
    fn keep(&mut self, st: &FrameState) {
        self.line = st.line.into();
        self.len = st.len;
        self.base = st.base;
        self.state = st.state;
        self.pos = st.pos;
        self.first = st.first;
        self.cur = st.cur;
        self.cur_good = st.cur_good;
        self.cur_given = st.cur_given;
        self.cur_from = st.cur_from;
        self.last = st.last;
        self.good = st.good;
        self.searched = st.searched;
        self.fails = st.fails;
        self.missed = st.missed;
        self.flip = st.flip;
        self.entered = st.entered;
    }

    /// Runs a function of the Rust synchronizer on this one, keeping the
    /// state it leaves.
    ///
    /// # Arguments
    ///
    /// * `op` - What to do with the Rust synchronizer.
    ///
    /// # Returns
    ///
    /// What `op` gives.
    fn with<T>(
        &mut self,
        op: impl FnOnce(&mut Frames<'_, '_>) -> Result<T, SyncError>,
    ) -> Result<T, SyncError> {
        let invert = inverter(self.invert);
        self.with_invert(invert.as_ref().map(|i| i as Invert<'_>), op)
    }

    /// Runs a function of the Rust synchronizer on this one, as
    /// [`xtce_pk_frame_sync::with`] does, with an InvertAlgorithm in
    /// place of `invert`.
    ///
    /// # Arguments
    ///
    /// * `invert` - What a bit is once AutoInvert inverts the stream, or
    ///              `None` to complement it.
    /// * `op`     - What to do with the Rust synchronizer.
    ///
    /// # Returns
    ///
    /// What `op` gives; the state it leaves is kept either way.
    ///
    /// # Errors
    ///
    /// What `op` gives when the InvertAlgorithm fails.
    fn with_invert<T>(
        &mut self,
        invert: Option<Invert<'_>>,
        op: impl FnOnce(&mut Frames<'_, '_>) -> Result<T, SyncError>,
    ) -> Result<T, SyncError> {
        let spec = self.rust_spec();
        let mut st = self.rust_state();
        let got = op(&mut Frames {
            spec: &spec,
            st: &mut st,
            bits: &mut self.bits,
            frame: &mut self.frame,
            invert,
        });
        self.keep(&st);
        got
    }

    /// Gives C the status of something the Rust synchronizer did,
    /// recording its error, which names the stream and the
    /// InvertAlgorithm, or the state a refused frame was found in, as the
    /// spec does.
    ///
    /// # Arguments
    ///
    /// * `err` - Where to record an error, or `None`.
    /// * `got` - What the Rust synchronizer gave.
    /// * `out` - Filled in with the value, if there is one.
    ///
    /// # Returns
    ///
    /// `XTCE_PK_OK`, or the error's code.
    fn status<T>(
        &self,
        err: Option<&mut xtce_pk_error>,
        got: Result<T, SyncError>,
        out: &mut T,
    ) -> c_int {
        match got {
            Ok(v) => {
                *out = v;
                XTCE_PK_OK
            }
            Err(e) => record_sync(err, e, self.spec.stream, self.spec.inverter),
        }
    }
}

/// Where a FixedFrameStream's synchronizer stands between the bytes
/// pushed to it; see [`tcsxtce::flat::stream::SyncStatus`].
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct xtce_pk_sync_status {
    /// `XTCE_PK_SEARCH`, `XTCE_PK_VERIFY`, `XTCE_PK_LOCK` or
    /// `XTCE_PK_CHECK`.
    pub state: c_int,
    /// In Verify or Check, the good patterns in a row found so far in
    /// that state, not counting the one Search found; 0 in Search and
    /// Lock.
    pub good: c_uint,
    /// Whether AutoInvert has inverted the stream.
    pub inverted: bool,
    /// How many times it has entered each state, indexed by
    /// `XTCE_PK_SEARCH` to `XTCE_PK_CHECK`; starting in Search isn't
    /// counted.
    pub entered: [u64; 4],
}

impl From<SyncStatus> for xtce_pk_sync_status {
    fn from(s: SyncStatus) -> Self {
        Self {
            state: s.state.code(),
            good: s.good,
            inverted: s.inverted,
            entered: s.entered,
        }
    }
}

/// Gives where a FixedFrameStream's synchronizer stands: its state, how
/// far Verify or Check has got, whether AutoInvert has inverted the
/// stream, and how many times it has entered each state.  It allocates
/// nothing.
///
/// # Arguments
///
/// * `s` - The synchronizer.
///
/// # Returns
///
/// Its status.
#[ffi_export]
pub fn xtce_pk_frame_sync_status<'a>(
    s: &'a xtce_pk_frame_sync<'a>,
) -> xtce_pk_sync_status {
    s.rust_state().status().into()
}

/// Decodes one level of a PCM stream: a bi-phase bit takes two levels,
/// the stream starting on a bit's first half.
///
/// # Arguments
///
/// * `l`   - The line's code and state, updated.
/// * `raw` - The level, 0 or 1, before any inversion.
///
/// # Returns
///
/// The data bit the level completes, or `XTCE_PK_NO_BIT`.
#[ffi_export]
pub fn xtce_pk_line_decode(l: &mut xtce_pk_line, raw: u8) -> u8 {
    let mut line = Line::from(*l);
    let bit = line.decode(raw);
    *l = line.into();
    bit
}

/// Starts finding the frames of a FixedFrameStream, in Search.
///
/// # Arguments
///
/// * `s`       - The state to set up.
/// * `spec`    - The stream's parameters, which must outlive `s`.
/// * `pattern` - The spec's pattern, `(pattern_bits + 7) / 8` bytes.
/// * `mask`    - The spec's mask, as many bytes.
/// * `bits`    - Room for the bits kept, one per byte, which must
///               outlive `s`.
/// * `frame`   - Room for one frame's bytes, which must outlive `s`.
#[ffi_export]
pub fn xtce_pk_frame_sync_init<'a>(
    s: Out<'a, xtce_pk_frame_sync<'a>>,
    spec: &'a xtce_pk_frame_spec<'a>,
    pattern: c_slice::Ref<'a, u8>,
    mask: c_slice::Ref<'a, u8>,
    bits: c_slice::Mut<'a, u8>,
    frame: c_slice::Mut<'a, u8>,
) {
    let st = FrameState::new(Line::new(
        spec.pcm,
        spec.inverted,
        spec.invert_bits,
        spec.invert_start,
        spec.start_one,
    ));
    let mut sync = xtce_pk_frame_sync {
        spec,
        pattern,
        mask,
        line: st.line.into(),
        bits,
        len: 0,
        base: 0,
        state: 0,
        pos: 0,
        first: 0,
        cur: 0,
        cur_good: false,
        cur_given: false,
        cur_from: SEARCH,
        last: 0,
        good: 0,
        searched: 0,
        fails: 0,
        missed: 0,
        flip: 0,
        entered: [0; 4],
        invert: None,
        frame,
    };
    sync.keep(&st);
    s.write(sync);
}

/// Gives a kept bit, inverted if AutoInvert has inverted the stream.
///
/// # Arguments
///
/// * `s`   - The state.
/// * `i`   - The bit's position in the whole stream, at least the base.
/// * `out` - Where the bit goes.
/// * `err` - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_INVERT_FAILED` or `XTCE_PK_INVERT_ANSWER`
/// when the InvertAlgorithm's answer can't be used.
#[ffi_export]
pub fn xtce_pk_frame_bit<'a>(
    s: &'a xtce_pk_frame_sync<'a>,
    i: usize,
    out: &mut u8,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let invert = inverter(s.invert);
    let got = kept_bit(
        &s.bits,
        &s.rust_state(),
        invert.as_ref().map(|i| i as Invert<'_>),
        i,
    );
    s.status(err, got, out)
}

/// Checks for the sync pattern, allowing the spec's `max_errors` wrong
/// bits.
///
/// # Arguments
///
/// * `s`   - The state.
/// * `at`  - The bit, in the whole stream, the frame would start at.
/// * `out` - Where whether the pattern is there, at its `location` in
///           the frame, goes.
/// * `err` - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_INVERT_FAILED` or `XTCE_PK_INVERT_ANSWER`
/// when the InvertAlgorithm's answer can't be used.
#[ffi_export]
pub fn xtce_pk_frame_matches<'a>(
    s: &'a xtce_pk_frame_sync<'a>,
    at: usize,
    out: &mut bool,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let invert = inverter(s.invert);
    let spec = s.rust_spec();
    let invert = invert.as_ref().map(|i| i as Invert<'_>);
    let got = pattern_at(&spec, &s.bits, &s.rust_state(), invert, at);
    s.status(err, got, out)
}

/// Gives the frame at a position to a callback.
///
/// # Arguments
///
/// * `s`   - The state.
/// * `at`  - The bit, in the whole stream, the frame starts at.
/// * `f`   - The callback.
/// * `ctx` - What to pass `f`.
/// * `err` - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_INVERT_FAILED` or `XTCE_PK_INVERT_ANSWER`
/// when the InvertAlgorithm's answer can't be used, `f` not called.
#[ffi_export]
pub fn xtce_pk_frame_emit<'a>(
    s: &'a mut xtce_pk_frame_sync<'a>,
    at: usize,
    f: xtce_pk_frame_fn,
    ctx: *mut c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = s.with(|r| r.emit(at, &mut frames_to(f, ctx)));
    s.status(err, got, &mut ())
}

/// Runs the state machine of a FixedFrameStream's synchronizer over the
/// bits it holds, then drops the bits it no longer needs.
///
/// # Arguments
///
/// * `s`   - The state.
/// * `f`   - Given each frame found.
/// * `ctx` - What to pass `f`.
/// * `err` - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_INVERT_FAILED` or `XTCE_PK_INVERT_ANSWER`
/// when the InvertAlgorithm's answer can't be used, which stops it,
/// keeping every bit it holds; or `XTCE_PK_FRAME_OUTSIDE_LOCK` when the
/// spec's `frames_given` is `XTCE_PK_FRAMES_REJECT` and the bits complete
/// a frame found outside Lock, which stops it the same way.
#[ffi_export]
pub fn xtce_pk_frame_run<'a>(
    s: &'a mut xtce_pk_frame_sync<'a>,
    f: xtce_pk_frame_fn,
    ctx: *mut c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = s.with(|r| r.run(&mut frames_to(f, ctx)));
    s.status(err, got, &mut ())
}

/// Takes the next bytes of a FixedFrameStream, and gives `f` each frame
/// they complete.
///
/// # Arguments
///
/// * `s`    - The state.
/// * `data` - The bytes.
/// * `f`    - Given each frame found.
/// * `ctx`  - What to pass `f`.
/// * `err`  - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_INVERT_FAILED` or `XTCE_PK_INVERT_ANSWER`
/// when the InvertAlgorithm's answer can't be used, or
/// `XTCE_PK_FRAME_OUTSIDE_LOCK` when the spec's `frames_given` is
/// `XTCE_PK_FRAMES_REJECT` and the bytes complete a frame found outside
/// Lock, either of which stops it: the bytes after the one it was taking
/// are not taken.
#[ffi_export]
pub fn xtce_pk_frame_sync_push<'a>(
    s: &'a mut xtce_pk_frame_sync<'a>,
    data: c_slice::Ref<'_, u8>,
    f: xtce_pk_frame_fn,
    ctx: *mut c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let got = s.with(|r| r.push(data.as_slice(), &mut frames_to(f, ctx)));
    s.status(err, got, &mut ())
}

/// Takes the next bytes of a FixedFrameStream, as
/// `xtce_pk_frame_sync_push` does, with an InvertAlgorithm given
/// `invert_ctx` in place of the synchronizer's `invert`.
///
/// # Arguments
///
/// * `s`          - The state.
/// * `data`       - The bytes.
/// * `f`          - Given each frame found.
/// * `ctx`        - What to pass `f`.
/// * `invert`     - What a bit is once AutoInvert inverts the stream, or
///                  NULL to complement it.
/// * `invert_ctx` - What `invert` is given first, such as the inputs of
///                  its algorithm; used only during the call.
/// * `err`        - Where an error is recorded, or NULL.
///
/// # Returns
///
/// As `xtce_pk_frame_sync_push`.
#[ffi_export]
pub fn xtce_pk_frame_sync_push_ctx<'a>(
    s: &'a mut xtce_pk_frame_sync<'a>,
    data: c_slice::Ref<'_, u8>,
    f: xtce_pk_frame_fn,
    ctx: *mut c_void,
    invert: xtce_pk_invert_ctx_fn,
    invert_ctx: *const c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    let inv = invert.map(|g| {
        move |b| {
            let mut out = 0u8;
            g(invert_ctx, b, &mut out).then_some(out)
        }
    });
    let inv = inv.as_ref().map(|i| i as Invert<'_>);
    let got =
        s.with_invert(inv, |r| r.push(data.as_slice(), &mut frames_to(f, ctx)));
    s.status(err, got, &mut ())
}

/// The parameters of a VariableFrameStream, as generated code lays them
/// out.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_flag_spec {
    /// How many flag bits in a row make a flag.
    pub flag_bits: c_uint,
    /// Whether the flag's bits are ones, not zeros.
    pub flag_ones: bool,
    /// The most bits a frame has.
    pub max_bits: usize,
    /// The line code, `XTCE_PK_NRZL` to `XTCE_PK_BIPHASE_S`.
    pub pcm: c_int,
    /// Whether the stream is inverted.
    pub inverted: bool,
    /// Whether `inverted` complements the decoded bits (`--resolve-open
    /// invert-target:decoded-bits`), not inverts the levels before
    /// decoding (`levels`).
    pub invert_bits: bool,
    /// Whether inverting the levels inverts an NRZ-M or NRZ-S stream's
    /// starting level too (`--resolve-open
    /// start-level:before-inversion`), not leaves it as it is after the
    /// inversion (`after-inversion`).
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1
    /// (`--resolve-open start-level-value:one`), not 0 (`zero`).
    pub start_one: bool,
    /// What is done with a frame of more than `max_bits`, as
    /// `--resolve-open frame-too-long` reads it: `XTCE_PK_LONG_REJECT`
    /// or `XTCE_PK_LONG_TRUNCATE`; any other code is read as
    /// `XTCE_PK_LONG_REJECT`.
    pub too_long: c_int,
    /// The stream's qualified name, a string constant, which an error of
    /// its synchronizer names; or NULL.
    pub stream: Name,
}

/// Finds the frames of a VariableFrameStream; see
/// [`tcsxtce::flat::stream::Flags`].  Its fields are the library's.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug)]
pub struct xtce_pk_flag_sync<'a> {
    /// The stream's parameters.
    pub spec: &'a xtce_pk_flag_spec,
    /// The line decoder.
    pub line: xtce_pk_line,
    /// The bits kept, one per byte: `max_bits + flag_bits + 2` of them.
    pub bits: c_slice::Mut<'a, u8>,
    /// How many bits of the frame have been taken, counting any not kept.
    pub len: usize,
    /// How many flag bits in a row have been taken.
    pub run: c_uint,
    /// Whether it is looking for a flag, not in a frame.
    pub hunting: bool,
    /// Where a frame's bytes are built.
    pub frame: c_slice::Mut<'a, u8>,
}

impl xtce_pk_flag_sync<'_> {
    /// Runs a function of the Rust synchronizer on this one, keeping the
    /// state it leaves, and gives C its status, recording its error,
    /// which names the stream as the spec does.
    ///
    /// # Arguments
    ///
    /// * `err` - Where an error is recorded, or NULL.
    /// * `op`  - What to do with the Rust synchronizer.
    ///
    /// # Returns
    ///
    /// `XTCE_PK_OK`, or the code of the error `op` gives.
    fn with(
        &mut self,
        err: Option<&mut xtce_pk_error>,
        op: impl FnOnce(&mut Flags<'_>) -> Result<(), SyncError>,
    ) -> c_int {
        let sp = self.spec;
        let spec = FlagSpec {
            flag_bits: sp.flag_bits,
            flag_ones: sp.flag_ones,
            max_bits: sp.max_bits,
            pcm: pcm_of(sp.pcm),
            inverted: sp.inverted,
            invert_bits: sp.invert_bits,
            invert_start: sp.invert_start,
            start_one: sp.start_one,
            too_long: LongFrames::of(sp.too_long).unwrap_or(LongFrames::Reject),
        };
        let mut st = FlagState {
            line: self.line.into(),
            len: self.len,
            run: self.run,
            hunting: self.hunting,
        };
        let got = op(&mut Flags {
            spec: &spec,
            st: &mut st,
            bits: &mut self.bits,
            frame: &mut self.frame,
        });
        self.line = st.line.into();
        self.len = st.len;
        self.run = st.run;
        self.hunting = st.hunting;
        match got {
            Ok(()) => XTCE_PK_OK,
            Err(e) => record_sync(err, e, sp.stream, None),
        }
    }
}

/// Starts finding the frames of a VariableFrameStream, hunting for a
/// flag.
///
/// # Arguments
///
/// * `s`     - The state to set up.
/// * `spec`  - The stream's parameters, which must outlive `s`.
/// * `bits`  - Room for `max_bits + flag_bits + 2` bits, one per byte,
///             which must outlive `s`.
/// * `frame` - Room for one frame's bytes, `(max_bits + 8) / 8`, which
///             must outlive `s`.
#[ffi_export]
pub fn xtce_pk_flag_sync_init<'a>(
    s: Out<'a, xtce_pk_flag_sync<'a>>,
    spec: &'a xtce_pk_flag_spec,
    bits: c_slice::Mut<'a, u8>,
    frame: c_slice::Mut<'a, u8>,
) {
    let st = FlagState::new(Line::new(
        spec.pcm,
        spec.inverted,
        spec.invert_bits,
        spec.invert_start,
        spec.start_one,
    ));
    s.write(xtce_pk_flag_sync {
        spec,
        line: st.line.into(),
        bits,
        len: st.len,
        run: st.run,
        hunting: st.hunting,
        frame,
    });
}

/// Takes one data bit of a VariableFrameStream: drops stuffed bits, ends
/// a frame at a flag, aborts one that has more than `flag_bits` in a row,
/// and cuts or refuses one longer than `max_bits`, as the spec's
/// `too_long` says.
///
/// # Arguments
///
/// * `s`   - The state.
/// * `b`   - The bit, 0 or 1.
/// * `f`   - Given each frame found.
/// * `ctx` - What to pass `f`.
/// * `err` - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_FRAME_TOO_LONG` when the bit ends a frame
/// of more than `max_bits` and the spec's `too_long` is
/// `XTCE_PK_LONG_REJECT`; the synchronizer goes on from the flag after
/// the frame.
#[ffi_export]
pub fn xtce_pk_flag_bit<'a>(
    s: &'a mut xtce_pk_flag_sync<'a>,
    b: u8,
    f: xtce_pk_frame_fn,
    ctx: *mut c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    s.with(err, |r| r.bit(b, &mut frames_to(f, ctx)))
}

/// Takes the next bytes of a VariableFrameStream, and gives `f` each
/// frame they complete.
///
/// # Arguments
///
/// * `s`    - The state.
/// * `data` - The bytes.
/// * `f`    - Given each frame found.
/// * `ctx`  - What to pass `f`.
/// * `err`  - Where an error is recorded, or NULL.
///
/// # Returns
///
/// `XTCE_PK_OK`, or `XTCE_PK_FRAME_TOO_LONG` when the bytes complete a
/// frame of more than `max_bits` and the spec's `too_long` is
/// `XTCE_PK_LONG_REJECT`, which stops it: the bits after the one that
/// ended the frame are not taken.
#[ffi_export]
pub fn xtce_pk_flag_sync_push<'a>(
    s: &'a mut xtce_pk_flag_sync<'a>,
    data: c_slice::Ref<'_, u8>,
    f: xtce_pk_frame_fn,
    ctx: *mut c_void,
    err: Option<&mut xtce_pk_error>,
) -> c_int {
    s.with(err, |r| r.push(data.as_slice(), &mut frames_to(f, ctx)))
}
