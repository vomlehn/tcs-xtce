//! Streams: the frame synchronizers of a mission's FixedFrameStreams and
//! VariableFrameStreams, and the decoding of its CustomStreams, run by
//! the runtime's `FrameSync` and `FlagSync` as the code generated for the
//! mission runs them, each stream fed by the one its input comes from.

use std::fmt;

use std::sync::Arc;

use crate::packet::{
    BitInvert, FlagSpec, FlagSync, FrameSpec, FrameSync, Pcm, SyncStatus,
};

use crate::dynxtce::funcs::{
    BitInvertFn, BitInvertInFn, StreamDecodeFn, StreamDecodeInFn,
};
use crate::dynxtce::{Algorithm, Inputs};
use crate::model::{HookInput, Input, Stream};

/// What runs a stream: a synchronizer of some size.
trait Push: fmt::Debug + Send + Sync {
    /// Takes the stream's next bytes, giving `f` each frame they complete.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    /// * `f`    - Called with each frame.
    fn push(&mut self, data: &[u8], f: &mut dyn FnMut(&[u8]));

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
    fn push_inverting(
        &mut self,
        data: &[u8],
        invert: &dyn Fn(u8) -> u8,
        f: &mut dyn FnMut(&[u8]),
    );

    /// Gives where a synchronizer with sync states stands.
    ///
    /// # Returns
    ///
    /// Its status, or `None` for one without sync states.
    fn status(&self) -> Option<SyncStatus>;
}

impl<const B: usize, const Y: usize> Push for FrameSync<'_, B, Y> {
    fn push(&mut self, data: &[u8], f: &mut dyn FnMut(&[u8])) {
        FrameSync::push(self, data, f)
    }

    fn push_inverting(
        &mut self,
        data: &[u8],
        invert: &dyn Fn(u8) -> u8,
        f: &mut dyn FnMut(&[u8]),
    ) {
        FrameSync::push_inverting(self, data, Some(&invert), f)
    }

    fn status(&self) -> Option<SyncStatus> {
        Some(FrameSync::status(self))
    }
}

impl<const B: usize, const Y: usize> Push for FlagSync<B, Y> {
    fn push(&mut self, data: &[u8], f: &mut dyn FnMut(&[u8])) {
        FlagSync::push(self, data, f)
    }

    fn push_inverting(
        &mut self,
        data: &[u8],
        _invert: &dyn Fn(u8) -> u8,
        f: &mut dyn FnMut(&[u8]),
    ) {
        FlagSync::push(self, data, f)
    }

    fn status(&self) -> Option<SyncStatus> {
        None
    }
}

/// A stream's algorithm's Constants, as its function is given them.
#[derive(Debug)]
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
/// types do. It borrows its sync pattern from the mission.
#[derive(Debug)]
pub struct Deframer<'m> {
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
    pub fn push(&mut self, data: &[u8], mut f: impl FnMut(&[u8])) {
        self.push_dyn(data, &mut f);
    }

    /// Takes the stream's next bytes, as [`Deframer::push`] does.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    /// * `f`    - Called with each frame.
    fn push_dyn(&mut self, data: &[u8], f: &mut dyn FnMut(&[u8])) {
        let inner = &mut self.inner;
        let mut own = |x: &[u8]| match inner {
            Inner::Sync(s, Invert::None) => s.push(x, f),
            Inner::Sync(s, Invert::Plain(i)) => {
                let _a = crate::dynxtce::funcs::bit_invert(Some(&*i));
                s.push(x, f)
            }
            Inner::Sync(s, Invert::Given(i, c)) => {
                let ins = c.inputs();
                s.push_inverting(x, &|b| i(&ins, b), f)
            }
            Inner::Custom(d) => d(x, f),
            Inner::CustomIn(d, c) => d(&c.inputs(), x, f),
        };
        match &mut self.feeder {
            None => own(data),
            Some(fd) => fd.push_dyn(data, &mut own),
        }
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
    Ok(Deframer { inner, feeder })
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
    /// complete, as [`Deframer::push`] does.
    ///
    /// # Arguments
    ///
    /// * `data` - The stream's next bytes, in the order they arrive.
    /// * `f`    - Called with the bytes of each frame.
    pub fn push(&mut self, data: &[u8], f: impl FnMut(&[u8])) {
        self.with_dependent_mut(|_, d| d.push(data, f));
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
