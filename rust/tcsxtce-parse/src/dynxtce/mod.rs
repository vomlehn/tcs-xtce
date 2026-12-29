//! The tcs-xtce run-time codec: reads a mission's XTCE documents while a
//! program runs, resolves them with the parser's own analysis
//! (`tcs-xtce-model`), and packs and unpacks their packets with values
//! held dynamically, for tools that are given their XTCE when they run,
//! such as expectb. See `docs/runtime-codec-design.rst`.
//!
//! This first part reads and resolves a mission and looks names up in
//! it: SpaceSystems, containers, meta-commands, parameters and
//! arguments, and the members and elements of aggregates and arrays,
//! by the rules XTCE documents use for their own references.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

mod alarms;
pub mod api;
mod cvt;
mod funcs;
mod inputs;
pub mod interp;
mod metadata;
mod node_meta;
mod persist;
mod streams;
mod text;
mod values;
mod wide;
pub use crate::model::{
    numbered, AlarmSuspension, AlgorithmInput, BlockStep, Condition,
    Constraint, DocumentName, Duration, FailedWhen, Interlock, Issue, Location,
    Operand, ParamRef, ParameterToSet, Percent, Position, Postfix, Reason,
    SetValue, Significance, Unit, UnitForm, Verifier, Window,
};
pub use crate::model::{
    AlgorithmInfo, AlgorithmText, AncillaryData, CharacterWidth,
    CharacterWidthError, DataSource, ItemKind, ParameterProperties,
    SpaceSystemInfo, SystemType,
};
pub use metadata::ItemId;
pub use node_meta::{
    CheckAlgorithm, CheckInfo, IncludedAssignment, ReferencePoint, SetBy,
};
pub use wide::{
    from_big, from_i128, from_le_bytes, to_big, to_i128, WideInt, WIDE_BYTES,
};

pub use crate::packet::AlarmLevel;
pub use crate::packet::{Derived, OutputError};
pub use alarms::Monitor;
pub use api::{
    CopyFault, Datum, Measured, Place, RangeOf, RawValue, ReasonText, RunError,
    Scratch, SetError, Shown, Source, Store, Unsupported,
};
pub use cvt::{
    Cvt, CvtError, CvtLook, CvtRead, Entry, Origin, Reading, SaveFormatError,
    State, Time, Validity,
};
pub use funcs::{
    AlarmFn, Algorithm, BinaryFromFn, BinaryToFn, BitInvertFn, ChecksumFn,
    CriterionFn, OutputsFn, StreamDecodeFn, TimeFromFn, TimeToFn,
};
pub use inputs::{InputView, Inputs};
pub use streams::{Deframer, OwnedDeframer};
pub use text::{Form, ValueError};
pub use values::ValueSpace;

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::compile::commands::mc_node_key;
use crate::compile::types::member_path;
use crate::compile::{
    qname, scoped, Compiler, Scoped, SourceDocument, TypeTable,
};
use crate::dump::Shared;
use crate::model::Records;
use crate::model::MAX_FIELD_BITS;
use crate::model::{
    Count, Encoding, Error as ModelError, Key, Lit, Node, Step, Stream, VType,
};
pub use crate::resolve::Resolutions;
use crate::{Document, SpaceSystemType};

/// The number of the next mission made, so that a handle names the
/// mission that gave it out.
static NEXT_MISSION: AtomicU64 = AtomicU64::new(1);

/// Why a mission can't be read or resolved. Each kind holds a
/// [`Reason`]: one [`Issue`], or a list of them, each saying where in the
/// documents it is, where that is known.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// A document isn't valid XTCE, or can't be read. Its one issue's
    /// location names the document, and says the line and column where
    /// the reader stopped, if it got that far.
    Read(Reason),
    /// The mission uses something that isn't supported.
    Unsupported(Reason),
    /// The documents have an issue in them.
    Invalid(Reason),
    /// The documents define something in terms of itself.
    Cycle(Reason),
}

impl Error {
    /// Gives what the error says, with where each issue is.
    ///
    /// # Returns
    ///
    /// Its reason.
    pub fn reason(&self) -> &Reason {
        match self {
            Error::Read(r)
            | Error::Unsupported(r)
            | Error::Invalid(r)
            | Error::Cycle(r) => r,
        }
    }

    /// Gives what the error says, naming each setting in a front end's
    /// terms, as [`Reason::render`] writes it.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`crate::setting::Spelling::CommandLine`].
    ///
    /// # Returns
    ///
    /// The text.
    pub fn render(&self, spelling: crate::setting::Spelling) -> String {
        self.reason().render(spelling)
    }

    /// Gives the issues the error lists, or its one issue.
    ///
    /// # Returns
    ///
    /// The issues, in the order found.
    pub fn issues(&self) -> &[Issue] {
        self.reason().issues()
    }

    /// Makes the error of a document that can't be read.
    ///
    /// # Arguments
    ///
    /// * `document` - The document's place in the order given, from 0.
    /// * `name`     - Its name.
    /// * `e`        - What the reader said, at the line and column it
    ///                stopped at, if it says one.
    ///
    /// # Returns
    ///
    /// The error.
    fn read(document: usize, name: &DocumentName, e: crate::Error) -> Error {
        let position = (e.line > 0).then_some(Position {
            line: e.line,
            column: e.column,
        });
        let location = Location {
            document,
            name: name.clone(),
            position,
        };
        Error::Read(Issue::at(Some(location), e.message).into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.reason().as_str())
    }
}

impl std::error::Error for Error {}

/// Why a value of a type can't be decoded or encoded alone, after the
/// type's name.
const OUTSIDE: &str = "a size or count of it is another value's, which \
     a value decoded or encoded alone doesn't have";

/// Why a value of a type with a boolean read as text can't be decoded or
/// encoded alone yet, after the type's name.
const BOOL_TEXT: &str = "it holds a boolean whose value is the text of its \
     oneStringValue or zeroStringValue (\x02--resolve-open \
     boolean-value:string), which a value decoded or encoded alone doesn't \
     give yet: decode it in a packet, or give boolean-value:boolean";

/// The most values before the latest that a condition may read from the
/// current value table by default, `Options::history_depth`'s default.
/// Each value a negative instance may reach is kept, from the table's
/// making, in a ring that deep, with a string's or binary value's whole
/// room in every place, so a document's `instance="-1000000"` alone would
/// make a table of a million copies of the parameter. 1024 is far deeper
/// than a condition comparing a value with its recent ones needs, and
/// small enough that a ring of 1024 values of the largest field tcs-xtce
/// lays out, 64 KiB, stays within 64 MiB; a document that reaches further
/// is refused, naming the option that raises the limit.
pub const HISTORY_DEPTH: u32 = 1024;

/// How a mission is read: the designations made when it is set up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// How to resolve what XTCE leaves undefined, ambiguous or
    /// contradictory, as `--resolve-open` does.
    pub resolve: Resolutions,
    /// Whether values whose size has no largest value may be stored so
    /// that they allocate while the mission runs. Strings and binary
    /// values with no largest size of their own start empty and grow as
    /// they need with it, and have room for the maximum field size from
    /// the start without. A value of a parameter type holding an array
    /// whose count has no largest value, such as one an earlier member
    /// gives, may be decoded alone ([`Mission::decode`]) only with it;
    /// without it, that is refused. Packets need nothing of it: every
    /// array in a packet has a largest count.
    pub dynamic_allocations: bool,
    /// The leap seconds that a date and time written for a time counted
    /// from the TAI, GPS or J2000 epochs is converted with, as
    /// `--leap-seconds` gives them: the table built in by default.
    pub leap_seconds: crate::leap::LeapTable,
    /// The kinds of behaviour a build without the `behaviour` feature
    /// reads without evaluating them, as `--allow-behaviour` gives them,
    /// instead of refusing the documents: none by default.
    pub allow_behaviour: crate::behaviour::Allowed,
    /// The room, in bytes, of each session variable's string or binary
    /// value, by its parameter's path, such as `/S/Name`: a parameter
    /// whose type has no data encoding, which no packet holds, and whose
    /// string or binary value nothing else bounds. Such a value takes its
    /// room, in order, from its type's SizeRangeInCharacters
    /// `maxInclusive` under `--resolve-open size-range:characters`, four
    /// bytes a character; from the room given here; or, with
    /// [`Options::dynamic_allocations`], from nothing, starting empty and
    /// growing. A mission with such a value that has none of them is
    /// refused when it is read, naming each parameter
    /// (`docs/cvt-design.rst`, D5); a path that names no parameter, or one
    /// whose value takes its room from elsewhere, is refused too. A
    /// string's room is UTF-8 bytes, not characters. Empty by default.
    pub session_room: std::collections::BTreeMap<String, usize>,
    /// The most values before the latest that a condition may read from
    /// the current value table, by a negative `instance`: each is kept,
    /// from the table's making, in a ring that deep. A document that
    /// reaches further is refused when it is read, naming this option.
    /// [`HISTORY_DEPTH`] by default.
    pub history_depth: u32,
}

impl Default for Options {
    /// The defaults: no `--resolve-open` readings but the defaults, no
    /// dynamic allocations, the leap seconds built in, no kinds of
    /// behaviour allowed, no session room stated, and a history depth of
    /// [`HISTORY_DEPTH`].
    fn default() -> Self {
        Options {
            resolve: Resolutions::default(),
            dynamic_allocations: false,
            leap_seconds: crate::leap::LeapTable::default(),
            allow_behaviour: crate::behaviour::Allowed::default(),
            session_room: std::collections::BTreeMap::new(),
            history_depth: HISTORY_DEPTH,
        }
    }
}

impl From<ModelError> for Error {
    fn from(e: ModelError) -> Self {
        match e {
            ModelError::Unsupported(m) => Error::Unsupported(m),
            ModelError::Invalid(m) => Error::Invalid(m),
            ModelError::Cycle(m) => Error::Cycle(m),
        }
    }
}

/// Why a lookup found nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct LookupError {
    /// What was looked for: one of [`LookupError::WHATS`].
    pub what: &'static str,
    /// The path as given.
    pub path: String,
    /// The absolute paths tried, in the order they were tried.
    pub tried: Vec<String>,
    /// Why what was found can't be used, if something was found. A
    /// setting it names, such as one that would relax a refusal, is marked
    /// (see [`crate::setting`]): [`LookupError::render`] gives the whole
    /// error as text, and [`crate::setting::mentions`] the settings.
    pub reason: Option<String>,
}

impl LookupError {
    /// Everything a lookup looks for, as `what` names it.
    pub const WHATS: [&'static str; 15] = [
        "SpaceSystem",
        "container",
        "meta-command",
        "parameter",
        "argument",
        "entry",
        "parameter type",
        "stream",
        "algorithm",
        "argument type",
        "BlockMetaCommand",
        "command container",
        "member",
        "message",
        "service",
    ];
}

impl LookupError {
    /// Gives what the error says, naming each setting in a front end's
    /// terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`crate::setting::Spelling::CommandLine`].
    ///
    /// # Returns
    ///
    /// The text.
    pub fn render(&self, spelling: crate::setting::Spelling) -> String {
        crate::setting::render(&Marked(self).to_string(), spelling)
    }
}

/// A lookup's error, written with each setting it names still marked.
struct Marked<'e>(
    /// The error.
    &'e LookupError,
);

impl fmt::Display for LookupError {
    /// Writes the error, naming settings in this crate's terms.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(crate::setting::Spelling::Library))
    }
}

impl fmt::Display for Marked<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let e = self.0;
        match &e.reason {
            Some(r) => write!(f, "{} {}: {r}", e.what, e.path),
            None if e.tried.is_empty() => {
                write!(f, "no {} {}", e.what, e.path)
            }
            None => write!(
                f,
                "no {} {}: looked for {}",
                e.what,
                e.path,
                e.tried.join(", ")
            ),
        }
    }
}

impl std::error::Error for LookupError {}

/// A SpaceSystem of a mission, as the mission that gave it out names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpaceSystemId {
    /// The mission's number.
    mission: u64,
    /// The SpaceSystem's place in the mission's list; 0 is the top.
    index: usize,
}

/// A BlockMetaCommand of a mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId {
    /// The mission's number.
    mission: u64,
    /// The block's place in the mission's list.
    index: usize,
}

/// Why [`Mission::pack_block`] couldn't pack a block.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockError {
    /// The step that couldn't be packed, from 0.
    pub step: usize,
    /// Why not, boxed, as a codec error is large and a block's packing
    /// rarely fails.
    pub error: Box<BlockFault>,
}

/// What went wrong packing a step of a block.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum BlockFault {
    /// A value the step gives can't be given to its argument, as
    /// [`Mission::set_field_text`] says.
    Value {
        /// The value's place among those the step gives, from 0, as
        /// [`BlockStep::arguments`] lists them.
        argument: usize,
        /// Why it can't be given.
        error: ValueError,
    },
    /// The step's meta-command can't be packed with its values, as
    /// [`Mission::pack`] says.
    Run(RunError),
}

/// A container or meta-command of a mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId {
    /// The mission's number.
    mission: u64,
    /// The node's place in the mission's list.
    index: usize,
}

/// One scalar value of a mission: a parameter or argument, or a member
/// or element of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotId {
    /// The mission's number.
    mission: u64,
    /// The slot's place in the mission's list.
    index: usize,
}

/// The slots of a whole value: a parameter or argument, or a member or
/// element of one, scalar or not. An aggregate's are its members' in
/// order, an array's its elements', the last index fastest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Slots {
    /// The mission's number.
    mission: u64,
    /// The first slot's place in the mission's list.
    first: usize,
    /// How many slots.
    count: usize,
}

impl Slots {
    /// Gives how many slots the value has.
    ///
    /// # Returns
    ///
    /// The number.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Says whether the value has no slots.
    ///
    /// # Returns
    ///
    /// Whether it has none.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Gives one of the slots.
    ///
    /// # Arguments
    ///
    /// * `i` - Its place, from 0.
    ///
    /// # Returns
    ///
    /// Its handle, or `None` past the last.
    pub fn get(&self, i: usize) -> Option<SlotId> {
        (i < self.count).then_some(SlotId {
            mission: self.mission,
            index: self.first + i,
        })
    }

    /// Gives the slots in order.
    ///
    /// # Returns
    ///
    /// Their handles.
    pub fn iter(&self) -> impl Iterator<Item = SlotId> + '_ {
        (0..self.count).filter_map(|i| self.get(i))
    }
}

/// A type of a mission: one of the types its slots have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TypeId {
    /// The mission's number.
    mission: u64,
    /// The type's place in the mission's list.
    index: usize,
}

/// The type of a slot: what a program needs to check a value before it
/// gives one.
#[derive(Debug, Clone)]
pub struct Type {
    /// Its handle.
    id: TypeId,
    /// The model's type.
    vt: Arc<VType>,
}

impl Type {
    /// Gives the type's handle, which stands for it as a number, as
    /// [`Mission::type_raw`] gives it, and finds it again with
    /// [`Mission::type_of`].
    ///
    /// # Returns
    ///
    /// The handle.
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// Gives the kind of value.
    ///
    /// # Returns
    ///
    /// `int`, `float`, `enum`, `bool`, `string` or `binary`.
    pub fn kind(&self) -> &str {
        &self.vt.kind
    }

    /// Gives an enumeration's labels.
    ///
    /// # Returns
    ///
    /// Each label and its value; none for other kinds.
    pub fn labels(&self) -> Vec<(&str, i64)> {
        self.vt
            .labels
            .iter()
            .map(|l| (l.label.as_str(), l.value))
            .collect()
    }

    /// Gives the label of one of an enumeration's values, as
    /// [`Datum::Enum`] holds it: the label whose value, or range of
    /// values, holds it. It doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `value` - The value.
    ///
    /// # Returns
    ///
    /// The label, or `None` if no label has the value, or the type isn't
    /// an enumeration.
    pub fn label(&self, value: i128) -> Option<&str> {
        enum_label(&self.vt, value)
    }

    /// Gives an integer's smallest and largest valid values.
    ///
    /// # Returns
    ///
    /// The range, if the type gives one.
    pub fn valid_range(&self) -> Option<(i64, i64)> {
        self.vt.valid_range
    }

    /// Says whether the value is a time, and which kind.
    ///
    /// # Returns
    ///
    /// `absolute` or `relative` for a time in seconds, which values of the
    /// slot are as [`Datum::Time`]; `None` for anything else, a time
    /// encoded as text or bytes included, which keeps its text or bytes.
    pub fn time(&self) -> Option<&'static str> {
        time_kind(&self.vt)
    }

    /// Says whether the value is calibrated: whether its engineering
    /// value differs from its raw one.
    ///
    /// # Returns
    ///
    /// Whether it has a calibrator.
    pub fn calibrated(&self) -> bool {
        self.vt.calibrator.is_some()
    }

    /// Gives the model's type, which says everything about the encoding.
    ///
    /// # Returns
    ///
    /// The type.
    pub fn model(&self) -> &VType {
        &self.vt
    }

    /// Gives how the type's values are shown as text: its ToString's
    /// NumberFormat, with the readings of its `--resolve-open` settings
    /// the mission was read with.
    ///
    /// # Returns
    ///
    /// The format; `None` for a type without a ToString.
    pub fn number_format(&self) -> Option<crate::packet::NumberFormat<'_>> {
        self.vt.format.as_ref().map(|f| f.view())
    }

    /// Shows a value of the type as text, as its NumberFormat asks. It
    /// doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `value` - The value: an integer or a float.
    /// * `out`   - Where the text goes, in UTF-8.
    ///
    /// # Returns
    ///
    /// The length of the text, in bytes.
    ///
    /// # Errors
    ///
    /// [`FormatError::NoFormat`] for a type without a ToString,
    /// [`FormatError::NotNumber`] for a value that isn't an integer or a
    /// float, and [`FormatError::Packet`] where the runtime can't show
    /// it: `Unformattable`, `OutOfRange` for a negative value beyond its
    /// two's complement size or an integer beyond 128 bits, or `NoSpace`
    /// where `out` is too small.
    pub fn format(
        &self,
        value: Datum<'_>,
        out: &mut [u8],
    ) -> std::result::Result<usize, FormatError> {
        use crate::packet as pk;
        let f = self.number_format().ok_or(FormatError::NoFormat)?;
        let field = FormatError::FIELD;
        match value {
            Datum::Int(i) => pk::format_int(&f, i, field, out),
            Datum::UInt(u) => pk::format_uint(&f, u, field, out),
            Datum::Big(w) => match (wide::to_i128(w), wide::to_u128(w)) {
                (Some(i), _) => pk::format_int(&f, i, field, out),
                (None, Some(u)) => pk::format_uint(&f, u, field, out),
                (None, None) => Err(pk::PacketError::OutOfRange { field }),
            },
            Datum::Float(x) => pk::format_float(&f, x, field, out),
            _ => return Err(FormatError::NotNumber),
        }
        .map_err(FormatError::Packet)
    }
}

/// Why [`Type::format`] can't show a value as text.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormatError {
    /// The type has no ToString, and so no NumberFormat.
    NoFormat,
    /// The value isn't an integer or a float.
    NotNumber,
    /// The runtime can't show the value: its error, about
    /// [`FormatError::FIELD`].
    Packet(crate::packet::PacketError),
}

impl FormatError {
    /// What the runtime's errors call the value they are about.
    pub const FIELD: &'static str = "a slot";
}

impl fmt::Display for FormatError {
    /// Writes the message, naming any setting as the Rust library does.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::NoFormat => f.write_str(
                "the type has no ToString, so no NumberFormat to show its \
                 values with",
            ),
            FormatError::NotNumber => f.write_str(
                "a NumberFormat shows only an integer or a float, and the \
                 value is neither",
            ),
            FormatError::Packet(e) => {
                e.write_as(crate::setting::Spelling::Library, f)
            }
        }
    }
}

impl std::error::Error for FormatError {}

/// A container or meta-command, as a mission holds it.
#[derive(Debug, Clone)]
struct NodeEntry {
    /// Its key.
    key: Key,
    /// Its absolute path.
    path: String,
    /// The node.
    node: Shared<Node>,
    /// Whether it is a meta-command.
    command: bool,
    /// Whether it is a Message, which packets are classified as but
    /// which a container lookup doesn't find.
    message: bool,
    /// Its arguments, a meta-command's: each name, with the key of the
    /// meta-command that has it.
    args: Vec<(String, String)>,
    /// The values it holds that aren't its fields, which unpacking keeps
    /// beside them: those packing computes (packet lengths, checksums,
    /// and the values that give another's size or count), and those its
    /// inheritance fixes, such as a derived container's identifier.
    kept: Vec<Shared<crate::model::Local>>,
    /// The containers, by their places in the mission's list, that a
    /// packet of it also is: under `--resolve-open non-abstract-base:both`,
    /// the bases it derives from that aren't abstract, nearest first;
    /// empty otherwise (ambiguous 24).
    also: Vec<usize>,
    /// Where decoding or encoding a packet of it reads a value from the
    /// current value table (CVT) -- a condition of it or of a base reads
    /// a parameter the packet doesn't carry (undefined 168) -- the number
    /// of the text saying so, which the codec's functions that take no
    /// table give; `None` where it reads none.
    table: Option<u32>,
    /// The same, for a packet classified from it, where a container
    /// derived from it may read one too.
    table_below: Option<u32>,
}

/// A value that conditions read from the current value table (CVT): where
/// the codec's workspace holds it, and where the table holds it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TableSlot {
    /// The number of its Local, which the workspace holds it under.
    pub(crate) id: i64,
    /// The slot it is copied from.
    pub(crate) slot: usize,
    /// How many values before the slot's latest it reads: 0 for the
    /// latest, more for one from the slot's ring of earlier values.
    pub(crate) back: u32,
    /// The number among the plan's names of the slot's path, which an
    /// error about a value the table has none of names.
    pub(crate) name: u32,
    /// Whether a value its ValidityCondition found invalid is copied in
    /// as no value (`--resolve-open withheld-across-packets:no-value`).
    pub(crate) withheld: bool,
    /// Whether its raw value is copied in too, the value being copied in
    /// as no value where it has none (`--resolve-open
    /// raw-of-unencoded:no-value`).
    pub(crate) raw: bool,
}

/// A value a condition reads from the current value table, bound to the
/// slot it is read from, as [`bind_table_reads`] gives it.
struct BoundRead {
    /// The number of its Local.
    id: i64,
    /// The slot.
    slot: usize,
    /// How many values before the slot's latest it reads.
    back: u32,
    /// Whether a value judged invalid reads as no value.
    withheld: bool,
    /// Whether it reads the raw value.
    raw: bool,
}

/// Binds each value a condition reads from the current value table (CVT)
/// to the slot of the parameter it reads, as the table holds it.
///
/// # Arguments
///
/// * `reads`  - The values read from the table, as compiling found them.
/// * `params` - The mission's parameters, with their slots.
/// * `c`      - The parser, whose records hold the values.
///
/// # Returns
///
/// Each value's Local's number, its slot, and how many values before the
/// latest it reads, once each.
///
/// # Errors
///
/// Unsupported, for a value whose parameter has no slot the table holds,
/// such as a string or binary value with no room, naming why.
fn bind_table_reads(
    reads: &[crate::model::TableRead],
    params: &[Owner],
    c: &Compiler<'_>,
) -> Result<Vec<BoundRead>, Error> {
    let by_key: std::collections::HashMap<&str, &Owner> =
        params.iter().map(|o| (o.key.as_str(), o)).collect();
    let mut out: Vec<BoundRead> = Vec::new();
    for tr in reads {
        let l = tr.local.get(&c.recs);
        if out.iter().any(|b| b.id == l.id) {
            continue;
        }
        let path = l.table.as_ref().map_or(&[][..], |t| &t.path);
        let back = l.table.as_ref().map_or(0, |t| t.back);
        let withheld = l.table.as_ref().is_some_and(|t| t.withheld);
        let raw = l.table.as_ref().is_some_and(|t| t.raw);
        let owner = by_key.get(l.key.as_str());
        let slot = match owner.map(|o| (&o.slots, &o.vt)) {
            Some((Ok(slots), Some(vt))) => {
                api::slot_offset(vt, path).and_then(|i| slots.get(i).copied())
            }
            Some((Err(why), _)) => {
                return Err(Error::Unsupported(
                    format!(
                        "{}: a condition reads parameter {} from the current \
                         value table (CVT), which holds no value of it: {why}",
                        tr.node.get(&c.recs).key,
                        l.key
                    )
                    .into(),
                ));
            }
            _ => None,
        };
        let Some(slot) = slot else {
            return Err(Error::Unsupported(
                format!(
                    "{}: a condition reads {}, a member or element of \
                     parameter {}, from the current value table (CVT), \
                     where no slot holds it alone: compare a value whose \
                     place in the parameter is fixed",
                    tr.node.get(&c.recs).key,
                    l.name,
                    l.key
                )
                .into(),
            ));
        };
        out.push(BoundRead {
            id: l.id,
            slot,
            back,
            withheld,
            raw,
        });
    }
    Ok(out)
}

/// Checks the room stated for session variables' string and binary
/// values against the parameters that need it (`docs/cvt-design.rst`,
/// D5): every such value must have room from some source, as nothing
/// allocates after setup without dynamic allocations, and every room
/// stated must be taken, as a room that changes nothing names the wrong
/// parameter, or one that no longer needs it.
///
/// # Arguments
///
/// * `rooms`    - The rooms stated, by parameter path.
/// * `params`   - The mission's parameters.
/// * `roomed`   - The parameters whose values took the room stated.
/// * `roomless` - The parameters with a string or binary value that no
///                source gives room, in the order read.
///
/// # Errors
///
/// Unsupported, naming every parameter without room and the three ways
/// to give it; or naming a path given room that is no parameter's, or a
/// parameter whose values take no room stated.
fn session_rooms(
    rooms: &std::collections::BTreeMap<String, usize>,
    params: &[Owner],
    roomed: &std::collections::HashSet<String>,
    roomless: &[String],
) -> Result<(), Error> {
    for path in rooms.keys() {
        if !params.iter().any(|o| o.key == *path) {
            return Err(Error::Unsupported(
                format!(
                    "\u{2}--session-room names {path}, which is no \
                     parameter of the mission: give each parameter's \
                     path as the mission names it, such as /S/Name"
                )
                .into(),
            ));
        }
        if !roomed.contains(path) {
            return Err(Error::Unsupported(
                format!(
                    "\u{2}--session-room gives room to parameter {path}, \
                     whose values take none from it: only a parameter whose \
                     type has no data encoding, holding a string or binary \
                     value that nothing in its type bounds, takes it, and a \
                     string whose type's SizeRangeInCharacters gives a \
                     maxInclusive takes its room from that. Leave {path} \
                     out"
                )
                .into(),
            ));
        }
    }
    if roomless.is_empty() {
        return Ok(());
    }
    let names = roomless.join(", ");
    let (them, have) = if roomless.len() == 1 {
        ("parameter", "has")
    } else {
        ("parameters", "have")
    };
    Err(Error::Unsupported(
        format!(
            "{them} {names} {have} no data encoding, so no packet holds \
             them, and a string or binary value that nothing bounds: the \
             run-time codec makes every value's room when the mission is \
             read, and allocates nothing afterwards unless told to, so it \
             needs the most each may hold. Give a string's type a \
             SizeRangeInCharacters with a maxInclusive, read under \
             \u{1}--resolve-open size-range:characters (four bytes a \
             character); state each parameter's room in bytes in \
             \u{1}--session-room; or read the mission with \
             \u{1}--dynamic-allocations, under which such values start \
             empty and grow"
        )
        .into(),
    ))
}

/// Marks the containers and meta-commands whose packets read values from
/// the current value table (CVT), so that the codec's functions that take
/// no table refuse them, naming those that do: a packet reads the table
/// where a condition of it or of a base reads one, and a packet
/// classified from a container may where one derived from it does.
///
/// # Arguments
///
/// * `nodes` - The mission's containers and meta-commands.
/// * `reads` - The values read from the table, each with its packet.
/// * `recs`  - The records of the model.
/// * `plan`  - The plan, which numbers the texts.
fn mark_table_nodes(
    nodes: &mut [NodeEntry],
    reads: &[crate::model::TableRead],
    recs: &Records,
    plan: &mut interp::Plan,
) {
    let readers: std::collections::HashSet<usize> =
        reads.iter().map(|r| r.node.index()).collect();
    if readers.is_empty() {
        return;
    }
    for e in nodes {
        let reads = |n: &Shared<Node>| readers.contains(&n.index());
        let here = e.node.chain(recs).iter().any(reads);
        let below = here || e.node.descendants(recs).iter().any(reads);
        if !below {
            continue;
        }
        let what = if e.command {
            "meta-command"
        } else {
            "container"
        };
        let id = plan.register(&format!(
            "{what} {}: a condition that decoding or encoding a packet of it \
             reads, an IncludeCondition, a RestrictionCriteria, a context \
             calibrator, a DiscreteLookup, an alarm or a ValidityCondition, \
             reads a parameter that the packet doesn't carry, which is read \
             from the current value table (CVT), the parameter's last \
             recorded value, as the Green Book reads it (undefined 168); \
             give the table to the function of the same name ending in \
             _with: unpack_with, classify_with, measure_with or pack_with",
            e.path
        ));
        e.table = here.then_some(id);
        e.table_below = Some(id);
    }
}

/// Lists, for each container, the bases it derives from that aren't
/// abstract, which a packet of it also is under `--resolve-open
/// non-abstract-base:both` (ambiguous 24).
///
/// # Arguments
///
/// * `nodes` - The mission's containers and meta-commands.
/// * `recs`  - The records of the model.
fn set_also(nodes: &mut [NodeEntry], recs: &crate::model::Records) {
    for i in 0..nodes.len() {
        if nodes[i].command || nodes[i].message {
            continue;
        }
        let mut also = Vec::new();
        let mut at = nodes[i].node.get(recs).base;
        while let Some(b) = at {
            let base = b.get(recs);
            if !base.declared_abstract() {
                if let Some(j) = nodes
                    .iter()
                    .position(|e| !e.command && !e.message && e.node.same(&b))
                {
                    also.push(j);
                }
            }
            at = base.base;
        }
        nodes[i].also = also;
    }
}

/// Finds the values a packet holds that aren't its fields, which
/// unpacking keeps as it does its fields: those packing computes, packet
/// lengths, checksums and the values that give only another's size or
/// count, and those an `==` restriction criterion or an argument
/// assignment fixes, whose decoded values are as much the packet's as a
/// field's are. A size, count or fixed value is left out where a field
/// holds the same parameter or argument, which a second copy of it would
/// overwrite; a field that is an alternative, such as a parameter an
/// IndirectParameterRefEntry can choose, doesn't leave it out, as the
/// packet holds the alternative only when it is chosen.
///
/// # Arguments
///
/// * `node` - The packet's node.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Their locals, each once, in the order the packet holds them.
fn kept_of(
    node: &Shared<Node>,
    recs: &Records,
) -> Vec<Shared<crate::model::Local>> {
    let nb = node.get(recs);
    let fields: Vec<i64> =
        nb.fields.iter().map(|(_, l)| l.get(recs).id).collect();
    let chosen =
        crate::compile::mission::chosen_locals(&node.packet_items(recs), recs);
    let field_keys: Vec<&str> = nb
        .fields
        .iter()
        .filter(|(_, l)| !chosen.iter().any(|c| c.same(l)))
        .map(|(_, l)| l.get(recs).key.as_str())
        .collect();
    let mut out: Vec<Shared<crate::model::Local>> = Vec::new();
    for it in crate::model::walk(&node.all_items(recs), true, recs) {
        if let crate::model::Item::Value(v) = it {
            let (id, kept) = {
                let l = v.local.get(recs);
                let given = nb.derived.0.iter().any(|e| e.0.same(&v.local))
                    || nb.fixed.0.iter().any(|e| e.0.same(&v.local));
                let own = given && !field_keys.contains(&l.key.as_str());
                (l.id, l.computed() || own)
            };
            if kept
                && !fields.contains(&id)
                && !out.iter().any(|l| l.get(recs).id == id)
            {
                out.push(v.local);
            }
        }
    }
    out
}

/// Finds the fields of a packet that hold their parameters' or
/// arguments' own slots: of each parameter or argument, the first field
/// outside a group of alternatives, or, where every field of it is in
/// one, the first; in a container, under `--resolve-open
/// instance-zero:last`, the last. A store's value of a parameter the
/// packet holds more than once is so the one its instance 0 is
/// (contradictory 28; the user, 2026-12-26): the first in the packet, as
/// the schema has it, or the last decoded, as the Element Description
/// has it. A meta-command's fields keep the first, as an argument has no
/// instances. An alternative, such as a parameter an
/// IndirectParameterRefEntry can select (Element Description 4.3.4.8.8),
/// is in the packet only when it is chosen, so it holds the slots only
/// where nothing else in the packet holds that parameter: a choice not
/// taken would otherwise leave the slots without the value of the
/// packet's own entry of it.
///
/// # Arguments
///
/// * `node` - The packet.
/// * `recs` - The records of the model.
/// * `last` - Whether instance 0 is the last value decoded
///            (`instance-zero:last`).
///
/// # Returns
///
/// The numbers of the Locals of those fields.
pub(crate) fn slot_holders(
    node: &Shared<Node>,
    recs: &Records,
    last: bool,
) -> std::collections::HashSet<i64> {
    let fields = &node.get(recs).fields;
    // instance 0 is a parameter's: a meta-command's fields keep the
    // first, as an argument has no instances.
    let last = last && node.get(recs).kind == "tm";
    let chosen =
        crate::compile::mission::chosen_locals(&node.packet_items(recs), recs);
    let alternative =
        |l: &Shared<crate::model::Local>| chosen.iter().any(|c| c.same(l));
    let mut out = std::collections::HashSet::new();
    for (i, (_, f)) in fields.iter().enumerate() {
        let l = f.get(recs);
        let same = |g: &Shared<crate::model::Local>| g.get(recs).key == l.key;
        // The fields that come before it in the order instance 0 counts
        // from: the earlier ones, or under `last` the later ones. Of the
        // alternatives, such as the containers derived from an included
        // abstract one, which a packet holds one of, the first holds the
        // slots either way, so that the program's value of the parameter
        // packs whichever is chosen.
        let flip = last && !alternative(f);
        let before = if flip { &fields[i + 1..] } else { &fields[..i] };
        let before: Vec<&Shared<crate::model::Local>> =
            before.iter().map(|(_, g)| g).collect();
        let holds = if alternative(f) {
            // Only where the packet has nothing else of it.
            !fields.iter().any(|(_, g)| same(g) && !alternative(g))
                && !before.iter().any(|g| same(g))
        } else {
            !before.iter().any(|g| same(g) && !alternative(g))
        };
        if holds {
            out.insert(l.id);
        }
    }
    out
}

/// Gives slots of their own to the entries whose values are of another
/// shape than their parameter's or argument's: a repeated entry, which
/// holds several copies, or an ArrayParameterRefEntry that holds only
/// some of the array's elements; and to the copies of a repeated
/// ContainerRefEntry, named by the container. Each later copy of a value
/// that a meta-command's included container copies, as SetLimits'
/// second copy of Limits' container gives, has slots of its own, named
/// by the includes that copy it. Another second copy of a value in one
/// packet, and an entry with no largest size, have none; they are kept
/// whole. A container a node refers to in more than one repeated entry
/// gives its copies none either, and their lookups say why. An
/// ArrayArgumentRefEntry that holds only some of its argument's elements
/// has none: it reads the argument's own, as its view says.
///
/// # Arguments
///
/// * `nodes`  - The containers and meta-commands.
/// * `params` - The parameters.
/// * `args`   - The arguments.
/// * `recs`   - The records of the model.
/// * `slots`  - The slots, which the entries' are added to.
/// * `last`   - Whether instance 0 is the last value decoded
///              (`--resolve-open instance-zero:last`), which decides the
///              field of a parameter held twice that holds its slots.
///
/// # Returns
///
/// The entries, as owners of their slots; each one's place in that list
/// by its Local's number; each copy of an included value, its Local's
/// number and key, by its node's place and its name through the
/// includes, such as `LimitsContainer[1].Lo`; and the view of each
/// argument's entry that holds part of it.
fn entry_owners(
    nodes: &[NodeEntry],
    params: &[Owner],
    args: &[Owner],
    recs: &Records,
    slots: &mut Vec<SlotEntry>,
    last: bool,
) -> EntryOwners {
    let mut entries = Vec::new();
    let mut by_id = std::collections::HashMap::new();
    let mut copies = CopyNames::default();
    let mut views = std::collections::HashMap::new();
    for (ni, n) in nodes.iter().enumerate() {
        let fields = &n.node.get(recs).fields;
        let scope = n.node.scope(recs);
        // A value of the node, not a copy, named as an include is.
        let clash = |c: &str| {
            scope.iter().map(|v| v.get(recs)).any(|v| {
                v.name == c && v.copy.is_empty() && !is_container_copies(v.vt())
            })
        };
        for (name, why) in fixed_copies(n, recs) {
            copies.clashes.insert((ni, name), why);
        }
        let holders = slot_holders(&n.node, recs, last);
        for (_, l) in fields {
            let l = l.get(recs);
            let first = holders.contains(&l.id);
            let named = copy_name(l);
            let clashes = l.copy.first().is_some_and(|(c, _)| clash(c));
            if let Some(text) = &named {
                let at = (ni, text.clone());
                if clashes {
                    copies.clashes.insert(
                        at,
                        format!(
                            "{} has a value named {}, so the copies its \
                             includes of {} make have no slots",
                            n.path, l.copy[0].0, l.copy[0].0
                        ),
                    );
                } else {
                    copies.names.insert(at, (l.id, l.key.clone()));
                }
            }
            // An array entry that holds part of its argument reads the
            // argument's slots, every such entry of it, the first or not.
            if named.is_none() {
                if let Some(v) = argument_view(l, args, slots) {
                    views.insert(l.id, v);
                    continue;
                }
            }
            if !first
                && !by_id.contains_key(&l.id)
                && !is_container_copies(l.vt())
            {
                if let Some(text) = named {
                    // A later copy of an included value: slots of its own,
                    // unless its name clashes with a value's.
                    let mut more = Vec::new();
                    let path = format!("{}#{text}", n.path);
                    let got = match copies.clashes.get(&(ni, text.clone())) {
                        Some(why) => Err(why.clone()),
                        None => expand(
                            &path,
                            &[],
                            l.vt(),
                            l.initial.as_ref(),
                            false,
                            &mut more,
                        )
                        .map(|()| {
                            let first = slots.len();
                            slots.extend(more);
                            (first..slots.len()).collect()
                        }),
                    };
                    by_id.insert(l.id, entries.len());
                    copies.later.insert(l.id);
                    entries.push(Owner {
                        key: path,
                        vt: got.is_ok().then(|| l.vt().clone()),
                        slots: got,
                        fixed: Vec::new(),
                    });
                }
                continue;
            }
            if !first || by_id.contains_key(&l.id) {
                continue;
            }
            let owner = params.iter().chain(args).find(|o| o.key == l.key);
            let (path, got) = match owner {
                Some(o) => {
                    let Ok(own) = &o.slots else {
                        continue;
                    };
                    // A repeated entry's copies start with its initial
                    // value, under --resolve-open repeat-initial:each,
                    // and an array entry holding some elements with its
                    // part of the array's, under subset-initial:indices.
                    let init = l.initial.as_ref();
                    let mut more = Vec::new();
                    if expand(&l.key, &[], l.vt(), init, false, &mut more)
                        .is_err()
                        || more.len() == own.len()
                    {
                        continue;
                    }
                    (l.key.clone(), Ok(more))
                }
                // The copies of a repeated container, which have no
                // parameter or argument of their own.
                None if is_container_copies(l.vt()) => {
                    let path = format!("{}#{}", n.path, l.name);
                    let twice = fields
                        .iter()
                        .filter(|(_, o)| o.get(recs).key == l.key)
                        .count()
                        > 1;
                    // Copies of the same container that plain or
                    // conditional entries include.
                    let included = fields.iter().any(|(_, o)| {
                        o.get(recs).copy.first().is_some_and(|c| c.0 == l.name)
                    });
                    let got = if twice {
                        Err(format!(
                            "{} refers to {} in more than one entry, so \
                             its copies have no slots",
                            n.path, l.name
                        ))
                    } else if included {
                        Err(format!(
                            "{} includes {} in a plain or conditional entry \
                             as well as repeating it, so its repeated copies \
                             have no slots",
                            n.path, l.name
                        ))
                    } else {
                        // They start with their values' initial values,
                        // under --resolve-open repeat-initial:each.
                        let init = l.initial.as_ref();
                        let mut more = Vec::new();
                        expand(&path, &[], l.vt(), init, false, &mut more)
                            .map(|()| more)
                    };
                    (path, got)
                }
                None => continue,
            };
            let place = entries.len();
            let got = got.map(|more| {
                let first = slots.len();
                slots.extend(more);
                (first..slots.len()).collect()
            });
            for (_, o) in fields {
                let o = o.get(recs);
                // Every copy of a container referred to twice shares the
                // reason it has no slots.
                if o.id == l.id || (got.is_err() && o.key == l.key) {
                    by_id.insert(o.id, place);
                }
            }
            entries.push(Owner {
                key: path,
                vt: got.is_ok().then(|| l.vt().clone()),
                fixed: match got {
                    Ok(_) => fixed_members(l),
                    Err(_) => Vec::new(),
                },
                slots: got,
            });
        }
    }
    EntryOwners {
        entries,
        by_id,
        copies,
        views,
    }
}

/// Finds where the elements of a field are among its argument's slots,
/// if it is an array entry that holds part of the argument.
///
/// # Arguments
///
/// * `l`     - The field.
/// * `args`  - The arguments.
/// * `slots` - Every slot made so far, the arguments' among them.
///
/// # Returns
///
/// Where its elements are, as [`view_of`] gives it; `None` if it isn't
/// an argument's, or holds the whole argument, or isn't such an entry.
fn argument_view(
    l: &crate::model::Local,
    args: &[Owner],
    slots: &[SlotEntry],
) -> Option<View> {
    let o = args.iter().find(|o| o.key == l.key)?;
    let own = o.slots.as_ref().ok()?;
    let mut part = Vec::new();
    expand(&l.key, &[], l.vt(), None, false, &mut part).ok()?;
    if part.len() == own.len() {
        return None;
    }
    view_of(l.vt(), &part, own, slots)
}

/// Says why a member of a repeated container's copies has no slot, if it
/// is one they are fixed at.
///
/// # Arguments
///
/// * `owner` - The field holding the copies.
/// * `steps` - The steps to the member.
///
/// # Returns
///
/// Why, naming the member, or `None` if it is no such member.
fn fixed_why(owner: &Owner, steps: &[Step]) -> Option<String> {
    let (_, why) = owner.fixed.iter().find(|f| f.0 == steps)?;
    let at: String = steps.iter().map(step_text).collect();
    Some(format!("{}{at} {why}", owner.key))
}

/// Says what fixes a value that has no slot for it.
///
/// # Arguments
///
/// * `vt`    - The value's type.
/// * `value` - What it is fixed at.
/// * `by`    - The Require that fixes it.
///
/// # Returns
///
/// The words, which follow the value's name.
fn fixed_text(vt: &VType, value: &Lit, by: &crate::model::Require) -> String {
    let mut v = interp::template(vt);
    interp::lit_assign(&mut v, vt, value);
    let mut shown = String::new();
    interp::describe(vt, &v, &mut shown);
    format!(
        "is fixed at {shown} by {} ({}), so it has no slot",
        by.container, by.text
    )
}

/// Says why each copy of an included value that a node fixes, with
/// `--resolve-open included-assignment:fixed` or in a plain entry, has
/// no slot, by its name through the includes.
///
/// # Arguments
///
/// * `n`    - The node.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Each one's name and why.
fn fixed_copies(n: &NodeEntry, recs: &Records) -> Vec<(String, String)> {
    let nb = n.node.get(recs);
    let all = n.node.all_items(recs);
    let requires: Vec<crate::model::Require> =
        crate::model::walk(&all, true, recs)
            .into_iter()
            .filter_map(|it| match it {
                crate::model::Item::Require(r) if r.fixes => Some(r),
                _ => None,
            })
            .collect();
    nb.fixed
        .0
        .iter()
        .filter_map(|(l, lit)| {
            let l = l.get(recs);
            let name = copy_name(l)?;
            // An assignment to parts of an argument makes an AllOf.
            let by = requires.iter().find(|r| {
                r.criteria
                    .iter()
                    .flat_map(|t| t.all_criteria(recs))
                    .any(|c| c.get(recs).local.get(recs).id == l.id)
            })?;
            let why = fixed_text(l.vt(), lit, by);
            Some((name.clone(), format!("{}#{name} {why}", n.path)))
        })
        .collect()
}

/// Lists the members the copies of a repeated container are fixed at,
/// with `--resolve-open included-assignment:fixed`, which have no slots.
///
/// # Arguments
///
/// * `l` - The field holding the copies.
///
/// # Returns
///
/// Each one's steps, and why it has no slot.
fn fixed_members(l: &crate::model::Local) -> Vec<(Vec<Step>, String)> {
    let vt = l.vt();
    let Encoding::Array(a) = &vt.enc else {
        return Vec::new();
    };
    let Encoding::Aggregate(e) = &a.elem.enc else {
        return Vec::new();
    };
    let mut all = Vec::new();
    if e.members.iter().all(|m| m.fixed.is_none())
        || expand("", &[], vt, None, true, &mut all).is_err()
    {
        return Vec::new();
    }
    // Each fixed member's last steps, through its includes, and why.
    let fixed: Vec<(Vec<Step>, String)> = e
        .members
        .iter()
        .filter_map(|m| {
            let f = m.fixed.as_ref()?;
            let mut tail = Vec::new();
            for (c, k) in &m.copy {
                tail.push(Step::Name(c.clone()));
                tail.push(Step::Index(*k));
            }
            tail.push(Step::Name(m.name.clone()));
            Some((tail, fixed_text(&m.vtype, &f.value, &f.check)))
        })
        .collect();
    all.into_iter()
        .filter_map(|entry| {
            let (_, why) =
                fixed.iter().find(|(t, _)| entry.steps.ends_with(t))?;
            Some((entry.steps, why.clone()))
        })
        .collect()
}

/// The names of the copies of values that meta-commands' included
/// containers copy.
#[derive(Debug, Default)]
struct CopyNames {
    /// Each copy's Local's number and key, by its node's place and its
    /// name through the includes, such as `LimitsContainer[1].Lo`.
    names: std::collections::HashMap<(usize, String), (i64, String)>,
    /// The Locals' numbers of the copies after the first of a value in
    /// its node, which have slots of their own.
    later: std::collections::HashSet<i64>,
    /// Why the copies whose names clash with a value's of their node, and
    /// those their node fixes, have no slots, by the node's place and the
    /// copy's name.
    clashes: std::collections::HashMap<(usize, String), String>,
}

/// Finds the longest start of a name, ending before a member or index
/// step or at its end, that a table holds for a node.
///
/// # Arguments
///
/// * `table` - The table, by the node's place and the name.
/// * `node`  - The node's place.
/// * `name`  - The name.
///
/// # Returns
///
/// What the table holds for it, and the rest of the name.
fn longest_start<'m, 'n, V>(
    table: &'m std::collections::HashMap<(usize, String), V>,
    node: usize,
    name: &'n str,
) -> Option<(&'m V, &'n str)> {
    if table.is_empty() {
        return None;
    }
    let ends = name
        .char_indices()
        .filter(|(_, c)| *c == '.' || *c == '[')
        .map(|(i, _)| i)
        .chain([name.len()]);
    let mut found = None;
    for end in ends {
        if let Some(held) = table.get(&(node, name[..end].to_string())) {
            found = Some((held, &name[end..]));
        }
    }
    found
}

/// Gives the name of a value a meta-command's included container copies,
/// through the includes that copy it.
///
/// # Arguments
///
/// * `l` - The value.
///
/// # Returns
///
/// The name, such as `LimitsContainer[1].Lo`, or `None` for a value no
/// include copies.
fn copy_name(l: &crate::model::Local) -> Option<String> {
    if l.copy.is_empty() {
        return None;
    }
    let mut text = String::new();
    for (c, k) in &l.copy {
        text.push_str(&format!("{c}[{k}]."));
    }
    text.push_str(&l.name);
    Some(text)
}

/// Says whether a field's type is the copies of a repeated container.
///
/// # Arguments
///
/// * `vt` - The field's type.
///
/// # Returns
///
/// Whether it is an array of copies of a container.
fn is_container_copies(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Array(a) => a.elem.doc == crate::model::CONTAINER_COPY_DOC,
        _ => false,
    }
}

/// A scalar value, as a mission holds it.
#[derive(Debug, Clone)]
struct SlotEntry {
    /// The member and index steps into it.
    steps: Vec<Step>,
    /// Its absolute path.
    path: String,
    /// Its type.
    vt: Arc<VType>,
    /// The value it starts with: its initialValue, if it has one.
    initial: Option<Lit>,
    /// The other steps it answers to: for the first copy of a value that
    /// a repeated container includes, its steps without the includes'.
    alias: Option<Vec<Step>>,
    /// Whether it is an element of an array whose count another value
    /// gives, at any depth.
    varying: bool,
}

/// Finds the slots a store starts with zero, or empty, under
/// `--resolve-open argument-no-value:zero`, as the generated code starts
/// the fields they hold: each scalar slot of an argument that has no
/// initialValue, an element of an array of a fixed size included. The
/// elements of an array whose count another value gives are left out: an
/// array no element of which is set packs empty, as the generated code
/// starts it.
///
/// # Arguments
///
/// * `args`  - The arguments.
/// * `slots` - The slots.
///
/// # Returns
///
/// The slots' places, in order.
fn zero_slots(args: &[Owner], slots: &[SlotEntry]) -> Vec<usize> {
    let mut out: Vec<usize> = args
        .iter()
        .filter_map(|a| a.slots.as_ref().ok())
        .flatten()
        .copied()
        .filter(|&i| {
            let s = &slots[i];
            s.initial.is_none() && !s.varying
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// A parameter or argument, with its slots or why it has none.
#[derive(Debug, Clone)]
struct Owner {
    /// Its key.
    key: String,
    /// The type of its whole value, as its slots lay it out, where it has
    /// slots.
    vt: Option<Arc<VType>>,
    /// Its slots, or why it has none.
    slots: std::result::Result<Vec<usize>, String>,
    /// The steps of each member its copies are fixed at, which has no
    /// slot, and why.
    fixed: Vec<(Vec<Step>, String)>,
}

/// Where the elements of an array entry that holds part of its argument
/// are among the argument's own slots. Such an entry has no slots of its
/// own: the argument is what the program gives a command, and the entry
/// only says which of its elements the packet holds, so packing reads
/// them from the argument's slots and unpacking writes them there.
#[derive(Debug, Clone)]
struct View {
    /// The argument's slot that each element of the entry starts at, in
    /// the entry's order.
    elems: Vec<usize>,
    /// How many slots each element has, which follow one another.
    each: usize,
}

/// What [`entry_owners`] finds of the entries whose values are of another
/// shape than their parameter's or argument's.
struct EntryOwners {
    /// The entries with slots of their own, as owners of their slots.
    entries: Vec<Owner>,
    /// Each such entry's place in `entries`, by its Local's number.
    by_id: std::collections::HashMap<i64, usize>,
    /// The names of the copies of values that meta-commands' included
    /// containers copy.
    copies: CopyNames,
    /// The array entries that hold part of their argument, by their
    /// Locals' numbers, each with where its elements are among the
    /// argument's slots.
    views: std::collections::HashMap<i64, View>,
}

/// Finds where the elements of an array entry that holds part of its
/// argument are among the argument's slots: each slot the entry would
/// have is the argument's slot named by the same indexes and members, as
/// an entry's DimensionList is in the indexes of the argument's type.
///
/// # Arguments
///
/// * `vt`    - The entry's type: an array of a fixed size.
/// * `part`  - The slots the entry would have, as [`expand`] gives them.
/// * `own`   - The argument's slots.
/// * `slots` - Every slot made so far, the argument's among them.
///
/// # Returns
///
/// Where its elements are; `None` if its type isn't an array of a fixed
/// size, or a slot it would have isn't one of the argument's, or an
/// element's slots don't follow one another in the argument's.
fn view_of(
    vt: &VType,
    part: &[SlotEntry],
    own: &[usize],
    slots: &[SlotEntry],
) -> Option<View> {
    let Encoding::Array(e) = &vt.enc else {
        return None;
    };
    let Count::Int(n) = e.count else {
        return None;
    };
    let n = usize::try_from(n).ok()?;
    if n == 0 || e.varies_inside() || !part.len().is_multiple_of(n) {
        return None;
    }
    let each = part.len() / n;
    let mapped = part
        .iter()
        .map(|p| own.iter().copied().find(|&i| slots[i].steps == p.steps))
        .collect::<Option<Vec<usize>>>()?;
    let elems = mapped
        .chunks(each.max(1))
        .map(|c| c.windows(2).all(|w| w[1] == w[0] + 1).then_some(c[0]))
        .collect::<Option<Vec<usize>>>()?;
    Some(View { elems, each })
}

/// A mission, read and resolved: its packets and the names they use.
///
/// Looking names up -- [`Mission::entry`], [`Mission::entry_slots`],
/// [`Mission::meta_command`], [`Mission::argument`] and the rest -- is
/// done while setting up, and may allocate. A program that mustn't
/// allocate while running looks up what it needs then, and keeps the
/// [`SlotId`] and [`NodeId`] handles; packing, unpacking, setting and
/// committing allocate nothing, unless the mission was read with
/// [`Options::dynamic_allocations`].
#[derive(Debug)]
pub struct Mission {
    /// The mission's number, which its handles carry.
    id: u64,
    /// The resolved model.
    model: Arc<crate::model::Mission>,
    /// The key of each SpaceSystem, the top (empty) first.
    spaces: Vec<Key>,
    /// What the documents say of their items beyond how they are laid
    /// out, resolved when the mission is read.
    meta: metadata::Metadata,
    /// The containers and meta-commands.
    nodes: Vec<NodeEntry>,
    /// The parameters.
    params: Vec<Owner>,
    /// The arguments.
    args: Vec<Owner>,
    /// The slots.
    slots: Vec<SlotEntry>,
    /// The digest of the documents.
    digest: [u8; crate::digest::DIGEST_SIZE],
    /// What the interpreter knows of the nodes, made once.
    plan: interp::Plan,
    /// Each slot's storage, as it starts.
    slot_templates: Vec<interp::Val>,
    /// Each slot's initialValue, which a store starts with.
    slot_initials: Vec<Option<Lit>>,
    /// The slots a store starts with zero, or empty, as the generated
    /// code starts them: under `--resolve-open argument-no-value:zero`,
    /// but not its pin `tcsxtce-0`, each scalar slot of an argument,
    /// outside an array, that has no initialValue (undefined 37).
    slot_zeros: Vec<usize>,
    /// Whether each slot is of a parameter whose ParameterProperties
    /// mark it `readOnly`, which a current value table lets only its data
    /// source set.
    slot_read_only: std::sync::Arc<Vec<bool>>,
    /// Whether each slot is of a parameter whose `persistence` is true,
    /// as it is where left out: the slots a current value table's save
    /// writes (`docs/cvt-design.rst`, Persistence).
    slot_persistent: std::sync::Arc<Vec<bool>>,
    /// Each slot's raw type.
    slot_raw_types: std::sync::Arc<Vec<Arc<VType>>>,
    /// Each slot's raw storage, as it starts.
    slot_raw_templates: Vec<interp::Val>,
    /// Each slot's type.
    slot_types: std::sync::Arc<Vec<Arc<VType>>>,
    /// The distinct types of the slots, which a `TypeId` indexes.
    types: Vec<Arc<VType>>,
    /// Each type's place in `types`, by the address of its `VType` (a
    /// number, not a pointer, so that it doesn't keep the mission from
    /// being sent to another thread).
    type_index: std::collections::HashMap<usize, usize>,
    /// Each slot's place in `types`.
    slot_type_index: Vec<usize>,
    /// Each ParameterType of the documents: its qualified name, and its
    /// place in `types`, or why it couldn't be resolved.
    ptypes: Vec<(String, std::result::Result<usize, String>)>,
    /// Each ArgumentType of the documents, as `ptypes` holds each
    /// ParameterType.
    atypes: Vec<(String, std::result::Result<usize, String>)>,
    /// The most bytes each string or binary slot holds.
    slot_caps: std::sync::Arc<Vec<usize>>,
    /// Each algorithm whose function the application supplies: its
    /// qualified name, its kind, its hook's name in the generated code,
    /// and whether its function must be given its inputs.
    hooks: Vec<(String, String, String, bool)>,
    /// The most values any of its functions gives, which every scratch
    /// has room for, so that evaluating a CustomAlgorithm's outputs
    /// allocates nothing.
    most_outputs: usize,
    /// The parameters whose alarms an alarm monitor keeps.
    monitored: alarms::Monitored,
    /// The number of the reason [`Mission::set_alarms`] is refused, under
    /// every reading of `--resolve-open command-alarm-check` but
    /// `on-set`, as [`Mission::reason`] gives its text; `None` under
    /// `on-set`.
    set_alarms_refused: Option<u32>,
    /// The sync patterns and masks its streams' deframers borrow.
    patterns: streams::Patterns,
    /// The string and binary slots with no maximum size of their own.
    unbounded: Vec<SlotId>,
    /// For each type, by its place in `types`, the number of the reason
    /// a value of it can't be decoded or encoded alone, if it can't: a
    /// size or count of it is another value's.
    alone: Vec<Option<u32>>,
    /// The first slot of each parameter and argument, and how many it
    /// has, by its key.
    owner_slots: std::collections::HashMap<String, (usize, usize)>,
    /// Each value that conditions read from the current value table
    /// (CVT), and where it is copied from.
    table_slots: Vec<TableSlot>,
    /// For each slot, how many values before its latest the table keeps
    /// of it, in a ring: the most that any reference reading it from the
    /// table reaches back (a negative instance), 0 for none.
    ring_depth: Arc<Vec<u32>>,
    /// Whether a slot's initialValue is the first value its ring of
    /// earlier values holds, as `--resolve-open initial-in-history:counts`
    /// reads it (undefined 37; `docs/cvt-design.rst`, O4), rather than
    /// only values recorded after the table is made, as `not-counted`
    /// reads it. Under `reject` no reference that reads a ring reaches a
    /// slot with an initialValue, so either serves.
    history_initial: bool,
    /// The `--resolve-open` readings the mission was read with, as given,
    /// which a save of its current value table is bound to.
    read_with: Arc<Resolutions>,
    /// For each container and meta-command, by its place in `nodes`, the
    /// first slot of a parameter that conditions read from the current
    /// value table and that a packet of it holds in a way a table's
    /// commit refuses (see [`Cvt::commit`]), and whether that is because
    /// recording it is not yet supported, rather than `--resolve-open
    /// instance-zero:reject`; `None` for one whose commit is accepted.
    held_twice: Arc<Vec<Option<(usize, bool)>>>,
    /// For each container and meta-command, by its place in `nodes`,
    /// under `--resolve-open instance-zero:last`: each parameter that
    /// conditions read from the current value table and that a packet of
    /// it holds more than once, the last copy of which a table's commit
    /// records.
    last_copies: Vec<Vec<api::LastCopies>>,
    /// The entries whose values are of another shape than their
    /// parameter's or argument's -- a repeated entry, or a parameter's
    /// array entry that holds only some of the array's elements -- each
    /// with slots of its own, of the entry's shape.
    entries: Vec<Owner>,
    /// Each such entry's place in `entries`, by its Local's number.
    entry_by_id: std::collections::HashMap<i64, usize>,
    /// The array entries that hold part of their argument, which have no
    /// slots of their own, by their Locals' numbers: where each one's
    /// elements are among the argument's slots.
    views: std::collections::HashMap<i64, View>,
    /// The names of the copies of values that meta-commands' included
    /// containers copy.
    copy_names: CopyNames,
    /// The place of the whole value of each field that has no slots, or
    /// is a second copy of a value in its packet, by its Local's number.
    whole_by_id: std::collections::HashMap<i64, usize>,
    /// The storage of each such whole value, as it starts.
    whole_templates: Vec<interp::Val>,
    /// The value each slot of a node must hold, by the node's and the
    /// slot's places, as [`Mission::required`] gives it.
    required: std::collections::HashMap<(usize, usize), interp::Val>,
    /// The values each node fixes, by its place: each one's slot, value
    /// and the number of the criterion that fixes it, as
    /// `Mission::check_fixed` checks them.
    fixed_checks: Vec<Vec<(usize, interp::Val, u32)>>,
    /// The places among the model's criteria of those an
    /// ArgumentAssignment makes, under `--resolve-open
    /// assignment-initial:assignment-wins` but not its pin `tcsxtce-0`
    /// (undefined 37): a value such a criterion fixes that the slot holds
    /// only as its initialValue isn't checked against it, the assignment
    /// fixing the value. Empty otherwise.
    assignment_criteria: std::collections::HashSet<usize>,
    /// Whether each of a node's `fixed_checks` is made by one of
    /// `assignment_criteria`, by the node's place and in the same order.
    fixed_by_assignment: Vec<Vec<bool>>,
    /// The places among the model's criteria of those any
    /// ArgumentAssignment makes, whatever the readings: the others that
    /// fix a value are RestrictionCriteria, whose values `--resolve-open
    /// restriction-encode` reads (incomplete 7).
    all_assignment_criteria: std::collections::HashSet<usize>,
    /// Whether each of a node's `fixed_checks` is made by a
    /// RestrictionCriteria outside CommandMetaData, not an
    /// ArgumentAssignment, by the node's place and in the same order: the
    /// values `--resolve-open restriction-encode` reads (incomplete 7).
    /// One in CommandMetaData is filled in under every reading, as the
    /// Element Description says (660.1-G-2, 4.4.5.2.4.8, p. 4-168).
    fixed_by_restriction: Vec<Vec<bool>>,
    /// The packet lengths and checksums of each node, by its place: each
    /// one's slot and its Local's number.
    computed_slots: Vec<Vec<(usize, i64)>>,
    /// The little-endian bytes of each of those too wide for 64 bits, as
    /// [`Mission::required_wide`] gives them.
    required_wide: std::collections::HashMap<(usize, usize), Vec<u8>>,
    /// How the issues XTCE leaves open were resolved when the mission was
    /// read, which reading a value from text follows too, but for the
    /// size of a value whose size another value gives, which text gives
    /// itself (see [`text_resolutions`]).
    resolve: Resolutions,
    /// The leap seconds a date and time is converted with, for a time
    /// counted from the TAI, GPS or J2000 epochs.
    leap: crate::leap::LeapTable,
    /// Each node's checks, as [`Mission::container_checks`] gives them, by
    /// its place.
    checks: Vec<Vec<CheckInfo>>,
    /// The values each node's included containers' ArgumentAssignments
    /// assign, as [`Mission::included_assignments`] gives them, by its
    /// place.
    included: Vec<Vec<IncludedAssignment>>,
}

/// Gives the resolutions a value given as text at run time is read with:
/// the mission's own, but for binary data whose size, and an array whose
/// count, another value gives. A document's initialValue for such a
/// value must be fitted to a size it doesn't know, which
/// `initial-binary-size` and `initial-array-count` govern; text given at
/// run time carries its own size, and is read whole, as their `current`
/// reading reads it (the user's decision, 2026-12-16).
///
/// # Arguments
///
/// * `resolve` - The mission's resolutions.
///
/// # Returns
///
/// The resolutions for text.
fn text_resolutions(resolve: &Resolutions) -> Resolutions {
    let mut r = resolve.clone();
    for issue in [
        crate::compile::fit::BINARY_ISSUE,
        crate::compile::fit::ARRAY_ISSUE,
    ] {
        r.set(issue, "current")
            .expect("current is a reading of both issues");
    }
    r
}

/// Adds a SpaceSystem and those inside it to a list, each once.
///
/// # Arguments
///
/// * `ss`   - The SpaceSystem.
/// * `path` - The key of the SpaceSystem it is in.
/// * `out`  - The list.
fn add_spaces(ss: &SpaceSystemType, path: &[String], out: &mut Vec<Key>) {
    let mut key = path.to_vec();
    key.push(ss.name.clone());
    if !out.contains(&key) {
        out.push(key.clone());
    }
    for c in &ss.space_system {
        add_spaces(c, &key, out);
    }
}

/// Writes a member or index step, as a path writes it.
///
/// # Arguments
///
/// * `s` - The step.
///
/// # Returns
///
/// `.name` or `[index]`.
fn step_text(s: &Step) -> String {
    match s {
        Step::Name(n) => format!(".{n}"),
        Step::Index(i) => format!("[{i}]"),
    }
}

/// Says whether a type is a time in seconds, and which kind. The model
/// keeps times as floats, saying what they are only in the type's
/// description, which the parser writes as `absolute time, seconds
/// ...` or `relative time, seconds ...`; this is the one place that reads
/// it, and the tests check it against the demo mission's times.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// `absolute` or `relative`, or `None` for anything but a time in
/// seconds.
pub(crate) fn time_kind(vt: &VType) -> Option<&'static str> {
    if vt.kind != "float" {
        return None;
    }
    if vt.doc.starts_with("absolute time, seconds") {
        Some("absolute")
    } else if vt.doc.starts_with("relative time, seconds") {
        Some("relative")
    } else {
        None
    }
}

/// Gives the label of an enumeration's value: the label whose value, or
/// range of values, holds it.
///
/// # Arguments
///
/// * `vt`    - The enumeration's type.
/// * `value` - The value.
///
/// # Returns
///
/// The label, or `None` if no label has the value, or the type isn't an
/// enumeration.
pub(crate) fn enum_label(vt: &VType, value: i128) -> Option<&str> {
    vt.labels
        .iter()
        .find(|l| (l.value as i128) <= value && value <= l.max_value as i128)
        .map(|l| l.label.as_str())
}

/// Gives the most bytes a string or binary value takes on the wire.
///
/// # Arguments
///
/// * `vt` - Its type.
///
/// # Returns
///
/// The bytes, or `None` for a type of another kind.
fn wire_room(vt: &VType) -> Option<usize> {
    let bits = match &vt.enc {
        Encoding::String(e) => e.fixed_bits.unwrap_or(e.max_bits),
        Encoding::Binary(e) => 8 * e.bytes(),
        Encoding::Xform(e) if !e.time => 8 * e.raw,
        _ => return None,
    };
    Some((bits / 8).max(0) as usize)
}

/// Says whether a type, as a packet binds it, is of the shape of the
/// type as its parameter or argument has it: the same members and
/// dimensions, and an array whose size another value gives in the one
/// where the other's does, so that it gives the same slots but for the
/// largest size of that array.
///
/// # Arguments
///
/// * `own`   - The type as its parameter or argument has it.
/// * `bound` - The type as a packet binds it.
///
/// # Returns
///
/// Whether it is.
fn same_shape(own: &VType, bound: &VType) -> bool {
    match (&own.enc, &bound.enc) {
        (Encoding::Aggregate(a), Encoding::Aggregate(b)) => {
            a.members.len() == b.members.len()
                && a.members.iter().zip(&b.members).all(|(x, y)| {
                    x.name == y.name && same_shape(&x.vtype, &y.vtype)
                })
        }
        (Encoding::Array(a), Encoding::Array(b)) => {
            let counts = match (&a.count, &b.count) {
                (Count::Int(x), Count::Int(y)) => x == y,
                (Count::Dyn(_), Count::Dyn(_)) => true,
                _ => false,
            };
            counts
                && a.sizes == b.sizes
                && a.starts == b.starts
                && a.column_major == b.column_major
                && same_shape(&a.elem, &b.elem)
        }
        (Encoding::Aggregate(_) | Encoding::Array(_), _)
        | (_, Encoding::Aggregate(_) | Encoding::Array(_)) => false,
        _ => true,
    }
}

/// Finds, for each parameter and argument that packets hold, the type
/// that a packet binds it to with the most slots, of the shape of its
/// own type: an array whose size another value gives has, as a packet
/// binds it, the largest size that value allows, which its own type
/// doesn't say. Among those with the most slots, the one that gives
/// each string and binary value in it the most room, if one does, which
/// the size another value gives such a value sets the same way. Values
/// inside the copies of repeated containers count too.
///
/// # Arguments
///
/// * `nodes` - The containers and meta-commands.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// For each parameter's or argument's key: the type, its slots' room,
/// and whether that room is at least every other binding's, each.
fn widest_bound(
    nodes: &[Shared<Node>],
    recs: &Records,
) -> std::collections::HashMap<String, Widest> {
    let mut out: std::collections::HashMap<String, Widest> =
        std::collections::HashMap::new();
    for n in nodes {
        for it in crate::model::walk_copies(&n.all_items(recs), recs) {
            let crate::model::Item::Value(v) = it else {
                continue;
            };
            let l = v.local.get(recs);
            let vt = l.vt();
            let Some(room) = rooms(&l.key, vt) else {
                continue;
            };
            let Some(w) = out.get_mut(&l.key) else {
                out.insert(l.key.clone(), (vt.clone(), room, true));
                continue;
            };
            if room.len() > w.1.len() {
                *w = (vt.clone(), room, true);
            } else if room.len() == w.1.len() {
                if covers(&room, &w.1) {
                    *w = (vt.clone(), room, true);
                } else if !covers(&w.1, &room) {
                    // Neither gives every value the room the other does.
                    w.2 = false;
                }
            }
        }
    }
    out
}

/// The widest type packets bind a parameter or argument to, as
/// [`widest_bound`] gives it: the type, the room of each of its slots,
/// and whether that room is at least every other binding's.
type Widest = (Arc<VType>, Vec<usize>, bool);

/// Gives the room of each slot of a value: a string's or binary value's
/// bytes, 0 for others.
///
/// # Arguments
///
/// * `key` - The value's parameter or argument, for its slots' names.
/// * `vt`  - Its type.
///
/// # Returns
///
/// The room of each, or `None` if it has no slots, such as an array
/// with no largest size.
fn rooms(key: &str, vt: &Arc<VType>) -> Option<Vec<usize>> {
    let mut slots = Vec::new();
    expand(key, &[], vt, None, false, &mut slots).ok()?;
    Some(
        slots
            .iter()
            .map(|e| wire_room(&e.vt).unwrap_or(0))
            .collect(),
    )
}

/// Says whether some slots have at least the room of others, each.
///
/// # Arguments
///
/// * `a` - The room of each of the first.
/// * `b` - The room of each of the others, as many.
///
/// # Returns
///
/// Whether each of `a` is at least the one of `b` in its place.
fn covers(a: &[usize], b: &[usize]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y)
}

/// Gives the type to make a parameter's or argument's slots of: its own,
/// unless an array in it has no largest size, which the widest a packet
/// binds it to of the same shape gives; or unless the packets give each
/// of its string and binary values at most the room its own type does,
/// and some less, as one whose size another value gives has the maximum
/// field size alone but what that value allows in a packet. A slot then
/// has the room the packets can give its value.
///
/// # Arguments
///
/// * `key`   - Its key, for its slots' names.
/// * `own`   - Its own type.
/// * `bound` - The widest type a packet binds it to, as
///             [`widest_bound`] gives it, if one does.
///
/// # Returns
///
/// The type.
fn sized<'a>(
    key: &str,
    own: &'a Arc<VType>,
    bound: Option<&'a Widest>,
) -> &'a Arc<VType> {
    let Some((b, room, widest)) = bound else {
        return own;
    };
    if !same_shape(own, b) {
        return own;
    }
    if no_largest(own) {
        return b;
    }
    match rooms(key, own) {
        Some(mine) if *widest && mine.len() == room.len() => {
            if covers(&mine, room) && mine != *room {
                b
            } else {
                own
            }
        }
        _ => own,
    }
}

/// Says whether a type holds an array with no largest size.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it does.
fn no_largest(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Aggregate(a) => {
            a.members.iter().any(|m| no_largest(&m.vtype))
        }
        Encoding::Array(a) => {
            matches!(&a.count, Count::Dyn(d) if d.max <= 0)
                || no_largest(&a.elem)
        }
        _ => false,
    }
}

/// Makes the slots of a value: one for a scalar, one for each member of
/// an aggregate, and one for each element of an array.
///
/// # Arguments
///
/// * `path`    - The path of the value.
/// * `steps`   - The steps to it from the parameter or argument.
/// * `vt`      - Its type.
/// * `initial` - The value it starts with, if it has one.
/// * `all`     - Whether to name the members a repeated container's copy
///               is fixed at too, which have no slots, as errors do.
/// * `out`     - Where the slots go.
///
/// # Errors
///
/// Why it can't have slots: it is an array with no largest size.
fn expand(
    path: &str,
    steps: &[Step],
    vt: &Arc<VType>,
    initial: Option<&Lit>,
    all: bool,
    out: &mut Vec<SlotEntry>,
) -> std::result::Result<(), String> {
    match &vt.enc {
        Encoding::Aggregate(a) => {
            for (i, m) in a.members.iter().enumerate() {
                if m.fixed.is_some() && !all {
                    continue;
                }
                // A copied member is named through each include.
                let mut st = steps.to_vec();
                let mut p = path.to_string();
                for (c, k) in &m.copy {
                    st.push(Step::Name(c.clone()));
                    st.push(Step::Index(*k));
                    p.push_str(&format!(".{c}[{k}]"));
                }
                st.push(Step::Name(m.name.clone()));
                p.push_str(&format!(".{}", m.name));
                let from = out.len();
                // The aggregate's own value gives the member's, where it
                // gives one; it holds each member's, the member's own
                // where the JSON leaves it out.
                let mi = match initial {
                    Some(Lit::Aggregate(v)) => {
                        v.get(i).and_then(Option::as_ref)
                    }
                    _ => m.initial.as_ref(),
                };
                expand(&p, &st, &m.vtype, mi, all, out)?;
                // The first member of its name answers to it alone too.
                if !m.copy.is_empty()
                    && !a.members[..i].iter().any(|o| o.name == m.name)
                {
                    let cut = steps.len()..st.len() - 1;
                    for e in &mut out[from..] {
                        let mut alias = e.steps.clone();
                        alias.drain(cut.clone());
                        e.alias = Some(alias);
                    }
                }
            }
            Ok(())
        }
        Encoding::Array(a) => {
            if matches!(&a.count, Count::Dyn(d) if d.max <= 0) {
                return Err(format!("{path} is an array with no largest size"));
            }
            // Each element of the largest array, so that an element has
            // the same slot whatever size the dimension that varies has.
            for place in 0..a.max_count().max(0) as usize {
                let mut st = steps.to_vec();
                let mut p = path.to_string();
                for k in a.doc_dims() {
                    let at = a.xtce_index(place, k);
                    st.push(Step::Index(at));
                    p.push_str(&format!("[{at}]"));
                }
                // An array's own value gives each element's, else the
                // element type's does.
                let ei = match initial {
                    Some(Lit::Array(v)) => v.get(place),
                    _ => a.elem.initial.as_ref(),
                };
                let from = out.len();
                expand(&p, &st, &a.elem, ei, all, out)?;
                if matches!(a.count, Count::Dyn(_)) {
                    for e in &mut out[from..] {
                        e.varying = true;
                    }
                }
            }
            Ok(())
        }
        _ => {
            out.push(SlotEntry {
                steps: steps.to_vec(),
                path: path.to_string(),
                vt: vt.clone(),
                initial: initial.cloned(),
                alias: None,
                varying: false,
            });
            Ok(())
        }
    }
}

/// Gives the value a parameter's or argument's slots start with: its own
/// initialValue, which takes precedence, or its type's.
///
/// # Arguments
///
/// * `vt`     - Its type.
/// * `own`    - Its own initialValue, if it has one.
/// * `where_` - Names it, for the message.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value, if either gives one.
///
/// # Errors
///
/// Unsupported, if its own isn't a valid value of its type.
fn starting(
    vt: &VType,
    own: Option<&str>,
    where_: impl Fn() -> String,
    vx: crate::compile::criteria::ValueRules<'_>,
) -> crate::model::Result<Option<Lit>> {
    match own {
        Some(v) => Ok(Some(crate::compile::criteria::initial(
            vt,
            crate::compile::xtype::InitialValue::Text(v),
            &where_(),
            vx,
        )?)),
        None => Ok(vt.initial.clone()),
    }
}

/// Gives the value a parameter's or argument's slots start with where
/// its type has binary data or an array whose size or count another value
/// gives: the initial value the packets that hold it fitted it to (see
/// [`crate::compile::fit`]), which they must agree on; in no packet, the
/// value fitted as a type's own is.
///
/// # Arguments
///
/// * `key`   - The parameter's or argument's key, as its Locals have it.
/// * `vt`    - Its type.
/// * `init`  - The value its slots start with, as read.
/// * `nodes` - The packets.
/// * `recs`  - The records of the model.
/// * `pad`   - Whether a binary value shorter than its size is padded
///             (`--resolve-open initial-binary-short:pad`).
///
/// # Returns
///
/// The value, if it has one.
///
/// # Errors
///
/// Why it has none: packets fit it differently, or it can't be fitted
/// outside a packet.
fn fitted_start(
    key: &str,
    vt: &VType,
    init: Option<Lit>,
    nodes: &[Shared<Node>],
    recs: &Records,
    pad: bool,
) -> std::result::Result<Option<Lit>, String> {
    if !crate::compile::fit::varies(vt) {
        return Ok(init);
    }
    let mut found: Option<Option<Lit>> = None;
    for n in nodes {
        for it in crate::model::walk_copies(&n.all_items(recs), recs) {
            let crate::model::Item::Value(v) = it else {
                continue;
            };
            let l = v.local.get(recs);
            if l.key != key || l.vt().kind != vt.kind {
                continue;
            }
            match &found {
                None => found = Some(l.initial.clone()),
                Some(f) if *f != l.initial => {
                    return Err(format!(
                        "{key}: packets fit its initialValue to different \
                         sizes, so its slots have no one value to start \
                         with: give the initialValue the size every packet \
                         gives it"
                    ))
                }
                Some(_) => {}
            }
        }
    }
    match (found, init) {
        (Some(f), _) => Ok(f),
        (None, None) => Ok(None),
        (None, Some(v)) => crate::compile::fit::fit(
            vt,
            &v,
            false,
            &crate::model::InitialFill::Element,
            &crate::compile::fit::InType { pad },
            &format!("{key}'s initialValue"),
        )
        .map(Some)
        .map_err(|e| e.marked()),
    }
}

impl Mission {
    /// Reads and resolves a mission from its documents.
    ///
    /// # Arguments
    ///
    /// * `docs` - Each document, as its name and anything that reads its
    ///            text, in the order the mission's documents build on one
    ///            another. Messages give the name: a file's path
    ///            ([`DocumentName::file`]), standard input
    ///            ([`DocumentName::standard_input`]) or one of the caller's
    ///            own; [`numbered`] names readers `document 1` and so on.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// Read, if a document can't be read or isn't valid XTCE; Unsupported,
    /// if the mission uses something that isn't supported; Invalid, if the
    /// documents have an issue in them; Cycle, if they define something in
    /// terms of itself.
    pub fn read_from<I, N, R>(docs: I) -> Result<Mission, Error>
    where
        I: IntoIterator<Item = (N, R)>,
        N: Into<DocumentName>,
        R: std::io::Read,
    {
        Self::read_from_opts(docs, &Options::default())
    }

    /// Reads and resolves a mission from its documents, resolving what
    /// XTCE leaves open as `--resolve-open` does.
    ///
    /// # Arguments
    ///
    /// * `docs`    - Each document, as its name and anything that reads
    ///               its text, as [`Mission::read_from`] takes them.
    /// * `resolve` - How to resolve what XTCE leaves undefined, ambiguous or
    ///               contradictory.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// As [`Mission::read_from`]'s.
    pub fn read_from_with<I, N, R>(
        docs: I,
        resolve: &Resolutions,
    ) -> Result<Mission, Error>
    where
        I: IntoIterator<Item = (N, R)>,
        N: Into<DocumentName>,
        R: std::io::Read,
    {
        let opts = Options {
            resolve: resolve.clone(),
            ..Options::default()
        };
        Self::read_from_opts(docs, &opts)
    }

    /// Reads and resolves a mission from its documents, with the
    /// designations its setup makes.
    ///
    /// # Arguments
    ///
    /// * `docs` - Each document, as its name and anything that reads its
    ///            text, as [`Mission::read_from`] takes them.
    /// * `opts` - How to read it.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// As [`Mission::read_from`]'s.
    pub fn read_from_opts<I, N, R>(
        docs: I,
        opts: &Options,
    ) -> Result<Mission, Error>
    where
        I: IntoIterator<Item = (N, R)>,
        N: Into<DocumentName>,
        R: std::io::Read,
    {
        let mut read = Vec::new();
        for (i, (name, r)) in docs.into_iter().enumerate() {
            let name = name.into();
            let mut d = Document::new(SpaceSystemType::default());
            let mut bytes = crate::Buffer::new();
            // A document given so has no file, so includes are refused
            // under every reading.
            bytes
                .load_from(r)
                .map_err(|e| crate::Error::new(format!("read failed: {e}")))
                .and_then(|_| d.load_at(bytes.as_bytes(), None, &opts.resolve))
                .map_err(|e| Error::read(i, &name, e))?;
            read.push((name, d));
        }
        Self::from_documents_opts(&read, opts)
    }

    /// Resolves a mission from documents already read. The mission keeps
    /// nothing of them, so they can be dropped as soon as it returns.
    ///
    /// # Arguments
    ///
    /// * `docs` - Each document with its name, as [`Mission::read_from`]
    ///            takes them, in the order they build on one another.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// Unsupported, if the mission uses something that isn't supported;
    /// Invalid, if the documents have an issue in them; Cycle, if they
    /// define something in terms of itself.
    pub fn from_documents(
        docs: &[(DocumentName, Document)],
    ) -> Result<Mission, Error> {
        Self::from_documents_with(docs, &Resolutions::default())
    }

    /// Resolves a mission from documents already read, resolving what
    /// XTCE leaves open as `--resolve-open` does.
    ///
    /// # Arguments
    ///
    /// * `docs`    - Each document with its name, in the order they build
    ///               on one another.
    /// * `resolve` - How to resolve what XTCE leaves undefined, ambiguous or
    ///               contradictory; [`Resolutions::parse`] reads it from
    ///               `--resolve-open` values.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// As [`Mission::from_documents`]'s.
    pub fn from_documents_with(
        docs: &[(DocumentName, Document)],
        resolve: &Resolutions,
    ) -> Result<Mission, Error> {
        let opts = Options {
            resolve: resolve.clone(),
            ..Options::default()
        };
        Self::from_documents_opts(docs, &opts)
    }

    /// Resolves a mission from documents already read, with the
    /// designations its setup makes.
    ///
    /// # Arguments
    ///
    /// * `docs` - Each document with its name, in the order they build on
    ///            one another.
    /// * `opts` - How to read it.
    ///
    /// # Returns
    ///
    /// The mission.
    ///
    /// # Errors
    ///
    /// As [`Mission::read_from_opts`]'s.
    pub fn from_documents_opts(
        docs: &[(DocumentName, Document)],
        opts: &Options,
    ) -> Result<Mission, Error> {
        let resolve = &opts.resolve;
        let roots: Vec<&SpaceSystemType> =
            docs.iter().map(|(_, d)| &d.root).collect();
        let mut spaces = vec![Key::new()];
        for r in &roots {
            add_spaces(r, &[], &mut spaces);
        }
        let digest = Self::digest_of(docs)?;
        let sources = docs
            .iter()
            .map(|(name, d)| SourceDocument::of(name.clone(), d))
            .collect();
        let mut c = Compiler::with_sources(roots, false, sources)?;
        c.resolve = resolve.clone();
        c.leap = opts.leap_seconds.clone();
        c.allow_behaviour = opts.allow_behaviour;
        // A condition's parameter its packet doesn't carry is read from
        // the current value table (undefined 168).
        c.table = true;
        // Where a session variable's string or binary value takes its
        // room from (D5), and how far back the table's rings may reach.
        c.session_room = opts
            .session_room
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        c.value_dynamic = opts.dynamic_allocations;
        c.history_depth = opts.history_depth;
        let mut model = c.compile()?;
        // The parser keeps the model's records while the mission is
        // made, as finding the parameters' types may add to them.
        c.recs = std::mem::take(&mut model.recs);
        let meta = metadata::Metadata::new(&mut c, &spaces);
        let monitored = alarms::Monitored::new(&model.monitored);
        let patterns = streams::Patterns::new(&model.streams, &c.recs);
        let mut slots = Vec::new();
        let widest = widest_bound(&model.nodes, &c.recs);
        let pad = c.resolve.is(crate::compile::fit::SHORT_ISSUE, "pad");
        let mut params = Vec::new();
        // The slots of parameters marked readOnly.
        let mut read_only = Vec::new();
        // The slots of the parameters whose values persist.
        let mut persistent = Vec::new();
        // The session variables whose string or binary values have no
        // room from any source, refused once all are known (D5); and
        // those a room is stated for that their values take.
        let mut roomless = Vec::new();
        let mut roomed = std::collections::HashSet::new();
        for key in c.params.keys().to_vec() {
            let (ppath, p) = c.params.get(&key).unwrap().clone();
            let pkey = qname(&key);
            let room = opts.session_room.get(&pkey).copied();
            c.unbounded_value = false;
            c.room_used = false;
            // A type without a data encoding is a session variable's,
            // which no packet lays out: compiled for a value only read or
            // set, as the table holds it (D5).
            let got = c
                .resolve_type(
                    &p.parameter_type_ref,
                    &ppath,
                    TypeTable::Param,
                    "parameter type",
                )
                .and_then(|t| c.value_vtype(&t, TypeTable::Param, room));
            if std::mem::take(&mut c.unbounded_value) {
                roomless.push(pkey.clone());
            }
            if std::mem::take(&mut c.room_used) {
                roomed.insert(pkey.clone());
            }
            let got = got
                .and_then(|vt| {
                    let init = starting(
                        &vt,
                        p.initial_value.as_deref(),
                        || format!("parameter {pkey}"),
                        crate::compile::criteria::ValueRules {
                            leap: &c.leap,
                            resolve: &c.resolve,
                        },
                    )?;
                    Ok((vt, init))
                })
                .map_err(|e| c.locate(e, &key, p.at).marked())
                .and_then(|(vt, init)| {
                    let init = fitted_start(
                        &pkey,
                        &vt,
                        init,
                        &model.nodes,
                        &c.recs,
                        pad,
                    )?;
                    Ok((vt, init))
                })
                .and_then(|(vt, init)| {
                    let vt = sized(&pkey, &vt, widest.get(&pkey));
                    let first = slots.len();
                    expand(&pkey, &[], vt, init.as_ref(), false, &mut slots)?;
                    Ok((vt.clone(), (first..slots.len()).collect()))
                });
            let ro = p
                .parameter_properties
                .as_ref()
                .is_some_and(|pp| pp.read_only == Some(true));
            if let (true, Ok((_, s))) = (ro, &got) {
                let s: &Vec<usize> = s;
                read_only.extend_from_slice(s);
            }
            // persistence is true where it is left out (XTCE 1.3 schema).
            let keep = p
                .parameter_properties
                .as_ref()
                .is_none_or(|pp| pp.persistence != Some(false));
            if let (true, Ok((_, s))) = (keep, &got) {
                let s: &Vec<usize> = s;
                persistent.extend_from_slice(s);
            }
            params.push(Owner {
                key: pkey,
                vt: got.as_ref().ok().map(|g| g.0.clone()),
                slots: got.map(|g| g.1),
                fixed: Vec::new(),
            });
        }
        session_rooms(&opts.session_room, &params, &roomed, &roomless)?;
        // Every ParameterType and every ArgumentType, those no parameter
        // or argument has too, which a program can name for values of its
        // own or ask the properties of.
        let [ptype_vts, atype_vts] =
            [TypeTable::Param, TypeTable::Arg].map(|table| {
                let mut vts = Vec::new();
                for key in c.types(table).keys().to_vec() {
                    let at = c.types(table).get(&key).unwrap().1.at();
                    let got = c
                        .vtype(&key, table)
                        .map_err(|e| c.locate(e, &key, at).marked());
                    vts.push((qname(&key), got));
                }
                vts
            });
        let mut nodes = Vec::new();
        let mut args = Vec::new();
        // Telemetry's containers, then those of CommandContainerSets.
        let mut containers = c.containers.keys().to_vec();
        containers.extend(c.tc_only_keys());
        let commands = c.mcs.keys().to_vec();
        for (key, command) in containers
            .iter()
            .map(|k| (k, false))
            .chain(commands.iter().map(|k| (k, true)))
        {
            // Meta-commands' nodes are named apart from containers'.
            let nkey = if command {
                mc_node_key(key)
            } else {
                key.clone()
            };
            // Those reached only as candidates of an included abstract
            // container have no node, as they aren't packets.
            let Some(&node) = c.nodes.get(&nkey) else {
                continue;
            };
            let mut names = Vec::new();
            if command {
                let scope = c.arg_scope(key, &[])?;
                // In the order the meta-command and its bases list them.
                let mut order: Vec<&str> = Vec::new();
                let mut k = key.clone();
                let mut chain = vec![];
                loop {
                    let (path, m) = c.mcs.get(&k).unwrap().clone();
                    chain.push(m);
                    match &m.base_meta_command {
                        Some(b) => {
                            let has = |x: &[String]| c.mcs.contains(x);
                            k = c.resolve(
                                &b.meta_command_ref,
                                &path,
                                &has,
                                "meta-command",
                            )?;
                        }
                        None => break,
                    }
                }
                for m in chain.iter().rev() {
                    for a in
                        m.argument_list.iter().flat_map(|l| l.argument.iter())
                    {
                        if !order.contains(&a.name.as_str()) {
                            order.push(&a.name);
                        }
                    }
                }
                for name in order {
                    let (owner, a) = scope.get(name).unwrap().clone();
                    let akey = format!("{}#{name}", qname(&owner));
                    names.push((name.to_string(), akey.clone()));
                    if args.iter().any(|o: &Owner| o.key == akey) {
                        continue;
                    }
                    let opath = c.mcs.get(&owner).unwrap().0.clone();
                    let got = c
                        .resolve_type(
                            &a.argument_type_ref,
                            &opath,
                            TypeTable::Arg,
                            "argument type",
                        )
                        .and_then(|t| c.vtype(&t, TypeTable::Arg))
                        .and_then(|vt| {
                            let init = starting(
                                &vt,
                                a.initial_value.as_deref(),
                                || format!("argument {akey}"),
                                crate::compile::criteria::ValueRules {
                                    leap: &c.leap,
                                    resolve: &c.resolve,
                                },
                            )?;
                            Ok((vt, init))
                        })
                        .map_err(|e| e.marked())
                        .and_then(|(vt, init)| {
                            let init = fitted_start(
                                &akey,
                                &vt,
                                init,
                                &model.nodes,
                                &c.recs,
                                pad,
                            )?;
                            Ok((vt, init))
                        })
                        .and_then(|(vt, init)| {
                            let vt = sized(&akey, &vt, widest.get(&akey));
                            let first = slots.len();
                            expand(
                                &akey,
                                &[],
                                vt,
                                init.as_ref(),
                                false,
                                &mut slots,
                            )?;
                            Ok((vt.clone(), (first..slots.len()).collect()))
                        });
                    args.push(Owner {
                        key: akey,
                        vt: got.as_ref().ok().map(|g| g.0.clone()),
                        slots: got.map(|g| g.1),
                        fixed: Vec::new(),
                    });
                }
            }
            nodes.push(NodeEntry {
                key: key.clone(),
                path: qname(key),
                kept: kept_of(&node, &c.recs),
                node,
                command,
                message: false,
                args: names,
                also: Vec::new(),
                table: None,
                table_below: None,
            });
        }
        // Messages, which packets are classified as.
        for key in c.messages.keys().to_vec() {
            let mut mkey = vec!["message".to_string()];
            mkey.extend(key.iter().cloned());
            let Some(node) = c.nodes.get(&mkey).cloned() else {
                continue;
            };
            nodes.push(NodeEntry {
                key: key.clone(),
                path: qname(&key),
                kept: kept_of(&node, &c.recs),
                node,
                command: false,
                message: true,
                args: Vec::new(),
                also: Vec::new(),
                table: None,
                table_below: None,
            });
        }
        if c.resolve.is("non-abstract-base", "both") {
            set_also(&mut nodes, &c.recs);
        }
        // Each value a condition reads from the current value table, bound
        // to its parameter's slot.
        let table_slots = bind_table_reads(&model.table_reads, &params, &c)?;
        let all: Vec<_> = c.nodes.iter().map(|(_, n)| *n).collect();
        let mut plan = interp::Plan::new(
            all.iter(),
            (c.ids + 1) as usize,
            &c.hook_order,
            &c.recs,
            &c.node_places(),
        );
        plan.check_unused = c.resolve.is("unused-bits", "must-be-zero");
        plan.check_fixed = c.resolve.is("fixed-value-check", "check");
        plan.check_excluded = !c.resolve.is("excluded-value", "ignore");
        plan.ignore_trailing = c.resolve.is("trailing-data", "ignore-trailing");
        plan.pick =
            crate::model::DerivedPick::of(c.resolve.get("derived-match"));
        plan.rules = interp::Rules {
            round_all: crate::resolve::round_all(
                c.resolve.get("calibrated-rounding"),
            ),
            accept_out_of_range: c.resolve.is("valid-range", "accept"),
            accept_unlisted: c.resolve.is("unlisted-enum", "accept"),
            correctly_rounded: c
                .resolve
                .is("calibration-precision", "correctly-rounded"),
            absent_false: c.resolve.is("absent-compare", "false"),
            most_severe_contexts: c.resolve.is("context-alarms", "most-severe"),
            fall_through_contexts: c
                .resolve
                .is("context-alarms", "fall-through"),
            held_contexts: c.resolve.is("context-held-alarm", "alarm-state"),
            ieee_overflow: c.resolve.is("float-overflow", "ieee-overflow"),
            float_result: c.resolve.is("undefined-arithmetic", "float-result"),
            // A store's setting, not the mission's: packing copies it.
            skip_raw_range: false,
        };
        if plan.rules.correctly_rounded && !cfg!(feature = "coremath-c") {
            return Err(Error::Unsupported(
                "\x02--resolve-open calibration-precision:correctly-rounded \
                 needs CORE-MATH, and tcsxtce-parse was built without its \
                 coremath-c feature: build it with the feature, or use \
                 calibration-precision:libm, the default"
                    .into(),
            ));
        }
        // With dynamic allocations, values with no largest size of their
        // own, which the maximum field size bounds instead, start with no
        // room and grow as they need; without, they have all of it.
        let field = (MAX_FIELD_BITS / 8).max(0) as usize;
        if opts.dynamic_allocations {
            plan.set_lean(field);
        }
        let most_outputs = c
            .hook_order
            .iter()
            .map(|h| usize::try_from(h.get(&c.recs).outputs).unwrap_or(0))
            .max()
            .unwrap_or(0);
        let mut hooks: Vec<(String, String, String, bool)> = c
            .hook_order
            .iter()
            .map(|h| {
                let h = h.get(&c.recs);
                let given = matches!(
                    h.kind.as_str(),
                    "criterion" | "algorithm" | "alarm"
                ) || !h.inputs.is_empty();
                (h.name.clone(), h.kind.clone(), h.ident.clone(), given)
            })
            .collect();
        // The functions streams take.
        for st in &model.streams {
            let st = st.get(&c.recs);
            for (name, kind, consts) in [
                (&st.decoder, "stream_decode", &st.decoder_inputs),
                (&st.inverter, "bit_invert", &st.inverter_inputs),
            ] {
                let ident = format!("stream {kind} {name}");
                let given = !consts.is_empty();
                match hooks.iter_mut().find(|h| h.2 == ident) {
                    // Shared by streams: given Constants if any has them.
                    Some(h) => h.3 |= given,
                    None if !name.is_empty() => {
                        plan.add_hook(&ident);
                        hooks.push((
                            name.clone(),
                            kind.to_string(),
                            ident,
                            given,
                        ));
                    }
                    None => {}
                }
            }
        }
        let EntryOwners {
            entries,
            by_id: entry_by_id,
            copies: copy_names,
            views,
        } = entry_owners(
            &nodes,
            &params,
            &args,
            &c.recs,
            &mut slots,
            c.resolve.is("instance-zero", "last"),
        );
        let slot_types: Vec<Arc<VType>> =
            slots.iter().map(|s| s.vt.clone()).collect();
        let mut slot_read_only = vec![false; slots.len()];
        for i in read_only {
            slot_read_only[i] = true;
        }
        let mut slot_persistent = vec![false; slots.len()];
        for i in persistent {
            slot_persistent[i] = true;
        }
        let slot_initials: Vec<Option<Lit>> =
            slots.iter().map(|s| s.initial.clone()).collect();
        // The pin tcsxtce-0 reads the issue as zero, but tcs-xtce 0's
        // run-time codec refused to pack such an argument, which the pin
        // still does.
        let zero = c.resolve.is("argument-no-value", "zero")
            && c.resolve.pinned("argument-no-value").is_none();
        let slot_zeros = if zero {
            zero_slots(&args, &slots)
        } else {
            Vec::new()
        };
        // The pin tcsxtce-0 reads the issue as assignment-wins, but tcs-xtce
        // 0's run-time codec refused to pack an initialValue against an
        // assignment, which the pin still does.
        let wins = c.resolve.is("assignment-initial", "assignment-wins")
            && c.resolve.pinned("assignment-initial").is_none();
        let all_assignment_criteria: std::collections::HashSet<usize> = c
            .node_assign
            .values()
            .flat_map(|a| a.gate.values().chain(a.own.values()))
            // An assignment to parts of an argument makes an AllOf of a
            // comparison for each part.
            .flat_map(|t| t.all_criteria(&c.recs))
            .map(|c| c.index())
            .collect();
        let assignment_criteria = if wins {
            all_assignment_criteria.clone()
        } else {
            std::collections::HashSet::new()
        };
        let slot_raw_types: Vec<Arc<VType>> = slot_types
            .iter()
            .map(|t| Arc::new(interp::raw_type(t)))
            .collect();
        let slot_templates =
            slot_types.iter().map(|t| plan.template(t)).collect();
        // A value read from the table has the room of the slot it is
        // copied from.
        // An error about a value the table has none of names its slot.
        let table_slots: Vec<TableSlot> = table_slots
            .into_iter()
            .map(|b| {
                let like = plan.template(&slot_types[b.slot]);
                // Its raw value, where it reads one, has the room of the
                // slot's raw value.
                let raw_like = b.raw.then(|| {
                    (
                        slot_raw_types[b.slot].clone(),
                        plan.template(&slot_raw_types[b.slot]),
                    )
                });
                plan.read_from_table(b.id, &like, raw_like);
                TableSlot {
                    id: b.id,
                    slot: b.slot,
                    back: b.back,
                    name: plan.register(&slots[b.slot].path),
                    withheld: b.withheld,
                    raw: b.raw,
                }
            })
            .collect();
        let mut ring_depth = vec![0u32; slots.len()];
        for t in &table_slots {
            ring_depth[t.slot] = ring_depth[t.slot].max(t.back);
        }
        mark_table_nodes(&mut nodes, &model.table_reads, &c.recs, &mut plan);
        let slot_raw_templates =
            slot_raw_types.iter().map(|t| plan.template(t)).collect();
        let slot_caps = slot_types
            .iter()
            .map(|t| match t.kind.as_str() {
                "string" => interp::str_cap(t),
                // A boolean held as text, whose raw value is its text.
                "bool" if matches!(t.enc, Encoding::String(_)) => {
                    interp::str_cap(t)
                }
                "binary" => interp::bytes_cap(t),
                _ => 0,
            })
            .collect();
        let mut types: Vec<Arc<VType>> = Vec::new();
        let mut type_index = std::collections::HashMap::new();
        let slot_type_index = slot_types
            .iter()
            .map(|t| {
                *type_index.entry(Arc::as_ptr(t) as usize).or_insert_with(
                    || {
                        types.push(t.clone());
                        types.len() - 1
                    },
                )
            })
            .collect();
        // Gives each type its place in `types`, with its scalars' types.
        let mut index_types =
            |vts: Vec<(String, std::result::Result<_, String>)>| {
                vts.into_iter()
                    .map(|(name, got)| {
                        let got = got.map(|t| {
                            // Its scalars' types too, which value_types gives.
                            let mut leaves = Vec::new();
                            let _ = values::scalars("", &t, &mut leaves);
                            for vt in leaves.iter().map(|l| &l.1).chain([&t]) {
                                type_index
                                    .entry(Arc::as_ptr(vt) as usize)
                                    .or_insert_with(|| {
                                        types.push(vt.clone());
                                        types.len() - 1
                                    });
                            }
                            type_index[&(Arc::as_ptr(&t) as usize)]
                        });
                        (name, got)
                    })
                    .collect::<Vec<_>>()
            };
        let ptypes = index_types(ptype_vts);
        let atypes = index_types(atype_vts);
        let id = NEXT_MISSION.fetch_add(1, Ordering::Relaxed);
        // Those the documents give no maximum size: the maximum field size
        // bounds them instead.
        let unbounded = slot_types
            .iter()
            .enumerate()
            .filter(|(_, t)| wire_room(t).is_some_and(|n| n >= field))
            .map(|(index, _)| SlotId { mission: id, index })
            .collect();
        let mut owner_slots = std::collections::HashMap::new();
        for o in params.iter().chain(args.iter()) {
            if let Ok(s) = &o.slots {
                if let Some(first) = s.first() {
                    owner_slots.insert(o.key.clone(), (*first, s.len()));
                }
            }
        }
        // Lone values' errors are about their types. One whose size or
        // count another value gives can't be decoded or encoded alone,
        // for the reason numbered here.
        let mut alone = Vec::with_capacity(types.len());
        for t in &types {
            plan.register(&t.key);
            let why = if interp::sized_outside(t) {
                Some(OUTSIDE)
            } else if has_bool_text(t) {
                Some(BOOL_TEXT)
            } else {
                None
            };
            // A run-time message names settings in the library's terms,
            // whichever front end reads it.
            alone.push(why.map(|w| {
                let w = crate::setting::render(
                    w,
                    crate::setting::Spelling::Library,
                );
                plan.register(&format!("{}: {w}", t.key))
            }));
        }
        // Why set_alarms is refused, under any reading of undefined 153
        // but on-set; the settings are marked, for the caller's front end
        // to spell.
        let check = c.resolve.get("command-alarm-check");
        let set_alarms_refused = (check != "on-set").then(|| {
            plan.register(&format!(
                "the alarm of a value the program sets is checked only \
                 under \x01--resolve-open command-alarm-check:on-set, and \
                 \x02--resolve-open command-alarm-check:{check} is in \
                 force, as XTCE doesn't say whether such an alarm is \
                 checked (undefined 153 in tcs-xtce's XTCE issues)"
            ))
        });
        // Made: the model is only read from now on, and shared by the
        // mission and every store and scratch made from it.
        model.recs = std::mem::take(&mut c.recs);
        // The warnings name settings in the library's terms, whichever
        // front end reads them.
        for w in &mut model.warnings {
            *w = crate::setting::render(w, crate::setting::Spelling::Library);
        }
        let model = Arc::new(model);
        plan.set_model(Arc::clone(&model));
        let mut m = Mission {
            id,
            model,
            spaces,
            meta,
            nodes,
            params,
            args,
            slots,
            digest,
            plan,
            slot_templates,
            slot_initials,
            slot_zeros,
            slot_read_only: Arc::new(slot_read_only),
            slot_persistent: Arc::new(slot_persistent),
            slot_raw_types: Arc::new(slot_raw_types),
            slot_raw_templates,
            slot_types: Arc::new(slot_types),
            types,
            type_index,
            slot_type_index,
            ptypes,
            atypes,
            slot_caps: Arc::new(slot_caps),
            owner_slots,
            table_slots,
            ring_depth: Arc::new(ring_depth),
            history_initial: opts.resolve.is("initial-in-history", "counts"),
            read_with: Arc::new(opts.resolve.clone()),
            held_twice: Arc::new(Vec::new()),
            last_copies: Vec::new(),
            entries,
            entry_by_id,
            views,
            copy_names,
            whole_by_id: std::collections::HashMap::new(),
            whole_templates: Vec::new(),
            required: std::collections::HashMap::new(),
            required_wide: std::collections::HashMap::new(),
            fixed_checks: Vec::new(),
            assignment_criteria,
            fixed_by_assignment: Vec::new(),
            all_assignment_criteria,
            fixed_by_restriction: Vec::new(),
            computed_slots: Vec::new(),
            hooks,
            most_outputs,
            monitored,
            set_alarms_refused,
            patterns,
            unbounded,
            alone,
            resolve: text_resolutions(&c.resolve),
            leap: c.leap.clone(),
            checks: Vec::new(),
            included: Vec::new(),
        };
        // Binding gives every array in a packet a largest count, at most
        // what the maximum field size holds (dyn_units, in
        // compile/types.rs), so no packet's storage grows.
        debug_assert!(m.growing().is_none(), "{:?}", m.growing());
        m.find_wholes();
        m.find_held_twice();
        m.find_required();
        m.find_checks(&c);
        m.find_included();
        Ok(m)
    }

    /// Finds a field of a packet whose storage would grow while the
    /// mission runs: one holding an array whose count has no largest
    /// value, which binding never leaves.
    ///
    /// # Returns
    ///
    /// The first such field, named, or `None`.
    fn growing(&self) -> Option<String> {
        let recs = &self.model.recs;
        let fields = self.nodes.iter().flat_map(|n| {
            n.node.get(recs).fields.iter().map(move |(_, l)| {
                let l = l.get(recs);
                (format!("{}#{}", n.path, l.name), l.vt().clone())
            })
        });
        let (what, _) = fields.into_iter().find(|(_, vt)| interp::grows(vt))?;
        Some(what)
    }

    /// Computes the digest of a mission's documents, as `xtce-digest`
    /// does: the bytes each was read from, or for one made in a program,
    /// the bytes it is written as.
    ///
    /// # Arguments
    ///
    /// * `docs` - The documents, with their names.
    ///
    /// # Returns
    ///
    /// The digest.
    ///
    /// # Errors
    ///
    /// Read, if a document's bytes aren't XML the digest takes, such as
    /// one with a DOCTYPE.
    fn digest_of(
        docs: &[(DocumentName, Document)],
    ) -> Result<[u8; crate::digest::DIGEST_SIZE], Error> {
        let mut texts: Vec<Vec<u8>> = Vec::new();
        for (i, (name, d)) in docs.iter().enumerate() {
            let read = |e: crate::Error| Error::read(i, name, e);
            if d.input().is_empty() {
                let mut buf = crate::Buffer::new();
                crate::to_xml(&d.root, crate::ROOT_ELEMENT, &mut buf, false)
                    .map_err(read)?;
                texts.push(buf.as_bytes().to_vec());
            } else {
                texts.push(d.input().as_bytes().to_vec());
            }
        }
        // Each document was taken alone, so what is left is the set's.
        crate::digest::digest_set_bytes(&texts)
            .map_err(|e| Error::Read(Issue::new(e.to_string()).into()))
    }

    /// Gives the mission's digest: the SHA-256 digest of what its documents
    /// mean, which `xtce-digest` and every language's runtime compute the
    /// same, so that two programs can check that they were built from the
    /// same XTCE.
    ///
    /// # Returns
    ///
    /// The digest.
    pub fn digest(&self) -> [u8; crate::digest::DIGEST_SIZE] {
        self.digest
    }

    /// Lists what the documents have that the codec ignores or can only
    /// guess at, as the parser's warnings do: such as a meta-command's
    /// VerifierSet, or binary data of no maximum size.
    ///
    /// # Returns
    ///
    /// The warnings, one each, in the order found.
    pub fn warnings(&self) -> &[String] {
        &self.model.warnings
    }

    /// Gives the top: the SpaceSystem above every document's root.
    ///
    /// # Returns
    ///
    /// Its handle.
    pub fn top(&self) -> SpaceSystemId {
        SpaceSystemId {
            mission: self.id,
            index: 0,
        }
    }

    /// Gives the key of a SpaceSystem a handle names.
    ///
    /// # Arguments
    ///
    /// * `base` - The handle.
    /// * `what` - What is being looked up, for the error.
    /// * `path` - The path being looked up, for the error.
    ///
    /// # Returns
    ///
    /// The key.
    ///
    /// # Errors
    ///
    /// A LookupError, if the handle is another mission's.
    fn base(
        &self,
        base: SpaceSystemId,
        what: &'static str,
        path: &str,
    ) -> Result<&Key, LookupError> {
        if base.mission != self.id {
            return Err(LookupError {
                what,
                path: path.to_string(),
                tried: Vec::new(),
                reason: Some(
                    "the base SpaceSystem is another mission's".into(),
                ),
            });
        }
        Ok(&self.spaces[base.index])
    }

    /// Gives the `--resolve-open` reading of an issue the mission was
    /// read with, its default if none was given for it.
    ///
    /// # Arguments
    ///
    /// * `tag` - The issue's tag, such as `name-scope`, one of
    ///           [`crate::resolve::ISSUES`] that text read at run time
    ///           reads as the mission does.
    ///
    /// # Returns
    ///
    /// The reading.
    fn reading(&self, tag: &str) -> &'static str {
        self.resolve.get(tag)
    }

    /// Finds the first of the keys a path may name that a table holds.
    ///
    /// # Arguments
    ///
    /// * `base`  - The key of the base SpaceSystem.
    /// * `path`  - The path.
    /// * `what`  - What is looked for, for the error.
    /// * `found` - Gives what a key names, if anything.
    ///
    /// # Returns
    ///
    /// What the first key that names something names.
    ///
    /// # Errors
    ///
    /// A LookupError listing the paths tried, if none names anything.
    fn find<T>(
        &self,
        base: &Key,
        path: &str,
        what: &'static str,
        found: impl Fn(&Key) -> Option<T>,
    ) -> Result<T, LookupError> {
        // From the top, a relative path means what it means as an
        // absolute one.  Otherwise it is looked up as the documents' own
        // references are, under the readings of name-scope (contradictory
        // 29) and path-scope (undefined 91) the mission was read with. An
        // absolute path is a qualified name as tcs-xtce writes one, a
        // root's name first, whatever absolute-path (undefined 101) the
        // mission was read with: it is this interface's own form, not an
        // XTCE reference.
        let p = path.trim();
        let r = if base.is_empty() && !p.starts_with('/') {
            format!("/{p}")
        } else {
            p.to_string()
        };
        let names = self.reading("name-scope");
        let paths = self.reading("path-scope");
        let (tag, tried) =
            match scoped(&r, base, names, paths, "root-named", found) {
                Scoped::Found(t) => return Ok(t),
                Scoped::Refused { tag, tried, .. } => (Some(tag), tried),
                Scoped::Missing(tried) => (None, tried),
            };
        // An unqualified name, or a relative path, found only from a
        // SpaceSystem enclosing the base is refused under the issue's
        // reject, as reading the documents refuses one.
        let reason = tag.map(|tag| {
            let k = tried.last().expect("the key found");
            let (where_, why) = if tag == "name-scope" {
                (
                    format!("the name from {}", qname(base)),
                    format!(
                        "it names {} in an enclosing SpaceSystem, which \
                         one reading looks in and another doesn't \
                         (contradictory 29)",
                        qname(k)
                    ),
                )
            } else {
                (
                    format!("the path from {}", qname(base)),
                    format!(
                        "it names nothing there, but from a SpaceSystem \
                         that encloses it, it names {}; one reading looks \
                         for a relative path from each enclosing \
                         SpaceSystem and another doesn't (undefined 91)",
                        qname(k)
                    ),
                )
            };
            crate::resolve::rejection(tag, &where_, &why)
        });
        Err(LookupError {
            what,
            path: path.to_string(),
            tried: tried.iter().map(|k| qname(k)).collect(),
            reason,
        })
    }

    /// Looks a SpaceSystem up from a base.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path; `/` names the top.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if no SpaceSystem has the path.
    pub fn space_system(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<SpaceSystemId, LookupError> {
        let b = self.base(base, "SpaceSystem", path)?;
        let p = path.trim();
        if p == "/" {
            return Ok(self.top());
        }
        if matches!(p.rsplit('/').next(), Some("." | "..")) {
            // A path that ends at a SpaceSystem it moves to, such as
            // `..`: it is walked from the base, or from the top.
            let mut key = if p.starts_with('/') {
                Key::new()
            } else {
                b.clone()
            };
            for part in p.split('/') {
                match part {
                    "" | "." => {}
                    ".." => {
                        key.pop();
                    }
                    name => key.push(name.to_string()),
                }
            }
            return match self.spaces.iter().position(|s| *s == key) {
                Some(index) => Ok(SpaceSystemId {
                    mission: self.id,
                    index,
                }),
                None => Err(LookupError {
                    what: "SpaceSystem",
                    path: path.to_string(),
                    tried: vec![qname(&key)],
                    reason: None,
                }),
            };
        }
        let index = self.find(b, path, "SpaceSystem", |k| {
            self.spaces.iter().position(|s| s == k)
        })?;
        Ok(SpaceSystemId {
            mission: self.id,
            index,
        })
    }

    /// Looks a node of one kind up from a base.
    ///
    /// # Arguments
    ///
    /// * `base`    - The SpaceSystem the path is relative to.
    /// * `path`    - The path.
    /// * `command` - Whether it is a meta-command rather than a container.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if none has the path, or the one found isn't
    /// supported.
    fn node(
        &self,
        base: SpaceSystemId,
        path: &str,
        command: bool,
    ) -> Result<NodeId, LookupError> {
        let what = if command { "meta-command" } else { "container" };
        let b = self.base(base, what, path)?;
        let index = self.find(b, path, what, |k| {
            // A name a MetaCommandRef gives means the meta-command it
            // imports.
            let k = match command {
                true => self
                    .model
                    .command_refs
                    .iter()
                    .find(|(name, _)| name == k)
                    .map_or(k, |(_, to)| to),
                false => k,
            };
            self.nodes
                .iter()
                .position(|n| n.command == command && !n.message && &n.key == k)
        })?;
        if let Some(e) = &self.nodes[index].node.get(self.plan.recs()).error {
            return Err(LookupError {
                what,
                path: path.to_string(),
                tried: Vec::new(),
                reason: Some(format!(
                    "{} is not supported: {e}",
                    self.nodes[index].path
                )),
            });
        }
        Ok(NodeId {
            mission: self.id,
            index,
        })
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
    /// A LookupError, if no container has the path, or it isn't
    /// supported.
    pub fn container(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<NodeId, LookupError> {
        self.node(base, path, false)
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
    /// A LookupError, if no meta-command has the path, or it isn't
    /// supported.
    pub fn meta_command(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<NodeId, LookupError> {
        self.node(base, path, true)
    }

    /// Finds the slot of a parameter or argument at some steps.
    ///
    /// # Arguments
    ///
    /// * `owner` - The parameter or argument.
    /// * `steps` - The member and index steps into it.
    /// * `what`  - What is looked for, for the error.
    /// * `path`  - The path given, for the error.
    ///
    /// # Returns
    ///
    /// The slot's handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if it has no slots, or none at the steps.
    fn slot(
        &self,
        owner: &Owner,
        steps: &[Step],
        what: &'static str,
        path: &str,
    ) -> Result<SlotId, LookupError> {
        let fail = |reason: String| LookupError {
            what,
            path: path.to_string(),
            tried: Vec::new(),
            reason: Some(reason),
        };
        let slots = owner.slots.as_ref().map_err(|e| fail(e.clone()))?;
        let at_steps = |i: usize| {
            let e = &self.slots[i];
            e.steps == steps || e.alias.as_deref() == Some(steps)
        };
        if let Some(&i) = slots.iter().find(|&&i| at_steps(i)) {
            return Ok(SlotId {
                mission: self.id,
                index: i,
            });
        }
        let at: String = steps.iter().map(step_text).collect();
        if let Some(why) = fixed_why(owner, steps) {
            return Err(fail(why));
        }
        let inside = slots
            .iter()
            .any(|&i| self.slots[i].steps.starts_with(steps));
        Err(fail(if inside {
            format!(
                "{}{at} is an aggregate or array: name one of its members \
                 or elements, or look its slots up",
                owner.key
            )
        } else {
            format!("{} has no member or element {at}", owner.key)
        }))
    }

    /// Finds the slots of a parameter or argument, or of a member or
    /// element of one, at some steps.
    ///
    /// # Arguments
    ///
    /// * `owner` - The parameter or argument.
    /// * `steps` - The member and index steps into it.
    /// * `what`  - What is looked for, for the error.
    /// * `path`  - The path given, for the error.
    ///
    /// # Returns
    ///
    /// The slots.
    ///
    /// # Errors
    ///
    /// A LookupError, if it has no slots, or none at the steps.
    fn slots_at(
        &self,
        owner: &Owner,
        steps: &[Step],
        what: &'static str,
        path: &str,
    ) -> Result<Slots, LookupError> {
        let fail = |reason: String| LookupError {
            what,
            path: path.to_string(),
            tried: Vec::new(),
            reason: Some(reason),
        };
        let slots = owner.slots.as_ref().map_err(|e| fail(e.clone()))?;
        let mut inside = slots
            .iter()
            .copied()
            .filter(|&i| self.slots[i].steps.starts_with(steps));
        let Some(first) = inside.next() else {
            let at: String = steps.iter().map(step_text).collect();
            return Err(fail(fixed_why(owner, steps).unwrap_or_else(|| {
                format!("{} has no member or element {at}", owner.key)
            })));
        };
        // Depth first, so a value's slots are together.
        let last = inside.next_back().unwrap_or(first);
        Ok(Slots {
            mission: self.id,
            first,
            count: last + 1 - first,
        })
    }

    /// Finds the parameter a path names from a base, and the member and
    /// index steps into it.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// The parameter and the steps.
    ///
    /// # Errors
    ///
    /// A LookupError, if no parameter has the path.
    fn parameter_owner(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<(&Owner, Vec<Step>), LookupError> {
        let b = self.base(base, "parameter", path)?;
        let (head, steps) = member_path(path).map_err(|e| LookupError {
            what: "parameter",
            path: path.to_string(),
            tried: Vec::new(),
            reason: Some(e.marked()),
        })?;
        let owner = self
            .find(b, &head, "parameter", |k| {
                let key = qname(k);
                self.params.iter().find(|p| p.key == key)
            })
            .map_err(|e| LookupError {
                path: path.to_string(),
                ..e
            })?;
        Ok((owner, steps))
    }

    /// Looks the slots of a parameter, or of a member or element of one,
    /// up from a base: a scalar's one, or all of an aggregate's or
    /// array's.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path, which may end in member and index steps, such as
    ///            `Attitude` or `Probes[1]`.
    ///
    /// # Returns
    ///
    /// The slots.
    ///
    /// # Errors
    ///
    /// A LookupError, if no parameter has the path, or it has no such
    /// member or element.
    pub fn parameter_slots(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<Slots, LookupError> {
        let (owner, steps) = self.parameter_owner(base, path)?;
        self.slots_at(owner, &steps, "parameter", path)
    }

    /// Finds the argument of a meta-command a name gives, and the member
    /// and index steps into it.
    ///
    /// # Arguments
    ///
    /// * `cmd`  - The meta-command.
    /// * `name` - The name.
    ///
    /// # Returns
    ///
    /// The argument and the steps.
    ///
    /// # Errors
    ///
    /// A LookupError, if the meta-command has no such argument.
    fn argument_owner(
        &self,
        cmd: NodeId,
        name: &str,
    ) -> Result<(&Owner, Vec<Step>), LookupError> {
        let n = self.node_entry(cmd, "argument", name)?;
        let fail = |reason: String| LookupError {
            what: "argument",
            path: name.to_string(),
            tried: Vec::new(),
            reason: Some(reason),
        };
        if !n.command {
            return Err(fail(format!(
                "{} is a container, not a meta-command",
                n.path
            )));
        }
        let (head, steps) = member_path(name).map_err(|e| fail(e.marked()))?;
        let Some((_, akey)) = n.args.iter().find(|a| a.0 == head) else {
            return Err(fail(format!("{} has no argument {head}", n.path)));
        };
        let owner = self.args.iter().find(|o| &o.key == akey).unwrap();
        Ok((owner, steps))
    }

    /// Looks the slots of an argument of a meta-command, or of a member or
    /// element of one, up, as [`Mission::argument`] does.
    ///
    /// # Arguments
    ///
    /// * `cmd`  - The meta-command.
    /// * `name` - The argument's name, which may end in member and index
    ///            steps.
    ///
    /// # Returns
    ///
    /// The slots.
    ///
    /// # Errors
    ///
    /// A LookupError, if the meta-command has no such argument, member or
    /// element.
    pub fn argument_slots(
        &self,
        cmd: NodeId,
        name: &str,
    ) -> Result<Slots, LookupError> {
        let (owner, steps) = self.argument_owner(cmd, name)?;
        self.slots_at(owner, &steps, "argument", name)
    }

    /// Finds the parameter or argument an entry name of a node gives, and
    /// the member and index steps into it.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `name` - The name.
    ///
    /// # Returns
    ///
    /// The parameter or argument and the steps, or `None` for a
    /// meta-command's argument, which [`Mission::argument_owner`] finds.
    ///
    /// # Errors
    ///
    /// A LookupError, if the node holds no such value.
    fn entry_owner(
        &self,
        node: NodeId,
        name: &str,
    ) -> Result<Option<(&Owner, Vec<Step>)>, LookupError> {
        let n = self.node_entry(node, "entry", name)?;
        let fail = |reason: String| LookupError {
            what: "entry",
            path: name.to_string(),
            tried: Vec::new(),
            reason: Some(reason),
        };
        let (held, steps) = match self.copy_named(node.index, name) {
            // A copy of an included value, by its name through the
            // includes.
            Some((held, rest)) => {
                let (_, steps) = member_path(&format!("_{rest}"))
                    .map_err(|e| fail(e.marked()))?;
                (Some(held), steps)
            }
            None => {
                let (head, steps) =
                    member_path(name).map_err(|e| fail(e.marked()))?;
                // By its name alone, the first copy of an included value;
                // the packet's own value before a parameter an
                // alternative, such as an IndirectParameterRefEntry's
                // choice, holds, which the packet holds only when it is
                // chosen.
                let recs = &self.model.recs;
                let scope = n.node.scope(recs);
                let chosen = crate::compile::mission::chosen_locals(
                    &n.node.packet_items(recs),
                    recs,
                );
                let named = |l: &&Shared<crate::model::Local>| {
                    let l = l.get(recs);
                    l.name == head && !self.copy_names.later.contains(&l.id)
                };
                let own = |l: &&Shared<crate::model::Local>| {
                    !chosen.iter().any(|c| c.same(l))
                };
                let held = scope
                    .iter()
                    .rev()
                    .filter(own)
                    .find(named)
                    .or_else(|| scope.iter().rev().find(named))
                    .map(|l| (l.get(recs).id, l.get(recs).key.clone()));
                if held.is_none() && !n.command {
                    return Err(fail(format!("{} holds no {head}", n.path)));
                }
                (held, steps)
            }
        };
        // An entry with slots of its own, of its shape, rather than its
        // parameter's or argument's.
        let owner = match held {
            Some((id, k)) => match self.entry_by_id.get(&id) {
                Some(&e) => Some(&self.entries[e]),
                None => self
                    .params
                    .iter()
                    .chain(self.args.iter())
                    .find(|o| o.key == k),
            },
            None => None,
        };
        match owner {
            Some(o) => Ok(Some((o, steps))),
            None if n.command => Ok(None),
            None => Err(fail(format!("{} holds no {name}", n.path))),
        }
    }

    /// Finds the copy of an included value that the start of a name
    /// names through the includes, such as `LimitsContainer[1].Lo`.
    ///
    /// # Arguments
    ///
    /// * `node` - The node's place.
    /// * `name` - The name, which may go on in member and index steps.
    ///
    /// # Returns
    ///
    /// The copy's Local's number and key, and the rest of the name; the
    /// longest such start wins. `None` if no start names a copy.
    fn copy_named<'n>(
        &self,
        node: usize,
        name: &'n str,
    ) -> Option<((i64, String), &'n str)> {
        longest_start(&self.copy_names.names, node, name)
            .map(|(held, rest)| (held.clone(), rest))
    }

    /// Says why a lookup failed when its name starts with that of a copy
    /// whose name clashes with a value's of its node.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    /// * `e`    - The lookup's error, which this changes.
    ///
    /// # Returns
    ///
    /// The error.
    fn clash_why(&self, node: NodeId, mut e: LookupError) -> LookupError {
        if node.mission == self.id {
            let held = &self.copy_names.clashes;
            if let Some((why, _)) = longest_start(held, node.index, &e.path) {
                e.reason = Some(why.clone());
            }
        }
        e
    }

    /// Looks the slots of an entry of a container or meta-command, or of a
    /// member or element of one, up, as [`Mission::entry`] does: an
    /// entry of another shape than its parameter or argument has slots
    /// of its own.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `name` - The name, which may end in member and index steps.
    ///
    /// # Returns
    ///
    /// The slots.
    ///
    /// # Errors
    ///
    /// A LookupError, if the node holds no such value, member or element.
    pub fn entry_slots(
        &self,
        node: NodeId,
        name: &str,
    ) -> Result<Slots, LookupError> {
        match self.entry_owner(node, name)? {
            Some((o, steps)) => self.slots_at(o, &steps, "entry", name),
            None => self
                .argument_slots(node, name)
                .map_err(|e| LookupError { what: "entry", ..e }),
        }
        .map_err(|e| self.clash_why(node, e))
    }

    /// Looks a parameter, or a member or element of one, up from a base.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path, which may end in member and index steps, such as
    ///            `Attitude.q[2]`.
    ///
    /// # Returns
    ///
    /// The slot's handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if no parameter has the path, or it names an
    /// aggregate or array rather than a scalar, or a member or element it
    /// doesn't have.
    pub fn parameter(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<SlotId, LookupError> {
        let (owner, steps) = self.parameter_owner(base, path)?;
        self.slot(owner, &steps, "parameter", path)
    }

    /// Gives the entry of a node a handle names.
    ///
    /// # Arguments
    ///
    /// * `node` - The handle.
    /// * `what` - What is looked for, for the error.
    /// * `name` - The name looked for, for the error.
    ///
    /// # Returns
    ///
    /// The entry.
    ///
    /// # Errors
    ///
    /// A LookupError, if the handle is another mission's.
    fn node_entry(
        &self,
        node: NodeId,
        what: &'static str,
        name: &str,
    ) -> Result<&NodeEntry, LookupError> {
        if node.mission != self.id {
            return Err(LookupError {
                what,
                path: name.to_string(),
                tried: Vec::new(),
                reason: Some("the node is another mission's".into()),
            });
        }
        Ok(&self.nodes[node.index])
    }

    /// Looks an argument of a meta-command up: one of its own or its
    /// bases', or a member or element of one.
    ///
    /// # Arguments
    ///
    /// * `cmd`  - The meta-command.
    /// * `name` - The argument's name, which may end in member and index
    ///            steps.
    ///
    /// # Returns
    ///
    /// The slot's handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if the meta-command has no such argument, or it
    /// names an aggregate or array rather than a scalar.
    pub fn argument(
        &self,
        cmd: NodeId,
        name: &str,
    ) -> Result<SlotId, LookupError> {
        let (owner, steps) = self.argument_owner(cmd, name)?;
        self.slot(owner, &steps, "argument", name)
    }

    /// Looks an entry of a container or meta-command up: a parameter or
    /// argument its entry list, or one of its bases', holds, by the name
    /// the parameter or argument has, or a member or element of one; or,
    /// for a meta-command, any of its arguments. An entry of another
    /// shape than its parameter or argument -- a repeated entry, or an
    /// ArrayParameterRefEntry that holds only some of the elements -- has
    /// slots of its own, of its shape, apart from the parameter's or
    /// argument's. An ArrayArgumentRefEntry that holds only some of the
    /// elements has none: its elements are the argument's, by the indexes
    /// of the argument's type, as the argument is what a program gives a
    /// command.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `name` - The name, which may end in member and index steps.
    ///
    /// # Returns
    ///
    /// The slot's handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if the node holds no such value, or it names an
    /// aggregate or array rather than a scalar.
    pub fn entry(
        &self,
        node: NodeId,
        name: &str,
    ) -> Result<SlotId, LookupError> {
        match self.entry_owner(node, name)? {
            Some((o, steps)) => self.slot(o, &steps, "entry", name),
            None => self
                .argument(node, name)
                .map_err(|e| LookupError { what: "entry", ..e }),
        }
        .map_err(|e| self.clash_why(node, e))
    }

    /// Gives the absolute path of a SpaceSystem.
    ///
    /// # Arguments
    ///
    /// * `ss` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The path; `/` for the top.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn path_of_space_system(&self, ss: SpaceSystemId) -> String {
        assert_eq!(ss.mission, self.id, "a SpaceSystemId of another mission");
        if ss.index == 0 {
            "/".into()
        } else {
            qname(&self.spaces[ss.index])
        }
    }

    /// Gives the absolute path of a container or meta-command.
    ///
    /// # Arguments
    ///
    /// * `node` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The path.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn path_of_node(&self, node: NodeId) -> &str {
        assert_eq!(node.mission, self.id, "a NodeId of another mission");
        &self.nodes[node.index].path
    }

    /// Gives the absolute path of a slot: its parameter's, or for an
    /// argument its meta-command's, `#` and its name, then its member and
    /// index steps.
    ///
    /// # Arguments
    ///
    /// * `slot` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The path.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn path_of_slot(&self, slot: SlotId) -> &str {
        assert_eq!(slot.mission, self.id, "a SlotId of another mission");
        &self.slots[slot.index].path
    }

    /// Gives the type of a slot.
    ///
    /// # Arguments
    ///
    /// * `slot` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn slot_type(&self, slot: SlotId) -> Type {
        assert_eq!(slot.mission, self.id, "a SlotId of another mission");
        self.type_of(TypeId {
            mission: self.id,
            index: self.slot_type_index[slot.index],
        })
    }

    /// Looks a ParameterType up from a base, by its own path, as
    /// [`Mission::parameter`] looks a parameter up: one the documents
    /// define, whether or not a parameter has it.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path, such as `/Demo/ModeType` or `ModeType`.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Errors
    ///
    /// A LookupError, if no ParameterType has the path, or the one that
    /// has it can't be resolved.
    pub fn parameter_type(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<Type, LookupError> {
        self.named_type(&self.ptypes, "parameter type", base, path)
    }

    /// Looks an ArgumentType up from a base, by its own path, as
    /// [`Mission::parameter_type`] looks a ParameterType up: one the
    /// documents define, whether or not an argument has it.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The path, such as `/Demo/LevelArgType` or
    ///            `LevelArgType`.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Errors
    ///
    /// A LookupError, if no ArgumentType has the path, or the one that
    /// has it can't be resolved.
    pub fn argument_type(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<Type, LookupError> {
        self.named_type(&self.atypes, "argument type", base, path)
    }

    /// Looks a type up from a base in one of the lists of types by name,
    /// for [`Mission::parameter_type`] and [`Mission::argument_type`].
    ///
    /// # Arguments
    ///
    /// * `list` - The types: each one's qualified name, and its place in
    ///            `types` or why it couldn't be resolved.
    /// * `what` - What the list holds, such as `parameter type`, for a
    ///            LookupError.
    /// * `base` - The SpaceSystem the path is relative to.
    /// * `path` - The type's path.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Errors
    ///
    /// A LookupError, if no type in the list has the path, or the one that
    /// has it can't be resolved.
    fn named_type(
        &self,
        list: &[(String, std::result::Result<usize, String>)],
        what: &'static str,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<Type, LookupError> {
        let b = self.base(base, what, path)?;
        let (name, got) = self.find(b, path, what, |k| {
            let key = qname(k);
            list.iter().find(|p| p.0 == key)
        })?;
        match got {
            Ok(index) => Ok(self.type_of(TypeId {
                mission: self.id,
                index: *index,
            })),
            Err(e) => Err(LookupError {
                what,
                path: name.clone(),
                tried: Vec::new(),
                reason: Some(e.clone()),
            }),
        }
    }

    /// Gives how many scalar values a value of a type is: 1 for a scalar,
    /// an aggregate's members, nested ones flattened depth-first, and an
    /// array's elements.
    ///
    /// # Arguments
    ///
    /// * `ty` - The type, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The number, or `None` if an array in the type has no fixed size.
    ///
    /// # Panics
    ///
    /// If the type is another mission's.
    pub fn value_count(&self, ty: &Type) -> Option<usize> {
        self.value_types(ty).map(|v| v.len())
    }

    /// Lists the scalar values a value of a type is, in the order
    /// [`Mission::encode`] takes them and [`Mission::decode`] gives them.
    ///
    /// # Arguments
    ///
    /// * `ty` - The type, which must be this mission's.
    ///
    /// # Returns
    ///
    /// Each one's path within the value, such as `Att.x` or `[2]`, empty
    /// for a scalar type, and its type; `None` if an array in the type has
    /// no fixed size.
    ///
    /// # Panics
    ///
    /// If the type is another mission's.
    pub fn value_types(&self, ty: &Type) -> Option<Vec<(String, Type)>> {
        assert_eq!(ty.id.mission, self.id, "a Type of another mission");
        let mut out = Vec::new();
        values::scalars("", &ty.vt, &mut out)?;
        Some(
            out.into_iter()
                .map(|(p, vt)| {
                    let index = *self
                        .type_index
                        .get(&(Arc::as_ptr(&vt) as usize))
                        .expect("every scalar's type is in the list");
                    let id = TypeId {
                        mission: self.id,
                        index,
                    };
                    (p, Type { id, vt })
                })
                .collect(),
        )
    }

    /// Gives the most bytes a value of a type encodes into: its most bits,
    /// rounded up to whole bytes.
    ///
    /// # Arguments
    ///
    /// * `ty` - The type.
    ///
    /// # Returns
    ///
    /// The bytes, or `None` if nothing bounds them.
    pub fn max_encoded_bytes(&self, ty: &Type) -> Option<usize> {
        values::most_bits(&ty.vt).map(|b| ((b + 7) / 8).max(0) as usize)
    }

    /// Makes storage for encoding and decoding values of a type, once, so
    /// that [`Mission::encode`] and [`Mission::decode`] don't allocate.
    ///
    /// # Arguments
    ///
    /// * `ty` - The type, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The storage.
    ///
    /// # Panics
    ///
    /// If the type is another mission's.
    pub fn value_space(&self, ty: &Type) -> ValueSpace {
        assert_eq!(ty.id.mission, self.id, "a Type of another mission");
        ValueSpace::new(self.id, ty.id.index, &ty.vt, &self.plan)
    }

    /// Encodes a value of a type, outside any container, as a container
    /// packs a field of the type: its scalars checked as setting a slot
    /// checks them, then written bit after bit, padded with zero bits at
    /// the end to whole bytes. It doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `ty`     - The type.
    /// * `values` - Its scalars, in the order [`Mission::value_types`] lists
    ///              them.
    /// * `space`  - Storage [`Mission::value_space`] made for the type.
    /// * `out`    - Where the bytes go.
    ///
    /// # Returns
    ///
    /// How many bytes were written.
    ///
    /// # Errors
    ///
    /// Count, for the wrong number of values; Kind or OutOfRange, as
    /// [`Store::set`] gives; Short, if `out` is too small; Encode, if the
    /// runtime can't encode the value, as one whose size another value
    /// gives; Foreign, for another mission's type, or storage made for
    /// another type.
    pub fn encode(
        &self,
        ty: &Type,
        values: &[Datum<'_>],
        space: &mut ValueSpace,
        out: &mut [u8],
    ) -> std::result::Result<usize, SetError> {
        if ty.id.mission != self.id
            || space.mission != self.id
            || space.ty != ty.id.index
        {
            return Err(SetError::Foreign);
        }
        self.encode_from(ty, values.len(), &mut |i| Ok(values[i]), space, out)
    }

    /// Encodes a value of a type as [`Mission::encode`] does, taking its
    /// scalars one at a time from a function, for an interface that holds
    /// them another way, as C does. Once `count` matches the type's,
    /// `value` is asked for each scalar exactly once, in order, from place
    /// 0, until it gives an error or the last is given; a caller may rely
    /// on that.
    ///
    /// # Arguments
    ///
    /// * `ty`    - The type.
    /// * `count` - How many scalars are given.
    /// * `value` - Gives each scalar by its place, or an error to give back.
    /// * `space` - Storage [`Mission::value_space`] made for the type.
    /// * `out`   - Where the bytes go.
    ///
    /// # Returns
    ///
    /// How many bytes were written.
    ///
    /// # Errors
    ///
    /// As [`Mission::encode`]'s, or the function's.
    pub fn encode_from<'v>(
        &self,
        ty: &Type,
        count: usize,
        value: &mut dyn FnMut(
            usize,
        )
            -> std::result::Result<Datum<'v>, SetError>,
        space: &mut ValueSpace,
        out: &mut [u8],
    ) -> std::result::Result<usize, SetError> {
        if ty.id.mission != self.id
            || space.mission != self.id
            || space.ty != ty.id.index
        {
            return Err(SetError::Foreign);
        }
        values::encode(&ty.vt, count, value, space, &self.plan, out)
    }

    /// Decodes a value of a type, outside any container, as unpacking
    /// decodes a field of the type. It doesn't allocate: strings and
    /// binary values are kept in the storage, which the scalars borrow.
    ///
    /// # Arguments
    ///
    /// * `ty`    - The type.
    /// * `bytes` - The bytes, the value first.
    /// * `space` - Storage [`Mission::value_space`] made for the type.
    /// * `out`   - Where the scalars go, as many as
    ///             [`Mission::value_count`] gives, in its order.
    ///
    /// # Returns
    ///
    /// How many bytes the value took, its last one counted whole.
    ///
    /// # Errors
    ///
    /// Packet, if the bytes don't decode as the type, or `out` isn't the
    /// type's number of values; Foreign, for another mission's type, or
    /// storage made for another type; Unsupported, for a type whose size
    /// or count another value gives, which a value decoded alone doesn't
    /// have.
    pub fn decode<'s>(
        &self,
        ty: &Type,
        bytes: &[u8],
        space: &'s mut ValueSpace,
        out: &mut [Datum<'s>],
    ) -> std::result::Result<usize, RunError> {
        if ty.id.mission != self.id
            || space.mission != self.id
            || space.ty != ty.id.index
        {
            return Err(RunError::Foreign);
        }
        let want = out.len();
        let mut room = true;
        let mut each = |i: usize, d, _: Option<&str>| match out.get_mut(i) {
            Some(o) => *o = d,
            None => room = false,
        };
        let (used, n) = self.decode_each(ty, bytes, space, &mut each)?;
        if !room || n != want {
            return Err(values::wrong_count(self.plan.name_id(&ty.vt.key)));
        }
        Ok(used)
    }

    /// Decodes a value of a type as [`Mission::decode`] does, giving its
    /// scalars one at a time to a function, for an interface that holds
    /// them another way, as C does.
    ///
    /// # Arguments
    ///
    /// * `ty`    - The type.
    /// * `bytes` - The bytes, the value first.
    /// * `space` - Storage [`Mission::value_space`] made for the type.
    /// * `each`  - Given each scalar's place and value, in the order
    ///             [`Mission::value_types`] lists them, and, for an
    ///             enumeration, its value's label, as [`Type::label`]
    ///             gives it.
    ///
    /// # Returns
    ///
    /// How many bytes the value took, its last one counted whole, and how
    /// many scalars it has.
    ///
    /// # Errors
    ///
    /// Packet, if the bytes don't decode as the type; Foreign, for another
    /// mission's type, or storage made for another type; Unsupported, as
    /// [`Mission::decode`] gives it.
    pub fn decode_each<'s>(
        &self,
        ty: &Type,
        bytes: &[u8],
        space: &'s mut ValueSpace,
        each: &mut dyn FnMut(usize, Datum<'s>, Option<&str>),
    ) -> std::result::Result<(usize, usize), RunError> {
        if ty.id.mission != self.id
            || space.mission != self.id
            || space.ty != ty.id.index
        {
            return Err(RunError::Foreign);
        }
        if let Some(w) = self.alone[ty.id.index] {
            return Err(RunError::Unsupported(w));
        }
        let field = self.plan.name_id(&ty.vt.key);
        values::decode(&ty.vt, field, bytes, space, &self.plan, each)
    }

    /// Gives the type a handle stands for.
    ///
    /// # Arguments
    ///
    /// * `ty` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn type_of(&self, ty: TypeId) -> Type {
        assert_eq!(ty.mission, self.id, "a TypeId of another mission");
        Type {
            id: ty,
            vt: self.types[ty.index].clone(),
        }
    }

    /// Says whether a container or meta-command is abstract: whether it is
    /// only ever the base of others, and so is unpacked by classifying a
    /// packet as one of them. Under `--resolve-open abstract-packet:pack`
    /// none is, as each is a packet of its own entries.
    ///
    /// # Arguments
    ///
    /// * `node` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// Whether it is.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn is_abstract(&self, node: NodeId) -> bool {
        assert_eq!(node.mission, self.id, "a NodeId of another mission");
        self.nodes[node.index].node.get(self.plan.recs()).abstract_
    }

    /// Gives the most bytes a packet of a concrete container or
    /// meta-command takes.
    ///
    /// # Arguments
    ///
    /// * `node` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The bytes, or `None` for an abstract node.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn max_bytes(&self, node: NodeId) -> Option<usize> {
        assert_eq!(node.mission, self.id, "a NodeId of another mission");
        let n = self.nodes[node.index].node.get(self.plan.recs());
        (!n.abstract_).then_some(n.max_bytes as usize)
    }

    /// Gives a meta-command's significances in force, as data, as the
    /// Element Description's Table 4-20 gives them: first its
    /// DefaultSignificance, else its nearest base's (a base's that its
    /// own overrides isn't given), then every ContextSignificance, its
    /// own and then each base's in turn; each is marked with the
    /// meta-command that gives it. Which holds is the application's to
    /// decide; [`Mission::default_significance`] gives the default.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The significances; none for a container.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn significance(&self, node: NodeId) -> &[Significance] {
        &self.command_data(node).significance
    }

    /// Gives the significance a meta-command has when no context's holds:
    /// its own DefaultSignificance, else its nearest base's, as the
    /// Element Description's Table 4-20 says (incomplete 27);
    /// [`Mission::significance`] gives every significance in force, its
    /// contexts' too.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The significance, or `None` if neither it nor a base gives one.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn default_significance(&self, node: NodeId) -> Option<&Significance> {
        self.significance(node).iter().find(|s| s.context.is_none())
    }

    /// Gives the significances a meta-command has when no context's holds:
    /// at most one, the one [`Mission::default_significance`] gives, as
    /// the Element Description's Table 4-20 settles inheritance
    /// (incomplete 27). It stays for programs written when `--resolve-open
    /// significance-inheritance:additive` could give more than one. It
    /// doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The significances, in the order of [`Mission::significance`]; none
    /// for a container or a meta-command that has none.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn default_significances(
        &self,
        node: NodeId,
    ) -> impl Iterator<Item = &Significance> {
        self.default_significance(node).into_iter()
    }

    /// Gives a meta-command's verifiers, as data: its bases' combined with
    /// its own as `--resolve-open verifier-inheritance` reads them, in the
    /// schema's order of stages. Evaluating them is the application's.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The verifiers; none for a container.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn verifiers(&self, node: NodeId) -> &[Verifier] {
        &self.command_data(node).verifiers
    }

    /// Gives a meta-command's transmission constraints, as data: its own
    /// and its bases', in the order `--resolve-open sending-inheritance`
    /// reads (contradictory 90). Checking them before sending the command
    /// is the application's.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The constraints; none for a container.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn constraints(&self, node: NodeId) -> &[Constraint] {
        &self.command_data(node).constraints
    }

    /// Gives a meta-command's Interlock, as data: its own, or its nearest
    /// base's (undefined 57). Holding back the next command is the
    /// application's.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The Interlock, if it or a base gives one.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn interlock(&self, node: NodeId) -> Option<&Interlock> {
        self.command_data(node).interlock.as_ref()
    }

    /// Gives a meta-command's parameters to set, as data: its bases'
    /// combined with its own as `--resolve-open
    /// parameter-to-set-inheritance` reads them (contradictory 75).
    /// Setting them is the application's.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The parameters to set; none for a container.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn parameters_to_set(&self, node: NodeId) -> &[ParameterToSet] {
        &self.command_data(node).to_set
    }

    /// Gives the parameters whose alarms a meta-command suspends, as data:
    /// its own first, each replacing a base's for the same parameter, as
    /// the Element Description's Table 4-20 says (undefined 57).
    /// Suspending them is the application's.
    ///
    /// # Arguments
    ///
    /// * `node` - The meta-command's handle, which must be this
    ///            mission's.
    ///
    /// # Returns
    ///
    /// The suspensions; none for a container.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn alarm_suspensions(&self, node: NodeId) -> &[AlarmSuspension] {
        &self.command_data(node).suspensions
    }

    /// Finds a BlockMetaCommand by its path, as
    /// [`Mission::meta_command`] finds a meta-command.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem a relative path starts from.
    /// * `path` - The block's path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// If no block has that path, or the base is another mission's.
    pub fn block(
        &self,
        base: SpaceSystemId,
        path: &str,
    ) -> Result<BlockId, LookupError> {
        let what = "BlockMetaCommand";
        let b = self.base(base, what, path)?;
        let index = self.find(b, path, what, |k| {
            self.model.blocks.iter().position(|bl| &bl.key == k)
        })?;
        Ok(BlockId {
            mission: self.id,
            index,
        })
    }

    /// Gives a BlockMetaCommand's path.
    ///
    /// # Arguments
    ///
    /// * `block` - The block's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// Its path, from the top SpaceSystem, such as `/Sat/Valve`, kept
    /// since the mission was read, so nothing is allocated.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn block_path(&self, block: BlockId) -> &str {
        &self.block_data(block).path
    }

    /// Gives a BlockMetaCommand's steps, as data: each meta-command to
    /// send, in order, with the argument values the step gives it.
    /// Sending them is the application's.
    ///
    /// # Arguments
    ///
    /// * `block` - The block's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The steps.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn block_steps(&self, block: BlockId) -> &[BlockStep] {
        &self.block_data(block).steps
    }

    /// Gives the meta-command a step of a BlockMetaCommand sends.
    ///
    /// # Arguments
    ///
    /// * `block` - The block's handle, which must be this mission's.
    /// * `step`  - The step's place, from 0.
    ///
    /// # Returns
    ///
    /// The meta-command's handle.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's or the block has no such step.
    pub fn block_step_command(&self, block: BlockId, step: usize) -> NodeId {
        let key = &self.block_data(block).steps[step].command;
        // Each step's meta-command was checked as supported when the
        // mission was read, so it is among the nodes.
        let index = self
            .nodes
            .iter()
            .position(|n| n.command && !n.message && &n.key == key)
            .expect("a block step's meta-command is a node");
        NodeId {
            mission: self.id,
            index,
        }
    }

    /// Packs a BlockMetaCommand's packets, as `--resolve-open
    /// block-packets` reads a block (ambiguous 110): under `per-step`, one
    /// for each step, in order; under `joined`, one holding each step's
    /// packet after the one before, with nothing between them. A block of
    /// more than one step is refused when the mission is read under
    /// `reject`, and one of a single step is its step's packet under each.
    ///
    /// Each step is packed from a fresh store: its arguments with the
    /// step's values, read from their text as [`Mission::set_field_text`]
    /// reads them, and the others with what [`Mission::store`] and the
    /// meta-command give them. A step that gives an argument an
    /// ArgumentAssignment fixes another value, as `--resolve-open
    /// block-step-override:step` allows (undefined 60), sends the step's
    /// value: the assignment is waived for that step, which [`Mission::pack`]
    /// of the meta-command never does.
    ///
    /// Packing a block allocates; it is for tools, not for programs that
    /// mustn't allocate.
    ///
    /// # Arguments
    ///
    /// * `block` - The block's handle, which must be this mission's.
    /// * `f`     - Called with each packet, in the order it is to be sent.
    ///             Nothing is called if a step can't be packed.
    ///
    /// # Errors
    ///
    /// The step that couldn't be packed, from 0, and why.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn pack_block(
        &self,
        block: BlockId,
        mut f: impl FnMut(&[u8]),
    ) -> Result<(), BlockError> {
        let steps = self.block_steps(block);
        let mut packets: Vec<Vec<u8>> = Vec::with_capacity(steps.len());
        let mut out = crate::buffer::Buffer::new();
        for (i, step) in steps.iter().enumerate() {
            let fail = |error| BlockError {
                step: i,
                error: Box::new(error),
            };
            let node = self.block_step_command(block, i);
            let mut store = self.store();
            let (waived, runs) = self.step_waivers(node, &step.arguments);
            self.fill_waived(node, &runs, &mut store);
            for (argument, (name, text)) in step.arguments.iter().enumerate() {
                self.set_field_text(
                    &mut store,
                    node,
                    name,
                    Form::Engineering,
                    text,
                )
                .map_err(|error| fail(BlockFault::Value { argument, error }))?;
            }
            let bytes = self
                .pack_waiving(node, &store, None, &mut out, &waived)
                .map_err(|e| fail(BlockFault::Run(e)))?;
            packets.push(bytes.to_vec());
        }
        if self.resolve.get("block-packets") == "joined" {
            f(&packets.concat());
        } else {
            for p in &packets {
                f(p);
            }
        }
        Ok(())
    }

    /// Lists the ArgumentAssignments a block's step overrides, which
    /// packing the step waives: those of the meta-command and its bases
    /// that fix an argument the step gives a value, as `--resolve-open
    /// block-step-override:step` allows (undefined 60); a mission read
    /// under its `reject` has none.
    ///
    /// # Arguments
    ///
    /// * `node`      - The step's meta-command.
    /// * `arguments` - The step's arguments, by name, with their values.
    ///
    /// # Returns
    ///
    /// The waivers, for [`Mission::pack_waiving`], and the slots of each
    /// argument they leave as the step's store holds it, as its first slot
    /// and how many, for [`Mission::fill_waived`].
    pub(crate) fn step_waivers(
        &self,
        node: NodeId,
        arguments: &[(String, String)],
    ) -> (Vec<interp::Waiver>, Vec<(usize, usize)>) {
        let recs = self.plan.recs();
        // The slots the step's values go to; reading the mission checked
        // each name.
        let given: Vec<usize> = arguments
            .iter()
            .filter_map(|(name, _)| self.entry_slots(node, name).ok())
            .flat_map(|s| s.iter().map(|x| x.index).collect::<Vec<_>>())
            .collect();
        let n = &self.nodes[node.index].node;
        let terms = n
            .chain(recs)
            .iter()
            .flat_map(|m| m.get(recs).criteria.clone())
            .chain(n.get(recs).own_criteria.clone())
            .collect::<Vec<_>>();
        let mut out: Vec<interp::Waiver> = Vec::new();
        let mut runs: Vec<(usize, usize)> = Vec::new();
        // An assignment to parts of an argument is an AllOf of a
        // comparison for each part: each part the step gives is waived
        // alone.
        for c in terms.iter().flat_map(|t| t.all_criteria(recs)) {
            if !self.all_assignment_criteria.contains(&c.index()) {
                continue;
            }
            let cr = c.get(recs);
            let l = cr.local.get(recs);
            let Some((first, count)) = self.slot_run(l) else {
                continue;
            };
            // The slots the comparison reads: the part's, or all the
            // argument's.
            let (from, n) = if cr.path.is_empty() {
                (first, count)
            } else {
                match api::slot_offset(l.vt(), &cr.path) {
                    Some(at) => (first + at, 1),
                    None => continue,
                }
            };
            let Some(&slot) =
                given.iter().find(|s| (from..from + n).contains(*s))
            else {
                continue;
            };
            let w = interp::Waiver {
                criterion: c.index(),
                local: l.id,
                slot: if n == count { first } else { slot },
            };
            if !out.contains(&w) {
                out.push(w);
            }
            if !runs.contains(&(first, count)) {
                runs.push((first, count));
            }
        }
        (out, runs)
    }

    /// Gives a block's step's store the values its meta-command's
    /// ArgumentAssignments fix for the arguments a step overrides part of,
    /// which packing then leaves as the store holds them: the parts the
    /// step doesn't give keep the values assigned (undefined 60).
    ///
    /// # Arguments
    ///
    /// * `node`  - The step's meta-command.
    /// * `runs`  - The slots of each argument packing leaves as the store
    ///             holds it, as [`Mission::step_waivers`] gives them.
    /// * `store` - The step's store, before its values are set.
    fn fill_waived(
        &self,
        node: NodeId,
        runs: &[(usize, usize)],
        store: &mut Store,
    ) {
        for &(first, count) in runs {
            for (slot, want, _) in &self.fixed_checks[node.index] {
                if (first..first + count).contains(slot) {
                    store.put_fixed(*slot, want);
                }
            }
        }
    }

    /// Gives a block's model, after checking its handle.
    ///
    /// # Arguments
    ///
    /// * `block` - The block's handle.
    ///
    /// # Returns
    ///
    /// The block.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    fn block_data(&self, block: BlockId) -> &crate::model::Block {
        assert_eq!(block.mission, self.id, "a BlockId of another mission");
        &self.model.blocks[block.index]
    }

    /// Gives the model of a meta-command or container, for the accessors
    /// of what a meta-command gives as data.
    ///
    /// # Arguments
    ///
    /// * `node` - Its handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// Its model node.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    fn command_data(&self, node: NodeId) -> &crate::model::Node {
        assert_eq!(node.mission, self.id, "a NodeId of another mission");
        self.nodes[node.index].node.get(self.plan.recs())
    }

    /// Gives a handle as numbers, for an interface to another language
    /// that holds handles as plain data.
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// Its mission's number and its place.
    pub fn space_system_raw(h: SpaceSystemId) -> (u64, usize) {
        (h.mission, h.index)
    }

    /// Gives a handle as numbers (see [`Mission::space_system_raw`]).
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// Its mission's number and its place.
    pub fn node_raw(h: NodeId) -> (u64, usize) {
        (h.mission, h.index)
    }

    /// Gives a handle as numbers (see [`Mission::space_system_raw`]).
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// Its mission's number and its place.
    pub fn block_raw(h: BlockId) -> (u64, usize) {
        (h.mission, h.index)
    }

    /// Gives a handle as numbers (see [`Mission::space_system_raw`]).
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// Its mission's number and its place.
    pub fn slot_raw(h: SlotId) -> (u64, usize) {
        (h.mission, h.index)
    }

    /// Gives a run of slots as numbers (see
    /// [`Mission::space_system_raw`]).
    ///
    /// # Arguments
    ///
    /// * `h` - The slots.
    ///
    /// # Returns
    ///
    /// Their mission's number, the first one's place and how many.
    pub fn slots_raw(h: Slots) -> (u64, usize, usize) {
        (h.mission, h.first, h.count)
    }

    /// Gives a handle as numbers (see [`Mission::space_system_raw`]).
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// Its mission's number and its place.
    pub fn type_raw(h: TypeId) -> (u64, usize) {
        (h.mission, h.index)
    }

    /// Makes a handle of this mission from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `index`   - Its place.
    ///
    /// # Returns
    ///
    /// The handle, or `None` if the numbers aren't one of this mission's.
    pub fn space_system_from_raw(
        &self,
        mission: u64,
        index: usize,
    ) -> Option<SpaceSystemId> {
        (mission == self.id && index < self.spaces.len())
            .then_some(SpaceSystemId { mission, index })
    }

    /// Makes a handle of this mission from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `index`   - Its place.
    ///
    /// # Returns
    ///
    /// The handle, or `None` if the numbers aren't one of this mission's.
    pub fn node_from_raw(&self, mission: u64, index: usize) -> Option<NodeId> {
        (mission == self.id && index < self.nodes.len())
            .then_some(NodeId { mission, index })
    }

    /// Makes a handle of this mission from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `index`   - Its place.
    ///
    /// # Returns
    ///
    /// The handle, or none if the numbers aren't one of this mission's.
    pub fn block_from_raw(
        &self,
        mission: u64,
        index: usize,
    ) -> Option<BlockId> {
        (mission == self.id && index < self.model.blocks.len())
            .then_some(BlockId { mission, index })
    }

    /// Makes a handle of this mission from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `index`   - Its place.
    ///
    /// # Returns
    ///
    /// The handle, or `None` if the numbers aren't one of this mission's.
    pub fn slot_from_raw(&self, mission: u64, index: usize) -> Option<SlotId> {
        (mission == self.id && index < self.slots.len())
            .then_some(SlotId { mission, index })
    }

    /// Makes a handle of this mission from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `index`   - Its place.
    ///
    /// # Returns
    ///
    /// The handle, or `None` if the numbers aren't one of this mission's.
    pub fn type_from_raw(&self, mission: u64, index: usize) -> Option<TypeId> {
        (mission == self.id && index < self.types.len())
            .then_some(TypeId { mission, index })
    }

    /// Makes a run of this mission's slots from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `first`   - The first slot's place.
    /// * `count`   - How many.
    ///
    /// # Returns
    ///
    /// The slots, or `None` if the numbers aren't this mission's.
    pub fn slots_from_raw(
        &self,
        mission: u64,
        first: usize,
        count: usize,
    ) -> Option<Slots> {
        let end = first.checked_add(count)?;
        (mission == self.id && end <= self.slots.len()).then_some(Slots {
            mission,
            first,
            count,
        })
    }

    /// Lists the mission's streams.
    ///
    /// # Returns
    ///
    /// Each one's name.
    pub fn streams(&self) -> Vec<String> {
        self.model
            .streams
            .iter()
            .map(|s| s.get(&self.model.recs).key.clone())
            .collect()
    }

    /// Finds a stream by its qualified name.
    ///
    /// # Arguments
    ///
    /// * `path` - The name.
    ///
    /// # Returns
    ///
    /// The stream.
    ///
    /// # Errors
    ///
    /// A LookupError, if the mission has none of that name.
    fn find_stream(
        &self,
        path: &str,
    ) -> Result<crate::dump::Mut<Stream>, LookupError> {
        self.model
            .streams
            .iter()
            .find(|s| s.get(&self.model.recs).key == path)
            .cloned()
            .ok_or_else(|| LookupError {
                what: "stream",
                path: path.to_string(),
                tried: Vec::new(),
                reason: None,
            })
    }

    /// Makes a stream's frame synchronizer, fed by the streams its input
    /// comes from, as the generated code's stream types are; the
    /// functions of a CustomStream's DecodingAlgorithm and of an
    /// InvertAlgorithm must be set first (see [`Mission::algorithms`]).
    ///
    /// # Arguments
    ///
    /// * `path` - The stream's qualified name, as [`Mission::streams`]
    ///            lists it.
    ///
    /// # Returns
    ///
    /// The stream, with nothing pushed to it yet.
    ///
    /// # Errors
    ///
    /// A LookupError, if the mission has no such stream, a function it
    /// needs isn't set, or its synchronizer is too large to run.
    pub fn stream(&self, path: &str) -> Result<Deframer<'_>, LookupError> {
        let st = self.find_stream(path)?;
        let fns = |name: &str, kind: &str| {
            self.plan.hook(&format!("stream {kind} {name}"))
        };
        let st = st.get(&self.model.recs);
        streams::deframer(st, &self.patterns, &fns, &self.model.recs).map_err(
            |reason| LookupError {
                what: "stream",
                path: path.to_string(),
                tried: Vec::new(),
                reason: Some(reason),
            },
        )
    }

    /// Makes a stream's frame synchronizer, as [`Mission::stream`] does,
    /// that holds the mission itself rather than borrowing it.
    ///
    /// # Arguments
    ///
    /// * `path` - The stream's qualified name, as [`Mission::streams`]
    ///            lists it.
    ///
    /// # Returns
    ///
    /// The stream, with nothing pushed to it yet.
    ///
    /// # Errors
    ///
    /// A LookupError, as [`Mission::stream`] gives.
    pub fn owned_stream(
        self: &Arc<Self>,
        path: &str,
    ) -> Result<OwnedDeframer, LookupError> {
        OwnedDeframer::try_new(Arc::clone(self), |m| m.stream(path))
    }

    /// Gives the container each frame of a stream is.
    ///
    /// # Arguments
    ///
    /// * `path` - The stream's qualified name.
    ///
    /// # Returns
    ///
    /// The container, or `None` for a CustomStream, whose output is
    /// another stream's input.
    ///
    /// # Errors
    ///
    /// A LookupError, if the mission has no such stream.
    pub fn stream_container(
        &self,
        path: &str,
    ) -> Result<Option<NodeId>, LookupError> {
        let st = self.find_stream(path)?;
        let st = st.get(&self.model.recs);
        Ok(self
            .nodes
            .iter()
            .position(|n| !n.command && !n.message && n.path == st.container)
            .map(|index| NodeId {
                mission: self.id,
                index,
            }))
    }

    /// Lists the string and binary slots whose documents give them no
    /// maximum size, so that the maximum field size bounds them: each
    /// gets that much room in every store and scratch, so that a program
    /// that must stay small can refuse the mission before it starts; or,
    /// for a mission read with dynamic allocations, starts empty and
    /// grows as it needs. Arrays with no largest count have no slots at
    /// all, and their lookups say so.
    ///
    /// # Returns
    ///
    /// The slots.
    pub fn unbounded(&self) -> &[SlotId] {
        &self.unbounded
    }

    /// Lists the algorithms whose functions the application supplies:
    /// custom algorithms in criteria, custom checksums, the algorithms of
    /// transforms, and CustomAlgorithms.
    ///
    /// # Returns
    ///
    /// Each one's name, the kind of function it needs (as
    /// [`Algorithm::kind`] names it), and whether one is set.
    pub fn algorithms(&self) -> Vec<(&str, &str, bool)> {
        self.hooks
            .iter()
            .map(|(name, kind, ident, _)| {
                (name.as_str(), kind.as_str(), self.plan.hook_set(ident))
            })
            .collect()
    }

    /// Says whether the function supplied for one of the mission's
    /// algorithms is given the algorithm's inputs (see
    /// [`Algorithm::takes_inputs`]).
    ///
    /// # Arguments
    ///
    /// * `name` - The algorithm's name, as [`Mission::algorithms`]
    ///            lists it.
    /// * `kind` - The kind of function, as [`Algorithm::kind`] names it.
    ///
    /// # Returns
    ///
    /// Whether it is, or `None` if the mission has no such algorithm
    /// used in that way.
    pub fn algorithm_takes_inputs(
        &self,
        name: &str,
        kind: &str,
    ) -> Option<bool> {
        self.hooks
            .iter()
            .find(|(n, k, _, _)| n == name && k == kind)
            .map(|h| h.3)
    }

    /// Supplies the function for one of the mission's algorithms, which
    /// decoding and encoding the packets that use it call.
    ///
    /// # Arguments
    ///
    /// * `name` - The algorithm's name, as [`Mission::algorithms`]
    ///            lists it.
    /// * `f`    - The function, of the kind its use needs.
    ///
    /// # Errors
    ///
    /// A LookupError, if the mission has no algorithm of that name used
    /// in that way.
    pub fn set_algorithm(
        &mut self,
        name: &str,
        f: Algorithm,
    ) -> Result<(), LookupError> {
        let found = self
            .hooks
            .iter()
            .find(|(n, k, _, _)| n == name && k == f.kind());
        match found {
            Some((_, _, ident, given)) if *given == f.takes_inputs() => {
                let ident = ident.clone();
                self.plan.set_hook(&ident, f);
                Ok(())
            }
            Some((_, k, _, given)) => Err(LookupError {
                what: "algorithm",
                path: name.to_string(),
                tried: Vec::new(),
                reason: Some(if *given {
                    format!(
                        "its InputSet has inputs, which its function is \
                         given: supply a {k} function that takes them \
                         first (in Rust Algorithm::{k}_in, in C \
                         xtce_dyn_set_{k}_in, in C++ the set_{k} that \
                         takes them)"
                    )
                } else {
                    format!(
                        "it has no inputs: supply a {k} function that \
                         doesn't take them (in Rust Algorithm::{k}, in C \
                         xtce_dyn_set_{k}, in C++ the set_{k} that \
                         doesn't take them)"
                    )
                }),
            }),
            None => Err(LookupError {
                what: "algorithm",
                path: name.to_string(),
                tried: Vec::new(),
                reason: self
                    .hooks
                    .iter()
                    .find(|(n, _, _, _)| n == name)
                    .map(|(_, k, _, _)| format!("it is used as a {k}")),
            }),
        }
    }

    /// Gives what the interpreter knows of the mission's nodes.
    ///
    /// # Returns
    ///
    /// The plan.
    pub fn plan(&self) -> &interp::Plan {
        &self.plan
    }

    /// Gives the resolved model the mission was made from.
    ///
    /// # Returns
    ///
    /// The model.
    pub fn model(&self) -> &crate::model::Mission {
        &self.model
    }
}

/// Says whether a type is, or holds, a boolean whose value is text, under
/// `--resolve-open boolean-value:string`.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is or does.
fn has_bool_text(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            e.members.iter().any(|m| has_bool_text(&m.vtype))
        }
        Encoding::Array(e) => has_bool_text(&e.elem),
        _ => vt.bool_text,
    }
}
