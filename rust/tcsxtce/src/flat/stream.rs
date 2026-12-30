//! Streams: line codes, and finding the frames of fixed-frame and
//! flag-delimited streams, as the C interface gives them.
//!
//! The synchronizers here keep their bits and build their frames in
//! buffers the caller gives, with their state in plain values that a C
//! struct can hold between calls.  [`crate::packet::FrameSync`] and
//! [`crate::packet::FlagSync`], which own fixed arrays, run on them too,
//! so that every runtime finds the same frames.

use crate::packet::{FlagSpec, FrameSpec, Pcm};

/// The level is the bit: `XTCE_PK_NRZL`.
pub const NRZL: i32 = 0;
/// A one is a change of level: `XTCE_PK_NRZM`.
pub const NRZM: i32 = 1;
/// A zero is a change of level: `XTCE_PK_NRZS`.
pub const NRZS: i32 = 2;
/// Bi-phase-L (Manchester): `XTCE_PK_BIPHASE_L`.
pub const BIPHASE_L: i32 = 3;
/// Bi-phase-M: `XTCE_PK_BIPHASE_M`.
pub const BIPHASE_M: i32 = 4;
/// Bi-phase-S: `XTCE_PK_BIPHASE_S`.
pub const BIPHASE_S: i32 = 5;

/// What [`Line::decode`] gives for the first half of a bi-phase bit:
/// `XTCE_PK_NO_BIT`.
pub const NO_BIT: u8 = 2;

/// A fixed-frame synchronizer looks for the sync pattern at every bit.
pub const SEARCH: i32 = 0;
/// It has found a pattern and is checking the frames after it.
pub const VERIFY: i32 = 1;
/// It gives each frame whose pattern it finds.
pub const LOCK: i32 = 2;
/// It has missed a pattern and is checking the frames after it.
pub const CHECK: i32 = 3;

/// The state of a FixedFrameStream's synchronizer, as XTCE's
/// `SyncStrategyType` names them.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyncState {
    /// It looks for the sync pattern at every bit: [`SEARCH`].
    Search,
    /// It has found a pattern and is checking the frames after it:
    /// [`VERIFY`].
    Verify,
    /// It gives each frame whose pattern it finds: [`LOCK`].
    Lock,
    /// It has missed a pattern and is checking the frames after it:
    /// [`CHECK`].
    Check,
}

impl SyncState {
    /// Gives the state a C code stands for.
    ///
    /// # Arguments
    ///
    /// * `code` - [`SEARCH`], [`VERIFY`], [`LOCK`] or [`CHECK`].
    ///
    /// # Returns
    ///
    /// The state, or `None` for a code that is none of them.
    pub fn of(code: i32) -> Option<Self> {
        match code {
            SEARCH => Some(SyncState::Search),
            VERIFY => Some(SyncState::Verify),
            LOCK => Some(SyncState::Lock),
            CHECK => Some(SyncState::Check),
            _ => None,
        }
    }

    /// Gives the C code of the state, which is also its index in
    /// [`SyncStatus::entered`].
    ///
    /// # Returns
    ///
    /// [`SEARCH`], [`VERIFY`], [`LOCK`] or [`CHECK`].
    pub fn code(self) -> i32 {
        match self {
            SyncState::Search => SEARCH,
            SyncState::Verify => VERIFY,
            SyncState::Lock => LOCK,
            SyncState::Check => CHECK,
        }
    }

    /// Gives the state's name, as XTCE's `SyncStrategyType` gives it.
    ///
    /// # Returns
    ///
    /// `Search`, `Verify`, `Lock` or `Check`.
    pub fn name(self) -> &'static str {
        match self {
            SyncState::Search => "Search",
            SyncState::Verify => "Verify",
            SyncState::Lock => "Lock",
            SyncState::Check => "Check",
        }
    }
}

/// Where a FixedFrameStream's synchronizer stands between the bytes
/// pushed to it: its state, how far Verify or Check has got, whether
/// AutoInvert has inverted the stream, and how many times it has entered
/// each state, so that a caller that looks only now and then can tell
/// which changes it didn't see.  It is a plain value, made without
/// allocating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyncStatus {
    /// The state it is in.
    pub state: SyncState,
    /// In Verify or Check, the good patterns in a row found so far, the
    /// one that started Verify counting; 0 in Search and Lock.
    pub good: u32,
    /// Whether AutoInvert has inverted the stream.
    pub inverted: bool,
    /// How many times it has entered each state since it was made,
    /// indexed by [`SyncState::code`]; starting in Search isn't counted.
    pub entered: [u64; 4],
}

/// Gives the C code of a line code.
///
/// # Arguments
///
/// * `pcm` - The line code.
///
/// # Returns
///
/// One of [`NRZL`] to [`BIPHASE_S`].
pub fn pcm_code(pcm: Pcm) -> i32 {
    match pcm {
        Pcm::Nrzl => NRZL,
        Pcm::Nrzm => NRZM,
        Pcm::Nrzs => NRZS,
        Pcm::BiphaseL => BIPHASE_L,
        Pcm::BiphaseM => BIPHASE_M,
        Pcm::BiphaseS => BIPHASE_S,
    }
}

/// Gives the line code a C code stands for, as [`Line::decode`] takes
/// it: a code past [`BIPHASE_S`] is Bi-phase-S, and one below [`NRZL`]
/// is NRZ-L.
///
/// # Arguments
///
/// * `code` - The C code.
///
/// # Returns
///
/// The line code.
pub fn pcm_of(code: i32) -> Pcm {
    match code {
        NRZM => Pcm::Nrzm,
        NRZS => Pcm::Nrzs,
        BIPHASE_L => Pcm::BiphaseL,
        BIPHASE_M => Pcm::BiphaseM,
        c if c >= BIPHASE_S => Pcm::BiphaseS,
        _ => Pcm::Nrzl,
    }
}

/// Decodes the levels of a PCM stream into data bits, as C's
/// `xtce_pk_line` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// The line code, [`NRZL`] to [`BIPHASE_S`], as [`pcm_of`] takes it.
    pub pcm: i32,
    /// Whether the stream is inverted, as its `inverted` attribute says.
    pub inverted: bool,
    /// What `inverted` and AutoInvert invert, as `--resolve-open
    /// invert-target` reads it (undefined 29): the decoded bits when
    /// true (`decoded-bits`), the levels before decoding when false
    /// (`levels`).
    pub invert_bits: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is a level
    /// of the line as it comes, which inverting the levels inverts with
    /// the rest, as `--resolve-open start-level:before-inversion` reads it
    /// (undefined 184); else it is the level after any inversion
    /// (`after-inversion`).
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1, as
    /// `--resolve-open start-level-value:one` reads it (undefined 29),
    /// not 0 (`zero`).
    pub start_one: bool,
    /// The level before, for NRZ-M and NRZ-S, after any inversion of the
    /// levels: at the start of the stream, the starting level, inverted
    /// when the stream's levels are inverted and `invert_start` is set.
    pub prev: u8,
    /// A bi-phase bit's first half, or [`NO_BIT`].
    pub half: u8,
}

impl Line {
    /// Makes a decoder at the start of a stream.
    ///
    /// # Arguments
    ///
    /// * `pcm`          - The line code, [`NRZL`] to [`BIPHASE_S`].
    /// * `inverted`     - Whether the stream is inverted.
    /// * `invert_bits`  - Whether `inverted` and AutoInvert complement the
    ///                    decoded bits, not invert the levels.
    /// * `invert_start` - Whether inverting the levels inverts an NRZ-M or
    ///                    NRZ-S stream's starting level too.
    /// * `start_one`    - Whether an NRZ-M or NRZ-S stream's starting
    ///                    level is 1, not 0.
    ///
    /// # Returns
    ///
    /// The decoder.
    pub fn new(
        pcm: i32,
        inverted: bool,
        invert_bits: bool,
        invert_start: bool,
        start_one: bool,
    ) -> Self {
        Self {
            pcm,
            inverted,
            invert_bits,
            invert_start,
            start_one,
            prev: u8::from(start_one)
                ^ u8::from(inverted && !invert_bits && invert_start),
            half: NO_BIT,
        }
    }

    /// Makes a decoder at the start of a stream, from a [`Pcm`].
    ///
    /// # Arguments
    ///
    /// * `pcm`          - The line code.
    /// * `inverted`     - Whether the stream is inverted.
    /// * `invert_bits`  - Whether `inverted` and AutoInvert complement the
    ///                    decoded bits, not invert the levels.
    /// * `invert_start` - Whether inverting the levels inverts an NRZ-M or
    ///                    NRZ-S stream's starting level too.
    /// * `start_one`    - Whether an NRZ-M or NRZ-S stream's starting
    ///                    level is 1, not 0.
    ///
    /// # Returns
    ///
    /// The decoder.
    pub fn of(
        pcm: Pcm,
        inverted: bool,
        invert_bits: bool,
        invert_start: bool,
        start_one: bool,
    ) -> Self {
        Self::new(
            pcm_code(pcm),
            inverted,
            invert_bits,
            invert_start,
            start_one,
        )
    }

    /// Decodes one level of the stream: a bi-phase bit takes two levels,
    /// the stream starting on a bit's first half. An inverted stream has
    /// its levels inverted before decoding, or its data bits complemented
    /// after, as `invert_bits` says.
    ///
    /// # Arguments
    ///
    /// * `raw` - The level, 0 or 1, before any inversion.
    ///
    /// # Returns
    ///
    /// The data bit the level completes, or [`NO_BIT`].
    pub fn decode(&mut self, raw: u8) -> u8 {
        let level = raw ^ u8::from(self.inverted && !self.invert_bits);
        let bit = self.decode_level(level);
        if bit == NO_BIT {
            bit
        } else {
            bit ^ u8::from(self.inverted && self.invert_bits)
        }
    }

    /// Decodes one level, after any inversion of the levels, by the line
    /// code alone.
    ///
    /// # Arguments
    ///
    /// * `level` - The level, 0 or 1.
    ///
    /// # Returns
    ///
    /// The data bit the level completes, or [`NO_BIT`].
    fn decode_level(&mut self, level: u8) -> u8 {
        let bit = if self.pcm >= BIPHASE_L {
            let first = self.half;
            if first == NO_BIT {
                self.half = level;
                return NO_BIT;
            }
            self.half = NO_BIT;
            if self.pcm == BIPHASE_L {
                first
            } else if self.pcm == BIPHASE_M {
                first ^ level
            } else {
                1 ^ first ^ level
            }
        } else if self.pcm == NRZM {
            level ^ self.prev
        } else if self.pcm == NRZS {
            1 ^ level ^ self.prev
        } else {
            level
        };
        self.prev = level;
        bit
    }
}

/// Packs bits into the first bytes of a buffer, most significant first,
/// padding the last byte with zeros.
///
/// # Arguments
///
/// * `out` - Where the bytes go; it must hold `n` bits.
/// * `n`   - How many bits there are.
/// * `bit` - Gives bit `i`, 0 or 1, or why it can't.
///
/// # Returns
///
/// The bytes used, `n` bits rounded up.
///
/// # Errors
///
/// The first error `bit` gives, which stops it.
fn pack<E>(
    out: &mut [u8],
    n: usize,
    bit: impl Fn(usize) -> Result<u8, E>,
) -> Result<usize, E> {
    let bytes = n.div_ceil(8);
    out[..bytes].fill(0);
    for i in 0..n {
        out[i / 8] |= bit(i)? << (7 - i % 8);
    }
    Ok(bytes)
}

/// The state of a FixedFrameStream's synchronizer between the bytes
/// pushed to it, apart from its buffers: what C's `xtce_pk_frame_sync`
/// holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameState {
    /// The line decoder.
    pub line: Line,
    /// How many bits are kept.
    pub len: usize,
    /// The first kept bit's position in the whole stream.
    pub base: usize,
    /// [`SEARCH`], [`VERIFY`], [`LOCK`] or [`CHECK`].
    pub state: i32,
    /// Where Search looks next, in bits of the stream.
    pub pos: usize,
    /// Where the frame that started Verify starts.
    pub first: usize,
    /// Where the current frame starts.
    pub cur: usize,
    /// Whether the current frame's pattern was found.
    pub cur_good: bool,
    /// Where the last frame whose pattern was found starts.
    pub last: usize,
    /// How many patterns in a row have been found, in Verify or Check.
    pub good: u32,
    /// How many bits Search has passed since it inverted the stream.
    pub searched: u64,
    /// How many times Verify has failed since the stream was last locked
    /// or inverted.
    pub fails: u32,
    /// 1 if AutoInvert has inverted the stream, else 0.
    pub flip: u8,
    /// How many times it has entered each state, indexed by the state's
    /// code; starting in Search isn't counted.
    pub entered: [u64; 4],
}

impl FrameState {
    /// Makes the state of a synchronizer in Search, with no bits.
    ///
    /// # Arguments
    ///
    /// * `line` - The line decoder, at the start of the stream.
    ///
    /// # Returns
    ///
    /// The state.
    pub fn new(line: Line) -> Self {
        Self {
            line,
            len: 0,
            base: 0,
            state: SEARCH,
            pos: 0,
            first: 0,
            cur: 0,
            cur_good: false,
            last: 0,
            good: 0,
            searched: 0,
            fails: 0,
            flip: 0,
            entered: [0; 4],
        }
    }

    /// Moves to a state, counting the move when the state changes.
    ///
    /// # Arguments
    ///
    /// * `to` - [`SEARCH`], [`VERIFY`], [`LOCK`] or [`CHECK`].
    pub fn enter(&mut self, to: i32) {
        if to != self.state {
            if let Some(n) = usize::try_from(to)
                .ok()
                .and_then(|i| self.entered.get_mut(i))
            {
                *n = n.saturating_add(1);
            }
            self.state = to;
        }
    }

    /// Sends the synchronizer from Check back to Search, the lock lost:
    /// Search looks again from the bit after the last pattern found, and
    /// AutoInvert's inversion is undone if the spec says so.
    ///
    /// # Arguments
    ///
    /// * `sp` - The stream's parameters.
    pub fn lose_lock(&mut self, sp: &FrameSpec<'_>) {
        self.pos = self.last + 1;
        if sp.invert_revert {
            self.flip = 0;
        }
        self.enter(SEARCH);
        self.searched = 0;
    }

    /// Gives where the synchronizer stands.
    ///
    /// # Returns
    ///
    /// Its status; a state code that is none of the four, which only a
    /// caller's writing it can leave, reads as Search.
    pub fn status(&self) -> SyncStatus {
        let state = SyncState::of(self.state).unwrap_or(SyncState::Search);
        let good = match state {
            SyncState::Verify | SyncState::Check => self.good,
            _ => 0,
        };
        SyncStatus {
            state,
            good,
            inverted: self.flip != 0,
            entered: self.entered,
        }
    }
}

/// An InvertAlgorithm: what a value is once AutoInvert has inverted the
/// stream, in place of its complement: a decoded bit under
/// `--resolve-open invert-target:decoded-bits`, a level of the line under
/// `levels`.  It gives `None` when it can't answer, and its answer must
/// be 0 or 1: [`invert_value`] checks it.  It is borrowed only for one
/// call of [`Frames`], so it needn't be `Send` or `Sync`: Python's calls
/// back into the interpreter.
pub type Invert<'s> = &'s dyn Fn(u8) -> Option<u8>;

/// Why an InvertAlgorithm's answer can't be used, which stops the
/// synchronizer that asked: its function gave none, or gave one that is
/// neither 0 nor 1.  It names no stream or algorithm, which the
/// synchronizer doesn't know; [`InvertError::at`] adds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvertError {
    /// The function reported that it can't answer for `given`.
    Failed {
        /// The bit or level it was given, 0 or 1.
        given: u8,
    },
    /// The function answered `answer` for `given`, which is no bit or
    /// level.
    NotABit {
        /// The bit or level it was given, 0 or 1.
        given: u8,
        /// What it answered, neither 0 nor 1.
        answer: u8,
    },
}

impl InvertError {
    /// Gives the error as the packet runtime's, naming the stream and its
    /// InvertAlgorithm: `InvertFailed` or `InvertAnswer`.
    ///
    /// # Arguments
    ///
    /// * `stream`    - The stream's qualified name.
    /// * `algorithm` - The name of its InvertAlgorithm.
    ///
    /// # Returns
    ///
    /// The error.
    pub fn at(
        self,
        stream: &'static str,
        algorithm: &'static str,
    ) -> crate::packet::PacketError {
        use crate::packet::PacketError as E;
        match self {
            Self::Failed { given } => E::InvertFailed {
                stream,
                algorithm,
                given,
            },
            Self::NotABit { given, answer } => E::InvertAnswer {
                stream,
                algorithm,
                given,
                answer,
            },
        }
    }

    /// Gives the kind of the packet runtime's error that
    /// [`InvertError::at`] makes, as [`crate::packet::PacketError::kind`]
    /// names it.
    ///
    /// # Returns
    ///
    /// `InvertFailed` or `InvertAnswer`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Failed { .. } => "InvertFailed",
            Self::NotABit { .. } => "InvertAnswer",
        }
    }

    /// Gives the numbers the message of the packet runtime's error holds,
    /// as [`crate::packet::PacketError::numbers`] gives them.
    ///
    /// # Returns
    ///
    /// The bit or level given, and the answer, 0 for none.
    pub fn numbers(&self) -> (usize, usize) {
        match *self {
            Self::Failed { given } => (given.into(), 0),
            Self::NotABit { given, answer } => (given.into(), answer.into()),
        }
    }
}

/// Asks an InvertAlgorithm what a bit or a level is once AutoInvert has
/// inverted the stream, refusing an answer it can't use.
///
/// # Arguments
///
/// * `f` - The InvertAlgorithm.
/// * `v` - The bit or level, 0 or 1.
///
/// # Returns
///
/// Its answer, 0 or 1.
///
/// # Errors
///
/// [`InvertError::Failed`] if it gives none, and
/// [`InvertError::NotABit`] if it gives one that is neither 0 nor 1.
pub fn invert_value(f: Invert<'_>, v: u8) -> Result<u8, InvertError> {
    match f(v) {
        None => Err(InvertError::Failed { given: v }),
        Some(a) if a > 1 => Err(InvertError::NotABit {
            given: v,
            answer: a,
        }),
        Some(a) => Ok(a),
    }
}

/// Gives a bit a fixed-frame synchronizer keeps, inverted if AutoInvert
/// has inverted the stream: the bit complemented, or given to the
/// InvertAlgorithm, under `--resolve-open invert-target:decoded-bits`,
/// or the bit the line's levels give once each is inverted, or given to
/// the InvertAlgorithm, under `levels`, as [`level_inverted_bit`] works
/// it out.
///
/// # Arguments
///
/// * `bits`   - The bits kept.
/// * `st`     - The synchronizer's state.
/// * `invert` - The InvertAlgorithm, or `None` to complement the bit or
///              the level.
/// * `i`      - The bit's position in the stream, at least the base.
///
/// # Returns
///
/// The bit.
///
/// # Errors
///
/// What [`invert_value`] gives when the InvertAlgorithm's answer can't be
/// used.
pub fn kept_bit(
    bits: &[u8],
    st: &FrameState,
    invert: Option<Invert<'_>>,
    i: usize,
) -> Result<u8, InvertError> {
    let b = bits[i - st.base];
    if st.flip == 0 {
        return Ok(b);
    }
    let complement = |v: u8| Some(v ^ 1);
    let f = invert.unwrap_or(&complement);
    if st.line.invert_bits {
        invert_value(f, b)
    } else {
        let l = &st.line;
        level_inverted_bit(l.pcm, l.invert_start, l.start_one, i, b, f)
    }
}

/// Gives the bit a line code decodes at a place in the stream once every
/// level of the line goes through a function, such as inversion, from
/// the bit it decodes there without it: what AutoInvert gives under
/// `--resolve-open invert-target:levels`.  The function is the same for
/// every level, so it is either one-to-one (it keeps or inverts every
/// level) or a constant.  NRZ-L's bit is its level, and Bi-phase-L's its
/// first half's, so the function maps the bit as it maps a level.  NRZ-M,
/// NRZ-S, Bi-phase-M and Bi-phase-S decode a bit from two levels, a
/// change or none: a one-to-one function changes no change, so it leaves
/// the bit as it is; a constant leaves no change at all.  NRZ-M's and
/// NRZ-S's first bit is decoded against the starting level, 0 or 1 as
/// `--resolve-open start-level-value` reads it: under `--resolve-open
/// start-level:before-inversion` that is a level of the line like the
/// others, which the function maps too, so the first bit is found as the
/// others are; under `after-inversion` it is the level after every
/// inversion, which no function changes, so the first bit follows its
/// level.  So inverting the levels of these four codes changes no bit,
/// but NRZ-M's and NRZ-S's first under `after-inversion`.
///
/// # Arguments
///
/// * `pcm`          - The line code, [`NRZL`] to [`BIPHASE_S`], as
///                    [`pcm_of`] takes it.
/// * `invert_start` - Whether the function maps the starting level too
///                    (`start-level:before-inversion`).
/// * `start_one`    - Whether the starting level is 1, not 0
///                    (`start-level-value:one`).
/// * `i`            - The bit's position in the stream, 0 its first.
/// * `b`            - The bit, decoded from the levels as they come,
///                    after any inversion `inverted` makes.
/// * `f`            - What each level becomes, as [`Invert`] says.
///
/// # Returns
///
/// The bit.
///
/// # Errors
///
/// What [`invert_value`] gives when `f`'s answer for a level can't be
/// used.
pub fn level_inverted_bit(
    pcm: i32,
    invert_start: bool,
    start_one: bool,
    i: usize,
    b: u8,
    f: Invert<'_>,
) -> Result<u8, InvertError> {
    let pcm = pcm_code(pcm_of(pcm));
    let first = i == 0 && !invert_start;
    let s = u8::from(start_one);
    Ok(if pcm == NRZL || pcm == BIPHASE_L {
        invert_value(f, b)?
    } else if first && pcm == NRZM {
        // Its level is the bit, against the starting level s: a level
        // of b ^ s, which f maps.
        invert_value(f, b ^ s)? ^ s
    } else if first && pcm == NRZS {
        // Its level is the bit's complement, against the starting level
        // s.
        1 ^ invert_value(f, 1 ^ b ^ s)? ^ s
    } else if invert_value(f, 0)? != invert_value(f, 1)? {
        // One-to-one: no change is changed.
        b
    } else if pcm == NRZM || pcm == BIPHASE_M {
        // A one is a change, and a constant makes none.
        0
    } else {
        // A zero is a change, and a constant makes none.
        1
    })
}

/// Checks a fixed-frame synchronizer's bits for the sync pattern,
/// allowing the spec's `max_errors` wrong bits under the mask.
///
/// # Arguments
///
/// * `spec`   - The stream's parameters.
/// * `bits`   - The bits kept.
/// * `st`     - The synchronizer's state.
/// * `invert` - The InvertAlgorithm, or `None` to complement bits.
/// * `at`     - The bit, in the whole stream, the frame would start at.
///
/// # Returns
///
/// Whether the pattern is there, at its `location` in the frame.
///
/// # Errors
///
/// What [`kept_bit`] gives.
pub fn pattern_at(
    spec: &FrameSpec,
    bits: &[u8],
    st: &FrameState,
    invert: Option<Invert<'_>>,
    at: usize,
) -> Result<bool, InvertError> {
    let n = spec.pattern_bits;
    let at = at + spec.location;
    let mut errors = 0u32;
    // Bit k (0 the least significant) of right-aligned bytes.
    let get =
        |b: &[u8], k: u32| (b[b.len() - 1 - k as usize / 8] >> (k % 8)) & 1;
    for j in 0..n {
        let shift = n - 1 - j;
        if get(spec.mask, shift) == 1
            && kept_bit(bits, st, invert, at + j as usize)?
                != get(spec.pattern, shift)
        {
            errors += 1;
            if errors > spec.max_errors {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Finds the frames of a FixedFrameStream in a stream of bytes, by the
/// state machine XTCE describes: in Search, it looks for the sync pattern
/// at every bit; in Verify, it needs `verify` frames in a row whose
/// patterns are where the frame length (give or take `aperture` bits)
/// says, then it locks; in Lock, it gives each frame whose pattern it
/// found, and a missed pattern sends it to Check, where `check` good
/// patterns in a row lock it again and a missed one sends it back to
/// Search; a `check` of 0 goes back to Lock, or on to Search, at once,
/// as the spec's `check_relock` says.  Searching `invert_after` bits
/// (when not 0) without finding a pattern inverts the bits, as does
/// failing Verify `invert_fails` times (when not 0) since the stream was
/// last locked or inverted; with `invert_revert`, losing the lock undoes
/// the inversion.
///
/// It is made for each call from the parts its owner keeps.
pub struct Frames<'s, 'a> {
    /// The stream's parameters.
    pub spec: &'s FrameSpec<'a>,
    /// The state between calls.
    pub st: &'s mut FrameState,
    /// The bits kept, one per byte; its size is the most it keeps.
    pub bits: &'s mut [u8],
    /// Where a frame's bytes are built.
    pub frame: &'s mut [u8],
    /// An InvertAlgorithm, as [`Invert`] says: what a bit or a level is
    /// once AutoInvert has inverted the stream (`None` for its complement
    /// or its inversion).
    pub invert: Option<Invert<'s>>,
}

impl Frames<'_, '_> {
    /// Gives a kept bit, inverted if AutoInvert has inverted the stream.
    ///
    /// # Arguments
    ///
    /// * `i` - The bit's position in the stream, at least the base.
    ///
    /// # Returns
    ///
    /// The bit.
    ///
    /// # Errors
    ///
    /// What [`kept_bit`] gives.
    pub fn bit(&self, i: usize) -> Result<u8, InvertError> {
        kept_bit(self.bits, self.st, self.invert, i)
    }

    /// Checks for the sync pattern, allowing the spec's `max_errors` wrong
    /// bits under the mask.
    ///
    /// # Arguments
    ///
    /// * `at` - The bit, in the whole stream, the frame would start at.
    ///
    /// # Returns
    ///
    /// Whether the pattern is there, at its `location` in the frame.
    ///
    /// # Errors
    ///
    /// What [`kept_bit`] gives.
    pub fn matches(&self, at: usize) -> Result<bool, InvertError> {
        pattern_at(self.spec, self.bits, self.st, self.invert, at)
    }

    /// Packs the frame at a position into bytes and gives it to `f`.
    ///
    /// # Arguments
    ///
    /// * `at` - The bit, in the whole stream, the frame starts at.
    /// * `f`  - Called with the frame's bytes, padded with zeros.
    ///
    /// # Errors
    ///
    /// What [`kept_bit`] gives, before `f` is called.
    pub fn emit(
        &mut self,
        at: usize,
        f: &mut impl FnMut(&[u8]),
    ) -> Result<(), InvertError> {
        let (bits, st, invert) = (&*self.bits, &*self.st, self.invert);
        let n = pack(self.frame, self.spec.frame_bits, |i| {
            kept_bit(bits, st, invert, at + i)
        })?;
        f(&self.frame[..n]);
        Ok(())
    }

    /// Runs the state machine over the bits kept, giving `f` each frame
    /// found, until it needs more bits; then drops the bits it no longer
    /// needs.
    ///
    /// # Arguments
    ///
    /// * `f` - Called with each frame.
    ///
    /// # Errors
    ///
    /// What [`kept_bit`] gives, which stops it where it is, keeping
    /// every bit it holds, so that a later call runs from there again.
    pub fn run(
        &mut self,
        f: &mut impl FnMut(&[u8]),
    ) -> Result<(), InvertError> {
        let sp = self.spec;
        let span = sp.location + sp.pattern_bits as usize;
        loop {
            let s = &*self.st;
            let end = s.base + s.len;
            if s.state == SEARCH {
                if s.pos + span > end {
                    break;
                }
                if self.matches(s.pos)? {
                    let s = &mut *self.st;
                    s.first = s.pos;
                    s.last = s.pos;
                    s.cur = s.pos;
                    s.cur_good = true;
                    s.good = 1;
                    s.searched = 0;
                    if sp.verify <= 1 {
                        s.enter(LOCK);
                        s.fails = 0;
                    } else {
                        s.enter(VERIFY);
                    }
                } else {
                    let s = &mut *self.st;
                    s.pos += 1;
                    s.searched += 1;
                    if sp.invert_after != 0 && s.searched >= sp.invert_after {
                        s.flip ^= 1;
                        s.searched = 0;
                    }
                }
                continue;
            }
            let cur = s.cur;
            let next = cur + sp.frame_bits;
            if next + sp.aperture + span > end {
                break;
            }
            let mut found = None;
            for d in 0..=sp.aperture {
                // After the current frame's pattern, which a wide aperture
                // could reach back to.
                if d < next - cur && self.matches(next - d)? {
                    found = Some(next - d);
                    break;
                } else if d != 0 && self.matches(next + d)? {
                    found = Some(next + d);
                    break;
                }
            }
            if let Some(at) = found {
                if self.st.state != LOCK {
                    let s = &mut *self.st;
                    let need = if s.state == VERIFY {
                        sp.verify
                    } else {
                        sp.check
                    };
                    s.good += 1;
                    if s.good >= need {
                        s.enter(LOCK);
                        s.fails = 0;
                    }
                }
                if self.st.state == LOCK && self.st.cur_good {
                    self.emit(cur, f)?;
                }
                let s = &mut *self.st;
                s.cur = at;
                s.last = at;
                s.cur_good = true;
            } else if self.st.state == LOCK {
                if self.st.cur_good {
                    self.emit(cur, f)?;
                }
                let s = &mut *self.st;
                s.enter(CHECK);
                s.good = 0;
                s.cur = next;
                s.cur_good = false;
                // A Check that needs no good marker ends at the miss that
                // took the stream there, as check-zero reads it.
                if sp.check == 0 {
                    if sp.check_relock {
                        s.enter(LOCK);
                    } else {
                        s.lose_lock(sp);
                    }
                }
            } else {
                let s = &mut *self.st;
                if s.state == VERIFY {
                    s.pos = s.first + 1;
                    if sp.invert_fails != 0 {
                        s.fails += 1;
                        if s.fails >= sp.invert_fails {
                            s.flip ^= 1;
                            s.fails = 0;
                        }
                    }
                    s.enter(SEARCH);
                    s.searched = 0;
                } else {
                    s.lose_lock(sp);
                }
            }
        }
        let s = &mut *self.st;
        let keep = match s.state {
            SEARCH => s.pos,
            VERIFY => s.first,
            _ => s.last,
        };
        let drop = keep - s.base;
        self.bits.copy_within(drop..s.len, 0);
        s.len -= drop;
        s.base = keep;
        Ok(())
    }

    /// Takes the next bytes of the stream, and gives `f` each frame they
    /// complete.
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes, most significant bit first.
    /// * `f`    - Called with each frame's bytes, padded with zeros.
    ///
    /// # Errors
    ///
    /// What [`Frames::run`] gives, which stops it: the bytes after the
    /// one it was taking are not taken.
    pub fn push(
        &mut self,
        data: &[u8],
        f: &mut impl FnMut(&[u8]),
    ) -> Result<(), InvertError> {
        for &byte in data {
            for k in (0..8).rev() {
                let b = self.st.line.decode((byte >> k) & 1);
                if b == NO_BIT {
                    continue;
                }
                let s = &mut *self.st;
                if s.len == self.bits.len() {
                    // Never, with the capacity the generator gives; start
                    // again rather than overrun.
                    s.base += s.len;
                    s.len = 0;
                    s.enter(SEARCH);
                    s.pos = s.base;
                }
                self.bits[s.len] = b;
                s.len += 1;
            }
            self.run(f)?;
        }
        Ok(())
    }
}

/// The state of a VariableFrameStream's synchronizer between the bytes
/// pushed to it, apart from its buffers: what C's `xtce_pk_flag_sync`
/// holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagState {
    /// The line decoder.
    pub line: Line,
    /// How many bits of the frame have been taken, counting any not kept.
    pub len: usize,
    /// How many flag bits in a row have been taken.
    pub run: u32,
    /// Whether it is looking for a flag, not in a frame.
    pub hunting: bool,
}

impl FlagState {
    /// Makes the state of a synchronizer hunting for a flag.
    ///
    /// # Arguments
    ///
    /// * `line` - The line decoder, at the start of the stream.
    ///
    /// # Returns
    ///
    /// The state.
    pub fn new(line: Line) -> Self {
        Self {
            line,
            len: 0,
            run: 0,
            hunting: true,
        }
    }
}

/// Finds the frames of a VariableFrameStream in a stream of bytes: frames
/// lie between flags, each `flag_bits` ones (or zeros, unless
/// `flag_ones`) with a bit of the other kind on either side, and a bit of
/// the other kind is stuffed into a frame after `flag_bits - 1` in a row,
/// which this removes.  More than `flag_bits` in a row abort the frame, as
/// does a frame of more than `max_bits`; frames are found again from the
/// next flag.
///
/// It is made for each call from the parts its owner keeps.
#[derive(Debug)]
pub struct Flags<'s> {
    /// The stream's parameters.
    pub spec: &'s FlagSpec,
    /// The state between calls.
    pub st: &'s mut FlagState,
    /// The bits kept, one per byte: `max_bits + flag_bits + 2` of them.
    pub bits: &'s mut [u8],
    /// Where a frame's bytes are built: `max_bits + 1` bits' worth.
    pub frame: &'s mut [u8],
}

impl Flags<'_> {
    /// Keeps a bit of a frame, aborting the frame if it is too long.
    ///
    /// # Arguments
    ///
    /// * `b` - The bit.
    fn keep(&mut self, b: u8) {
        let sp = self.spec;
        let s = &mut *self.st;
        if s.len < self.bits.len() {
            self.bits[s.len] = b;
        }
        s.len += 1;
        let most = sp
            .max_bits
            .wrapping_add(sp.flag_bits as usize)
            .wrapping_add(1);
        if s.len > most {
            s.hunting = true;
            s.len = 0;
        }
    }

    /// Takes one data bit: drops stuffed bits, ends a frame at a flag and
    /// aborts one that is too long or has more than `flag_bits` in a row.
    ///
    /// # Arguments
    ///
    /// * `b` - The bit, 0 or 1.
    /// * `f` - Called with each frame's bytes, padded with zeros.
    pub fn bit(&mut self, b: u8, f: &mut impl FnMut(&[u8])) {
        let sp = self.spec;
        let flag = u8::from(sp.flag_ones);
        let fb = sp.flag_bits;
        if b == flag {
            self.st.run = self.st.run.wrapping_add(1);
            if self.st.run > fb {
                self.st.hunting = true;
            }
            if !self.st.hunting {
                self.keep(b);
            }
            if self.st.hunting {
                self.st.len = 0;
            }
            return;
        }
        if self.st.run == fb {
            if !self.st.hunting {
                let mut n = self.st.len.wrapping_sub(fb as usize);
                if n > 0 && self.bits.get(n - 1).is_some_and(|&x| x != flag) {
                    n -= 1;
                }
                // Never fewer, with the buffers the generator gives.
                let n = n.min(self.bits.len()).min(self.frame.len() * 8);
                if n > 0 {
                    let bits = &*self.bits;
                    let bytes = pack(self.frame, n, |i| Ok(bits[i]))
                        .unwrap_or_else(
                            |e: core::convert::Infallible| match e {},
                        );
                    f(&self.frame[..bytes]);
                }
            }
            self.st.hunting = false;
            self.st.len = 0;
        } else if self.st.run == fb.wrapping_sub(1) && !self.st.hunting {
            // a stuffed bit
        } else if !self.st.hunting {
            self.keep(b);
        }
        self.st.run = 0;
    }

    /// Takes the next bytes of the stream, and gives `f` each frame they
    /// complete.
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes, most significant bit first.
    /// * `f`    - Called with each frame's bytes, padded with zeros.
    pub fn push(&mut self, data: &[u8], f: &mut impl FnMut(&[u8])) {
        for &byte in data {
            for k in (0..8).rev() {
                let b = self.st.line.decode((byte >> k) & 1);
                if b != NO_BIT {
                    self.bit(b, f);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decodes levels with each line code.
    ///
    /// # Arguments
    ///
    /// * `pcm`    - The line code.
    /// * `levels` - The levels.
    ///
    /// # Returns
    ///
    /// What each level gives, as digits.
    fn decode(pcm: i32, levels: &[u8]) -> [u8; 8] {
        let mut l = Line::new(pcm, false, false, false, false);
        let mut out = [9; 8];
        for (o, &v) in out.iter_mut().zip(levels) {
            *o = l.decode(v);
        }
        out
    }

    /// Each line code turns levels into bits as the C runtime does.
    #[test]
    fn line_codes() {
        let levels = [1, 1, 0, 1, 0, 0, 1, 0];
        assert_eq!(decode(NRZL, &levels), [1, 1, 0, 1, 0, 0, 1, 0]);
        assert_eq!(decode(-1, &levels), decode(NRZL, &levels));
        assert_eq!(decode(NRZM, &levels), [1, 0, 1, 1, 1, 0, 1, 1]);
        assert_eq!(decode(NRZS, &levels), [0, 1, 0, 0, 0, 1, 0, 0]);
        let b = NO_BIT;
        assert_eq!(decode(BIPHASE_L, &levels), [b, 1, b, 0, b, 0, b, 1]);
        assert_eq!(decode(BIPHASE_M, &levels), [b, 0, b, 1, b, 0, b, 1]);
        assert_eq!(decode(BIPHASE_S, &levels), [b, 1, b, 0, b, 1, b, 0]);
        assert_eq!(decode(9, &levels), decode(BIPHASE_S, &levels));
        assert_eq!(pcm_of(pcm_code(Pcm::BiphaseM)), Pcm::BiphaseM);
        let mut l = Line::new(NRZL, true, false, false, false);
        assert_eq!((l.decode(1), l.decode(0)), (0, 1));
    }

    /// Decodes levels into the data bits they complete, leaving out
    /// bi-phase first halves.
    ///
    /// # Arguments
    ///
    /// * `l`      - The decoder.
    /// * `levels` - The levels.
    ///
    /// # Returns
    ///
    /// The bits, and how many there are.
    fn bits_of(mut l: Line, levels: &[u8]) -> ([u8; 16], usize) {
        let mut out = [9; 16];
        let mut n = 0;
        for &v in levels {
            let b = l.decode(v);
            if b != NO_BIT {
                out[n] = b;
                n += 1;
            }
        }
        (out, n)
    }

    /// Under `--resolve-open invert-target:decoded-bits`, an inverted
    /// stream's bits are the complements of those it decodes when not
    /// inverted, for every line code, whatever `start-level` says; under
    /// `levels`, its levels are inverted before decoding, which changes no
    /// bit of NRZ-M, NRZ-S, Bi-phase-M or Bi-phase-S, but NRZ-M's and
    /// NRZ-S's first under `start-level:after-inversion`, where the
    /// starting level is 0 after the inversion.
    #[test]
    fn inverted_bits_or_levels() {
        let levels = [1, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 1];
        for pcm in [NRZL, NRZM, NRZS, BIPHASE_L, BIPHASE_M, BIPHASE_S] {
            for (start, one) in
                [(false, false), (false, true), (true, false), (true, true)]
            {
                let plain_line = Line::new(pcm, false, false, start, one);
                let (plain, n) = bits_of(plain_line, &levels);
                let line = Line::new(pcm, true, true, start, one);
                let (bits, m) = bits_of(line, &levels);
                assert_eq!(n, m);
                for i in 0..n {
                    assert_eq!(bits[i], plain[i] ^ 1, "pcm {pcm}, bit {i}");
                }
                let line = Line::new(pcm, true, false, start, one);
                let (lv, _) = bits_of(line, &levels);
                for i in 0..n {
                    let differential = pcm != NRZL && pcm != BIPHASE_L;
                    let first = i == 0 && (pcm == NRZM || pcm == NRZS);
                    let same = differential && (start || !first);
                    assert_eq!(
                        lv[i] == plain[i],
                        same,
                        "pcm {pcm}, bit {i}, invert_start {start}, \
                         start_one {one}"
                    );
                }
            }
        }
    }

    /// An NRZ-M or NRZ-S stream starts at its starting level, 0 under
    /// `--resolve-open start-level-value:zero` and 1 under `one`, as the
    /// line gives it under `--resolve-open start-level:before-inversion`,
    /// so inverted once its levels are, and after the inversion under
    /// `after-inversion`; a stream not inverted, or whose `inverted`
    /// complements the decoded bits, starts at it under both.
    #[test]
    fn the_starting_level() {
        for pcm in [NRZM, NRZS] {
            for one in [false, true] {
                let s = u8::from(one);
                let prev = |i, b, st| Line::new(pcm, i, b, st, one).prev;
                assert_eq!(prev(true, false, true), 1 ^ s);
                assert_eq!(prev(true, false, false), s);
                assert_eq!(prev(false, false, true), s);
                assert_eq!(prev(true, true, true), s);
            }
        }
        // A first level of 1 on an inverted NRZ-M line is 0 once
        // inverted: no change from a start of 0 after the inversion, a
        // change from 1, the start of 0 inverted.
        assert_eq!(Line::new(NRZM, true, false, false, false).decode(1), 0);
        assert_eq!(Line::new(NRZM, true, false, true, false).decode(1), 1);
        // NRZ-S's bit is the complement.
        assert_eq!(Line::new(NRZS, true, false, false, false).decode(1), 1);
        assert_eq!(Line::new(NRZS, true, false, true, false).decode(1), 0);
        // A starting level of 1 turns the first bit over: a first level
        // of 1 is no change from it.
        assert_eq!(Line::new(NRZM, false, false, false, true).decode(1), 0);
        assert_eq!(Line::new(NRZM, false, false, false, false).decode(1), 1);
        assert_eq!(Line::new(NRZS, false, false, false, true).decode(1), 1);
        assert_eq!(Line::new(NRZS, false, false, false, false).decode(1), 0);
    }

    /// What AutoInvert makes of a kept bit under `--resolve-open
    /// invert-target:levels` is the bit the line's levels give once each
    /// goes through the inversion, or through an InvertAlgorithm, whether
    /// it keeps, inverts or fixes every level, whether the stream is
    /// inverted too, and whether the starting level goes through them
    /// (`start-level:before-inversion`) or not (`after-inversion`).
    #[test]
    fn level_inversion_matches_decoding() {
        let levels = [1, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 1];
        let fs: [&dyn Fn(u8) -> Option<u8>; 4] =
            [&|v| Some(v), &|v| Some(v ^ 1), &|_| Some(0), &|_| Some(1)];
        for pcm in [NRZL, NRZM, NRZS, BIPHASE_L, BIPHASE_M, BIPHASE_S] {
            for k in 0..8 {
                let (inverted, start, one) =
                    (k & 1 != 0, k & 2 != 0, k & 4 != 0);
                let line = Line::new(pcm, inverted, false, start, one);
                let (plain, n) = bits_of(line, &levels);
                for f in fs {
                    // The levels as `inverted` leaves them, through f, then
                    // decoded with no inversion, from the starting level
                    // as the inversions leave it under before-inversion.
                    let mut mapped = levels;
                    for v in &mut mapped {
                        *v = f(*v ^ u8::from(inverted)).unwrap_or(2);
                    }
                    let mut plain_line =
                        Line::new(pcm, false, false, false, one);
                    if start {
                        let s = u8::from(inverted) ^ u8::from(one);
                        plain_line.prev = f(s).unwrap_or(2);
                    }
                    let (want, _) = bits_of(plain_line, &mapped);
                    for i in 0..n {
                        let got =
                            level_inverted_bit(pcm, start, one, i, plain[i], f);
                        assert_eq!(
                            got,
                            Ok(want[i]),
                            "pcm {pcm}, bit {i}, inverted {inverted}, \
                             invert_start {start}, start_one {one}"
                        );
                    }
                }
            }
        }
    }

    /// A fixed-frame synchronizer over the caller's buffers locks on a
    /// pattern repeated a frame apart and gives the frames.
    #[test]
    fn fixed_frames() {
        let spec = FrameSpec {
            frame_bits: 16,
            pattern: &[0xa5],
            mask: &[0xff],
            pattern_bits: 8,
            location: 0,
            max_errors: 0,
            aperture: 0,
            verify: 2,
            check: 1,
            check_relock: false,
            invert_after: 0,
            invert_fails: 0,
            invert_revert: false,
            pcm: Pcm::Nrzl,
            inverted: false,
            invert_bits: false,
            invert_start: false,
            start_one: false,
        };
        let mut st =
            FrameState::new(Line::of(spec.pcm, false, false, false, false));
        let (mut bits, mut frame) = ([0u8; 128], [0u8; 2]);
        let mut got = [0u8; 8];
        let mut n = 0;
        let data = [0x00, 0xa5, 0x01, 0xa5, 0x02, 0xa5, 0x03, 0xa5, 0x04];
        Frames {
            spec: &spec,
            st: &mut st,
            bits: &mut bits,
            frame: &mut frame,
            invert: None,
        }
        .push(&data, &mut |f: &[u8]| {
            got[n..n + 2].copy_from_slice(f);
            n += 2;
        })
        .expect("no InvertAlgorithm to fail");
        assert_eq!(&got[..n], &[0xa5, 0x01, 0xa5, 0x02, 0xa5, 0x03]);
        assert_eq!(st.state, LOCK);
    }

    /// A fixed-frame synchronizer's status follows it through Verify and
    /// Lock, then through Check back to Search when the pattern stops,
    /// counting each state it enters.
    #[test]
    fn fixed_status() {
        let spec = FrameSpec {
            frame_bits: 16,
            pattern: &[0xa5],
            mask: &[0xff],
            pattern_bits: 8,
            location: 0,
            max_errors: 0,
            aperture: 0,
            verify: 2,
            check: 1,
            check_relock: false,
            invert_after: 0,
            invert_fails: 0,
            invert_revert: false,
            pcm: Pcm::Nrzl,
            inverted: false,
            invert_bits: false,
            invert_start: false,
            start_one: false,
        };
        let mut st =
            FrameState::new(Line::of(spec.pcm, false, false, false, false));
        let (mut bits, mut frame) = ([0u8; 128], [0u8; 2]);
        let start = st.status();
        assert_eq!(start.state, SyncState::Search);
        assert_eq!(start.entered, [0; 4]);
        let mut push = |st: &mut FrameState, data: &[u8]| {
            Frames {
                spec: &spec,
                st,
                bits: &mut bits,
                frame: &mut frame,
                invert: None,
            }
            .push(data, &mut |_: &[u8]| {})
            .expect("no InvertAlgorithm to fail");
        };
        push(&mut st, &[0x00, 0xa5, 0x01]);
        let s = st.status();
        assert_eq!(
            (s.state, s.good, s.inverted),
            (SyncState::Verify, 1, false)
        );
        push(&mut st, &[0xa5, 0x02, 0xa5, 0x03, 0xa5, 0x04]);
        let s = st.status();
        assert_eq!((s.state, s.good), (SyncState::Lock, 0));
        assert_eq!(s.entered, [0, 1, 1, 0]);
        push(&mut st, &[0x00; 8]);
        let s = st.status();
        assert_eq!(s.state, SyncState::Search);
        assert_eq!(s.entered, [1, 1, 1, 1]);
        for state in [
            SyncState::Search,
            SyncState::Verify,
            SyncState::Lock,
            SyncState::Check,
        ] {
            assert_eq!(SyncState::of(state.code()), Some(state));
        }
        assert_eq!(SyncState::of(4), None);
        assert_eq!(SyncState::Check.name(), "Check");
    }

    /// A `check` of 0 ends Check at the miss that took the stream there:
    /// back in Lock under check-zero's `relock-at-once`, on the frames'
    /// grid, or in Search under `search-at-once`, which finds a pattern
    /// off the grid (undefined 193).
    #[test]
    fn check_zero_ends_check_at_the_miss() {
        let data = [
            0xa5, 0x11, 0xa5, 0x22, 0x00, 0xa5, 0x33, 0x00, 0xa5, 0x44, 0xa5,
            0x55,
        ];
        let cases: [(bool, &[u8], [u64; 4]); 2] = [
            (true, &[0xa5, 0x11, 0xa5, 0x22, 0xa5, 0x44], [0, 0, 3, 2]),
            (
                false,
                &[0xa5, 0x11, 0xa5, 0x22, 0xa5, 0x33, 0xa5, 0x44],
                [2, 0, 3, 2],
            ),
        ];
        for (relock, want, entered) in cases {
            let spec = FrameSpec {
                frame_bits: 16,
                pattern: &[0xa5],
                mask: &[0xff],
                pattern_bits: 8,
                location: 0,
                max_errors: 0,
                aperture: 0,
                verify: 0,
                check: 0,
                check_relock: relock,
                invert_after: 0,
                invert_fails: 0,
                invert_revert: false,
                pcm: Pcm::Nrzl,
                inverted: false,
                invert_bits: false,
                invert_start: false,
                start_one: false,
            };
            let mut st =
                FrameState::new(Line::of(spec.pcm, false, false, false, false));
            let (mut bits, mut frame) = ([0u8; 128], [0u8; 2]);
            let mut got = [0u8; 16];
            let mut n = 0;
            Frames {
                spec: &spec,
                st: &mut st,
                bits: &mut bits,
                frame: &mut frame,
                invert: None,
            }
            .push(&data, &mut |f: &[u8]| {
                got[n..n + 2].copy_from_slice(f);
                n += 2;
            })
            .expect("no InvertAlgorithm to fail");
            assert_eq!(&got[..n], want, "{relock}");
            let s = st.status();
            assert_eq!((s.state, s.entered), (SyncState::Lock, entered));
        }
    }

    /// Runs a fixed-frame synchronizer that AutoInvert has inverted, under
    /// `--resolve-open invert-target:decoded-bits` or `levels`, over bytes
    /// whose pattern only the InvertAlgorithm could find.
    ///
    /// # Arguments
    ///
    /// * `invert_bits` - Whether the InvertAlgorithm is given decoded bits,
    ///                   not levels.
    /// * `f`           - The InvertAlgorithm.
    ///
    /// # Returns
    ///
    /// What pushing gives, and how many frames it gave.
    fn run_inverted(
        invert_bits: bool,
        f: Invert<'_>,
    ) -> (Result<(), InvertError>, usize) {
        let spec = FrameSpec {
            frame_bits: 16,
            pattern: &[0xa5],
            mask: &[0xff],
            pattern_bits: 8,
            location: 0,
            max_errors: 0,
            aperture: 0,
            verify: 1,
            check: 1,
            check_relock: false,
            invert_after: 0,
            invert_fails: 0,
            invert_revert: false,
            pcm: Pcm::Nrzl,
            inverted: false,
            invert_bits,
            invert_start: false,
            start_one: false,
        };
        let mut st = FrameState::new(Line::of(
            spec.pcm,
            false,
            invert_bits,
            false,
            false,
        ));
        st.flip = 1;
        let (mut bits, mut frame) = ([0u8; 128], [0u8; 2]);
        let mut frames = 0;
        let got = Frames {
            spec: &spec,
            st: &mut st,
            bits: &mut bits,
            frame: &mut frame,
            invert: Some(f),
        }
        .push(&[0x5a, 0x00, 0x5a, 0x00, 0x5a], &mut |_: &[u8]| frames += 1);
        (got, frames)
    }

    /// An InvertAlgorithm that answers gives the frames it finds, and one
    /// that reports it can't, or answers neither 0 nor 1, stops the
    /// synchronizer with an error saying so, rather than giving the bit's
    /// complement or an answer that is no bit.
    #[test]
    fn an_invert_algorithm_that_fails_stops_the_stream() {
        for invert_bits in [true, false] {
            let (got, frames) = run_inverted(invert_bits, &|v| Some(v ^ 1));
            assert_eq!((got, frames), (Ok(()), 2), "{invert_bits}");
            let (got, frames) = run_inverted(invert_bits, &|_| None);
            assert_eq!(
                (got, frames),
                (Err(InvertError::Failed { given: 0 }), 0),
                "{invert_bits}"
            );
            let (got, frames) = run_inverted(invert_bits, &|v| {
                Some(if v == 0 { 2 } else { 0 })
            });
            assert_eq!(
                (got, frames),
                (
                    Err(InvertError::NotABit {
                        given: 0,
                        answer: 2
                    }),
                    0
                ),
                "{invert_bits}"
            );
        }
    }

    /// Under `--resolve-open invert-target:levels`, an answer that can't
    /// be used stops working out a bit of a line code whose bit is two
    /// levels apart, too, where the answer for each level decides only
    /// whether the InvertAlgorithm is one-to-one.
    #[test]
    fn a_level_answer_that_is_no_bit_is_refused() {
        for pcm in [NRZM, NRZS, BIPHASE_M, BIPHASE_S] {
            let got = level_inverted_bit(pcm, true, false, 3, 1, &|v| {
                Some(if v == 1 { 7 } else { 1 })
            });
            assert_eq!(
                got,
                Err(InvertError::NotABit {
                    given: 1,
                    answer: 7
                }),
                "{pcm}"
            );
            let got = level_inverted_bit(pcm, true, false, 3, 1, &|_| None);
            assert_eq!(got, Err(InvertError::Failed { given: 0 }), "{pcm}");
        }
    }

    /// A flag synchronizer gives the bits between flags, without the
    /// stuffed bits.
    #[test]
    fn flag_frames() {
        let spec = FlagSpec {
            flag_bits: 6,
            flag_ones: true,
            max_bits: 64,
            pcm: Pcm::Nrzl,
            inverted: false,
            invert_bits: false,
            invert_start: false,
            start_one: false,
        };
        let mut st =
            FlagState::new(Line::of(spec.pcm, false, false, false, false));
        let (mut bits, mut frame) = ([0u8; 72], [0u8; 9]);
        let mut got = [0u8; 2];
        let mut n = 0;
        // A flag, 0xf8 with a zero stuffed after five ones, a flag.
        let data = [0x7e, 0xf8, 0x3f, 0x00];
        Flags {
            spec: &spec,
            st: &mut st,
            bits: &mut bits,
            frame: &mut frame,
        }
        .push(&data, &mut |f: &[u8]| {
            got[..f.len()].copy_from_slice(f);
            n = f.len();
        });
        assert_eq!(&got[..n], &[0xf8]);
    }
}
