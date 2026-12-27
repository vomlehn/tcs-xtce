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
//! The lock keeps each commit whole; it does not order commits. The value
//! a slot holds is the last one committed, in the order the program
//! commits, whatever the values' own times, as the Green Book's "value
//! decommutated last" says. A program that wants its packets' values in
//! the order they came commits them in that order, from one thread.

use std::fmt::{self, Write as _};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::dynxtce::api::{Datum, RawValue, Scratch, SetError, Store};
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

/// What the program states, when the table is made, that the mission
/// can't say about the table's room. Nothing yet: room for a string or
/// binary session variable, a parameter whose type has no encoding,
/// comes from its type's SizeRangeInCharacters under `--resolve-open
/// size-range:characters`, and the mission is refused without it. A
/// room stated here is the design's second source (`docs/cvt-design.rst`,
/// D5), still to be built.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct CvtLimits {}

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
    /// are recorded by [`Cvt::commit`] only.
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
    /// The packet holds a parameter that conditions read from the table
    /// more than once, and `--resolve-open instance-zero:reject` refuses
    /// to choose which copy the table records (contradictory 28;
    /// `docs/cvt-design.rst`, O1); or it holds one in an entry with slots
    /// of its own, such as a repeated one, or of another shape than the
    /// parameter's, which the table can't yet record. Nothing of the
    /// packet is recorded.
    HeldTwice {
        /// The packet's container or meta-command.
        node: NodeId,
        /// The parameter's first slot.
        slot: SlotId,
        /// Whether recording it is not yet supported, rather than
        /// refused by `instance-zero:reject`.
        unbuilt: bool,
    },
    /// A thread panicked while it held the table's write lock, which can
    /// leave an entry half written; the table can't be read or written
    /// again.
    Poisoned,
}

impl fmt::Display for CvtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_bare(self, f)
    }
}

impl std::error::Error for CvtError {}

/// Writes what a table's error says without naming its slot, for
/// `Display`, which has no mission to name it by.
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
fn write_bare(e: &CvtError, f: &mut dyn fmt::Write) -> fmt::Result {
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
        CvtError::Origin { origin, .. } => write!(
            f,
            "a value of origin {origin:?} can't be set: a packet's values \
             are recorded by committing the packet; set a value as the \
             data source or as an operator"
        ),
        CvtError::ReadOnly { .. } => f.write_str(
            "the parameter is marked readOnly, so only what speaks for its \
             data source may set it: set it as the data source, if the \
             program is that",
        ),
        CvtError::Set { why, .. } => write!(f, "{why}"),
        // The settings it names, as the Rust library spells them.
        CvtError::HeldTwice { unbuilt: false, .. } => Rendering {
            out: f,
            spelling: Spelling::Library,
        }
        .write_str(
            "the packet holds this parameter more than once, and a \
             condition reads the parameter from the current value table: \
             which of the packet's values the table records, the first or \
             the last, XTCE leaves open (contradictory 28), and \
             \u{2}--resolve-open instance-zero:reject, the default, \
             refuses to choose, so the packet is not committed. Hold the \
             parameter once in the packet, or give \u{1}--resolve-open \
             instance-zero:last or \u{1}--resolve-open \
             instance-zero:first-in-packet",
        ),
        CvtError::HeldTwice { unbuilt: true, .. } => f.write_str(
            "the packet holds this parameter in an entry of its own, such \
             as a repeated one, or of another shape than the parameter's, \
             and a condition reads the parameter from the current value \
             table: recording such an entry's values in the table is not \
             yet supported, so the packet is not committed. Hold the \
             parameter in a plain entry, or read it only within the packet",
        ),
        CvtError::Poisoned => f.write_str(
            "a thread panicked while it was writing to the current value \
             table, which may hold a half-written entry and can't be used \
             again: make a new table",
        ),
    }
}

/// The record of every slot beside its value, in arrays made with the
/// table, one element per slot.
#[derive(Debug)]
struct Records {
    /// What recorded each slot's value; `None` while it is `Unset` or
    /// `Initial`.
    origin: Vec<Option<Origin>>,
    /// The time each slot's value was recorded with; `None` while it is
    /// `Unset` or `Initial`.
    time: Vec<Option<Time>>,
    /// What each slot's ValidityCondition gave for its value.
    validity: Vec<Validity>,
    /// How many values each slot has recorded, one more with each: a
    /// reader compares two to see whether a slot changed. 64 bits, which
    /// can't wrap in any mission's life.
    sequence: Vec<u64>,
}

/// What the table's lock guards: the values and their records.
#[derive(Debug)]
struct Table {
    /// The values: engineering, raw, and whether each is the initialValue.
    store: Store,
    /// The record of each slot's value.
    records: Records,
}

/// The current value table (CVT) of a mission: see the module's
/// documentation. `Send` and `Sync`; every method takes `&self`.
#[derive(Debug)]
pub struct Cvt {
    /// The number of the mission it belongs to.
    mission: u64,
    /// Whether each slot is of a parameter marked `readOnly`.
    read_only: Arc<Vec<bool>>,
    /// For each container and meta-command, a parameter its packet holds
    /// in a way whose commit is refused (see [`CvtError::HeldTwice`]),
    /// and whether because recording it is not yet supported.
    held_twice: Arc<Vec<Option<(usize, bool)>>>,
    /// The values and their records, behind the table's own lock.
    table: RwLock<Table>,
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
    /// nothing it does afterwards allocates.
    ///
    /// # Arguments
    ///
    /// * `limits` - What the program states about the table's room.
    ///
    /// # Returns
    ///
    /// The table.
    ///
    /// # Errors
    ///
    /// None yet; a room the table can't make will be refused here.
    pub fn cvt(&self, limits: &CvtLimits) -> Result<Cvt, CvtError> {
        let CvtLimits {} = limits;
        let store = self.store();
        let n = self.slots.len();
        Ok(Cvt {
            mission: self.id,
            read_only: Arc::clone(&self.slot_read_only),
            held_twice: Arc::clone(&self.held_twice),
            table: RwLock::new(Table {
                store,
                records: Records {
                    origin: vec![None; n],
                    time: vec![None; n],
                    validity: vec![Validity::Unjudged; n],
                    sequence: vec![0; n],
                },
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
        let slot = match e {
            CvtError::Origin { slot, .. }
            | CvtError::ReadOnly { slot }
            | CvtError::Set { slot, .. }
            | CvtError::HeldTwice { slot, .. } => Some(*slot),
            _ => None,
        };
        if let Some(s) = slot.filter(|s| s.mission == self.id) {
            write!(f, "{}: ", self.path_of_slot(s))?;
        }
        write_bare(e, f)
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
    fn write(&self) -> Result<RwLockWriteGuard<'_, Table>, CvtError> {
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
    /// holds no packet decoded whole; HeldTwice, for a packet that holds a
    /// parameter that conditions read from the table more than once;
    /// Poisoned, as [`Cvt::read`]'s. The table is unchanged after an
    /// error.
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
        if let Some((index, unbuilt)) = self.held_twice[node] {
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
        let mut table = self.write()?;
        let Table { store, records } = &mut *table;
        store.commit(scratch).map_err(|_| CvtError::Foreign)?;
        store.commit_copies(scratch);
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
    /// validity `Unjudged`, and one more in its sequence. The value has
    /// no raw value until something encodes it, as [`Store::set`] gives
    /// it none.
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
            Origin::Packet(_) => {
                return Err(CvtError::Origin { slot, origin: by });
            }
        }
        let mut table = self.write()?;
        let Table { store, records } = &mut *table;
        store
            .set(slot, value)
            .map_err(|why| CvtError::Set { slot, why })?;
        let i = slot.index;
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
        let i = slot.index;
        let value = t.store.get(slot);
        let state = if value.is_none() {
            State::Unset
        } else if t.store.from_initial[i] {
            State::Initial
        } else if t.records.sequence[i] == 0 {
            // Unpacking into a store set it, and the table records every
            // value it holds: only an argument's zero under
            // argument-no-value:zero, which no packet gave.
            State::Initial
        } else {
            State::Recorded
        };
        Ok(Entry {
            value,
            raw: t.store.get_raw(slot),
            state,
            origin: t.records.origin[i],
            time: t.records.time[i],
            validity: t.records.validity[i],
            sequence: t.records.sequence[i],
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
        let cvt = Arc::new(m.cvt(&CvtLimits::default()).unwrap());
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
