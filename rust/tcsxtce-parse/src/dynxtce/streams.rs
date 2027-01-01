//! Streams: the frame synchronizers of a mission's FixedFrameStreams and
//! VariableFrameStreams, and the decoding of its CustomStreams, run by
//! the runtime's `FrameSync` and `FlagSync` as the code generated for the
//! mission runs them, each stream fed by the one its input comes from.

use std::fmt;

use std::sync::Arc;

use crate::packet::{
    BitInvert, FlagSpec, FlagSync, FrameSpec, FrameSync, FramesGiven,
    LongFrames, Pcm, SyncError, SyncStatus,
};

use crate::dynxtce::funcs::{
    BitInvertFn, BitInvertInFn, StreamDecodeFn, StreamDecodeInFn,
};
use crate::dynxtce::{Algorithm, Inputs};
use crate::model::{HookInput, Input, Stream};
use crate::setting::Spelling;

/// Why a stream stopped taking bytes: the InvertAlgorithm of the stream
/// pushed to, or of one its input comes from, gave no answer, or one
/// that is neither 0 nor 1; or, under `--resolve-open
/// frames-given:reject`, the bytes complete a frame of one of them whose
/// pattern was found outside Lock; or, under `--resolve-open
/// frame-too-long:reject`, a variable frame stream's frame longer than
/// the largest container it holds; or such a CustomStream's
/// DecodingAlgorithm reported that it can't decode the bytes it was
/// given.  [`Deframer::describe`] gives its message, which names the
/// stream and the algorithm, or the state the frame was found in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamError {
    /// Which stream's: 0 for the one pushed to, 1 for the one its input
    /// comes from, 2 for that one's, and so on, as
    /// [`Deframer::sync_status`] counts them.
    pub depth: usize,
    /// What its synchronizer or its algorithm did.
    pub why: StreamFault,
}

/// What a stream's synchronizer or algorithm did that stopped the stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StreamFault {
    /// Its synchronizer stopped: its InvertAlgorithm gave no answer, or
    /// one that is neither 0 nor 1, or, under `--resolve-open
    /// frames-given:reject`, the bytes complete a frame found outside
    /// Lock, or, under `--resolve-open frame-too-long:reject`, a frame
    /// longer than the largest container the stream holds.
    Sync(SyncError),
    /// Its DecodingAlgorithm, a CustomStream's, returned false: it can't
    /// decode the bytes it was given.
    Decode,
}

impl StreamFault {
    /// Gives the kind of the packet runtime's error the fault is, as
    /// [`crate::packet::PacketError::kind`] names it.
    ///
    /// # Returns
    ///
    /// `InvertFailed`, `InvertAnswer`, `FrameOutsideLock`,
    /// `FrameTooLong` or `DecodeFailed`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Sync(e) => e.kind(),
            Self::Decode => "DecodeFailed",
        }
    }

    /// Gives the numbers the fault's message holds.
    ///
    /// # Returns
    ///
    /// A synchronizer's, as [`SyncError::numbers`] gives them; 0 and 0
    /// for a DecodingAlgorithm.
    pub fn numbers(&self) -> (usize, usize) {
        match self {
            Self::Sync(e) => e.numbers(),
            Self::Decode => (0, 0),
        }
    }
}

/// What runs a stream: a synchronizer of some size.
trait Push: fmt::Debug + Send + Sync {
    /// Takes the stream's next bytes, giving `f` each frame they complete.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    /// * `f`    - Called with each frame.
    ///
    /// # Errors
    ///
    /// What the synchronizer's InvertAlgorithm did that stopped it.
    fn push(
        &mut self,
        data: &[u8],
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), SyncError>;

    /// Takes the stream's next bytes, as [`Push::push`] does, with an
    /// InvertAlgorithm in place of the synchronizer's own; one that
    /// doesn't invert ignores it.
    ///
    /// # Arguments
    ///
    /// * `data`   - The bytes.
    /// * `invert` - What a bit or a level is once AutoInvert inverts the
    ///              stream, as `BitInvertFn` says.
    /// * `f`      - Called with each frame.
    ///
    /// # Errors
    ///
    /// What `invert` did that stopped the synchronizer.
    fn push_inverting(
        &mut self,
        data: &[u8],
        invert: &dyn Fn(u8) -> Option<u8>,
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), SyncError>;

    /// Gives where a synchronizer with sync states stands.
    ///
    /// # Returns
    ///
    /// Its status, or `None` for one without sync states.
    fn status(&self) -> Option<SyncStatus>;

    /// Copies the synchronizer, its state and buffers with it.
    ///
    /// # Returns
    ///
    /// The copy.
    fn boxed_clone<'s>(&self) -> Box<dyn Push + 's>
    where
        Self: 's;
}

impl<const B: usize, const Y: usize> Push for FrameSync<'_, B, Y> {
    fn push(
        &mut self,
        data: &[u8],
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), SyncError> {
        FrameSync::push(self, data, f)
    }

    fn push_inverting(
        &mut self,
        data: &[u8],
        invert: &dyn Fn(u8) -> Option<u8>,
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), SyncError> {
        FrameSync::push_inverting(self, data, Some(&invert), f)
    }

    fn status(&self) -> Option<SyncStatus> {
        Some(FrameSync::status(self))
    }

    fn boxed_clone<'s>(&self) -> Box<dyn Push + 's>
    where
        Self: 's,
    {
        Box::new(self.clone())
    }
}

impl<const B: usize, const Y: usize> Push for FlagSync<B, Y> {
    fn push(
        &mut self,
        data: &[u8],
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), SyncError> {
        FlagSync::push(self, data, f)
    }

    fn push_inverting(
        &mut self,
        data: &[u8],
        _invert: &dyn Fn(u8) -> Option<u8>,
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), SyncError> {
        FlagSync::push(self, data, f)
    }

    fn status(&self) -> Option<SyncStatus> {
        None
    }

    fn boxed_clone<'s>(&self) -> Box<dyn Push + 's>
    where
        Self: 's,
    {
        Box::new(self.clone())
    }
}

/// A stream's algorithm's Constants, as its function is given them.
#[derive(Debug, Clone)]
struct Consts<'m> {
    /// Their names, as the stream has them.
    names: &'m [HookInput],
    /// Their values.
    values: Vec<Input>,
}

impl<'m> Consts<'m> {
    /// Takes the Constants of a stream's algorithm.
    ///
    /// # Arguments
    ///
    /// * `names`  - Their names.
    /// * `values` - Their texts, in the same order.
    ///
    /// # Returns
    ///
    /// The Constants.
    fn of(names: &'m [HookInput], values: &[String]) -> Self {
        Consts {
            names,
            values: values.iter().map(|v| Input::Const(v.clone())).collect(),
        }
    }

    /// Gives the Constants as a function is given them.
    ///
    /// # Returns
    ///
    /// The inputs.
    fn inputs(&self) -> Inputs<'_> {
        Inputs::constants(self.names, &self.values)
    }
}

/// A stream's InvertAlgorithm's function.
#[derive(Clone)]
enum Invert<'m> {
    /// None: AutoInvert complements the bits.
    None,
    /// One without inputs, which the synchronizer calls through an
    /// adapter while it runs.
    Plain(Arc<BitInvertFn>),
    /// One given the algorithm's Constants.
    Given(Arc<BitInvertInFn>, Consts<'m>),
}

/// What a stream's frames come from.
enum Inner<'m> {
    /// A synchronizer, and its InvertAlgorithm's function.
    Sync(Box<dyn Push + 'm>, Invert<'m>),
    /// A CustomStream's DecodingAlgorithm.
    Custom(Arc<StreamDecodeFn>),
    /// A CustomStream's DecodingAlgorithm, given its Constants.
    CustomIn(Arc<StreamDecodeInFn>, Consts<'m>),
}

impl Clone for Inner<'_> {
    fn clone(&self) -> Self {
        match self {
            Inner::Sync(s, i) => Inner::Sync(s.boxed_clone(), i.clone()),
            Inner::Custom(d) => Inner::Custom(d.clone()),
            Inner::CustomIn(d, c) => Inner::CustomIn(d.clone(), c.clone()),
        }
    }
}

impl fmt::Debug for Inner<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Inner::Sync(s, _) => s.fmt(f),
            Inner::Custom(_) | Inner::CustomIn(..) => f.write_str("Custom"),
        }
    }
}

/// A stream of a mission, which takes the stream's bytes as they arrive
/// and gives each frame they complete, as the generated code's stream
/// types do. It borrows its sync pattern from the mission. A clone is a
/// copy of the stream as it stands, its synchronizers' state with it.
#[derive(Debug, Clone)]
pub struct Deframer<'m> {
    /// The stream, whose names an error gives.
    stream: &'m Stream,
    /// What its frames come from.
    inner: Inner<'m>,
    /// The stream its input comes from, if any.
    feeder: Option<Box<Deframer<'m>>>,
}

impl Deframer<'_> {
    /// Takes the stream's next bytes, and gives `f` each frame they
    /// complete (its bits padded with zeros), or for a CustomStream, the
    /// bytes it decodes.
    ///
    /// # Arguments
    ///
    /// * `data` - The stream's next bytes, in the order they arrive.
    /// * `f`    - Called with the bytes of each frame.
    ///
    /// # Errors
    ///
    /// A [`StreamError`] when the InvertAlgorithm of the stream, or of
    /// one its input comes from, gives no answer, or one that is neither
    /// 0 nor 1, when, under `--resolve-open frames-given:reject`, the
    /// bytes complete a frame of one of them whose pattern was found
    /// outside Lock, when, under `--resolve-open frame-too-long:reject`,
    /// they complete a frame of one of them longer than the largest
    /// container it holds, or when such a CustomStream's DecodingAlgorithm
    /// returns false. It stops the stream where it was: the rest of the
    /// bytes are not taken, and the frames they would complete are not
    /// given.
    pub fn push(
        &mut self,
        data: &[u8],
        mut f: impl FnMut(&[u8]),
    ) -> Result<(), StreamError> {
        self.push_dyn(data, &mut f)
    }

    /// Takes the stream's next bytes, as [`Deframer::push`] does.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    /// * `f`    - Called with each frame.
    ///
    /// # Errors
    ///
    /// As [`Deframer::push`].
    fn push_dyn(
        &mut self,
        data: &[u8],
        f: &mut dyn FnMut(&[u8]),
    ) -> Result<(), StreamError> {
        let inner = &mut self.inner;
        // The first error this stream's synchronizer gives, after which
        // it takes nothing more of what its feeder gives.
        let mut failed = None;
        let mut own = |x: &[u8]| {
            if failed.is_some() {
                return;
            }
            let got = match inner {
                Inner::Sync(s, Invert::None) => {
                    s.push(x, f).map_err(StreamFault::Sync)
                }
                Inner::Sync(s, Invert::Plain(i)) => {
                    let _a = crate::dynxtce::funcs::bit_invert(Some(&*i));
                    s.push(x, f).map_err(StreamFault::Sync)
                }
                Inner::Sync(s, Invert::Given(i, c)) => {
                    let ins = c.inputs();
                    s.push_inverting(x, &|b| i(&ins, b), f)
                        .map_err(StreamFault::Sync)
                }
                Inner::Custom(d) => {
                    d(x, f).then_some(()).ok_or(StreamFault::Decode)
                }
                Inner::CustomIn(d, c) => d(&c.inputs(), x, f)
                    .then_some(())
                    .ok_or(StreamFault::Decode),
            };
            if let Err(why) = got {
                failed = Some(StreamError { depth: 0, why });
            }
        };
        match &mut self.feeder {
            None => own(data),
            Some(fd) => {
                fd.push_dyn(data, &mut own).map_err(|e| StreamError {
                    depth: e.depth + 1,
                    why: e.why,
                })?
            }
        }
        failed.map_or(Ok(()), Err)
    }

    /// Gives the names an error of the stream's names: that of the stream
    /// whose synchronizer or algorithm stopped it, and that of the
    /// algorithm, its InvertAlgorithm or its DecodingAlgorithm, or of the
    /// state a refused frame was found in.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    ///
    /// # Returns
    ///
    /// The stream's qualified name and its algorithm's name, or the
    /// state's, or `None` if there is no stream as deep as the error
    /// says.
    pub fn error_names(&self, e: &StreamError) -> Option<(&str, &str)> {
        let mut d = self;
        for _ in 0..e.depth {
            d = d.feeder.as_deref()?;
        }
        let second = match &e.why {
            StreamFault::Sync(s) => s.second(&d.stream.inverter),
            StreamFault::Decode => &d.stream.decoder,
        };
        Some((&d.stream.key, second))
    }

    /// Writes the message of an error of the stream, naming the stream
    /// and its algorithm or the state, any setting it names in a front
    /// end's terms.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The message.
    pub fn describe(&self, e: &StreamError, spelling: Spelling) -> String {
        let mut out = String::new();
        // Writing to a String can't fail.
        let _ = self.write_error(e, spelling, &mut out);
        out
    }

    /// Writes the message of an error of the stream, as
    /// [`Deframer::describe`] gives it, allocating nothing.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `spelling` - The front end's terms.
    /// * `f`        - Where the message is written.
    ///
    /// # Returns
    ///
    /// Nothing.
    ///
    /// # Errors
    ///
    /// What `f` gives when it can't be written to.
    pub fn write_error(
        &self,
        e: &StreamError,
        spelling: Spelling,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        let (stream, algorithm) = self.error_names(e).unwrap_or(("", ""));
        let (given, answer) = e.why.numbers();
        // The kind is always one the runtime knows.
        crate::packet::write_error_message_as(
            e.why.kind(),
            stream,
            algorithm,
            [&given, &answer],
            spelling,
            f,
        )
        .unwrap_or(Ok(()))
    }

    /// Gives where the synchronizer of the stream, or of one its input
    /// comes from, stands: its state, how far Verify or Check has got,
    /// whether AutoInvert has inverted the stream, and how many times it
    /// has entered each state.  It allocates nothing.
    ///
    /// # Arguments
    ///
    /// * `depth` - Which stream: 0 for this one, 1 for the one its input
    ///             comes from, 2 for that one's, and so on.
    ///
    /// # Returns
    ///
    /// The status, or `None` where there is no stream that deep or it has
    /// no sync states: a VariableFrameStream or a CustomStream.
    pub fn sync_status(&self, depth: usize) -> Option<SyncStatus> {
        let mut d = self;
        for _ in 0..depth {
            d = d.feeder.as_deref()?;
        }
        match &d.inner {
            Inner::Sync(s, _) => s.status(),
            Inner::Custom(_) | Inner::CustomIn(..) => None,
        }
    }
}

/// The most bits a synchronizer keeps that the codec runs.
pub(crate) const MAX_BITS: usize = 1 << 22;

/// Gives the runtime's PCM type of a stream's.
///
/// # Arguments
///
/// * `pcm` - The PCM type, as XTCE names it.
///
/// # Returns
///
/// The runtime's.
fn pcm(pcm: &str) -> Pcm {
    Pcm::from_name(pcm).unwrap_or(Pcm::Nrzl)
}

/// Gives the bytes of a pattern or mask, most significant first, as the
/// runtime takes them.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - Its bits.
///
/// # Returns
///
/// The bytes.
fn pattern_bytes(v: &num_bigint::BigInt, bits: i64) -> Vec<u8> {
    let n = (bits.max(0) as usize).div_ceil(8);
    let (_, b) = v.to_bytes_be();
    let mut out = vec![0u8; n.saturating_sub(b.len())];
    out.extend_from_slice(&b[b.len().saturating_sub(n)..]);
    out
}

/// The sync patterns and masks of a mission's streams, which its
/// deframers borrow.
#[derive(Debug, Default)]
pub(crate) struct Patterns {
    /// Each FixedFrameStream's pattern and mask, by its qualified name.
    by_stream: std::collections::HashMap<String, (Vec<u8>, Vec<u8>)>,
}

impl Patterns {
    /// Makes the patterns and masks of some streams.
    ///
    /// # Arguments
    ///
    /// * `streams` - The streams.
    /// * `recs`    - The records of the model.
    ///
    /// # Returns
    ///
    /// Their patterns and masks.
    pub(crate) fn new(
        streams: &[crate::dump::Mut<Stream>],
        recs: &crate::model::Records,
    ) -> Self {
        let mut p = Patterns::default();
        for st in streams {
            let st = st.get(recs);
            if !st.fixed {
                continue;
            }
            let pat = pattern_bytes(&st.pattern, st.pattern_bits);
            let mask = pattern_bytes(&st.mask, st.pattern_bits);
            p.by_stream.insert(st.key.clone(), (pat, mask));
        }
        p
    }
}

/// Makes a synchronizer whose buffers are of the least size that holds a
/// stream's: it keeps `B` bits and makes frames of up to `B / 8 + 8`
/// bytes.
macro_rules! sized {
    ($bits:expr, $make:ident) => {
        match $bits {
            n if n <= 1 << 8 => $make!({ 1 << 8 }, { (1 << 8) / 8 + 8 }),
            n if n <= 1 << 9 => $make!({ 1 << 9 }, { (1 << 9) / 8 + 8 }),
            n if n <= 1 << 10 => $make!({ 1 << 10 }, { (1 << 10) / 8 + 8 }),
            n if n <= 1 << 11 => $make!({ 1 << 11 }, { (1 << 11) / 8 + 8 }),
            n if n <= 1 << 12 => $make!({ 1 << 12 }, { (1 << 12) / 8 + 8 }),
            n if n <= 1 << 13 => $make!({ 1 << 13 }, { (1 << 13) / 8 + 8 }),
            n if n <= 1 << 14 => $make!({ 1 << 14 }, { (1 << 14) / 8 + 8 }),
            n if n <= 1 << 15 => $make!({ 1 << 15 }, { (1 << 15) / 8 + 8 }),
            n if n <= 1 << 16 => $make!({ 1 << 16 }, { (1 << 16) / 8 + 8 }),
            n if n <= 1 << 17 => $make!({ 1 << 17 }, { (1 << 17) / 8 + 8 }),
            n if n <= 1 << 18 => $make!({ 1 << 18 }, { (1 << 18) / 8 + 8 }),
            n if n <= 1 << 19 => $make!({ 1 << 19 }, { (1 << 19) / 8 + 8 }),
            n if n <= 1 << 20 => $make!({ 1 << 20 }, { (1 << 20) / 8 + 8 }),
            n if n <= 1 << 21 => $make!({ 1 << 21 }, { (1 << 21) / 8 + 8 }),
            _ => $make!({ 1 << 22 }, { (1 << 22) / 8 + 8 }),
        }
    };
}

/// The stack a thread making a synchronizer gets, per byte of it, on top
/// of [`STACK_MARGIN`]. It is the larger of what debug and release builds
/// need: making the largest the tests make, 590,076 bytes, needed about
/// 3,560,000 bytes of stack in a debug build, which copies the value as
/// it moves, and about 31,000 in a release build, which makes it in
/// place.
const STACK_PER_BYTE: usize = 6;

/// The stack a thread making a synchronizer gets beyond what
/// [`STACK_PER_BYTE`] gives.
const STACK_MARGIN: usize = 1 << 20;

/// Makes a value on a thread of its own with a stack that holds it, so
/// that a large synchronizer never overflows the caller's stack on its
/// way to the heap.
///
/// # Arguments
///
/// * `bytes` - About how large it is.
/// * `f`     - Makes it.
///
/// # Returns
///
/// It, on the heap.
fn on_big_stack<'m>(
    bytes: usize,
    f: impl FnOnce() -> Box<dyn Push + 'm> + Send,
) -> Box<dyn Push + 'm> {
    if bytes < 1 << 16 {
        return f();
    }
    std::thread::scope(|sc| {
        std::thread::Builder::new()
            .stack_size(STACK_PER_BYTE * bytes + STACK_MARGIN)
            .spawn_scoped(sc, f)
            .expect("a thread to make a stream's synchronizer")
            .join()
            .expect("a stream's synchronizer")
    })
}

/// Makes the synchronizer of a FixedFrameStream or VariableFrameStream.
///
/// # Arguments
///
/// * `st`       - The stream.
/// * `patterns` - The mission's sync patterns and masks.
/// * `invert`   - Its InvertAlgorithm's function, if it has one.
///
/// # Returns
///
/// The synchronizer.
fn synchronizer<'m>(
    st: &Stream,
    patterns: &'m Patterns,
    invert: Option<BitInvert>,
) -> Box<dyn Push + 'm> {
    let (bits, _) = st.sync_capacity();
    if st.fixed {
        let (pattern, mask) = &patterns.by_stream[&st.key];
        let spec = FrameSpec {
            frame_bits: st.frame_bits.max(0) as usize,
            pattern,
            mask,
            pattern_bits: st.pattern_bits as u32,
            location: st.location.max(0) as usize,
            max_errors: st.max_errors as u32,
            aperture: st.aperture.max(0) as usize,
            verify: st.verify as u32,
            check: st.check as u32,
            check_relock: st.check_relock,
            check_within: st.check_within,
            frames_given: FramesGiven::named(&st.frames_given)
                .unwrap_or(FramesGiven::Reject),
            invert_after: st.invert_after.max(0) as u64,
            invert_fails: u32::try_from(st.invert_fails).unwrap_or(u32::MAX),
            invert_revert: st.invert_revert,
            pcm: pcm(&st.pcm),
            inverted: st.inverted,
            invert_bits: st.invert_bits,
            invert_start: st.invert_start,
            start_one: st.start_one,
        };
        macro_rules! make {
            ($b:expr, $y:expr) => {
                on_big_stack(bits + bits / 8, move || {
                    let s = FrameSync::<$b, $y>::new(spec);
                    match invert {
                        Some(f) => Box::new(s.with_invert(f)),
                        None => Box::new(s),
                    }
                })
            };
        }
        sized!(bits, make)
    } else {
        let spec = FlagSpec {
            flag_bits: st.flag_bits as u32,
            flag_ones: st.flag_ones,
            max_bits: st.max_bits.max(0) as usize,
            pcm: pcm(&st.pcm),
            inverted: st.inverted,
            invert_bits: st.invert_bits,
            invert_start: st.invert_start,
            start_one: st.start_one,
            too_long: LongFrames::named(&st.frame_too_long)
                .unwrap_or(LongFrames::Reject),
        };
        macro_rules! make {
            ($b:expr, $y:expr) => {
                on_big_stack(bits + bits / 8, move || {
                    Box::new(FlagSync::<$b, $y>::new(spec))
                })
            };
        }
        sized!(bits, make)
    }
}

/// Makes a stream, and the streams its input comes from.
///
/// # Arguments
///
/// * `st`       - The stream.
/// * `patterns` - The mission's sync patterns and masks.
/// * `fns`      - Gives the function set for an algorithm: its name and
///                the kind of function, `stream_decode` or `bit_invert`.
/// * `recs`     - The records of the model.
///
/// # Returns
///
/// The stream.
///
/// # Errors
///
/// What is missing: the name of an algorithm whose function isn't set,
/// or why a synchronizer is too large to run.
pub(crate) fn deframer<'m>(
    st: &'m Stream,
    patterns: &'m Patterns,
    fns: &dyn Fn(&str, &str) -> Option<Algorithm>,
    recs: &'m crate::model::Records,
) -> Result<Deframer<'m>, String> {
    let feeder = match &st.feeder {
        Some(f) => Some(Box::new(deframer(f.get(recs), patterns, fns, recs)?)),
        None => None,
    };
    let inner = if st.custom {
        match fns(&st.decoder, "stream_decode") {
            Some(Algorithm::StreamDecode(d)) => Inner::Custom(d),
            Some(Algorithm::StreamDecodeIn(d)) => Inner::CustomIn(
                d,
                Consts::of(&st.decoder_inputs, &st.decoder_values),
            ),
            _ => {
                return Err(format!(
                    "{}: its DecodingAlgorithm {} isn't set",
                    st.key, st.decoder
                ))
            }
        }
    } else {
        if st.sync_capacity().0 > MAX_BITS {
            return Err(format!(
                "{}: a synchronizer of more than {MAX_BITS} bits",
                st.key
            ));
        }
        let invert = if st.inverter.is_empty() {
            Invert::None
        } else {
            match fns(&st.inverter, "bit_invert") {
                Some(Algorithm::BitInvert(f)) => Invert::Plain(f),
                Some(Algorithm::BitInvertIn(f)) => Invert::Given(
                    f,
                    Consts::of(&st.inverter_inputs, &st.inverter_values),
                ),
                _ => {
                    return Err(format!(
                        "{}: its InvertAlgorithm {} isn't set",
                        st.key, st.inverter
                    ))
                }
            }
        };
        // The synchronizer calls the application's through the adapter.
        let adapter = matches!(invert, Invert::Plain(_))
            .then_some(crate::dynxtce::funcs::BIT_INVERT_ADAPTER);
        Inner::Sync(synchronizer(st, patterns, adapter), invert)
    };
    Ok(Deframer {
        stream: st,
        inner,
        feeder,
    })
}

self_cell::self_cell!(
    /// A stream of a mission that keeps the mission alive itself, so that
    /// it can be held where the mission's lifetime can't be named, as in
    /// another language's object: a [`Deframer`] and the `Arc` of the
    /// mission it borrows from. [`Mission::owned_stream`] makes one.
    ///
    /// [`Mission::owned_stream`]: crate::dynxtce::Mission::owned_stream
    pub struct OwnedDeframer {
        owner: Arc<crate::dynxtce::Mission>,
        #[covariant]
        dependent: Deframer,
    }

    impl {Debug}
);

impl OwnedDeframer {
    /// Takes the stream's next bytes, and gives `f` each frame they
    /// complete, as [`Deframer::push`] does.  It allocates nothing: this,
    /// not [`OwnedDeframer::push_or_restore`], is the push for operational
    /// code, which allocates nothing once it is running.
    ///
    /// # Arguments
    ///
    /// * `data` - The stream's next bytes, in the order they arrive.
    /// * `f`    - Called with the bytes of each frame.
    ///
    /// # Errors
    ///
    /// As [`Deframer::push`].
    pub fn push(
        &mut self,
        data: &[u8],
        f: impl FnMut(&[u8]),
    ) -> Result<(), StreamError> {
        self.with_dependent_mut(|_, d| d.push(data, f))
    }

    /// Takes the stream's next bytes, as [`OwnedDeframer::push`] does,
    /// leaving the stream as it was before the call if the push fails or
    /// `failed` says that something the push called did: no state that
    /// the bytes before the failure left is kept.
    ///
    /// It allocates on every call: it copies the stream, and with it the
    /// whole chain of streams its input comes from, their synchronizers'
    /// kept bits and frames, before it pushes, to have the copy to put
    /// back. It is for the Python bridge alone, whose functions report
    /// failure apart from what they give, by raising, and which drops the
    /// frames it was given then; operational code uses
    /// [`OwnedDeframer::push`], which allocates nothing, and whose
    /// algorithms report failure in what they give.
    ///
    /// # Arguments
    ///
    /// * `data`   - The stream's next bytes, in the order they arrive.
    /// * `f`      - Called with the bytes of each frame.
    /// * `failed` - Says, once the push is done, whether something it
    ///              called failed.
    ///
    /// # Returns
    ///
    /// Whether the stream was left as it was because `failed` said so.
    ///
    /// # Errors
    ///
    /// As [`Deframer::push`]; the stream is left as it was then too.
    pub fn push_or_restore(
        &mut self,
        data: &[u8],
        f: impl FnMut(&[u8]),
        failed: impl FnOnce() -> bool,
    ) -> Result<bool, StreamError> {
        self.with_dependent_mut(|_, d| {
            let before = d.clone();
            let got = d.push(data, f);
            if got.is_err() {
                *d = before;
                return got.map(|()| false);
            }
            if failed() {
                *d = before;
                return Ok(true);
            }
            Ok(false)
        })
    }

    /// Gives the names an error of the stream's names, as
    /// [`Deframer::error_names`] does.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    ///
    /// # Returns
    ///
    /// The stream's qualified name and its algorithm's name, or the
    /// state's, or `None` if there is no stream as deep as the error
    /// says.
    pub fn error_names(&self, e: &StreamError) -> Option<(&str, &str)> {
        self.borrow_dependent().error_names(e)
    }

    /// Writes the message of an error of the stream, as
    /// [`Deframer::describe`] does.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The message.
    pub fn describe(&self, e: &StreamError, spelling: Spelling) -> String {
        self.with_dependent(|_, d| d.describe(e, spelling))
    }

    /// Writes the message of an error of the stream, as
    /// [`Deframer::write_error`] does.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `spelling` - The front end's terms.
    /// * `f`        - Where the message is written.
    ///
    /// # Returns
    ///
    /// Nothing.
    ///
    /// # Errors
    ///
    /// What `f` gives when it can't be written to.
    pub fn write_error(
        &self,
        e: &StreamError,
        spelling: Spelling,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        self.with_dependent(|_, d| d.write_error(e, spelling, f))
    }

    /// Gives where the synchronizer of the stream, or of one its input
    /// comes from, stands, as [`Deframer::sync_status`] does.
    ///
    /// # Arguments
    ///
    /// * `depth` - Which stream: 0 for this one, 1 for the one its input
    ///             comes from, and so on.
    ///
    /// # Returns
    ///
    /// The status, or `None` where there is no stream that deep or it has
    /// no sync states.
    pub fn sync_status(&self, depth: usize) -> Option<SyncStatus> {
        self.with_dependent(|_, d| d.sync_status(depth))
    }
}
