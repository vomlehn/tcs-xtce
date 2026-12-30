//! The current value table (CVT): the latest value of every slot of a
//! mission, kept from one packet to the next, with a record of each
//! value -- whether it is set, what gave it, the time the program gave
//! with it, whether its ValidityCondition held, and how many values the
//! slot has recorded -- as `docs/cvt-design.rst` designs it.
//!
//! What ground systems call a current value table is what the Green Book
//! calls a conceptual value table (CCSDS 660.1-G-2, 3.4.4, p. 3-18): the
//! place a reference to a parameter reads the parameter's last recorded
//! value from where the container being processed doesn't hold it.
//! "Current" means the latest value received, which may be old: nothing
//! in XTCE makes a value expire.
//!
//! The table holds a [`Store`] for its values, so that a value is kept
//! once, and adds the record of each. It is made once, sized for every
//! slot, and nothing it does afterwards allocates. It holds everything
//! behind one `std::sync::RwLock` of its own, so that a program shares it
//! between threads as an `Arc<Cvt>`: readers take a [`CvtRead`] guard,
//! any number at once; [`Cvt::commit`] and [`Cvt::set`] take the write
//! lock for the write only.
//!
//! A thread must not take a second guard, or commit or set, while it
//! holds a [`CvtRead`]: `std::sync::RwLock` may deadlock or panic when
//! the thread holding it locks it again, and a second read guard can
//! deadlock where a writer waits between the two. Drop the guard first.
//!
//! A slot that a reference reads an earlier value of, a negative
//! instance, has a ring of earlier values, made with the table, as deep
//! as the furthest such reference reaches; every value recorded counts,
//! whatever gave it (the user's ruling of 2026-12-22 under
//! `instance-past`). Whether an initialValue counts is `--resolve-open
//! initial-in-history`'s (undefined 37; `docs/cvt-design.rst`, O4).
//!
//! The lock keeps each commit whole; it does not order commits. The value
//! a slot holds is the last one committed, in the order the program
//! commits, whatever the values' own times, as the Green Book's "value
//! decommutated last" says. A program that wants its packets' values in
//! the order they came commits them in that order, from one thread.

use std::fmt::{self, Write as _};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::dynxtce::api::{
    raw_at, typed_datum, Datum, RawValue, Scratch, SetError, Store,
};
use crate::dynxtce::interp::{assign, fresh, Look, Values};
use crate::dynxtce::{Mission, NodeId, SlotId};
use tcsxtce::flat::text::Text;
use tcsxtce::setting::{Rendering, Spelling};

/// A time the program gives with each value recorded: integer
/// nanoseconds from an epoch the program names. The table stores it and
/// never reads a clock: a live program gives the time a packet arrived, a
/// program reprocessing an archive each packet's own time, a test a
/// virtual clock's. 64 bits of nanoseconds span about 292 years each side
/// of the epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(pub i64);

/// Whether a slot holds a value, and of which kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum State {
    /// Nothing has given the slot a value, and it has no initialValue.
    Unset,
    /// The slot holds its parameter's initialValue, or its type's,
    /// nothing having recorded a value since the table was made.
    Initial,
    /// A packet, or a setter (see [`Origin`]), recorded the value.
    Recorded,
}

/// What recorded a slot's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Origin {
    /// A packet of a container or meta-command, committed with
    /// [`Cvt::commit`].
    Packet(NodeId),
    /// The program, speaking for the parameter's data source: the one
    /// origin that may set a `readOnly` parameter (XTCE 1.3 schema,
    /// `readOnly`'s annotation).
    DataSource,
    /// An operator's setting, made through the program.
    Operator,
    /// A save of an earlier table, restored with
    /// [`Mission::cvt_restored`].
    Restore,
}

/// What a value's ValidityCondition gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Validity {
    /// Its parameter has no ValidityCondition, or the condition wasn't
    /// evaluated for this value: [`Mission::judge`] wasn't called before
    /// the commit, a value the condition reads was absent, or the value
    /// came from a setter rather than a packet.
    #[default]
    Unjudged,
    /// The condition held.
    Valid,
    /// The condition didn't hold.
    Invalid,
}

/// Why the table refused a call.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum CvtError {
    /// A slot, node or scratch of another mission than the table's.
    Foreign,
    /// The scratch holds no packet decoded whole: the last unpacking
    /// failed, or nothing has been unpacked into it, or it was last used
    /// to measure a packet; committing it would record nothing.
    NoPacket,
    /// A setter may not give a value of this origin: a packet's values
    /// are recorded by [`Cvt::commit`] only, and a save's by
    /// [`Mission::cvt_restored`].
    Origin {
        /// The slot.
        slot: SlotId,
        /// The origin given.
        origin: Origin,
    },
    /// The slot is of a parameter marked `readOnly`, which only what
    /// speaks for its data source ([`Origin::DataSource`]) may set.
    ReadOnly {
        /// The slot.
        slot: SlotId,
    },
    /// The value isn't one the slot can hold, as [`Store::set`] says.
    Set {
        /// The slot.
        slot: SlotId,
        /// Why.
        why: SetError,
    },
    /// The packet holds a parameter more than once, and `--resolve-open
    /// instance-zero:reject` refuses to choose which copy the table
    /// records, as [`Store::commit`] refuses it (contradictory 28;
    /// `docs/cvt-design.rst`, O1); or it holds one that conditions read
    /// from the table in an entry with slots of its own, such as a
    /// repeated one, or of another shape than the parameter's, which the
    /// table can't yet record. Nothing of the packet is recorded.
    HeldTwice {
        /// The packet's container or meta-command.
        node: NodeId,
        /// The parameter's first slot.
        slot: SlotId,
        /// Whether recording it is not yet supported, rather than
        /// refused by `instance-zero:reject`.
        unbuilt: bool,
    },
    /// The table keeps fewer earlier values of the slot than were asked
    /// for: as many as the furthest reference of the mission that reads
    /// one reaches, and none for a slot no such reference reads.
    NotKept {
        /// The slot.
        slot: SlotId,
        /// How many values before the latest were asked for.
        back: u32,
    },
    /// The buffer given to [`Cvt::save_into`] is shorter than the save.
    TooSmall {
        /// How many bytes the save takes.
        need: usize,
    },
    /// A save of another version of the format than this tcs-xtce
    /// reads.
    Version {
        /// The version the save names.
        saved: u16,
        /// The version this tcs-xtce writes and reads.
        supported: u16,
    },
    /// A save of a table of another mission: its digest, as `xtce-digest`
    /// computes it, differs from the mission's.
    Digest {
        /// The digest the save names.
        saved: [u8; crate::digest::DIGEST_SIZE],
        /// The mission's.
        mission: [u8; crate::digest::DIGEST_SIZE],
    },
    /// A save of a table of the mission read with other `--resolve-open`
    /// readings than it is read with now: the first point, in the order
    /// of [`ISSUES`](crate::resolve::ISSUES), whose reading differs.
    Readings {
        /// The point's tag.
        point: &'static str,
        /// The reading the save names, or `None` where it names none, as
        /// a save made by a tcs-xtce without the point does.
        saved: Option<Reading>,
        /// The reading the mission is read with.
        mission: Reading,
    },
    /// Bytes that aren't a save in the format, at the byte given.
    Format {
        /// Where in the bytes, counted from 0.
        at: usize,
        /// What is wrong there.
        why: SaveFormatError,
    },
    /// A thread panicked while it held the table's write lock, which can
    /// leave an entry half written; the table can't be read or written
    /// again.
    Poisoned,
}

/// A `--resolve-open` point's reading, as a save of a current value table
/// names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reading {
    /// The reading, one of the point's in
    /// [`ISSUES`](crate::resolve::ISSUES).
    pub reading: &'static str,
    /// The tcs-xtce major version whose `tcsxtce-<major>` pin chose it,
    /// if a pin did: a pin can read a point otherwise than its reading
    /// alone does.
    pub pinned: Option<u32>,
}

/// What is wrong in bytes given to [`Mission::cvt_restored`] as a save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveFormatError {
    /// They don't start with the format's mark, so aren't a save.
    Mark,
    /// They end in the middle of what the format puts there.
    Short,
    /// A slot's number that the mission doesn't have.
    Slot,
    /// A slot of a parameter whose `persistence` is false, which a save
    /// never holds.
    NotPersistent,
    /// A slot given a second time.
    Twice,
    /// A byte saying what follows that the format doesn't define.
    Tag,
    /// A string's bytes that aren't UTF-8.
    Text,
    /// Bytes after the last entry the save counts.
    Trailing,
    /// A `--resolve-open` point, or a reading of one, that this tcs-xtce
    /// doesn't have, or a point named a second time: a save made by
    /// another tcs-xtce.
    Point,
}

impl fmt::Display for CvtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_bare(self, Spelling::Library, f)
    }
}

impl std::error::Error for CvtError {}

/// Writes what a table's error says without naming its slot, for
/// `Display`, which has no mission to name it by.
///
/// # Arguments
///
/// * `e`        - The error.
/// * `spelling` - The terms the settings it names are given in: those
///                of the front end whose caller reads it.
/// * `f`        - Where the text goes.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `f` gives.
fn write_bare(
    e: &CvtError,
    spelling: Spelling,
    f: &mut dyn fmt::Write,
) -> fmt::Result {
    match e {
        CvtError::Foreign => f.write_str(
            "a slot, node or scratch of another mission than the current \
             value table's: use handles of the mission the table was made \
             from",
        ),
        CvtError::NoPacket => f.write_str(
            "the scratch holds no packet decoded whole, so there is \
             nothing to commit: commit only after an unpack that succeeded",
        ),
        CvtError::Origin { origin, .. } => {
            f.write_str(match origin {
                Origin::Packet(_) => {
                    "a value can't be set as a packet's: a packet's values \
                     are recorded by committing the packet"
                }
                Origin::Restore => {
                    "a value can't be set as a save's: a save's values are \
                     recorded by making a table from the save"
                }
                _ => "a value can't be set with this origin",
            })?;
            f.write_str("; set a value as the data source or as an operator")
        }
        CvtError::ReadOnly { .. } => f.write_str(
            "the parameter is marked readOnly, so only what speaks for its \
             data source may set it: set it as the data source, if the \
             program is that",
        ),
        CvtError::Set { why, .. } => write!(f, "{why}"),
        // The settings it names, as the Rust library spells them.
        CvtError::HeldTwice { unbuilt: false, .. } => {
            Rendering { out: f, spelling }.write_str(
                "the packet holds this parameter more than once: which of \
             the packet's values the table records, the first or \
             the last, XTCE leaves open (contradictory 28), and \
             \u{2}--resolve-open instance-zero:reject, the default, \
             refuses to choose, so the packet is not committed. Hold the \
             parameter once in the packet, or give \u{1}--resolve-open \
             instance-zero:last or \u{1}--resolve-open \
             instance-zero:first-in-packet",
            )
        }
        CvtError::HeldTwice { unbuilt: true, .. } => f.write_str(
            "the packet holds this parameter in an entry of its own, such \
             as a repeated one, or of another shape than the parameter's, \
             or, where a condition reads an earlier value of it, more than \
             twice, and a condition reads the parameter from the current \
             value table: recording such an entry's values in the table is \
             not yet supported, so the packet is not committed. Hold the \
             parameter in a plain entry, at most twice, or read it only \
             within the packet",
        ),
        CvtError::NotKept { back, .. } => write!(
            f,
            "the current value table keeps fewer than {back} earlier values \
             of this parameter: it keeps as many as the furthest negative \
             instance of the mission's references to it reaches, and none \
             where no reference reads an earlier value. Read a later value"
        ),
        CvtError::TooSmall { need } => write!(
            f,
            "the buffer is too small for the save of the current value \
             table, which takes {need} bytes: make it as large as \
             the table's save size"
        ),
        CvtError::Version { saved, supported } => write!(
            f,
            "the save is of version {saved} of the current value table's \
             format, and this tcs-xtce reads version {supported}: restore \
             it with the tcs-xtce that saved it"
        ),
        CvtError::Digest { saved, mission } => {
            f.write_str(
                "the save is of a table of another mission: its digest is ",
            )?;
            write_hex(f, saved)?;
            f.write_str(" and the mission's is ")?;
            write_hex(f, mission)?;
            f.write_str(
                ", as xtce-digest computes them; restore it with the \
                 documents it was saved with",
            )
        }
        CvtError::Readings {
            point,
            saved,
            mission,
        } => {
            let mut out = Rendering { out: f, spelling };
            match saved {
                Some(s) => {
                    out.write_str(
                        "the save is of a table of the mission read with ",
                    )?;
                    write_reading(&mut out, point, s)?;
                    if s.pinned.is_some() {
                        write!(out, ", which reads it as {},", s.reading)?;
                    }
                }
                None => write!(
                    out,
                    "the save was made by a tcs-xtce without the \
                     --resolve-open point {point},"
                )?,
            }
            out.write_str(" and the mission is read with ")?;
            write_reading(&mut out, point, mission)?;
            if mission.pinned.is_some() {
                write!(out, ", which reads it as {}", mission.reading)?;
            }
            out.write_str(
                "; a save is bound to the readings it was made under, as \
                 they may change what its values mean: restore it into the \
                 mission read with the readings it was saved with",
            )
        }
        CvtError::Format { at, why } => {
            let what = match why {
                SaveFormatError::Mark => {
                    "they don't start with a save's mark, so aren't one"
                }
                SaveFormatError::Short => "they end in the middle of an entry",
                SaveFormatError::Slot => {
                    "a slot's number the mission doesn't have"
                }
                SaveFormatError::NotPersistent => {
                    "a slot of a parameter whose persistence is false, which \
                     a save never holds"
                }
                SaveFormatError::Twice => "a slot given a second time",
                SaveFormatError::Tag => {
                    "a byte saying what follows that the format doesn't \
                     define"
                }
                SaveFormatError::Text => "a string's bytes that aren't UTF-8",
                SaveFormatError::Trailing => {
                    "bytes after the last entry the save counts"
                }
                SaveFormatError::Point => {
                    "a --resolve-open point or reading this tcs-xtce \
                     doesn't have, or a point named twice, so another \
                     tcs-xtce made the save"
                }
            };
            write!(
                f,
                "the bytes aren't a save of the current value table: at byte \
                 {at}, {what}. Restore only bytes a save of the table \
                 wrote"
            )
        }
        CvtError::Poisoned => f.write_str(
            "a thread panicked while it was writing to the current value \
             table, which may hold a half-written entry and can't be used \
             again: make a new table",
        ),
    }
}

/// A reading as `--resolve-open` names it: the reading, or the
/// `tcsxtce-<major>` pin that chose it.
struct PinOrReading<'a>(&'a Reading);

impl fmt::Display for PinOrReading<'_> {
    /// Writes the reading, or the pin.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.pinned {
            Some(v) => write!(f, "tcsxtce-{v}"),
            None => f.write_str(self.0.reading),
        }
    }
}

/// Writes a point's reading as the `--resolve-open` setting in force,
/// whole, so that the front end's terms name it with its value, without
/// allocating.
///
/// # Arguments
///
/// * `out`   - Where the text goes, in the front end's terms.
/// * `point` - The point's tag.
/// * `r`     - Its reading.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `out` gives.
fn write_reading(
    out: &mut dyn fmt::Write,
    point: &str,
    r: &Reading,
) -> fmt::Result {
    // A point's tag and a reading are a few dozen bytes at most.
    let mut buf = [0u8; 160];
    let mut t = Text::unterminated(&mut buf);
    // Writing to a Text never fails.
    let _ = write!(t, "\u{2}--resolve-open {point}:{}", PinOrReading(r));
    let (kept, _) = t.finish();
    // Only whole characters were kept.
    out.write_str(std::str::from_utf8(kept).unwrap_or(""))
}

/// Writes bytes in lowercase hexadecimal.
///
/// # Arguments
///
/// * `f`     - Where the text goes.
/// * `bytes` - The bytes.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `f` gives.
fn write_hex(f: &mut dyn fmt::Write, bytes: &[u8]) -> fmt::Result {
    for b in bytes {
        write!(f, "{b:02x}")?;
    }
    Ok(())
}

/// The record of every slot beside its value, in arrays made with the
/// table, one element per slot.
#[derive(Debug)]
pub(super) struct Records {
    /// What recorded each slot's value; `None` while it is `Unset` or
    /// `Initial`.
    pub(super) origin: Vec<Option<Origin>>,
    /// The time each slot's value was recorded with; `None` while it is
    /// `Unset` or `Initial`.
    pub(super) time: Vec<Option<Time>>,
    /// What each slot's ValidityCondition gave for its value.
    pub(super) validity: Vec<Validity>,
    /// How many values each slot has recorded, one more with each: a
    /// reader compares two to see whether a slot changed. 64 bits, which
    /// can't wrap in any mission's life.
    pub(super) sequence: Vec<u64>,
}

/// What a value of a slot was recorded with, besides the value: the
/// record of the latest value, or of one in a ring of earlier values.
#[derive(Debug, Clone, Copy)]
pub(super) struct Record {
    /// Whether it is set, and of which kind.
    pub(super) state: State,
    /// What recorded it.
    pub(super) origin: Option<Origin>,
    /// The time it was recorded with.
    pub(super) time: Option<Time>,
    /// What its ValidityCondition gave.
    pub(super) validity: Validity,
    /// The slot's count of values recorded when it was.
    pub(super) sequence: u64,
}

/// The earlier values of the slots that keep them, each slot's in a ring
/// made with the table: a value recorded over a slot's latest goes into
/// the ring first, so that the ring holds the values before the latest,
/// most recent last.
///
/// A ring as deep as `d` has `d + 1` places: the one at `head` is never
/// read, and a value is written there and then taken in by moving
/// `head` on, so that a value refused after it is written takes nothing
/// out of the ring.
#[derive(Debug)]
struct Rings {
    /// How many values before its latest each slot keeps, 0 for none.
    depth: Arc<Vec<u32>>,
    /// Where each slot's ring starts among the places.
    start: Vec<usize>,
    /// For each slot, the place in its ring written next, counted from
    /// its start.
    head: Vec<u32>,
    /// For each slot, how many earlier values its ring holds, at most its
    /// depth.
    len: Vec<u32>,
    /// The values in the places, each with its slot's room.
    values: Values,
    /// Their raw values, where unpacking or `set_raw` gave one.
    raws: Values,
    /// Their records.
    records: Vec<Record>,
}

impl Rings {
    /// Makes the rings of a mission's slots, each place with the room of
    /// its slot's value, so that nothing written to them later
    /// allocates.
    ///
    /// # Arguments
    ///
    /// * `depth`     - How many values before its latest each slot keeps.
    /// * `templates` - Each slot's storage, with its room.
    /// * `raw`       - Each slot's raw value's storage, with its room.
    ///
    /// # Returns
    ///
    /// The rings, each empty.
    fn new(
        depth: &Arc<Vec<u32>>,
        templates: &[crate::dynxtce::interp::Val],
        raw: &[crate::dynxtce::interp::Val],
    ) -> Self {
        let mut start = Vec::with_capacity(depth.len());
        let mut values = Vec::new();
        let mut raws = Vec::new();
        for (i, &d) in depth.iter().enumerate() {
            start.push(values.len());
            for _ in 0..if d > 0 { d as usize + 1 } else { 0 } {
                values.push(fresh(&templates[i]));
                raws.push(fresh(&raw[i]));
            }
        }
        let empty = Record {
            state: State::Unset,
            origin: None,
            time: None,
            validity: Validity::Unjudged,
            sequence: 0,
        };
        let places = values.len();
        Rings {
            depth: Arc::clone(depth),
            start,
            head: vec![0; depth.len()],
            len: vec![0; depth.len()],
            values: Values::new(values),
            raws: Values::new(raws),
            records: vec![empty; places],
        }
    }

    /// Takes a slot's latest value, as a store holds it, into the slot's
    /// ring, with its record, if the slot keeps earlier values and the
    /// value is one that counts: a recorded value, or, where `initial`
    /// says so, an initialValue.
    ///
    /// # Arguments
    ///
    /// * `i`       - The slot's index.
    /// * `store`   - Where the value is.
    /// * `rec`     - Its record.
    /// * `initial` - Whether an initialValue counts as a value recorded
    ///               (`--resolve-open initial-in-history:counts`).
    fn keep(&mut self, i: usize, store: &Store, rec: Record, initial: bool) {
        let d = self.depth[i];
        let counts = match rec.state {
            State::Recorded => true,
            State::Initial => initial,
            State::Unset => false,
        };
        if d == 0 || !counts {
            return;
        }
        let at = (self.start[i] + self.head[i] as usize) as i64;
        let id = i as i64;
        for (dst, src) in [
            (&mut self.values, &store.values),
            (&mut self.raws, &store.raws),
        ] {
            match src.val(id) {
                Some(v) => {
                    let mut x = dst.take(at);
                    assign(&mut x, v);
                    dst.put(at, x);
                }
                None => dst.absent(at),
            }
        }
        self.records[at as usize] = rec;
        self.head[i] = (self.head[i] + 1) % (d + 1);
        self.len[i] = (self.len[i] + 1).min(d);
    }

    /// Gives where a slot's ring holds the value a number of values
    /// before the latest.
    ///
    /// # Arguments
    ///
    /// * `i`    - The slot's index.
    /// * `back` - How many values before the latest, at least 1.
    ///
    /// # Returns
    ///
    /// The place, or `None` if fewer values than that have come.
    ///
    /// # Errors
    ///
    /// The slot's depth, if the ring is shallower than `back`.
    fn place(&self, i: usize, back: u32) -> Result<Option<usize>, u32> {
        let d = self.depth[i];
        if back == 0 || back > d {
            return Err(d);
        }
        if back > self.len[i] {
            return Ok(None);
        }
        let n = d + 1;
        let off = (self.head[i] + n - back) % n;
        Ok(Some(self.start[i] + off as usize))
    }
}

/// What the table's lock guards: the values and their records.
#[derive(Debug)]
pub(super) struct Table {
    /// The values: engineering, raw, and whether each is the initialValue.
    pub(super) store: Store,
    /// The record of each slot's value.
    pub(super) records: Records,
    /// The earlier values of the slots that keep them.
    rings: Rings,
}

impl Table {
    /// Gives the record of a slot's latest value.
    ///
    /// # Arguments
    ///
    /// * `i` - The slot's index.
    ///
    /// # Returns
    ///
    /// The record.
    pub(super) fn record(&self, i: usize) -> Record {
        let state = if self.store.values.val(i as i64).is_none() {
            State::Unset
        } else if self.store.from_initial[i] || self.records.sequence[i] == 0 {
            // Unpacking into a store set it, and the table records every
            // value it holds: a slot with sequence 0 that is set holds a
            // value nothing recorded, an argument's zero under
            // argument-no-value:zero.
            State::Initial
        } else {
            State::Recorded
        };
        Record {
            state,
            origin: self.records.origin[i],
            time: self.records.time[i],
            validity: self.records.validity[i],
            sequence: self.records.sequence[i],
        }
    }

    /// Takes a slot's latest value into its ring, if it keeps earlier
    /// values, before a new value is recorded over it.
    ///
    /// # Arguments
    ///
    /// * `i`       - The slot's index.
    /// * `initial` - Whether an initialValue counts as a value recorded.
    fn keep_latest(&mut self, i: usize, initial: bool) {
        let rec = self.record(i);
        self.rings.keep(i, &self.store, rec, initial);
    }
}

/// The current value table (CVT) of a mission: see the module's
/// documentation. `Send` and `Sync`; every method takes `&self`.
#[derive(Debug)]
pub struct Cvt {
    /// The number of the mission it belongs to.
    pub(super) mission: u64,
    /// The digest of the mission's documents, which a save names.
    pub(super) digest: [u8; crate::digest::DIGEST_SIZE],
    /// The `--resolve-open` readings the mission was read with, which a
    /// save names too.
    pub(super) read_with: Arc<crate::resolve::Resolutions>,
    /// Whether each slot's value persists, which a save writes.
    pub(super) persistent: Arc<Vec<bool>>,
    /// The most bytes a save of the table takes.
    pub(super) save_size: usize,
    /// Whether each slot is of a parameter marked `readOnly`.
    read_only: Arc<Vec<bool>>,
    /// For each container and meta-command, a parameter its packet holds
    /// in a way whose commit is refused (see [`CvtError::HeldTwice`]),
    /// and whether because recording it is not yet supported.
    held_twice: Arc<Vec<Option<(usize, bool)>>>,
    /// Whether an initialValue counts as a value recorded, the first a
    /// ring of earlier values holds (`--resolve-open
    /// initial-in-history:counts`).
    history_initial: bool,
    /// The values and their records, behind the table's own lock.
    pub(super) table: RwLock<Table>,
}

/// One slot's entry, as a reader sees it: its value, raw value and
/// record, borrowed from a [`CvtRead`] guard.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Entry<'a> {
    /// The engineering (calibrated) value; `None` while the slot is
    /// `Unset`.
    pub value: Option<Datum<'a>>,
    /// The raw value, as [`Store::get_raw`] gives it.
    pub raw: RawValue<'a>,
    /// Whether the slot holds a value, and of which kind.
    pub state: State,
    /// What recorded the value; `None` unless the state is `Recorded`.
    pub origin: Option<Origin>,
    /// The time the value was recorded with; `None` unless the state is
    /// `Recorded`.
    pub time: Option<Time>,
    /// What the value's ValidityCondition gave.
    pub validity: Validity,
    /// How many values the slot has recorded: 0 while it is `Unset` or
    /// `Initial`, one more with each value recorded.
    pub sequence: u64,
}

/// Reading a current value table: what [`CvtRead`] gives, and the
/// snapshot the design plans will give too.
pub trait CvtLook {
    /// Gives a slot's entry.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot, which must be the table's mission's.
    ///
    /// # Returns
    ///
    /// The entry.
    ///
    /// # Errors
    ///
    /// Foreign, for another mission's slot.
    fn entry(&self, slot: SlotId) -> Result<Entry<'_>, CvtError>;

    /// Gives a value recorded before a slot's latest, from the slot's
    /// ring of earlier values: what a negative instance reads.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot, which must be the table's mission's.
    /// * `back` - How many values before the latest: 1 for the one
    ///            before it.
    ///
    /// # Returns
    ///
    /// The entry; one in state `Unset`, with no value, while fewer values
    /// than that have come.
    ///
    /// # Errors
    ///
    /// Foreign, for another mission's slot; NotKept, for more values
    /// back than the table keeps of the slot, or 0.
    fn earlier(&self, slot: SlotId, back: u32) -> Result<Entry<'_>, CvtError>;

    /// Gives the store holding the table's values, for reading whole
    /// values, such as an aggregate's, as a store gives them.
    ///
    /// # Returns
    ///
    /// The store.
    fn store(&self) -> &Store;
}

/// A read guard on a current value table: while it is held, no commit or
/// set changes the table, so every entry read through it is of one state
/// of the table. Any number may be held at once, on any threads; drop it
/// before committing or setting from the same thread, and hold only one
/// at a time on a thread (see the module's documentation).
#[derive(Debug)]
pub struct CvtRead<'a> {
    /// The number of the table's mission.
    mission: u64,
    /// The lock, held for reading.
    guard: RwLockReadGuard<'a, Table>,
}

// The table is shared between threads: keep it so.
const _: fn() = || {
    /// Compiles only for a type that may be sent and shared between
    /// threads.
    fn shared<T: Send + Sync>() {}
    shared::<Cvt>();
    shared::<Time>();
    shared::<CvtError>();
};

impl Mission {
    /// Makes a current value table for the mission, with an entry for
    /// every slot, each holding its initialValue (state `Initial`) where
    /// it has one, as [`Mission::store`] starts a store, and `Unset`
    /// otherwise. Everything the table will need is made here, so that
    /// nothing it does afterwards allocates: every room it needs is known
    /// once the mission is read, a session variable's string or binary
    /// value's included (`Options::session_room`).
    ///
    /// # Returns
    ///
    /// The table.
    ///
    /// # Errors
    ///
    /// None yet: kept, so that a table the mission can't make can be
    /// refused here without changing the function.
    pub fn cvt(&self) -> Result<Cvt, CvtError> {
        let store = self.store();
        let n = self.slots.len();
        let rings = Rings::new(
            &self.ring_depth,
            &self.slot_templates,
            &self.slot_raw_templates,
        );
        Ok(Cvt {
            mission: self.id,
            digest: self.digest,
            read_with: Arc::clone(&self.read_with),
            persistent: Arc::clone(&self.slot_persistent),
            save_size: self.save_size(),
            read_only: Arc::clone(&self.slot_read_only),
            held_twice: Arc::clone(&self.held_twice),
            history_initial: self.history_initial,
            table: RwLock::new(Table {
                store,
                records: Records {
                    origin: vec![None; n],
                    time: vec![None; n],
                    validity: vec![Validity::Unjudged; n],
                    sequence: vec![0; n],
                },
                rings,
            }),
        })
    }

    /// Writes what a current value table's error says, naming its slot
    /// by its path, without allocating.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    /// * `f` - Where the text goes.
    ///
    /// # Returns
    ///
    /// Ok.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    pub fn write_cvt_error(
        &self,
        e: &CvtError,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        self.write_cvt_error_as(e, Spelling::Library, f)
    }

    /// Writes what a current value table's error says, as
    /// [`Mission::write_cvt_error`] does, naming the settings it offers in
    /// a front end's terms: the C or Python bridge's arguments, or the
    /// Rust library's API.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `spelling` - The front end's terms.
    /// * `f`        - Where the text goes.
    ///
    /// # Returns
    ///
    /// Ok.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    pub fn write_cvt_error_as(
        &self,
        e: &CvtError,
        spelling: Spelling,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        let slot = match e {
            CvtError::Origin { slot, .. }
            | CvtError::ReadOnly { slot }
            | CvtError::Set { slot, .. }
            | CvtError::HeldTwice { slot, .. }
            | CvtError::NotKept { slot, .. } => Some(*slot),
            _ => None,
        };
        if let Some(s) = slot.filter(|s| s.mission == self.id) {
            write!(f, "{}: ", self.path_of_slot(s))?;
        }
        write_bare(e, spelling, f)
    }

    /// Describes a current value table's error into a buffer the caller
    /// supplies, as [`Mission::write_cvt_error`] writes it, without
    /// allocating. What doesn't fit is left out, at a character's end.
    ///
    /// # Arguments
    ///
    /// * `e`   - The error.
    /// * `buf` - Where the text goes.
    ///
    /// # Returns
    ///
    /// The text that fit, and the bytes the whole text takes, which is
    /// more than `buf` holds if it was cut short.
    pub fn describe_cvt_into<'b>(
        &self,
        e: &CvtError,
        buf: &'b mut [u8],
    ) -> (&'b str, usize) {
        let mut t = Text::unterminated(buf);
        // Writing to a Text never fails.
        let _ = self.write_cvt_error(e, &mut t);
        let (kept, whole) = t.finish();
        // Only whole characters were kept.
        let text = std::str::from_utf8(kept).unwrap_or("");
        (text, whole)
    }
}

impl Cvt {
    /// Takes the table's read lock.
    ///
    /// # Returns
    ///
    /// A guard holding it until it is dropped.
    ///
    /// # Errors
    ///
    /// Poisoned, if a thread panicked while it held the write lock.
    pub fn read(&self) -> Result<CvtRead<'_>, CvtError> {
        let guard = self.table.read().map_err(|_| CvtError::Poisoned)?;
        Ok(CvtRead {
            mission: self.mission,
            guard,
        })
    }

    /// Takes the table's write lock.
    ///
    /// # Returns
    ///
    /// The guard.
    ///
    /// # Errors
    ///
    /// Poisoned, if a thread panicked while it held the write lock.
    pub(super) fn write(
        &self,
    ) -> Result<RwLockWriteGuard<'_, Table>, CvtError> {
        self.table.write().map_err(|_| CvtError::Poisoned)
    }

    /// Records the values of the packet last unpacked into a scratch, all
    /// at once under the write lock: each slot the packet set gets the
    /// packet's value and raw value, state `Recorded`, origin
    /// [`Origin::Packet`] with the packet's container or meta-command,
    /// the time given, what [`Mission::judge`] found of its validity
    /// (`Unjudged` if it wasn't called), and one more in its sequence.
    /// Slots the packet didn't set -- an entry its IncludeCondition left
    /// out, a parameter of another packet -- keep their entries. A
    /// parameter the packet holds more than once is recorded with its
    /// first copy, as [`Store::commit`] records it.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    /// * `t`       - The time to record the values with.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch is another mission's; NoPacket, if it
    /// holds no packet decoded whole; HeldTwice, for a packet that holds
    /// a parameter more than once under `--resolve-open
    /// instance-zero:reject`, as [`Store::commit`] refuses it, or one
    /// whose copies the table can't record yet; Poisoned, as
    /// [`Cvt::read`]'s. The table is unchanged after an error.
    pub fn commit(&self, scratch: &Scratch, t: Time) -> Result<(), CvtError> {
        if scratch.mission != self.mission {
            return Err(CvtError::Foreign);
        }
        let Some(node) = scratch.last else {
            return Err(CvtError::NoPacket);
        };
        let origin = Origin::Packet(NodeId {
            mission: self.mission,
            index: node,
        });
        // Under instance-zero:reject, as the store refuses it.
        let twice = scratch.twice.map(|index| (index, false));
        if let Some((index, unbuilt)) = self.held_twice[node].or(twice) {
            return Err(CvtError::HeldTwice {
                node: NodeId {
                    mission: self.mission,
                    index: node,
                },
                slot: SlotId {
                    mission: self.mission,
                    index,
                },
                unbuilt,
            });
        }
        let initial = self.history_initial;
        let mut table = self.write()?;
        // Each value the packet records over goes into its slot's ring
        // first, where the slot keeps earlier values.
        for &i in &scratch.touched {
            table.keep_latest(i, initial);
        }
        let Table {
            store,
            records,
            rings,
        } = &mut *table;
        // Under instance-zero:last the first copy is a value recorded
        // before the last: the store holds it for the ring to take, and
        // then the last.
        store.commit_copies(scratch);
        for &(i, _) in &scratch.copied {
            let rec = Record {
                state: State::Recorded,
                origin: Some(origin),
                time: Some(t),
                validity: scratch.judged[i],
                sequence: records.sequence[i] + 1,
            };
            rings.keep(i, store, rec, initial);
        }
        // Neither of its refusals can come: the scratch is the table's
        // mission's, and HeldTwice was refused above.
        store.commit(scratch).map_err(|_| CvtError::Foreign)?;
        for &i in &scratch.touched {
            records.origin[i] = Some(origin);
            records.time[i] = Some(t);
            records.validity[i] = scratch.judged[i];
            records.sequence[i] += 1;
        }
        // Each copy beyond the first, under instance-zero:last, is a value
        // recorded too.
        for &(i, more) in &scratch.copied {
            records.sequence[i] += more;
        }
        Ok(())
    }

    /// Records a value the program gives for a slot, under the write
    /// lock: the value, state `Recorded`, the origin and time given,
    /// validity `Unjudged`, and one more in its sequence. Its raw value
    /// is as [`Store::set`] leaves it: the value itself where its type
    /// has no calibrator, and none until something encodes it for a
    /// calibrated value or a time.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot, which must be the table's mission's.
    /// * `value` - The value.
    /// * `t`     - The time to record it with.
    /// * `by`    - What gives it: [`Origin::DataSource`] or
    ///             [`Origin::Operator`].
    ///
    /// # Errors
    ///
    /// Foreign, for another mission's slot; Origin, for an origin other
    /// than those two; ReadOnly, for a slot of a `readOnly` parameter set
    /// other than as its data source; Set, for a value the slot can't
    /// hold, as [`Store::set`] refuses it (a string longer than its room
    /// among them, refused rather than cut short); Poisoned, as
    /// [`Cvt::read`]'s. The table is unchanged after an error.
    pub fn set(
        &self,
        slot: SlotId,
        value: Datum<'_>,
        t: Time,
        by: Origin,
    ) -> Result<(), CvtError> {
        if slot.mission != self.mission {
            return Err(CvtError::Foreign);
        }
        match by {
            Origin::DataSource => {}
            Origin::Operator if self.read_only[slot.index] => {
                return Err(CvtError::ReadOnly { slot });
            }
            Origin::Operator => {}
            Origin::Packet(_) | Origin::Restore => {
                return Err(CvtError::Origin { slot, origin: by });
            }
        }
        let initial = self.history_initial;
        let mut table = self.write()?;
        let i = slot.index;
        // The latest value goes into the slot's ring first: written into
        // the one place a ring never reads, and taken in only once the
        // set succeeds.
        let before = table.rings.head.get(i).copied();
        let len = table.rings.len.get(i).copied();
        table.keep_latest(i, initial);
        let Table {
            store,
            records,
            rings,
        } = &mut *table;
        if let Err(why) = store.set(slot, value) {
            if let (Some(h), Some(l)) = (before, len) {
                rings.head[i] = h;
                rings.len[i] = l;
            }
            return Err(CvtError::Set { slot, why });
        }
        records.origin[i] = Some(by);
        records.time[i] = Some(t);
        records.validity[i] = Validity::Unjudged;
        records.sequence[i] += 1;
        Ok(())
    }

    /// Runs a function holding the write lock, then panics, poisoning the
    /// lock, for the test of what a poisoned table reports.
    ///
    /// # Panics
    ///
    /// Always, by design.
    #[cfg(test)]
    fn poison(&self) {
        let _held = self.table.write();
        panic!("poisoning the table for a test");
    }
}

impl CvtLook for CvtRead<'_> {
    fn entry(&self, slot: SlotId) -> Result<Entry<'_>, CvtError> {
        if slot.mission != self.mission {
            return Err(CvtError::Foreign);
        }
        let t = &*self.guard;
        let rec = t.record(slot.index);
        Ok(Entry {
            value: t.store.get(slot),
            raw: t.store.get_raw(slot),
            state: rec.state,
            origin: rec.origin,
            time: rec.time,
            validity: rec.validity,
            sequence: rec.sequence,
        })
    }

    fn earlier(&self, slot: SlotId, back: u32) -> Result<Entry<'_>, CvtError> {
        if slot.mission != self.mission {
            return Err(CvtError::Foreign);
        }
        let t = &*self.guard;
        let i = slot.index;
        let rings = &t.rings;
        let Ok(place) = rings.place(i, back) else {
            return Err(CvtError::NotKept { slot, back });
        };
        let Some(at) = place else {
            return Ok(Entry {
                value: None,
                raw: RawValue::Unset,
                state: State::Unset,
                origin: None,
                time: None,
                validity: Validity::Unjudged,
                sequence: 0,
            });
        };
        let vt = &t.store.types[i];
        let rec = rings.records[at];
        let id = at as i64;
        Ok(Entry {
            value: rings.values.val(id).map(|v| typed_datum(v, vt)),
            raw: raw_at(&rings.values, &rings.raws, id, vt),
            state: rec.state,
            origin: rec.origin,
            time: rec.time,
            validity: rec.validity,
            sequence: rec.sequence,
        })
    }

    fn store(&self) -> &Store {
        &self.guard.store
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mission of one parameter, P, an unsigned 8-bit integer.
    const DOC: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem name="S" xmlns="http://www.omg.org/spec/XTCE/20250214">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="P" parameterTypeRef="U8"/></ParameterSet>
    <ContainerSet>
      <SequenceContainer name="C"><EntryList>
        <ParameterRefEntry parameterRef="P"/>
      </EntryList></SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

    #[test]
    fn a_poisoned_table_is_reported_not_panicked() {
        let m = Mission::read_from(crate::model::numbered([DOC.as_bytes()]))
            .unwrap();
        let cvt = Arc::new(m.cvt().unwrap());
        let other = Arc::clone(&cvt);
        let poisoned = std::thread::spawn(move || other.poison()).join();
        assert!(poisoned.is_err(), "the thread panicked");
        assert_eq!(cvt.read().err(), Some(CvtError::Poisoned));
        let p = m.parameter(m.top(), "/S/P").unwrap();
        let got = cvt.set(p, Datum::Int(1), Time(0), Origin::Operator);
        assert_eq!(got, Err(CvtError::Poisoned));
        let mut scratch = m.scratch();
        let c = m.container(m.top(), "/S/C").unwrap();
        m.unpack(c, &[7], &mut scratch).unwrap();
        assert_eq!(cvt.commit(&scratch, Time(0)), Err(CvtError::Poisoned));
    }
}
