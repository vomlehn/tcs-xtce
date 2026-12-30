//! The functions an application supplies for a mission's algorithms, as
//! closures, and the adapters through which the tcsxtce runtime, which
//! takes plain function pointers, calls them.
//!
//! An adapter is a plain function that calls the closure installed in a
//! slot of its own kind for the current thread. The codec installs the
//! closure just before it calls the runtime and puts back what the slot
//! held when that call returns, so calls inside each other each find
//! their own; installing moves a reference count, so it allocates
//! nothing.

use std::cell::Cell;
use std::fmt;
use std::sync::Arc;
use std::thread::LocalKey;

use crate::dynxtce::Inputs;
use crate::packet as pk;

/// A custom algorithm in a criterion: whether it holds, from its inputs,
/// or `None` if it can't say, which fails the packet with a
/// `CriterionFailed`.
pub type CriterionFn = dyn Fn(&Inputs<'_>) -> Option<bool> + Send + Sync;
/// A CustomAlgorithm's outputs, from its inputs, into the slice given;
/// false if it gives none.
pub type OutputsFn = dyn Fn(&Inputs<'_>, &mut [f64]) -> bool + Send + Sync;
/// A custom alarm's level, 0 (normal) to 5 (severe), from its inputs, or
/// `None` if it can't give one: `None` is an `AlarmFailed`, and a level
/// above 5 an `AlarmLevel`.
pub type AlarmFn = dyn Fn(&Inputs<'_>) -> Option<u8> + Send + Sync;
/// A checksum of the bits from `start` to `end` of the data, or `None` if
/// it can't compute one, which fails the packet with a `ChecksumFailed`.
pub type ChecksumFn = dyn Fn(&[u8], usize, usize) -> Option<u64> + Send + Sync;
/// Decodes a value's bytes into the slice given: the bytes it took and
/// those it made, or the room it needs.
pub type BinaryFromFn =
    dyn Fn(&[u8], &mut [u8]) -> Option<(usize, usize)> + Send + Sync;
/// Encodes a value's bytes into the slice given: the bytes it made, or the
/// room it needs.
pub type BinaryToFn = dyn Fn(&[u8], &mut [u8]) -> Option<usize> + Send + Sync;
/// Decodes a time: the bytes it took and the seconds.
pub type TimeFromFn = dyn Fn(&[u8]) -> Option<(usize, f64)> + Send + Sync;
/// Encodes a time into the slice given: the bytes it made, or the room it
/// needs.
pub type TimeToFn = dyn Fn(f64, &mut [u8]) -> Option<usize> + Send + Sync;
/// A CustomStream's DecodingAlgorithm: gives the function given the bytes
/// it decodes from those it is given, and returns true, or returns false
/// if it can't decode them, which stops the stream with a
/// [`StreamError`].
///
/// [`StreamError`]: crate::dynxtce::StreamError
pub type StreamDecodeFn =
    dyn Fn(&[u8], &mut dyn FnMut(&[u8])) -> bool + Send + Sync;
/// A stream's InvertAlgorithm: once AutoInvert has inverted the stream,
/// what a decoded bit is under `--resolve-open invert-target:decoded-bits`,
/// or what a level of the line is, before the levels are decoded, under
/// `levels`: 0 or 1, or `None` if it can't say.  `None`, or an answer
/// that is neither 0 nor 1, stops the stream with a [`StreamError`].
///
/// [`StreamError`]: crate::dynxtce::StreamError
pub type BitInvertFn = dyn Fn(u8) -> Option<u8> + Send + Sync;
/// A [`ChecksumFn`] whose algorithm has inputs, given them first.
pub type ChecksumInFn =
    dyn Fn(&Inputs<'_>, &[u8], usize, usize) -> Option<u64> + Send + Sync;
/// A [`BinaryFromFn`] whose algorithm has inputs, given them first.
pub type BinaryFromInFn =
    dyn Fn(&Inputs<'_>, &[u8], &mut [u8]) -> Took + Send + Sync;
/// What a decoding of bytes gives: the bytes it took and those it made,
/// or nothing if it can't.
type Took = Option<(usize, usize)>;
/// A [`BinaryToFn`] whose algorithm has inputs, given them first.
pub type BinaryToInFn =
    dyn Fn(&Inputs<'_>, &[u8], &mut [u8]) -> Option<usize> + Send + Sync;
/// A [`TimeFromFn`] whose algorithm has inputs, given them first.
pub type TimeFromInFn =
    dyn Fn(&Inputs<'_>, &[u8]) -> Option<(usize, f64)> + Send + Sync;
/// A [`TimeToFn`] whose algorithm has inputs, given them first.
pub type TimeToInFn =
    dyn Fn(&Inputs<'_>, f64, &mut [u8]) -> Option<usize> + Send + Sync;
/// A [`StreamDecodeFn`] whose algorithm has Constants, given them first.
pub type StreamDecodeInFn =
    dyn Fn(&Inputs<'_>, &[u8], &mut dyn FnMut(&[u8])) -> bool + Send + Sync;
/// A [`BitInvertFn`] whose algorithm has Constants, given them first.
pub type BitInvertInFn = dyn Fn(&Inputs<'_>, u8) -> Option<u8> + Send + Sync;

/// A function the application supplies for one of a mission's
/// algorithms, of the kind the algorithm's use needs: the same as the
/// code generated for the mission takes in its `hooks` module, but any
/// closure, so that it can carry what it needs, as a C function and its
/// context or a Python callable does.
#[derive(Clone)]
#[non_exhaustive]
pub enum Algorithm {
    /// A custom algorithm in a criterion.
    Criterion(Arc<CriterionFn>),
    /// A CustomAlgorithm's outputs.
    Outputs(Arc<OutputsFn>),
    /// A custom alarm's level.
    Alarm(Arc<AlarmFn>),
    /// A custom checksum.
    Checksum(Arc<ChecksumFn>),
    /// A transform's decoding algorithm.
    BinaryFrom(Arc<BinaryFromFn>),
    /// A transform's encoding algorithm.
    BinaryTo(Arc<BinaryToFn>),
    /// A time's decoding algorithm.
    TimeFrom(Arc<TimeFromFn>),
    /// A time's encoding algorithm.
    TimeTo(Arc<TimeToFn>),
    /// A CustomStream's DecodingAlgorithm.
    StreamDecode(Arc<StreamDecodeFn>),
    /// A stream's InvertAlgorithm.
    BitInvert(Arc<BitInvertFn>),
    /// A custom checksum whose algorithm has inputs.
    ChecksumIn(Arc<ChecksumInFn>),
    /// A transform's decoding algorithm, which has inputs.
    BinaryFromIn(Arc<BinaryFromInFn>),
    /// A transform's encoding algorithm, which has inputs.
    BinaryToIn(Arc<BinaryToInFn>),
    /// A time's decoding algorithm, which has inputs.
    TimeFromIn(Arc<TimeFromInFn>),
    /// A time's encoding algorithm, which has inputs.
    TimeToIn(Arc<TimeToInFn>),
    /// A CustomStream's DecodingAlgorithm, which has Constants.
    StreamDecodeIn(Arc<StreamDecodeInFn>),
    /// A stream's InvertAlgorithm, which has Constants.
    BitInvertIn(Arc<BitInvertInFn>),
}

impl fmt::Debug for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Algorithm::{}", self.kind())
    }
}

impl Algorithm {
    /// Makes a custom algorithm in a criterion.
    ///
    /// # Arguments
    ///
    /// * `f` - Whether it holds, from its inputs, or `None` if it can't
    ///         say, as [`CriterionFn`] says.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn criterion(
        f: impl Fn(&Inputs<'_>) -> Option<bool> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::Criterion(Arc::new(f))
    }

    /// Makes a CustomAlgorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - Its outputs from its inputs; false if it gives none.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn outputs(
        f: impl Fn(&Inputs<'_>, &mut [f64]) -> bool + Send + Sync + 'static,
    ) -> Self {
        Algorithm::Outputs(Arc::new(f))
    }

    /// Makes a custom alarm.
    ///
    /// # Arguments
    ///
    /// * `f` - Its level from its inputs, or `None` if it can't give one,
    ///         as [`AlarmFn`] says.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn alarm(
        f: impl Fn(&Inputs<'_>) -> Option<u8> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::Alarm(Arc::new(f))
    }

    /// Makes a custom checksum.
    ///
    /// # Arguments
    ///
    /// * `f` - The checksum of the bits from `start` to `end` of the data,
    ///         or `None` if it can't compute one.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn checksum(
        f: impl Fn(&[u8], usize, usize) -> Option<u64> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::Checksum(Arc::new(f))
    }

    /// Makes a transform's decoding algorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - Decodes bytes: the bytes it took and those it made.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn binary_from(
        f: impl Fn(&[u8], &mut [u8]) -> Option<(usize, usize)>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Algorithm::BinaryFrom(Arc::new(f))
    }

    /// Makes a transform's encoding algorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - Encodes bytes: the bytes it made.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn binary_to(
        f: impl Fn(&[u8], &mut [u8]) -> Option<usize> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::BinaryTo(Arc::new(f))
    }

    /// Makes a time's decoding algorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - Decodes a time: the bytes it took and the seconds.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn time_from(
        f: impl Fn(&[u8]) -> Option<(usize, f64)> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::TimeFrom(Arc::new(f))
    }

    /// Makes a time's encoding algorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - Encodes a time: the bytes it made.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn time_to(
        f: impl Fn(f64, &mut [u8]) -> Option<usize> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::TimeTo(Arc::new(f))
    }

    /// Makes a CustomStream's DecodingAlgorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - Gives its function the bytes it decodes from those it is
    ///         given, and returns true, or false if it can't decode them.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn stream_decode<F>(f: F) -> Self
    where
        F: Fn(&[u8], &mut dyn FnMut(&[u8])) -> bool + Send + Sync + 'static,
    {
        Algorithm::StreamDecode(Arc::new(f))
    }

    /// Makes a stream's InvertAlgorithm.
    ///
    /// # Arguments
    ///
    /// * `f` - What a bit or a level is once AutoInvert has inverted the
    ///         stream, as [`BitInvertFn`] says.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn bit_invert(
        f: impl Fn(u8) -> Option<u8> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::BitInvert(Arc::new(f))
    }

    /// Makes a custom checksum whose algorithm has inputs.
    ///
    /// # Arguments
    ///
    /// * `f` - The checksum of the bits from `start` to `end` of the
    ///         data, given the inputs first, or `None` if it can't compute
    ///         one.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn checksum_in<F>(f: F) -> Self
    where
        F: Fn(&Inputs<'_>, &[u8], usize, usize) -> Option<u64>
            + Send
            + Sync
            + 'static,
    {
        Algorithm::ChecksumIn(Arc::new(f))
    }

    /// Makes a transform's decoding algorithm that has inputs.
    ///
    /// # Arguments
    ///
    /// * `f` - Decodes bytes, given the inputs first: the bytes it took
    ///         and those it made.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn binary_from_in(
        f: impl Fn(&Inputs<'_>, &[u8], &mut [u8]) -> Option<(usize, usize)>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Algorithm::BinaryFromIn(Arc::new(f))
    }

    /// Makes a transform's encoding algorithm that has inputs.
    ///
    /// # Arguments
    ///
    /// * `f` - Encodes bytes, given the inputs first: the bytes it made.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn binary_to_in(
        f: impl Fn(&Inputs<'_>, &[u8], &mut [u8]) -> Option<usize>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Algorithm::BinaryToIn(Arc::new(f))
    }

    /// Makes a time's decoding algorithm that has inputs.
    ///
    /// # Arguments
    ///
    /// * `f` - Decodes a time, given the inputs first: the bytes it took
    ///         and the seconds.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn time_from_in(
        f: impl Fn(&Inputs<'_>, &[u8]) -> Option<(usize, f64)>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Algorithm::TimeFromIn(Arc::new(f))
    }

    /// Makes a time's encoding algorithm that has inputs.
    ///
    /// # Arguments
    ///
    /// * `f` - Encodes a time, given the inputs first: the bytes it made.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn time_to_in(
        f: impl Fn(&Inputs<'_>, f64, &mut [u8]) -> Option<usize>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Algorithm::TimeToIn(Arc::new(f))
    }

    /// Makes a CustomStream's DecodingAlgorithm that has Constants.
    ///
    /// # Arguments
    ///
    /// * `f` - Gives its function the bytes it decodes from those it is
    ///         given, given the Constants first, and returns true, or
    ///         false if it can't decode them.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn stream_decode_in(
        f: impl Fn(&Inputs<'_>, &[u8], &mut dyn FnMut(&[u8])) -> bool
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Algorithm::StreamDecodeIn(Arc::new(f))
    }

    /// Makes a stream's InvertAlgorithm that has Constants.
    ///
    /// # Arguments
    ///
    /// * `f` - What a bit or a level is once AutoInvert has inverted the
    ///         stream, as [`BitInvertFn`] says, given the Constants first.
    ///
    /// # Returns
    ///
    /// The algorithm.
    pub fn bit_invert_in(
        f: impl Fn(&Inputs<'_>, u8) -> Option<u8> + Send + Sync + 'static,
    ) -> Self {
        Algorithm::BitInvertIn(Arc::new(f))
    }

    /// Says whether the function is given its algorithm's inputs: always
    /// for a criterion's, a CustomAlgorithm's and an alarm's; for one of
    /// another kind, when it was made by a constructor ending in `_in`,
    /// for an algorithm that has inputs.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn takes_inputs(&self) -> bool {
        !matches!(
            self,
            Algorithm::Checksum(_)
                | Algorithm::BinaryFrom(_)
                | Algorithm::BinaryTo(_)
                | Algorithm::TimeFrom(_)
                | Algorithm::TimeTo(_)
                | Algorithm::StreamDecode(_)
                | Algorithm::BitInvert(_)
        )
    }

    /// Says whether two are the one function, as supplied.
    ///
    /// # Arguments
    ///
    /// * `o` - The other.
    ///
    /// # Returns
    ///
    /// Whether they are.
    pub(crate) fn same(&self, o: &Algorithm) -> bool {
        self.addr() == o.addr()
    }

    /// Gives the address of the function, which tells it from every
    /// other while it lives.
    ///
    /// # Returns
    ///
    /// The address.
    fn addr(&self) -> *const () {
        match self {
            Algorithm::Criterion(f) => Arc::as_ptr(f) as *const (),
            Algorithm::Outputs(f) => Arc::as_ptr(f) as *const (),
            Algorithm::Alarm(f) => Arc::as_ptr(f) as *const (),
            Algorithm::Checksum(f) => Arc::as_ptr(f) as *const (),
            Algorithm::BinaryFrom(f) => Arc::as_ptr(f) as *const (),
            Algorithm::BinaryTo(f) => Arc::as_ptr(f) as *const (),
            Algorithm::TimeFrom(f) => Arc::as_ptr(f) as *const (),
            Algorithm::TimeTo(f) => Arc::as_ptr(f) as *const (),
            Algorithm::StreamDecode(f) => Arc::as_ptr(f) as *const (),
            Algorithm::BitInvert(f) => Arc::as_ptr(f) as *const (),
            Algorithm::ChecksumIn(f) => Arc::as_ptr(f) as *const (),
            Algorithm::BinaryFromIn(f) => Arc::as_ptr(f) as *const (),
            Algorithm::BinaryToIn(f) => Arc::as_ptr(f) as *const (),
            Algorithm::TimeFromIn(f) => Arc::as_ptr(f) as *const (),
            Algorithm::TimeToIn(f) => Arc::as_ptr(f) as *const (),
            Algorithm::StreamDecodeIn(f) => Arc::as_ptr(f) as *const (),
            Algorithm::BitInvertIn(f) => Arc::as_ptr(f) as *const (),
        }
    }

    /// Gives the kind of use the function is for, as the model names it.
    ///
    /// # Returns
    ///
    /// `criterion`, `algorithm`, `alarm`, `checksum`, `binary_from`,
    /// `binary_to`, `time_from`, `time_to`, `stream_decode` or
    /// `bit_invert`; one given inputs has its kind's.
    pub fn kind(&self) -> &'static str {
        match self {
            Algorithm::Criterion(_) => "criterion",
            Algorithm::Outputs(_) => "algorithm",
            Algorithm::Alarm(_) => "alarm",
            Algorithm::Checksum(_) | Algorithm::ChecksumIn(_) => "checksum",
            Algorithm::BinaryFrom(_) | Algorithm::BinaryFromIn(_) => {
                "binary_from"
            }
            Algorithm::BinaryTo(_) | Algorithm::BinaryToIn(_) => "binary_to",
            Algorithm::TimeFrom(_) | Algorithm::TimeFromIn(_) => "time_from",
            Algorithm::TimeTo(_) | Algorithm::TimeToIn(_) => "time_to",
            Algorithm::StreamDecode(_) | Algorithm::StreamDecodeIn(_) => {
                "stream_decode"
            }
            Algorithm::BitInvert(_) | Algorithm::BitInvertIn(_) => "bit_invert",
        }
    }
}

/// A closure installed in a thread's slot for as long as it lives, after
/// which the slot holds what it held before.
pub(crate) struct Installed<T: ?Sized + 'static> {
    /// The slot.
    slot: &'static LocalKey<Cell<Option<Arc<T>>>>,
    /// What it held before.
    old: Option<Arc<T>>,
}

impl<T: ?Sized + 'static> Drop for Installed<T> {
    fn drop(&mut self) {
        let old = self.old.take();
        self.slot.with(|s| s.set(old));
    }
}

/// Installs a closure in a thread's slot.
///
/// # Arguments
///
/// * `slot` - The slot.
/// * `f`    - The closure.
///
/// # Returns
///
/// What puts the slot back as it was, when it is dropped.
fn install<T: ?Sized + 'static>(
    slot: &'static LocalKey<Cell<Option<Arc<T>>>>,
    f: &Arc<T>,
) -> Installed<T> {
    let old = slot.with(|s| s.replace(Some(f.clone())));
    Installed { slot, old }
}

/// Calls the closure installed in a thread's slot.
///
/// # Arguments
///
/// * `slot` - The slot.
/// * `call` - Calls the closure.
///
/// # Returns
///
/// What it gives, or `None` if none is installed.
fn call<T: ?Sized + 'static, R>(
    slot: &'static LocalKey<Cell<Option<Arc<T>>>>,
    call: impl FnOnce(&T) -> R,
) -> Option<R> {
    // Taken out while it runs, so that it may install others.
    let f = slot.with(|s| s.take());
    let r = f.as_deref().map(call);
    slot.with(|s| s.set(f));
    r
}

thread_local! {
    /// The checksum the runtime is computing.
    static CHECKSUM: Cell<Option<Arc<ChecksumFn>>> = const { Cell::new(None) };
    /// The transform decoding the runtime is running.
    static BINARY_FROM: Cell<Option<Arc<BinaryFromFn>>> =
        const { Cell::new(None) };
    /// The transform encoding the runtime is running.
    static BINARY_TO: Cell<Option<Arc<BinaryToFn>>> = const { Cell::new(None) };
    /// The time decoding the runtime is running.
    static TIME_FROM: Cell<Option<Arc<TimeFromFn>>> = const { Cell::new(None) };
    /// The time encoding the runtime is running.
    static TIME_TO: Cell<Option<Arc<TimeToFn>>> = const { Cell::new(None) };
    /// The bit inversion of the stream being synchronized.
    static BIT_INVERT: Cell<Option<Arc<BitInvertFn>>> =
        const { Cell::new(None) };
}

/// The adapter for a checksum.
///
/// # Arguments
///
/// * `d`     - The data.
/// * `start` - The first bit.
/// * `end`   - The bit after the last.
///
/// # Returns
///
/// What the installed checksum gives, or `None`, which fails the packet,
/// if none is.
fn checksum_adapter(d: &[u8], start: usize, end: usize) -> Option<u64> {
    call(&CHECKSUM, |f| f(d, start, end)).flatten()
}

/// The adapter for a transform's decoding.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// What the installed function gives.
fn binary_from_adapter(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    call(&BINARY_FROM, |f| f(b, out)).flatten()
}

/// The adapter for a transform's encoding.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where the result goes.
///
/// # Returns
///
/// What the installed function gives.
fn binary_to_adapter(b: &[u8], out: &mut [u8]) -> Option<usize> {
    call(&BINARY_TO, |f| f(b, out)).flatten()
}

/// The adapter for a time's decoding.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// What the installed function gives.
fn time_from_adapter(b: &[u8]) -> Option<(usize, f64)> {
    call(&TIME_FROM, |f| f(b)).flatten()
}

/// The adapter for a time's encoding.
///
/// # Arguments
///
/// * `s`   - The seconds.
/// * `out` - Where the bytes go.
///
/// # Returns
///
/// What the installed function gives.
fn time_to_adapter(s: f64, out: &mut [u8]) -> Option<usize> {
    call(&TIME_TO, |f| f(s, out)).flatten()
}

/// The plain function a stream's synchronizer takes for its
/// InvertAlgorithm, which calls the one installed while it runs.
pub(crate) const BIT_INVERT_ADAPTER: pk::BitInvert = bit_invert_adapter;

/// The adapter for a stream's bit inversion.
///
/// # Arguments
///
/// * `bit` - The bit.
///
/// # Returns
///
/// What the installed function gives, or `None`, which stops the
/// stream, if none is.
fn bit_invert_adapter(bit: u8) -> Option<u8> {
    call(&BIT_INVERT, |f| f(bit)).flatten()
}

/// A plain function for the runtime, and the closure it calls installed
/// for as long as this lives.
pub(crate) struct Adapted<F, T: ?Sized + 'static> {
    /// The plain function, or `None` where there is no closure.
    pub f: Option<F>,
    /// The closure's installation.
    _installed: Option<Installed<T>>,
}

/// Gives the runtime a plain function that calls a closure of a kind.
macro_rules! adapt {
    ($name:ident, $slot:ident, $ty:ty, $ptr:ty, $adapter:ident) => {
        /// Installs a closure and gives the plain function that calls it.
        ///
        /// # Arguments
        ///
        /// * `f` - The closure, or `None`.
        ///
        /// # Returns
        ///
        /// The plain function, valid while what is returned lives.
        pub(crate) fn $name(f: Option<&Arc<$ty>>) -> Adapted<$ptr, $ty> {
            match f {
                Some(f) => Adapted {
                    f: Some($adapter as $ptr),
                    _installed: Some(install(&$slot, f)),
                },
                None => Adapted {
                    f: None,
                    _installed: None,
                },
            }
        }
    };
}

adapt!(
    checksum,
    CHECKSUM,
    ChecksumFn,
    fn(&[u8], usize, usize) -> Option<u64>,
    checksum_adapter
);
adapt!(
    binary_from,
    BINARY_FROM,
    BinaryFromFn,
    pk::BinaryFromFn,
    binary_from_adapter
);
adapt!(
    binary_to,
    BINARY_TO,
    BinaryToFn,
    pk::BinaryToFn,
    binary_to_adapter
);
adapt!(
    time_from,
    TIME_FROM,
    TimeFromFn,
    pk::TimeFromFn,
    time_from_adapter
);
adapt!(time_to, TIME_TO, TimeToFn, pk::TimeToFn, time_to_adapter);
adapt!(
    bit_invert,
    BIT_INVERT,
    BitInvertFn,
    pk::BitInvert,
    bit_invert_adapter
);
