//! Telemetry containers: their entries compiled into items, the
//! containers they include and repeat, transforms, and the nodes of the
//! inheritance tree, as the Python parser's `tm_items` and `tm_node` and
//! what they call make them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::generated as x;
use crate::pyfmt::repr;
use crate::xml::XmlElement;

use super::bind::{dims_p, LocRef, RepeatRef};
use super::checks::edc_items;
use super::commands::{and_text, asserted};
use super::container_segments::{Planned, SegCond};
use super::criteria::{
    entry_text, set_inputs, ArgKey, CondOf, CritRef, Pruned, XRef,
    INCLUDE_OUTSIDE,
};
use super::layout::{
    check_aligned, copy_alignment, fixed_bits, max_bits, max_extent_from,
    measure, span_of, static_end, static_end_from,
};
use super::types::{dyn_least, dyn_units, int_bounds, IntValue, IntValueRef};
use super::{qname, AlgorithmDef, Bin, Compiler, Included, Table};
use crate::dump::{Mut, Shared};
use crate::model::InitialFill;
use crate::model::Issue;
use crate::model::Lit;
use crate::model::Records;
use crate::model::MAX_FIELD_BITS;
use crate::model::{
    invalid, unsupported, walk, AggregateEnc, AllOf, AnyOf, ArrayEnc,
    BinaryEnc, Cond, CopyBody, CopyField, Count, Criterion, DynSize, Encoding,
    EndSeek, Error, Fill, IntEnc, Item, Key, Local, Mark, Member, MemberFix,
    Node, Pad, PathStep, Require, Result, Seek, Segment, Span, StringEnc,
    TailPad, TailSeek, Term, Transform, VType, Value, Verify, XformEnc,
};
use crate::model::{Alt, Choice, Fit};
use crate::names::{snake, Namer};

/// The tag of the point a container that holds a parameter whose
/// dataSource is derived, local or ground is (undefined 170), for
/// `--resolve-open` and `--match-implementation`.
pub const SOURCE_ISSUE: &str = "packet-data-source";

/// One segment of a value an entry list holds in segments: the segment,
/// its order attribute (under `--resolve-open
/// segment-repeat-order:count-up`, plus which repeat of its entry it
/// is), and which segment of the value it is.
type Part = (Mut<Segment>, Option<i64>, i64);

/// A value still incomplete in an entry list: its name, its Local, the
/// bits of its encoding, and its segments so far.
type Group = (String, Shared<Local>, Option<i64>, Vec<Part>);

/// The segments of an entry list, as `one_segment` collects them.
#[derive(Default)]
pub(crate) struct Segs {
    /// How many segments of each thing there have been.
    counts: HashMap<String, i64>,
    /// The values still incomplete, in the order first seen: each one's
    /// Local, the bits of its encoding, and its segments.
    groups: Vec<Group>,
    /// The containers the entry list holds the whole of, by qualified
    /// name, and how each is put back together from its segments.
    pub(crate) planned: HashMap<String, Planned>,
}

/// The tag of the point entries that may run past a container's
/// SizeInBits are (incomplete 36), for `--resolve-open`.
const SIZE_OVERRUN: &str = "size-overrun";

/// The issue of a derived container's own size laid over others
/// (incomplete 41).
const UNION_SIZE: &str = "union-size";

/// The size a container's BinaryEncoding gives it, as
/// [`Compiler::container_size`] finds it.
struct SizeFit {
    /// The size, fixed or from a value.
    size: Count,
    /// Where the entries end and the furthest bit they reach, from the
    /// container's start, where that doesn't depend on the data.
    fixed: Option<(i64, i64)>,
    /// Whether the size holds the entries in every packet: the furthest
    /// bit they may reach is no further than the least the size may be.
    holds: bool,
}

/// The tag of the point a SizeInBits a derived container inherits is
/// (ambiguous 9), for `--resolve-open`.
const INHERITED_SIZE: &str = "inherited-size";

/// The SizeInBits that sizes a container, as [`Compiler::sizing`] finds
/// it, and what it counts.
pub(crate) struct Sizing<'a> {
    /// The BinaryEncoding that has it, if any: the container's own, or
    /// the one it inherits.
    pub(crate) be: Bin<'a>,
    /// The key of the SpaceSystem that BinaryEncoding is written in.
    pub(crate) path: Key,
    /// Whether the size counts the container's own entries only, from
    /// the Mark at their start, rather than all of it, its bases'
    /// entries too.
    pub(crate) own: bool,
}

/// Where a container's SizeInBits is measured: its items start at one
/// Mark, and the size counts from another, the same one, or, for a
/// derived container, the one at the start of its own entries, as its
/// size counts its own entries only (the user's decision Q-dp-4,
/// 2026-12-31: 660.1-G-2, 9.3.2.5, p. 9-7, and Annex A, p. A-3).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Measure {
    /// The id of the Mark the items start at.
    pub(crate) start: i64,
    /// The id of the Mark the size counts from: `start`, or one among the
    /// items.
    pub(crate) from: i64,
}

impl Measure {
    /// Measures a container's size from a Mark among its items.
    ///
    /// # Arguments
    ///
    /// * `start` - The id of the Mark the items start at.
    /// * `own`   - The id of the Mark its size counts from, or `None` for
    ///             `start`.
    ///
    /// # Returns
    ///
    /// The measure.
    pub(crate) fn from(start: i64, own: Option<i64>) -> Self {
        Measure {
            start,
            from: own.unwrap_or(start),
        }
    }
}

/// Makes the Fills that size a derived container laid over others
/// (incomplete 41). Its padding mustn't lie under another's fields, which
/// encoding would refuse with BadOverlay and decoding check as padding, so
/// its own items only check that its entries don't run past its size,
/// where they may, and the padding follows the overlay, up to the size
/// from the start of its own entries, after the included container's,
/// where the overlay ends before it, as its size counts its own entries
/// only (the user's decision Q-dp-4, 2026-12-31).
///
/// # Arguments
///
/// * `sf`     - The size, as [`Compiler::container_size`] finds it.
/// * `m`      - The id of the Mark at the start of its own entries.
/// * `where_` - What includes it, for error messages.
///
/// # Returns
///
/// The check to end its own items, `None` where its entries can't run
/// past its size, and the padding after the overlay.
fn overlay_fills(sf: SizeFit, m: i64, where_: &str) -> (Option<Fill>, Fill) {
    let fill = |fit| Fill {
        start: m,
        size: sf.size.clone(),
        container: where_.into(),
        fit,
    };
    // A fixed size that entries of a fixed size fit was found when the
    // document was read.
    let fits = matches!(sf.size, Count::Int(_)) && sf.fixed.is_some();
    let check = (!fits).then(|| fill(Fit::Check));
    (check, fill(Fit::Floor))
}

/// The names of the algorithms that transform the bits of a container's
/// BinaryEncoding.
///
/// # Arguments
///
/// * `be` - The BinaryEncoding.
///
/// # Returns
///
/// The from-binary and to-binary names, either `None` if missing, or
/// `None` if it has neither.
pub(crate) fn container_transform(
    be: &x::ContainerBinaryDataEncodingType,
) -> Option<(Option<String>, Option<String>)> {
    let fa = be
        .from_binary_transform_algorithm
        .as_ref()
        .map(|a| a.name.clone());
    let ta = be
        .to_binary_transform_algorithm
        .as_ref()
        .map(|a| a.name.clone());
    if fa.is_none() && ta.is_none() {
        None
    } else {
        Some((fa, ta))
    }
}

/// The ErrorDetectCorrect of a container whose checks cover another
/// that includes or repeats it: the container's BinaryEncoding, the key
/// of the SpaceSystem it is in, and its qualified name.
type Covering<'a> = (Bin<'a>, Key, String);

/// Says whether a container's BinaryEncoding has transform algorithms.
///
/// # Arguments
///
/// * `be` - The container's BinaryEncoding.
///
/// # Returns
///
/// Whether it has.
pub(crate) fn has_transform(be: Bin<'_>) -> bool {
    be.is_some_and(|b| container_transform(b).is_some())
}

/// Says whether a container's BinaryEncoding gives it a SizeInBits that
/// sizes its entries: one with no transform algorithms, whose SizeInBits
/// is the transformed size.
///
/// # Arguments
///
/// * `be` - The BinaryEncoding, if any.
///
/// # Returns
///
/// Whether it does.
pub(crate) fn be_sizes(be: Bin<'_>) -> bool {
    be.is_some_and(|b| b.size_in_bits.is_some()) && !has_transform(be)
}

/// Says whether the bases in a container's chain declare at least one
/// entry, which the container inherits: the condition under which
/// `--resolve-open derived-transform-span` (undefined 160) arises. An
/// entry with an IncludeCondition
/// counts, as it is declared whether or not it is there.
///
/// # Arguments
///
/// * `chain` - The container's chain, its bases first and itself last, as
///             [`Compiler::include_chain`] gives it.
///
/// # Returns
///
/// Whether a base declares an entry.
pub(crate) fn inherits_entries(
    chain: &[(Key, &x::SequenceContainerType, Key)],
) -> bool {
    chain.split_last().is_some_and(|(_, bases)| {
        bases.iter().any(|b| !b.1.entry_list.items.is_empty())
    })
}

/// Says whether compiled items hold an entry, for a command's bases
/// (undefined 159 and 160): a value, a fixed value, a segment, or one
/// under an IncludeCondition.
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records the items refer to.
///
/// # Returns
///
/// Whether they hold one.
pub(crate) fn holds_entries(items: &[Item], recs: &Records) -> bool {
    walk(items, true, recs).iter().any(|i| {
        matches!(
            i,
            Item::Value(_) | Item::Fixed(_) | Item::Segment(_) | Item::Cond(_)
        )
    })
}

/// What an entry located from its container's end takes.
pub(crate) enum EndSized {
    /// A value's bits: its type's fixed size, or the span its count
    /// gives.
    Value(Shared<Local>),
    /// A number of bits.
    Bits(i64),
    /// The bits a span that values give takes.
    Span(Box<Span>),
}

/// Gives what an included container located from its container's end
/// takes.
///
/// # Arguments
///
/// * `got`    - Its items: a Value when it is repeated.
/// * `name`   - Its name, for error messages.
/// * `where_` - What includes it, for error messages.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// Its value, or its bits.
///
/// # Errors
///
/// Unsupported, if its size varies.
pub(crate) fn included_sized(
    got: &[Item],
    name: &str,
    where_: &str,
    recs: &Records,
) -> Result<EndSized> {
    if let [Item::Value(v)] = got {
        return Ok(EndSized::Value(v.local));
    }
    match static_end(got, -1, recs) {
        Some((bits, _)) => Ok(EndSized::Bits(bits)),
        None => unsupported(format!(
            "{where_}: included container {name}, located from the \
             container's end, whose size varies"
        )),
    }
}

/// Puts what places an entry from its container's end in place of the
/// EndSeek that ends a list of items.
///
/// # Arguments
///
/// * `out`   - The items, the last an EndSeek.
/// * `place` - What places the entry.
pub(crate) fn put_place(out: &mut [Item], place: Item) {
    *out.last_mut().expect("an EndSeek") = place;
}

/// Gives what a segment entry located from an end takes.
///
/// # Arguments
///
/// * `items` - The entry's items.
/// * `bits`  - The bits the entry takes, `None` when they vary.
///
/// # Returns
///
/// `bits`, or else the value of its repeated segments, whose size varies.
pub(crate) fn segment_sized(items: &[Item], bits: Option<i64>) -> EndSized {
    if let Some(b) = bits {
        return EndSized::Bits(b);
    }
    items
        .iter()
        .find_map(|i| match i {
            Item::Value(v) => Some(EndSized::Value(v.local)),
            _ => None,
        })
        .unwrap_or(EndSized::Bits(0))
}

/// Gives the bits of a parameter's encoding that its segments hold: not
/// any padding after binary data (incomplete 6).
///
/// # Arguments
///
/// * `vt` - The parameter's type.
///
/// # Returns
///
/// The bits, or `None` if they are known only when it is decoded.
fn segment_total(vt: &VType) -> Option<i64> {
    match &vt.enc {
        Encoding::Binary(b) if !b.variable() => Some(b.bits),
        _ => fixed_bits(vt),
    }
}

/// A segment entry, of any of the three kinds.
#[derive(Clone, Copy)]
pub(crate) enum SegRef<'b> {
    /// A ParameterSegmentRefEntry.
    Param(&'b x::ParameterSegmentRefEntryType),
    /// A ContainerSegmentRefEntry.
    Container(&'b x::ContainerSegmentRefEntryType),
    /// A StreamSegmentEntry.
    Stream(&'b x::StreamSegmentEntryType),
    /// A command's ParameterSegmentRefEntry.
    AParam(&'b x::ArgumentParameterSegmentRefEntryType),
    /// A command's ContainerSegmentRefEntry.
    AContainer(&'b x::ArgumentContainerSegmentRefEntryType),
    /// A command's StreamSegmentEntry.
    AStream(&'b x::ArgumentStreamSegmentEntryType),
}

impl<'b> SegRef<'b> {
    /// Gives the entry's sizeInBits.
    ///
    /// # Returns
    ///
    /// It.
    pub(crate) fn size_in_bits(&self) -> i64 {
        match self {
            SegRef::Param(e) => e.size_in_bits,
            SegRef::Container(e) => e.size_in_bits,
            SegRef::Stream(e) => e.size_in_bits,
            SegRef::AParam(e) => e.size_in_bits,
            SegRef::AContainer(e) => e.size_in_bits,
            SegRef::AStream(e) => e.size_in_bits,
        }
    }

    /// Gives the entry's order.
    ///
    /// # Returns
    ///
    /// It, if given.
    pub(crate) fn order(&self) -> Option<i64> {
        match self {
            SegRef::Param(e) => e.order,
            SegRef::Container(e) => e.order,
            SegRef::Stream(e) => e.order,
            SegRef::AParam(e) => e.order,
            SegRef::AContainer(e) => e.order,
            SegRef::AStream(e) => e.order,
        }
    }

    /// Gives the entry's RepeatEntry.
    ///
    /// # Returns
    ///
    /// It, if given.
    pub(crate) fn repeat(&self) -> Option<RepeatRef<'b>> {
        match *self {
            SegRef::Param(e) => RepeatRef::of(e.repeat_entry.as_ref()),
            SegRef::Container(e) => RepeatRef::of(e.repeat_entry.as_ref()),
            SegRef::Stream(e) => RepeatRef::of(e.repeat_entry.as_ref()),
            SegRef::AParam(e) => RepeatRef::arg(e.repeat_entry.as_ref()),
            SegRef::AContainer(e) => RepeatRef::arg(e.repeat_entry.as_ref()),
            SegRef::AStream(e) => RepeatRef::arg(e.repeat_entry.as_ref()),
        }
    }

    /// Gives the parameter a parameter segment is of.
    ///
    /// # Returns
    ///
    /// Its reference, or `None` for a container or stream segment.
    pub(crate) fn parameter_ref(&self) -> Option<&'b str> {
        match *self {
            SegRef::Param(e) => Some(&e.parameter_ref),
            SegRef::AParam(e) => Some(&e.parameter_ref),
            _ => None,
        }
    }
}

/// An IndirectParameterRefEntry, of telemetry or a command: its
/// aliasNameSpace, its RepeatEntry, if any, and its ParameterInstance.
pub(crate) type Indirect<'b> = (
    Option<&'b str>,
    Option<RepeatRef<'b>>,
    &'b x::ParameterInstanceRefType,
);

/// What every kind of entry has.
struct Entry<'b> {
    /// Its location.
    loc: Option<&'b x::LocationInContainerInBitsType>,
    /// Its IncludeCondition.
    cond: Option<&'b x::MatchCriteriaType>,
    /// Its element, such as `ParameterRefEntry`.
    kind: &'static str,
    /// What it refers to, as written; `None` for an
    /// IndirectParameterRefEntry.
    name: Option<&'b str>,
}

/// Views an entry's common parts.
///
/// # Arguments
///
/// * `ch` - The entry.
///
/// # Returns
///
/// Its location, condition, element and what it refers to.
fn entry(ch: &x::EntryListChoice) -> Entry<'_> {
    use x::EntryListChoice as E;
    macro_rules! e {
        ($v:expr, $kind:literal, $name:expr) => {
            Entry {
                loc: $v.location_in_container_in_bits.as_ref(),
                cond: $v.include_condition.as_ref(),
                kind: $kind,
                name: $name,
            }
        };
    }
    match ch {
        E::ParameterRefEntry(v) => {
            e!(v, "ParameterRefEntry", Some(&v.parameter_ref))
        }
        E::ParameterSegmentRefEntry(v) => {
            e!(v, "ParameterSegmentRefEntry", Some(&v.parameter_ref))
        }
        E::ContainerRefEntry(v) => {
            e!(v, "ContainerRefEntry", Some(&v.container_ref))
        }
        E::ContainerSegmentRefEntry(v) => {
            e!(v, "ContainerSegmentRefEntry", Some(&v.container_ref))
        }
        E::StreamSegmentEntry(v) => {
            e!(v, "StreamSegmentEntry", Some(&v.stream_ref))
        }
        E::IndirectParameterRefEntry(v) => {
            e!(v, "IndirectParameterRefEntry", None)
        }
        E::ArrayParameterRefEntry(v) => {
            e!(v, "ArrayParameterRefEntry", Some(&v.parameter_ref))
        }
    }
}

impl<'a> Compiler<'a> {
    /// Resolves a reference to a container in the one namespace that the
    /// Element Description (3.3.2) gives the containers of a ContainerSet,
    /// of a CommandContainerSet and of each MetaCommand: the nearest of
    /// them with the name, whichever kind it is.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `path` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The container's key, in `containers`, `tc_containers` or
    /// `mc_containers`.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names none: no validation rule of the XTCE
    /// schema requires the container to exist (see "References that name
    /// nothing" in the manual).
    pub(crate) fn any_container_key(
        &self,
        ref_: &str,
        path: &[String],
    ) -> Result<Key> {
        let has = |k: &[String]| {
            self.tc_containers.contains(k) || self.mc_containers.contains_key(k)
        };
        self.resolve(ref_, path, &has, "container")
    }

    /// Resolves a reference to a telemetry container, or, while a
    /// container of a CommandContainerSet is compiled as a packet of its
    /// own (`tc_family`), to a container of a CommandContainerSet too.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `path` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The container's key.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names none (see "References that name nothing"
    /// in the manual), or if it names a container of a CommandContainerSet,
    /// which telemetry can't hold, or a meta-command's CommandContainer,
    /// which is private to its meta-command (contradictory 23), under
    /// `tc_family` too.
    pub(crate) fn container_key(
        &self,
        ref_: &str,
        path: &[String],
    ) -> Result<Key> {
        let key = self.any_container_key(ref_, path)?;
        let where_ = || {
            format!(
                "container reference {} in {}",
                repr(ref_.trim()),
                qname(path)
            )
        };
        if self.tc_family {
            if self.tc_containers.contains(&key) {
                return Ok(key);
            }
            return self.private_container(&key, &where_());
        }
        if !self.containers.contains(&key) {
            let where_ = where_();
            if self.mc_containers.contains_key(&key) {
                return self.private_container(&key, &where_);
            }
            return unsupported(format!(
                "{where_} names the command container {}, which telemetry \
                 can't hold",
                qname(&key)
            ));
        }
        Ok(key)
    }

    /// Gives the BinaryEncoding that sizes a container: its own if it has
    /// one, else its base's, as the Element Description's Table 4-19 says
    /// ("otherwise, child gets parent's content if specified").
    ///
    /// # Arguments
    ///
    /// * `key` - The container's key.
    ///
    /// # Returns
    ///
    /// That BinaryEncoding, if any, and the key of the SpaceSystem of the
    /// container that has it.
    pub(crate) fn sized(&self, key: &Key) -> (Bin<'a>, Key) {
        self.sized_in(key, false)
    }

    /// Gives the BinaryEncoding that sizes a container, as
    /// [`Compiler::sized`] does, from telemetry's containers or those a
    /// command may include.
    ///
    /// # Arguments
    ///
    /// * `key` - The container's key.
    /// * `tc`  - Whether it is one a command may include, in
    ///           `tc_containers`, rather than telemetry's.
    ///
    /// # Returns
    ///
    /// That BinaryEncoding, if any, and the key of the SpaceSystem of the
    /// container that has it.
    pub(crate) fn sized_in(&self, key: &Key, tc: bool) -> (Bin<'a>, Key) {
        let table = self.container_table(tc);
        let (mut path, mut sc) = table.get(key).unwrap().clone();
        let mut seen = vec![key.clone()];
        while sc.binary_encoding.is_none() {
            let Some(bc) = &sc.base_container else {
                break;
            };
            // A command's container names its base among those a command
            // may include, as `chain_of` finds it.
            let k = if tc {
                self.any_container_key(&bc.container_ref, &path)
            } else {
                self.container_key(&bc.container_ref, &path)
            };
            let Ok(k) = k else {
                break;
            };
            if seen.contains(&k) || !table.contains(&k) {
                break;
            }
            (path, sc) = table.get(&k).unwrap().clone();
            seen.push(k);
        }
        (sc.binary_encoding.as_ref(), path)
    }

    /// Finds the SizeInBits that sizes a container, and what it counts. A
    /// container's own SizeInBits counts its own entries only, not those
    /// it inherits from its bases (the user's decision Q-dp-4,
    /// 2026-12-31, on 660.1-G-2, 9.3.2.5, p. 9-7, and Annex A, p. A-3,
    /// whose `PWHTMRPacket` has a size of its own entries alone), which
    /// for a container with no base is all of it. A derived container
    /// without one of its own whose base has one (the Element
    /// Description's Table 4-19, p. 4-153: "child gets parent's content
    /// if specified", quoted) is read as `--resolve-open inherited-size`
    /// says (ambiguous 9): refused under `reject`; under
    /// `inherit-literally` the size counts its own entries, as its own
    /// would; under `not-inherited` it has none; under `whole-packet`,
    /// which tcs-xtce 0 read, the size counts all of it, its bases'
    /// entries too, but a container that isn't a packet, a repeated copy
    /// or one a command includes, has none, as tcs-xtce 0 read them, so
    /// that the pin gives what 0.x did (the user's decision Q-dp-25,
    /// 2027-01-01). A BinaryEncoding without a SizeInBits, or with
    /// transform algorithms, whose SizeInBits is the transformed size,
    /// sizes nothing here.
    ///
    /// # Arguments
    ///
    /// * `key`    - The container's key.
    /// * `tc`     - Whether it is one a command may include, in
    ///              `tc_containers`, rather than telemetry's.
    /// * `where_` - What it is, for the refusal.
    /// * `whole`  - Whether `whole-packet` gives it an inherited size:
    ///              false for a repeated copy and for a container a
    ///              command includes or extends, which tcs-xtce 0 gave
    ///              none.
    ///
    /// # Returns
    ///
    /// The BinaryEncoding, the key of the SpaceSystem it is written in,
    /// and whether its size counts the container's own entries only.
    ///
    /// # Errors
    ///
    /// Unsupported, where `inherited-size:reject` refuses an inherited
    /// size.
    pub(crate) fn sizing(
        &self,
        key: &Key,
        tc: bool,
        where_: &str,
        whole: bool,
    ) -> Result<Sizing<'a>> {
        let (path, sc) = self.container_table(tc).get(key).unwrap().clone();
        let derived = sc.base_container.is_some();
        let found = self.sized_in(key, tc);
        self.read_sizing(
            sc.binary_encoding.as_ref(),
            path,
            derived,
            found,
            where_,
            whole,
        )
    }

    /// Reads what the SizeInBits that sizes a container counts, as
    /// [`Compiler::sizing`] says, once the BinaryEncoding that has it is
    /// found: a telemetry container's, or a command's CommandContainer's,
    /// which the Element Description's Table 4-19 (p. 4-153) sizes by the
    /// same rules, as 4.4.5.2.3.4 c) (p. 4-164) and 4.4.5.2.4.9 (p.
    /// 4-168) of 660.1-G-2 say of CommandContainer inheritance.
    ///
    /// # Arguments
    ///
    /// * `own`     - The container's own BinaryEncoding, if it has one.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `derived` - Whether it has a base, whose entries come first.
    /// * `found`   - The BinaryEncoding that sizes it, its own or the
    ///               first of its bases' up its chain, and the key of the
    ///               SpaceSystem that one is written in.
    /// * `where_`  - What it is, for the refusal.
    /// * `whole`   - Whether `whole-packet` gives it an inherited size:
    ///               false for one that isn't a packet.
    ///
    /// # Returns
    ///
    /// The BinaryEncoding, the key of the SpaceSystem it is written in,
    /// and whether its size counts the container's own entries only.
    ///
    /// # Errors
    ///
    /// Unsupported, where `inherited-size:reject` refuses an inherited
    /// size.
    pub(crate) fn read_sizing(
        &self,
        own: Bin<'a>,
        path: Key,
        derived: bool,
        found: (Bin<'a>, Key),
        where_: &str,
        whole: bool,
    ) -> Result<Sizing<'a>> {
        if let Some(be) = own {
            let sizes = be.size_in_bits.is_some() && !has_transform(Some(be));
            return Ok(Sizing {
                be: Some(be),
                path,
                own: derived && sizes,
            });
        }
        let (be, bpath) = found;
        let sizes =
            be.is_some_and(|b| b.size_in_bits.is_some()) && !has_transform(be);
        if !derived || !sizes {
            return Ok(Sizing {
                be,
                path: bpath,
                own: false,
            });
        }
        let reading = self.resolve.get(INHERITED_SIZE);
        Ok(match reading {
            "inherit-literally" => Sizing {
                be,
                path: bpath,
                own: true,
            },
            "not-inherited" => Sizing {
                be: None,
                path,
                own: false,
            },
            "whole-packet" if whole => Sizing {
                be,
                path: bpath,
                own: false,
            },
            "whole-packet" => Sizing {
                be: None,
                path,
                own: false,
            },
            _ => {
                return crate::resolve::rejected(
                    INHERITED_SIZE,
                    where_,
                    "it has no SizeInBits of its own, and a container it \
                     derives from has one, which the Element \
                     Description's Table 4-19 (p. 4-153) gives it; a \
                     derived container's own SizeInBits counts its own \
                     entries only (660.1-G-2, 9.3.2.5), and nothing says \
                     whether an inherited one counts its own entries too, \
                     sizes nothing, or counts the whole packet, its \
                     bases' entries too (ambiguous 9)",
                );
            }
        })
    }

    /// Says whether `--resolve-open packet-data-source:reject` (undefined
    /// 170) refuses a parameter in a container: one whose
    /// ParameterProperties give dataSource derived, local or ground, which
    /// XTCE defines as values that don't come from telemetry, saying
    /// nothing of such a parameter in a container. `decode-as-telemetered`
    /// decodes and encodes it as a telemetered parameter;
    /// `--match-implementation packet-data-source:yamcs` does so for a
    /// ground parameter alone, as Yamcs does. A constant, which the Green
    /// Book calls "an unchanging telemetered value", and a parameter with
    /// no dataSource are telemetered, and pass.
    ///
    /// # Arguments
    ///
    /// * `pkey` - The parameter's key.
    ///
    /// # Returns
    ///
    /// `None` if it passes; otherwise its dataSource, the schema's
    /// definition of that source, and whether it is ground, which Yamcs's
    /// reading takes.
    fn refused_source(
        &self,
        pkey: &Key,
    ) -> Option<(&'static str, &'static str, bool)> {
        use x::TelemetryDataSourceType as T;
        let source = self
            .params
            .get(pkey)
            .and_then(|(_, p)| p.parameter_properties.as_ref())
            .and_then(|pp| pp.data_source);
        let (name, meaning) = match source {
            Some(T::Derived) => {
                ("derived", "one calculated, usually by an Algorithm")
            }
            Some(T::Local) => {
                ("local", "one used purely by the software locally")
            }
            Some(T::Ground) => (
                "ground",
                "one generated by an asset which is not the spacecraft",
            ),
            _ => return None,
        };
        let ground = source == Some(T::Ground);
        let yamcs = ground
            && self.resolve.departs(SOURCE_ISSUE) == Some("ground-telemetered");
        if yamcs || !self.resolve.is(SOURCE_ISSUE, "reject") {
            return None;
        }
        Some((name, meaning, ground))
    }

    /// Refuses, under `--resolve-open packet-data-source:reject`
    /// (undefined 170), an entry that places a parameter whose
    /// ParameterProperties give dataSource derived, local or ground. A
    /// constant and a parameter with no dataSource are telemetered, and
    /// pass; `--match-implementation packet-data-source:yamcs` passes a
    /// ground parameter alone.
    ///
    /// # Arguments
    ///
    /// * `pref`   - The parameter, as the entry names it.
    /// * `path`   - The key of the SpaceSystem the entry is written in.
    /// * `where_` - What the container is, for the message.
    /// * `entry`  - The entry, such as `entry 2, a ParameterRefEntry of D`.
    ///
    /// # Errors
    ///
    /// Invalid, if the reference doesn't resolve; Unsupported, naming the
    /// issue, where `reject` refuses it.
    pub fn placed_source(
        &self,
        pref: &str,
        path: &[String],
        where_: &str,
        entry: &str,
    ) -> Result<()> {
        let pkey = self.resolve_param(pref, path)?;
        let Some((name, meaning, ground)) = self.refused_source(&pkey) else {
            return Ok(());
        };
        let also = if ground {
            format!(
                "; \u{1}--match-implementation {SOURCE_ISSUE}:yamcs reads a \
                 ground parameter as telemetered, as Yamcs does"
            )
        } else {
            String::new()
        };
        crate::resolve::rejected(
            SOURCE_ISSUE,
            where_,
            &format!(
                "{entry} places parameter {}, whose ParameterProperties give \
                 dataSource=\"{name}\". The XTCE schema defines a {name} \
                 parameter as {meaning}, and says nothing of one in a \
                 container; the Green Book (CCSDS 660.1-G-2, 4.3.2.2.5.9, \
                 pp. 4-37 and 4-38) says such values are not supplied \
                 through telemetry directly (undefined 170){also}",
                qname(&pkey)
            ),
        )
    }

    /// Gives the text of the run-time error of an IndirectParameterRefEntry
    /// that chooses a parameter whose ParameterProperties give dataSource
    /// derived, local or ground, worded as what its container requires
    /// (that the selector not choose it), under `--resolve-open
    /// packet-data-source:reject` (undefined 170): the document is
    /// accepted, as which parameter is chosen is known only as the packet
    /// is decoded or encoded, and choosing such a one fails then.
    ///
    /// # Arguments
    ///
    /// * `selector` - The value that chooses the parameter, as named.
    /// * `pkey`     - The parameter's key.
    ///
    /// # Returns
    ///
    /// The text, or `None` if such a parameter may be chosen.
    fn chosen_source(&self, selector: &str, pkey: &Key) -> Option<String> {
        let (name, meaning, ground) = self.refused_source(pkey)?;
        let also = if ground {
            format!(
                ", or --match-implementation {SOURCE_ISSUE}:yamcs to read a \
                 ground parameter so, as Yamcs does"
            )
        } else {
            String::new()
        };
        Some(format!(
            "{selector} not to choose parameter {}, whose \
             ParameterProperties give dataSource=\"{name}\", which the XTCE \
             schema defines as {meaning}; XTCE says nothing of such a \
             parameter in a container (undefined 170), and --resolve-open \
             {SOURCE_ISSUE}:reject refuses it: give the selector a value \
             that chooses another parameter, or give --resolve-open \
             {SOURCE_ISSUE}:decode-as-telemetered to read such a parameter \
             from the packet as a telemetered one{also}",
            qname(pkey)
        ))
    }

    /// Readies, under `--resolve-open constant-changed:runtime-error`
    /// (undefined 176), the checks decoding makes of a parameter whose
    /// ParameterProperties give dataSource constant, which an entry
    /// places: that the packet's value is the parameter's current value,
    /// its initialValue until a current value table keeps another. The
    /// Green Book calls a constant "an unchanging telemetered value";
    /// XTCE doesn't say what a packet that holds another value of one
    /// means. Under `update`, and under `--match-implementation
    /// constant-changed:yamcs`, which keeps the first value as the
    /// current one but delivers each packet's, nothing is checked.
    ///
    /// An aggregate initialValue that gives only some members has each
    /// member it gives checked, and no other (the user, 2026-12-26). A
    /// float initialValue is compared as its encoding holds it, rounded
    /// to the encoding's precision (the user, 2026-12-26); a float or
    /// integer one of a calibrated type is taken back through the
    /// calibrator and calibrated again, which `--resolve-open
    /// calibrator-inverse:reject` refuses (undefined 158; the user,
    /// 2026-12-28). A constant with no initialValue has no current value
    /// to compare with: it is
    /// refused, or left unchecked under `--resolve-open
    /// constant-no-initial:unchecked` (the user, 2026-12-26).
    ///
    /// # Arguments
    ///
    /// * `pref`   - The parameter, as the entry names it.
    /// * `path`   - The key of the SpaceSystem the entry is written in.
    /// * `where_` - What the container is, for the message.
    /// * `entry`  - The entry, such as `entry 2, a ParameterRefEntry of K`.
    /// * `items`  - The items the entry compiled to, which hold the
    ///              parameter's value once it is whole.
    ///
    /// # Errors
    ///
    /// Invalid, if the reference doesn't resolve; Unsupported where
    /// `constant-no-initial:reject` refuses a constant with no
    /// initialValue, and where the check isn't supported yet: for an
    /// initialValue that leaves a member of an array's element without a
    /// value, and for a float initialValue its encoding can't hold; for a
    /// float initialValue of a calibrated type, where
    /// `calibrator-inverse:reject` refuses to take the calibrator back
    /// (undefined 158), and where it can't be taken back.
    pub fn placed_constant(
        &mut self,
        pref: &str,
        path: &[String],
        where_: &str,
        entry: &str,
        items: &[Item],
    ) -> Result<()> {
        use x::TelemetryDataSourceType as T;
        const TAG: &str = "constant-changed";
        const NO_INITIAL: &str = "constant-no-initial";
        let pkey = self.resolve_param(pref, path)?;
        let source = self
            .params
            .get(&pkey)
            .and_then(|(_, p)| p.parameter_properties.as_ref())
            .and_then(|pp| pp.data_source);
        if source != Some(T::Constant)
            || !self.resolve.is(TAG, "runtime-error")
            || self.resolve.departs(TAG).is_some()
        {
            return Ok(());
        }
        let key = qname(&pkey);
        // How encoding rounds a float in an integer encoding, and how a
        // calibrator is computed.
        let rules = crate::dynxtce::interp::Rules::of(&self.resolve);
        let locals: Vec<Shared<Local>> = walk(items, true, &self.recs)
            .into_iter()
            .filter_map(|it| match it {
                Item::Value(v) if v.local.get(&self.recs).key == key => {
                    Some(v.local)
                }
                _ => None,
            })
            .collect();
        let what = format!(
            "{where_}: {entry} places parameter {key}, whose \
             ParameterProperties give dataSource=\"constant\""
        );
        let relax = format!(
            "\u{2}--resolve-open {TAG}:runtime-error checks that a \
             packet's value of it is its current value (undefined 176), \
             and tcs-xtce doesn't support that check here yet: give \
             \u{1}--resolve-open {TAG}:update to take each packet's value \
             instead"
        );
        for lc in locals {
            let l = lc.get(&self.recs);
            let vt = l.vt().clone();
            let Some(initial) = l.initial.clone() else {
                if self.resolve.is(NO_INITIAL, "unchecked") {
                    continue;
                }
                return crate::resolve::rejected(
                    NO_INITIAL,
                    where_,
                    &format!(
                        "{entry} places parameter {key}, whose \
                         ParameterProperties give dataSource=\"constant\", \
                         and which has no initialValue: under \
                         \u{2}--resolve-open {TAG}:runtime-error a packet's \
                         value of it must be its current value, and it has \
                         none until a current value table keeps one, which \
                         tcs-xtce doesn't yet (undefined 176)"
                    ),
                );
            };
            let mut checks = Vec::new();
            let mut at = Vec::new();
            let held = Held {
                name: &l.name,
                rules,
            };
            match constant_checks(&vt, &initial, held, &mut at, &mut checks) {
                Ok(()) => {}
                Err(Refusal::Unsupported(why)) => {
                    return unsupported(format!("{what}, {why}. {relax}"));
                }
                Err(Refusal::Inverse(why)) => {
                    return unsupported(format!(
                        "{what}, {why}. XTCE doesn't say whether a \
                         telemetry type's calibrator is taken back to the \
                         raw value (undefined 158), and \u{2}--resolve-open \
                         calibrator-inverse:reject, the default, refuses \
                         to: give \u{1}--resolve-open \
                         calibrator-inverse:invert to take it back, or \
                         \u{1}--resolve-open {TAG}:update to take each \
                         packet's value without comparing it (undefined \
                         176)"
                    ));
                }
            }
            lc.get_mut(&mut self.recs).constant = checks;
        }
        Ok(())
    }

    /// Applies `--resolve-open derived-transform-span` (undefined 160) to
    /// a container with transform algorithms that inherits entries from
    /// its bases, or, abstract and included, has the containers derived
    /// from it matched after its entries: whether its transform covers
    /// only its own entries, or the whole container. `whole-container`
    /// reads only a container a ContainerRefEntry includes; a packet's
    /// own container, a command's, and a container in the inheritance
    /// of either have their bases' entries read on their own.
    ///
    /// # Arguments
    ///
    /// * `be`       - The container's BinaryEncoding.
    /// * `inherits` - Whether it inherits at least one declared entry.
    /// * `arms`     - Whether containers derived from it are matched
    ///                after its entries (Green Book 5.5).
    /// * `included` - Whether a ContainerRefEntry includes it.
    /// * `what`     - What the container is, for the message.
    ///
    /// # Returns
    ///
    /// Whether its transform covers only its own entries; false where the
    /// point doesn't arise, as the readings then agree.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the issue, where `reject` refuses it, or
    /// `whole-container` is given for a container no ContainerRefEntry
    /// includes.
    pub(crate) fn own_transform(
        &self,
        be: Bin<'_>,
        inherits: bool,
        arms: bool,
        included: bool,
        what: &str,
    ) -> Result<bool> {
        if !has_transform(be) || !(inherits || arms) {
            return Ok(false);
        }
        let from = match (inherits, arms) {
            (true, true) => {
                "entries it inherits from its base containers, and those of \
                 the containers derived from it that are matched after it,"
            }
            (true, false) => "entries it inherits from its base containers",
            _ => {
                "entries of the containers derived from it that are matched \
                 after it"
            }
        };
        match self.resolve.get("derived-transform-span") {
            "reject" => {
                let why = format!(
                    "it has transform algorithms, and XTCE doesn't say \
                     whether they transform only its own entries or the \
                     {from} too (undefined 160)"
                );
                if included {
                    crate::resolve::rejected(
                        "derived-transform-span",
                        what,
                        &why,
                    )
                } else {
                    crate::resolve::rejected_offering(
                        "derived-transform-span",
                        what,
                        &why,
                        &["own-entries"],
                    )
                }
            }
            "whole-container" if !included => unsupported(format!(
                "{what}: it has transform algorithms and inherits entries \
                 from its base containers. \x02--resolve-open \
                 derived-transform-span:whole-container was given, but it \
                 reads only a container that a ContainerRefEntry includes. \
                 This one isn't included that way: it is a packet's or a \
                 command's own container, or a base of one, whose base \
                 containers' entries are read as they stand (undefined \
                 160). Give \x01--resolve-open \
                 derived-transform-span:own-entries to transform only its \
                 own entries, or include the container with a \
                 ContainerRefEntry"
            )),
            "whole-container" => Ok(false),
            _ => Ok(true),
        }
    }

    /// Refuses, as `--resolve-open check-into-transform:reject` does
    /// (undefined 74), a base container's ErrorDetectCorrect whose bits
    /// may run into the entries of a container derived from it that are
    /// transformed on their own, as `derived-transform-span:own-entries`
    /// transforms them (undefined 160): the check, outside the transform,
    /// would cover transformed data. A check stops before them only where
    /// it runs from the start up to its field (`check-span:to-field`) and
    /// its field is in a base, whose entries come first.
    ///
    /// # Arguments
    ///
    /// * `chain` - The derived container's chain, its bases first.
    /// * `what`  - What the derived container is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, naming undefined 74, for such a check.
    pub(crate) fn base_checks_into_own(
        &self,
        chain: &[(Key, &x::SequenceContainerType, Key)],
        what: &str,
    ) -> Result<()> {
        use x::ErrorDetectCorrectChoice as E;
        let Some((_, bases)) = chain.split_last() else {
            return Ok(());
        };
        let to_field = self.resolve.is("check-span", "to-field");
        let in_bases = |name: &str| {
            bases.iter().any(|(_, c, _)| {
                c.entry_list.items.iter().any(|e| {
                    matches!(
                        e,
                        x::EntryListChoice::ParameterRefEntry(p)
                            if p.parameter_ref == name
                    )
                })
            })
        };
        for (_, b, bkey) in bases {
            for (_, v) in edc_items(b.binary_encoding.as_ref()) {
                let (pref, reference) = match v {
                    E::Checksum(c) => (&c.parameter_ref, c.reference),
                    E::CRC(c) => (&c.parameter_ref, c.reference),
                    E::XOR(c) => (&c.parameter_ref, c.reference),
                    E::Parity(c) => (&c.parameter_ref, c.reference),
                };
                let field = pref.as_deref().unwrap_or("");
                let from_end = reference.map(|r| r.as_str()) == Some("end");
                let outside = in_bases(field);
                if to_field && !from_end && outside {
                    continue;
                }
                if !outside {
                    return crate::resolve::rejected(
                        "check-into-transform",
                        what,
                        &format!(
                            "the ErrorDetectCorrect of its base container \
                             {}, whose field {field} isn't in a base, may \
                             cover its own entries, which its transform \
                             algorithms transform on their own (undefined \
                             160). XTCE doesn't say whether the check covers \
                             their bytes on the wire or before the transform \
                             (undefined 74)",
                            qname(bkey)
                        ),
                    );
                }
                self.check_into_own(&qname(bkey), field, what)?;
            }
        }
        Ok(())
    }

    /// Applies `--resolve-open transform-check` (undefined 27) to an
    /// ErrorDetectCorrect check of a container with transform algorithms,
    /// or of one it includes, whose field is inside the transformed data:
    /// `before` reads it over the bytes before the transform; `reject`
    /// and `after`, which reads only a check whose field is outside the
    /// transformed data, refuse it.
    ///
    /// # Arguments
    ///
    /// * `what` - What the container is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the issue, unless the reading is `before`.
    fn check_in_transform(&self, what: &str) -> Result<()> {
        let why = "an ErrorDetectCorrect check of a container with transform \
                   algorithms, or of one it includes, covers its bytes before \
                   the transform by one reading and on the wire by another \
                   (undefined 27)";
        match self.resolve.get("transform-check") {
            "reject" => crate::resolve::rejected_offering(
                "transform-check",
                what,
                why,
                &["before"],
            ),
            "after" => unsupported(format!(
                "{what}: it has an ErrorDetectCorrect check whose field is \
                 inside the data its transform algorithms transform. \
                 \x02--resolve-open transform-check:after covers only a \
                 check whose field is outside that data, as the bytes on \
                 the wire hold the field transformed (undefined 27). Give \
                 \x01--resolve-open transform-check:before to cover its \
                 bytes before the transform"
            )),
            _ => Ok(()),
        }
    }

    /// Applies `--resolve-open transform-check` (undefined 27) to a base
    /// container's ErrorDetectCorrect whose field is in a base but whose
    /// bits run into a derived container's entries, transformed on their
    /// own (undefined 160): `after` covers the bytes as sent, after the
    /// transform, as tcs-xtce 0 read a packet's, which its pin gives;
    /// `reject` and `before`, which reads only a check whose field is in
    /// the transformed data, refuse it.
    ///
    /// # Arguments
    ///
    /// * `base`  - The base container's qualified name.
    /// * `field` - The check's field, as the document names it.
    /// * `what`  - What the derived container is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the issue, unless the reading is `after` or
    /// tcs-xtce 0's pin.
    fn check_into_own(
        &self,
        base: &str,
        field: &str,
        what: &str,
    ) -> Result<()> {
        if self.resolve.pinned("transform-check") == Some(0) {
            return Ok(());
        }
        match self.resolve.get("transform-check") {
            "reject" => crate::resolve::rejected_offering(
                "transform-check",
                what,
                &format!(
                    "the ErrorDetectCorrect of its base container {base}, \
                     whose field {field} is in the base, covers its own \
                     entries too, which its transform algorithms transform \
                     on their own. XTCE doesn't say whether the check covers \
                     their bytes as sent or before the transform (undefined \
                     27). transform-check:tcsxtce-0 and all:tcsxtce-0 read it \
                     as after does"
                ),
                &["after"],
            ),
            "before" => unsupported(format!(
                "{what}: the ErrorDetectCorrect of its base container \
                 {base}, whose field {field} is in the base, covers its own \
                 entries too, which its transform algorithms transform on \
                 their own. \x02--resolve-open transform-check:before covers \
                 only a check whose field is in the transformed data: \
                 reading this one before the transform would mean keeping \
                 the bytes both as sent and before the transform (undefined \
                 27). Give \x01--resolve-open transform-check:after to cover \
                 the bytes as sent"
            )),
            _ => Ok(()),
        }
    }

    /// Gives the containers that others derive from.
    ///
    /// # Returns
    ///
    /// Their keys.
    pub(crate) fn derived_keys(&mut self) -> &HashSet<Key> {
        if self.derived.is_none() {
            let mut out = HashSet::new();
            for key in self.containers.keys().to_vec() {
                let (path, sc) = self.containers.get(&key).unwrap().clone();
                if let Some(bc) = &sc.base_container {
                    if let Ok(k) = self.container_key(&bc.container_ref, &path)
                    {
                        out.insert(k);
                    }
                }
            }
            self.derived = Some(out);
        }
        self.derived.as_ref().unwrap()
    }

    /// Gives the containers reached only as candidates of an included abstract
    /// container (contradictory 22): the concrete containers derived directly
    /// from an abstract container that a ContainerRefEntry names, which no
    /// container derives from in turn. They aren't packets of their own, as
    /// their criteria may compare values only the including container holds, as
    /// in the Green Book's pattern with dynamic secondary header matching
    /// (660.1-G-2, 6.2.5, p. 6-3).
    ///
    /// # Returns
    ///
    /// Their keys.
    pub(crate) fn candidate_keys(&mut self) -> &HashSet<Key> {
        if self.candidates.is_none() {
            let mut out = HashSet::new();
            let derived = self.derived_keys().clone();
            let mut included = HashSet::new();
            for (_, (path, sc)) in self.containers.iter() {
                for ch in &sc.entry_list.items {
                    if let x::EntryListChoice::ContainerRefEntry(e) = ch {
                        if let Ok(k) =
                            self.container_key(&e.container_ref, path)
                        {
                            included.insert(k);
                        }
                    }
                }
            }
            for (key, (path, sc)) in self.containers.iter() {
                let base = sc.base_container.as_ref().and_then(|b| {
                    self.container_key(&b.container_ref, path).ok()
                });
                let Some(base) = base else { continue };
                let dynamic = included.contains(&base)
                    && self
                        .containers
                        .get(&base)
                        .is_some_and(|(_, b)| b.abstract_.unwrap_or(false));
                if dynamic
                    && !sc.abstract_.unwrap_or(false)
                    && !derived.contains(key)
                {
                    out.insert(key.clone());
                }
            }
            self.candidates = Some(out);
        }
        self.candidates.as_ref().unwrap()
    }

    /// Makes the id of a Mark for the start of a packet's container's own
    /// entries, where its SizeInBits counts those only, as
    /// [`Compiler::sizing`] finds: a derived container with a size of
    /// its own, or one that is a packet and inherits its base's under
    /// `--resolve-open inherited-size:inherit-literally`.
    ///
    /// # Arguments
    ///
    /// * `key`    - The container's key.
    /// * `sc`     - The XTCE container.
    /// * `node`   - Its node.
    /// * `where_` - What it is, for the refusal.
    ///
    /// # Returns
    ///
    /// The Mark's id, or `None` where the size, if any, counts all of it.
    ///
    /// # Errors
    ///
    /// Unsupported, where `inherited-size:reject` refuses an inherited
    /// size.
    fn own_mark(
        &mut self,
        key: &Key,
        sc: &x::SequenceContainerType,
        node: &Shared<Node>,
        where_: &str,
    ) -> Result<Option<i64>> {
        if sc.base_container.is_none() {
            return Ok(None);
        }
        let own_size = sc
            .binary_encoding
            .as_ref()
            .is_some_and(|b| b.size_in_bits.is_some());
        // An abstract container others derive from is never a packet: a
        // size it inherits sizes theirs, not it.
        let packet = !(node.get(&self.recs).abstract_
            && self.derived_keys().contains(key));
        let own =
            own_size || (packet && self.sizing(key, false, where_, true)?.own);
        Ok(own.then(|| self.next_id()))
    }

    /// Makes the padding that makes a packet of a container occupy the
    /// SizeInBits that sizes it, as [`Compiler::sizing`] finds it: from
    /// the packet's start, or from the Mark at the start of its own
    /// entries where the size counts those only. A container that others
    /// derive from has its padding only when it is the packet (its
    /// `own_items`), after those derived from it have been tried; an
    /// abstract one, never a packet, has none.
    ///
    /// # Arguments
    ///
    /// * `key`    - The container's key.
    /// * `node`   - Its node, with its entries' items.
    /// * `own`    - The id of the Mark at the start of its own entries,
    ///              where its size counts those only.
    /// * `where_` - What it is, for error messages.
    /// * `scope`  - The values decoded before its end.
    ///
    /// # Returns
    ///
    /// The items to put after its entries.
    ///
    /// # Errors
    ///
    /// Unsupported, where `inherited-size:reject` refuses an inherited
    /// size; Invalid, if the entries don't fit the size.
    fn packet_pad(
        &mut self,
        key: &Key,
        node: &Shared<Node>,
        own: Option<i64>,
        where_: &str,
        scope: &[Shared<Local>],
    ) -> Result<Vec<Item>> {
        let derived_from = self.derived_keys().contains(key);
        if derived_from && node.get(&self.recs).abstract_ {
            return Ok(Vec::new());
        }
        let sz = self.sizing(key, false, where_, true)?;
        let all = node.all_items(&self.recs);
        let at = Measure::from(0, own.filter(|_| sz.own));
        let pad =
            self.size_pad(sz.be, &all, at, where_, where_, scope, &sz.path)?;
        if !derived_from {
            return Ok(pad);
        }
        // Its padding is there only when it is the packet.
        node.get_mut(&mut self.recs).own_items = pad;
        Ok(Vec::new())
    }

    /// Compiles a telemetry container's RestrictionCriteria. One that
    /// tests a parameter the packet doesn't carry is refused as not
    /// supported yet, as the Green Book reads it as the parameter's last
    /// recorded value, which needs values kept across packets (undefined
    /// 168).
    ///
    /// # Arguments
    ///
    /// * `rc`     - The criteria.
    /// * `path`   - The key of the SpaceSystem they are written in.
    /// * `scope`  - The values they may compare.
    /// * `where_` - The container, for messages.
    ///
    /// # Returns
    ///
    /// Their terms.
    ///
    /// # Errors
    ///
    /// Unsupported or Invalid, as compiling them refuses them.
    fn restriction_terms(
        &mut self,
        rc: &x::RestrictionCriteriaType,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
    ) -> Result<Vec<Term>> {
        self.condition = Some(CondOf::Restriction);
        let got =
            self.match_(CritRef::restriction(rc), path, scope, where_, None);
        self.condition = None;
        got
    }

    /// Compiles a telemetry entry's IncludeCondition. One that tests a
    /// parameter the packet doesn't carry is refused as not supported yet,
    /// as the Green Book reads it as the parameter's last recorded value,
    /// which needs values kept across packets (undefined 168); under
    /// `--match-implementation include-condition-outside-packet:yamcs` it
    /// is read as Yamcs reads it, each comparison on such a parameter
    /// false, with a warning for each such parameter naming the container,
    /// the entry and the parameter, where Yamcs says nothing. An entry so
    /// left out carries nothing: its parameters are no longer laid out
    /// later, so that a later condition on one is read the same way, as
    /// Yamcs finds it undefined too.
    ///
    /// # Arguments
    ///
    /// * `c`      - The condition.
    /// * `ch`     - The entry.
    /// * `entry`  - The entry, as messages name it.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `scope`  - The values decoded before it.
    /// * `where_` - The container, for messages.
    ///
    /// # Returns
    ///
    /// The condition's terms, or `None` where the entry is left out.
    ///
    /// # Errors
    ///
    /// Unsupported, as compiling the condition refuses it, or for a
    /// segment entry that would be left out, which isn't built.
    fn include_condition(
        &mut self,
        c: &x::MatchCriteriaType,
        ch: &'a x::EntryListChoice,
        entry: &str,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
    ) -> Result<Option<Vec<Term>>> {
        use x::EntryListChoice as E;
        let mut rest = None;
        if self.resolve.departs(INCLUDE_OUTSIDE).is_some() {
            let mut missing = Vec::new();
            let pruned = self.prune_outside(c, path, scope, &mut missing);
            let never = pruned == Pruned::Never;
            let segment = matches!(
                ch,
                E::ParameterSegmentRefEntry(_)
                    | E::ContainerSegmentRefEntry(_)
                    | E::StreamSegmentEntry(_)
            );
            if never && segment {
                return unsupported(format!(
                    "{where_}: {entry}: its IncludeCondition tests parameter \
                     {}, which this packet doesn't carry (undefined 168), \
                     so \u{2}--match-implementation {INCLUDE_OUTSIDE}:yamcs \
                     would leave the entry out; leaving out a segment entry, \
                     one part of a value or container laid out in segments, \
                     is not built: change the document",
                    missing.join(", ")
                ));
            }
            let then = if never {
                "so the entry is left out"
            } else {
                "so the condition's other comparisons alone decide whether \
                 the entry is included"
            };
            for name in &missing {
                self.warn(format!(
                    "{where_}: {entry}: its IncludeCondition tests parameter \
                     {name}, which this packet doesn't carry (undefined \
                     168); under \u{2}--match-implementation \
                     {INCLUDE_OUTSIDE}:yamcs a comparison on it is false, as \
                     Yamcs takes it, {then}"
                ));
            }
            match pruned {
                Pruned::Never => {
                    let mut gone = HashSet::new();
                    self.laid_out_entry(ch, path, &mut Vec::new(), &mut gone);
                    for key in gone {
                        let held =
                            scope.iter().any(|l| l.get(&self.recs).key == key);
                        if !held {
                            self.ahead.remove(&key);
                        }
                    }
                    return Ok(None);
                }
                Pruned::Kept => {}
                Pruned::Rest(m) => rest = Some(m),
            }
        }
        let c = rest.as_ref().unwrap_or(c);
        self.condition = Some(CondOf::Entry {
            entry: entry.to_string(),
        });
        let got =
            self.match_(CritRef::match_criteria(c), path, scope, where_, None);
        self.condition = None;
        got.map(Some)
    }

    /// Gives the BinaryEncoding whose SizeInBits places a container's
    /// entries located from its end, the key of the SpaceSystem that
    /// encoding is written in, and the Mark the end is measured from. A
    /// derived container's own SizeInBits counts its own entries only
    /// (the user's decision Q-dp-4, 2026-12-31), so its end is that size
    /// from the start of its own entries (Q-dp-6, 2027-01-01). A packet's
    /// own container without a BinaryEncoding has the size
    /// [`Compiler::sizing`] finds, read as `--resolve-open inherited-size`
    /// says (ambiguous 9): under `whole-packet` its end is that size from
    /// the packet's start, under `inherit-literally` from the start of
    /// its own entries, and under `not-inherited` it has none. A
    /// container that others derive from, an included one, or one whose
    /// own entries a transform takes otherwise keeps its own, which is
    /// none here.
    ///
    /// # Arguments
    ///
    /// * `sc`     - The XTCE container.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    /// * `stack`  - The keys of the containers being compiled, the
    ///              outermost first and this one's last.
    /// * `start`  - The id of the Mark at the container's start; 0 is the
    ///              packet's start.
    /// * `own`    - The id of the Mark at the start of its own entries,
    ///              where its size counts those only.
    /// * `where_` - What it is, for the refusal.
    ///
    /// # Returns
    ///
    /// The BinaryEncoding, if any, the SpaceSystem's key, and the id of
    /// the Mark its end is measured from.
    ///
    /// # Errors
    ///
    /// Unsupported, where `inherited-size:reject` refuses an inherited
    /// size.
    fn end_sized(
        &mut self,
        sc: &'a x::SequenceContainerType,
        path: &Key,
        stack: &[Key],
        start: i64,
        own: Option<i64>,
        where_: &str,
    ) -> Result<(Bin<'a>, Key, i64)> {
        let own_be = sc.binary_encoding.as_ref();
        let sizes = own_be.is_some_and(|b| b.size_in_bits.is_some())
            && !has_transform(own_be);
        if let (true, true, Some(o)) = (sizes, sc.base_container.is_some(), own)
        {
            return Ok((own_be, path.clone(), o));
        }
        let mine = (own_be, path.clone(), start);
        let [key] = stack else {
            return Ok(mine);
        };
        if own_be.is_some()
            || start != 0
            || sc.base_container.is_none()
            || self.derived_keys().contains(key)
        {
            return Ok(mine);
        }
        let sz = self.sizing(key, false, where_, true)?;
        let from = if sz.own { own.unwrap_or(start) } else { start };
        Ok((sz.be, sz.path, from))
    }

    /// Compiles a container's entries into items.
    ///
    /// # Arguments
    ///
    /// * `sc`          - The XTCE container.
    /// * `path`        - The key of the SpaceSystem it is defined in.
    /// * `stack`       - The keys of the containers being compiled, the
    ///                   outermost first and this one's last.
    /// * `start`       - The id of the Mark at the container's start.
    /// * `own`         - The id of the Mark the caller puts at the start
    ///                   of its own entries, where its SizeInBits counts
    ///                   those only (see [`Compiler::sizing`]), from
    ///                   which its end is measured.
    /// * `scope`       - The values read so far; grows as entries are added.
    /// * `conditional` - Whether the container is inside an IncludeCondition.
    ///
    /// # Returns
    ///
    /// The items.
    ///
    /// # Errors
    ///
    /// Unsupported, if an entry uses something not supported; Cycle, if a
    /// container includes itself.
    #[allow(clippy::too_many_arguments)] // a container and its context
    pub(crate) fn tm_items(
        &mut self,
        sc: &'a x::SequenceContainerType,
        path: &Key,
        stack: &[Key],
        start: i64,
        own: Option<i64>,
        scope: &mut Vec<Shared<Local>>,
        conditional: bool,
    ) -> Result<Vec<Item>> {
        use x::EntryListChoice as E;
        let mut items: Vec<Item> = Vec::new();
        let mut segs = Segs::default();
        let where_ = format!("container {}", qname(stack.last().unwrap()));
        super::refuse_own_ancillary(
            &|w| sc.write_xml(w, "SequenceContainer"),
            &where_,
        )?;
        super::refuse_rate_bounds(
            sc.default_rate_in_stream.as_ref(),
            sc.rate_in_stream_set.as_ref(),
            &where_,
        )?;
        self.check_rate_streams(sc.rate_in_stream_set.as_ref(), path, &where_)?;
        self.check_locations(sc.binary_encoding.as_ref(), &where_)?;
        let (be, end_path, end) =
            self.end_sized(sc, path, stack, start, own, &where_)?;
        let cs: Vec<(SegRef<'a>, SegCond)> = sc
            .entry_list
            .items
            .iter()
            .filter_map(|ch| match ch {
                E::ContainerSegmentRefEntry(e) => Some((
                    SegRef::Container(e),
                    e.include_condition
                        .as_ref()
                        .map(|c| CritRef::match_criteria(c).xml_text()),
                )),
                _ => None,
            })
            .collect();
        if !cs.is_empty() {
            let w = where_.clone();
            self.plan_container_segments(
                &cs,
                path,
                scope,
                &where_,
                &mut segs,
                &mut |c, e, inner| {
                    let SegRef::Container(e) = e else {
                        unreachable!("a container segment")
                    };
                    let k = c.container_key(&e.container_ref, path)?;
                    if stack.contains(&k) {
                        return Err(c.cycle(
                            path,
                            e.at,
                            &format!("{w}: container includes itself, a loop"),
                        ));
                    }
                    let cond = e.include_condition.is_some();
                    c.include_once(&k, stack, inner, &w, cond)
                },
            )?;
        }
        let pending = self.tail_fills.len();
        for (n, ch) in sc.entry_list.items.iter().enumerate() {
            let en = entry(ch);
            let entry_fills = self.tail_fills.len();
            let cond = match en.cond {
                Some(c) => {
                    let text = entry_text(n + 1, en.kind, en.name);
                    match self
                        .include_condition(c, ch, &text, path, scope, &where_)?
                    {
                        Some(terms) => Some(terms),
                        // Left out under --match-implementation
                        // include-condition-outside-packet:yamcs
                        // (undefined 168).
                        None => continue,
                    }
                }
                None => None,
            };
            let loc = self.location(
                en.loc.map(LocRef::P),
                start,
                end,
                path,
                scope,
                &where_,
                None,
            )?;
            let mut out = loc;
            match ch {
                E::ParameterSegmentRefEntry(_)
                | E::ContainerSegmentRefEntry(_)
                | E::StreamSegmentEntry(_) => {
                    let seg = match ch {
                        E::ParameterSegmentRefEntry(e) => SegRef::Param(e),
                        E::ContainerSegmentRefEntry(e) => SegRef::Container(e),
                        E::StreamSegmentEntry(e) => SegRef::Stream(e),
                        _ => unreachable!("a segment"),
                    };
                    let es = match out.last() {
                        Some(Item::EndSeek(es)) => Some(es.clone()),
                        _ => None,
                    };
                    let before = scope.clone();
                    let got = self.segment(
                        seg,
                        path,
                        &where_,
                        &mut segs,
                        cond.as_deref(),
                        scope,
                        None,
                    )?;
                    let mut after = Vec::new();
                    if let Some(es) = es {
                        let bits =
                            self.segment_bits(seg, path, &where_, &segs, &got)?;
                        let (s, a) = self.end_seek(
                            &es,
                            be,
                            segment_sized(&got, bits),
                            &where_,
                            Some(&before),
                            &end_path,
                            None,
                        )?;
                        put_place(&mut out, s);
                        after = a;
                    }
                    out.extend(got);
                    out.extend(after);
                }
                E::IndirectParameterRefEntry(e) => {
                    let ind = (
                        e.alias_name_space.as_deref(),
                        RepeatRef::of(e.repeat_entry.as_ref()),
                        &e.parameter_instance,
                    );
                    let before = scope.clone();
                    let got = self.indirect(ind, path, scope, &where_, None)?;
                    self.end_indirect(
                        &mut out, got, be, &where_, &before, &end_path, None,
                    )?;
                }
                E::ParameterRefEntry(_) | E::ArrayParameterRefEntry(_) => {
                    let (pref, rp, dl) = match ch {
                        E::ParameterRefEntry(e) => {
                            (&e.parameter_ref, e.repeat_entry.as_ref(), None)
                        }
                        E::ArrayParameterRefEntry(e) => (
                            &e.parameter_ref,
                            e.repeat_entry.as_ref(),
                            e.dimension_list.as_ref(),
                        ),
                        _ => unreachable!("a parameter entry"),
                    };
                    let local = self.param_local(pref, path)?;
                    let local =
                        self.subset(local, dl.map(dims_p), path, &where_)?;
                    let local =
                        self.repeat(local, RepeatRef::of(rp), path, &where_)?;
                    let local = self.bind(local, scope, &where_, None)?;
                    let mut after = Vec::new();
                    if let Some(Item::EndSeek(es)) = out.last() {
                        let es = es.clone();
                        let (s, a) = self.end_seek(
                            &es,
                            be,
                            EndSized::Value(local),
                            &where_,
                            Some(scope),
                            &end_path,
                            None,
                        )?;
                        put_place(&mut out, s);
                        after = a;
                    }
                    out.push(Item::Value(Value {
                        local,
                        assembled: 0,
                    }));
                    out.extend(after);
                    scope.push(local);
                }
                E::ContainerRefEntry(e) => {
                    let before = scope.clone();
                    let got = self.container_ref(
                        e,
                        path,
                        stack,
                        scope,
                        &where_,
                        conditional || cond.is_some(),
                    )?;
                    let name = e.container_ref.to_string();
                    self.end_place(
                        &mut out,
                        got,
                        |c, got| included_sized(got, &name, &where_, &c.recs),
                        be,
                        &where_,
                        &before,
                        &end_path,
                        None,
                    )?;
                }
            }
            // A parameter whose dataSource isn't telemetered (undefined
            // 170), once the entry is otherwise read.
            if let (
                E::ParameterRefEntry(_)
                | E::ArrayParameterRefEntry(_)
                | E::ParameterSegmentRefEntry(_),
                Some(pref),
            ) = (ch, en.name)
            {
                let entry = entry_text(n + 1, en.kind, en.name);
                self.placed_source(pref, path, &where_, &entry)?;
                self.placed_constant(pref, path, &where_, &entry, &out)?;
            }
            let rules = self.next_rules();
            Self::next_seek(
                &mut items,
                &mut out,
                &where_,
                rules,
                cond.as_deref(),
                &self.recs,
            )?;
            match cond {
                None => items.extend(out),
                Some(cond) => {
                    for it in walk(&out, true, &self.recs) {
                        if let Item::Value(v) = it {
                            v.local.get_mut(&mut self.recs).optional = true;
                        }
                    }
                    // An entry there only under its condition ends the
                    // packet only when it is there.
                    out.extend(
                        self.tail_fills.drain(entry_fills..).map(Item::Fill),
                    );
                    items.push(Item::Cond(Cond {
                        criteria: cond,
                        items: out,
                        group: 0,
                        choice: Choice::Exclusive,
                        alt: Alt::Entry,
                        forward: false,
                    }));
                }
            }
        }
        items.extend(self.tail_fills.drain(pending..).map(Item::Fill));
        Self::no_next(&items, &where_, &self.recs)?;
        self.raw_segments(&mut items, segs, scope)?;
        Ok(items)
    }

    /// Compiles a ContainerRefEntry: the container's items, or a value of
    /// its aggregate when it is repeated.
    ///
    /// # Arguments
    ///
    /// * `e`           - The entry.
    /// * `path`        - The key of the SpaceSystem it is in.
    /// * `stack`       - The keys of the containers being compiled.
    /// * `scope`       - The values read so far; grows.
    /// * `where_`      - What it is in, for error messages.
    /// * `conditional` - Whether it is inside an IncludeCondition.
    ///
    /// # Returns
    ///
    /// The items.
    ///
    /// # Errors
    ///
    /// Unsupported, if the container can't be included so; Cycle, if it
    /// includes itself.
    fn container_ref(
        &mut self,
        e: &'a x::ContainerRefEntryType,
        path: &Key,
        stack: &[Key],
        scope: &mut Vec<Shared<Local>>,
        where_: &str,
        conditional: bool,
    ) -> Result<Vec<Item>> {
        let ckey = self.container_key(&e.container_ref, path)?;
        if stack.contains(&ckey) {
            return Err(self.cycle(
                path,
                e.at,
                &format!("{where_}: container includes itself, a loop"),
            ));
        }
        let (_, inc) = self.container_table(false).get(&ckey).unwrap().clone();
        let dynamic = inc.abstract_.unwrap_or(false)
            && self.derived_keys().contains(&ckey);
        let mut out = Vec::new();
        if dynamic && e.repeat_entry.is_some() {
            return unsupported(format!(
                "{where_}: a repeated ContainerRefEntry to abstract container \
                 {}, which others derive from: tcs-xtce doesn't yet repeat \
                 the derived containers it includes, laid over one another \
                 (contradictory 22); include it once",
                qname(&ckey)
            ));
        }
        if e.repeat_entry.is_some() {
            let rp = RepeatRef::of(e.repeat_entry.as_ref());
            out.push(self.repeated_container(
                &ckey, false, rp, path, where_, stack, scope, None,
            )?);
            return Ok(out);
        }
        out.extend(self.include_once(
            &ckey,
            stack,
            scope,
            where_,
            conditional,
        )?);
        Ok(out)
    }

    /// Compiles a container included once, as a ContainerRefEntry without
    /// a RepeatEntry includes it: a Mark at its start, its bases' entries
    /// and its own, those of the containers derived from it when it is
    /// abstract and others derive from it, padding to its size, and its
    /// checks, all in a Transform when it has transform algorithms.
    ///
    /// # Arguments
    ///
    /// * `ckey`        - The container's key.
    /// * `stack`       - The keys of the containers being compiled.
    /// * `scope`       - The values read so far; grows.
    /// * `where_`      - What includes it, for error messages.
    /// * `conditional` - Whether it is inside an IncludeCondition.
    ///
    /// # Returns
    ///
    /// The items.
    ///
    /// # Errors
    ///
    /// As [`Compiler::tm_items`]; Cycle, if it includes itself.
    pub(crate) fn include_once(
        &mut self,
        ckey: &Key,
        stack: &[Key],
        scope: &mut Vec<Shared<Local>>,
        where_: &str,
        conditional: bool,
    ) -> Result<Vec<Item>> {
        let ckey = ckey.clone();
        let (cpath, inc) =
            self.container_table(false).get(&ckey).unwrap().clone();
        let dynamic = inc.abstract_.unwrap_or(false)
            && self.derived_keys().contains(&ckey);
        let mut out = Vec::new();
        let m = self.next_id();
        let mut inner = vec![Item::Mark(Mark { id: m })];
        // The values its size may come from, read before it.
        let before = scope.len();
        // A derived container is its bases' entries, then its own.
        let chain = self.include_chain(&ckey, stack, where_, false)?;
        let be = inc.binary_encoding.as_ref();
        let what = format!("{where_}: container {}", qname(&ckey));
        let inherits = inherits_entries(&chain);
        // Under derived-transform-span:own-entries its transform covers
        // its own entries only, as a base's does (undefined 160).
        let own = self.own_transform(be, inherits, dynamic, true, &what)?;
        if own {
            self.base_checks_into_own(&chain, &what)?;
        }
        // The size that sizes it, and what that counts (the user's
        // decisions Q-dp-4, 2026-12-31, and Q-dp-6, 2027-01-01).
        let sz = self.sizing(&ckey, false, &what, true)?;
        if dynamic {
            self.dynamic_sizing(&ckey, sz.be, &what)?;
        }
        // The bases whose ErrorDetectCorrect checks cover the container
        // from its start, as a base's cover a packet extending it.
        let (items, covering, own_mark) = self.chain_items(
            &chain,
            stack,
            m,
            scope,
            where_,
            conditional,
            false,
            false,
            own,
            sz.own,
        )?;
        inner.extend(items);
        let at = Measure::from(m, own_mark);
        // Under inherited-size:inherit-literally and not-inherited, the
        // size of an abstract container included with those derived from
        // it sizes it only where none of them is taken: its own entries
        // alone, padded to it after the group, where its arm for none
        // taken holds (ambiguous 9, contradictory 22). Under whole-packet
        // it sizes the whole included container, whichever are taken.
        let split = dynamic && !self.resolve.is(INHERITED_SIZE, "whole-packet");
        let alone = if split {
            self.size_pad(sz.be, &inner, at, where_, &what, scope, &sz.path)?
        } else {
            Vec::new()
        };
        if dynamic {
            let mut st = stack.to_vec();
            st.push(ckey.clone());
            let arms =
                self.derived_arms(&ckey, &st, &inner, m, scope, where_, alone)?;
            inner.extend(arms);
        }
        if !split {
            let pad = self
                .size_pad(sz.be, &inner, at, where_, &what, scope, &sz.path)?;
            inner.extend(pad);
        }
        // The bases' checks end where the container ends: inside its
        // transform, if it covers the whole container, which then makes
        // them; on the wire, if it covers only its own entries.
        for (kbe, kp, kname) in covering {
            let got = self.included_edc(
                kbe,
                &kp,
                &kname,
                m,
                scope,
                conditional,
                where_,
            )?;
            inner.extend(got);
        }
        let wrapped = self.wrap_transform(
            if own { None } else { be },
            inner,
            m,
            where_,
            &cpath,
            &qname(&ckey),
            Some((&scope[..before], None)),
            &scope[..before],
        )?;
        out.extend(wrapped);
        let got = self.included_edc(
            be,
            &cpath,
            &qname(&ckey),
            m,
            scope,
            conditional,
            where_,
        )?;
        out.extend(got);
        Ok(out)
    }

    /// Compiles what a ContainerRefEntry to an abstract container that
    /// others derive from includes after the abstract container's own
    /// entries: the concrete containers derived from it whose
    /// RestrictionCriteria hold, each with its own entries, as the Element
    /// Description says (660.1-G-2, 4.3.4.8.5.2, p. 4-143, and 5.5, p.
    /// 5-15): every one, each from where the first starts, laid over one
    /// another, a union in which one container overlays the other (5.5;
    /// contradictory 22). Where none
    /// holds, the abstract container is included alone. The Element
    /// Description speaks only of concrete containers derived from the
    /// abstract one; one derived from it that is abstract, or that others
    /// derive from in turn, is refused, as what that includes isn't yet
    /// decided.
    ///
    /// A derived container's own BinaryEncoding's SizeInBits, which counts
    /// its own entries only, from where the included container's entries
    /// end (the user's decision Q-dp-4, 2026-12-31), is each one's extent,
    /// measured so too, its entries only checked against it in its own
    /// items, and the padding up to it put after the group, where no
    /// other's fields
    /// are (see [`overlay_fills`]), as the schema says a container's
    /// SizeInBits is the bits it occupies (incomplete 41). Where its
    /// entries may run past the size, that holds only under
    /// `--resolve-open union-size:declared-size`, and `reject` refuses it.
    /// Under `--resolve-open inherited-size:inherit-literally`, one
    /// without a BinaryEncoding of its own inherits the size that sizes
    /// the included container (the Element Description's Table 4-19, p.
    /// 4-153), which counts its own entries, as its own would, and is
    /// placed the same way; under the other readings it has none here.
    ///
    /// Where `alone` holds padding, the included container's size sizes
    /// it where none of the derived containers is taken, its own entries
    /// alone (ambiguous 9): an arm for none taken follows the group, a
    /// Cond whose criterion, a NoneOf of each one's criteria, holds where
    /// none of theirs does. It is tested after the group, as the
    /// padding of those with a size is, on the values before them all,
    /// which are there whichever are taken; none is, where one of them
    /// has no criteria, which always hold.
    ///
    /// # Arguments
    ///
    /// * `base`   - The key of the container the others derive from.
    /// * `stack`  - The keys of the containers being compiled, `base`'s
    ///              last.
    /// * `head`   - The items of the included container before the derived
    ///              ones, from the Mark at its start, which place the
    ///              start of the derived containers' own entries.
    /// * `m`      - The id of the Mark at the included container's start.
    /// * `scope`  - The values read so far; grows.
    /// * `where_` - What includes it, for error messages.
    /// * `alone`  - The padding up to the included container's size
    ///              where none of those derived from it is taken; empty
    ///              where it has none then.
    ///
    /// # Returns
    ///
    /// One Cond for each derived container, the alternatives of a group
    /// laid over one another, then one for each with a size, padding up
    /// to it where its criteria hold, then one holding `alone` where
    /// none of theirs does.
    ///
    /// # Errors
    ///
    /// Unsupported, for a derived container with a BinaryEncoding with
    /// checks or transform algorithms, which aren't yet placed so, one
    /// with a SizeInBits its entries may run past under
    /// `union-size:reject`, or beside one the included container has, or
    /// one that is abstract or that others derive from; Cycle, if one
    /// includes itself; and as [`Compiler::tm_items`], [`Compiler::match_`]
    /// and
    /// [`Compiler::container_size`].
    #[allow(clippy::too_many_arguments)] // the arms and the packet's context
    fn derived_arms(
        &mut self,
        base: &Key,
        stack: &[Key],
        head: &[Item],
        m: i64,
        scope: &mut Vec<Shared<Local>>,
        where_: &str,
        alone: Vec<Item>,
    ) -> Result<Vec<Item>> {
        let mut kids = Vec::new();
        for (k, (kp, kc)) in self.containers.iter() {
            let derived = kc.base_container.as_ref().is_some_and(|b| {
                self.container_key(&b.container_ref, kp).ok().as_ref()
                    == Some(base)
            });
            if derived {
                kids.push((k.clone(), kp.clone(), *kc));
            }
        }
        // The BinaryEncoding that sizes each, and the key of the
        // SpaceSystem it is written in: its own, or, under
        // inherited-size:inherit-literally, the one it inherits.
        let literal = self.resolve.is(INHERITED_SIZE, "inherit-literally");
        let mut sizes = Vec::new();
        for (k, kp, kc) in &kids {
            sizes.push(match &kc.binary_encoding {
                Some(be) => (Some(be), kp.clone()),
                None if literal => self.sized(k),
                None => (None, kp.clone()),
            });
        }
        let group = self.next_id();
        // Each one's criteria see only the values before them all, which
        // are there whichever are taken.
        let before = scope.clone();
        // Each one's own entries start where the included container's
        // end, where this Mark is, if any has a size of its own: that
        // counts its own entries only, from here (the user's decision
        // Q-dp-4, 2026-12-31).
        let sized = sizes
            .iter()
            .any(|(be, _)| be.is_some_and(|b| b.size_in_bits.is_some()));
        let own = sized.then(|| self.next_id());
        let mut out: Vec<Item> =
            own.map(|id| Item::Mark(Mark { id })).into_iter().collect();
        let mut head = head.to_vec();
        head.extend(out.iter().cloned());
        // The criteria of each taken whose size is its own, and the padding
        // up to that size, after them all.
        let mut after = Vec::new();
        // Each one's criteria, for the arm for none taken.
        let mut each = Vec::new();
        for ((k, kp, kc), (sbe, spath)) in kids.into_iter().zip(sizes) {
            if stack.contains(&k) {
                return Err(self.cycle(
                    &kp,
                    kc.at,
                    &format!("{where_}: container includes itself, a loop"),
                ));
            }
            if kc.abstract_.unwrap_or(false) || self.derived_keys().contains(&k)
            {
                return unsupported(format!(
                    "{where_}: container {}, derived from abstract container \
                     {} that it includes, is {}, and the Element Description \
                     speaks only of concrete containers derived from the one \
                     included (660.1-G-2, 5.5, p. 5-15): what the union of \
                     the derived containers includes then isn't decided \
                     yet",
                    qname(&k),
                    qname(base),
                    if kc.abstract_.unwrap_or(false) {
                        "abstract"
                    } else {
                        "one others derive from"
                    }
                ));
            }
            let kbe = kc.binary_encoding.as_ref();
            self.derived_arm_encoding(kbe, base, &k, where_)?;
            let criteria = match kc
                .base_container
                .as_ref()
                .and_then(|b| b.restriction_criteria.as_ref())
            {
                Some(rc) => self.restriction_terms(rc, &kp, &before, where_)?,
                None => Vec::new(),
            };
            let mut st = stack.to_vec();
            st.push(k.clone());
            let mut items = self.tm_items(kc, &kp, &st, m, own, scope, true)?;
            // Its own size, from the start of its own entries.
            let what = format!("{where_}: container {}", qname(&k));
            let mut all = head.clone();
            all.extend(items.iter().cloned());
            let at = Measure::from(m, own);
            let sized =
                self.container_size(sbe, &all, at, &what, scope, &spath)?;
            if let Some(sf) = sized {
                if !sf.holds && self.resolve.is(UNION_SIZE, "reject") {
                    return crate::resolve::rejected(
                        UNION_SIZE,
                        &what,
                        &format!(
                            "derived from abstract container {} that it \
                             includes, it has a BinaryEncoding with a \
                             SizeInBits its entries may run past; its \
                             entries are laid over those of the other \
                             containers that match, and XTCE doesn't say \
                             how far the block they take reaches where a \
                             container's entries run past its own size \
                             (incomplete 41)",
                            qname(base)
                        ),
                    );
                }
                let (check, pad) = overlay_fills(sf, at.from, where_);
                items.extend(check.map(Item::Fill));
                after.push((criteria.clone(), pad));
            }
            for it in walk(&items, true, &self.recs) {
                if let Item::Value(v) = it {
                    v.local.get_mut(&mut self.recs).optional = true;
                }
            }
            each.push(criteria.clone());
            out.push(Item::Cond(Cond {
                criteria,
                items,
                group,
                choice: Choice::Overlay,
                alt: Alt::Container {
                    base: qname(base),
                    container: qname(&k),
                },
                forward: false,
            }));
        }
        // The overlay is as long as the furthest of the sizes of those
        // taken, padded after all their entries (incomplete 41).
        for (criteria, pad) in after {
            out.push(Item::Cond(Cond {
                criteria,
                items: vec![Item::Fill(pad)],
                group: 0,
                choice: Choice::Exclusive,
                alt: Alt::Entry,
                forward: false,
            }));
        }
        // Where none is taken, the included container alone, padded to
        // its size; never, where one has no criteria and so always is.
        if !alone.is_empty() && each.iter().all(|c| !c.is_empty()) {
            let mut any = Vec::new();
            for terms in each {
                let text = and_text(&terms, &self.recs);
                any.push(Term::AllOf(Shared::new(
                    &mut self.recs,
                    AllOf { terms, text },
                )));
            }
            let text: Vec<String> =
                any.iter().map(|t| t.text(&self.recs)).collect();
            let none = AnyOf {
                terms: any,
                text: text.join(" or "),
            };
            out.push(Item::Cond(Cond {
                criteria: vec![Term::NoneOf(Shared::new(&mut self.recs, none))],
                items: alone,
                group: 0,
                choice: Choice::Exclusive,
                alt: Alt::Entry,
                forward: false,
            }));
        }
        Ok(out)
    }

    /// Reads the SizeInBits of an abstract container included with those
    /// derived from it, which those without a size of their own inherit
    /// (the Element Description's Table 4-19, p. 4-153), as
    /// `--resolve-open inherited-size` says (ambiguous 9): refused under
    /// `reject`; under `whole-packet`, which tcs-xtce 0 read, it sizes the
    /// included container, the derived one taken included. Under
    /// `inherit-literally` and `not-inherited` it passes: the size counts
    /// a derived container's own entries, or nothing, where one is taken,
    /// and the abstract container's own entries only where none is, as
    /// [`Compiler::derived_arms`] places it.
    ///
    /// # Arguments
    ///
    /// * `base`   - The abstract container's key.
    /// * `be`     - The BinaryEncoding that sizes it, as
    ///              [`Compiler::sizing`] finds it.
    /// * `what`   - What it is, for the refusals.
    ///
    /// # Errors
    ///
    /// Unsupported, as above.
    fn dynamic_sizing(
        &self,
        base: &Key,
        be: Bin<'_>,
        what: &str,
    ) -> Result<()> {
        if !be.is_some_and(|b| b.size_in_bits.is_some()) || has_transform(be) {
            return Ok(());
        }
        let reading = self.resolve.get(INHERITED_SIZE);
        match reading {
            "reject" => crate::resolve::rejected(
                INHERITED_SIZE,
                what,
                &format!(
                    "abstract container {} has a SizeInBits, which the \
                     Element Description's Table 4-19 (p. 4-153) gives \
                     the containers derived from it that it includes; a \
                     derived container's own SizeInBits counts its own \
                     entries only (660.1-G-2, 9.3.2.5), and nothing says \
                     whether an inherited one counts its own entries too, \
                     sizes nothing, or counts the whole container, the \
                     abstract one's entries too (ambiguous 9)",
                    qname(base)
                ),
            ),
            _ => Ok(()),
        }
    }

    /// Refuses the BinaryEncoding of a container derived from an included
    /// abstract one where [`Compiler::derived_arms`] doesn't yet place it:
    /// checks or transform algorithms, or, under `--resolve-open
    /// inherited-size:whole-packet`, a SizeInBits beside one the included
    /// container has, which sizes the whole included container there. A
    /// SizeInBits alone passes, as does one beside the included
    /// container's under the other readings: it is the container's
    /// extent, and the included container's applies only where none of
    /// those derived from it is taken, as [`Compiler::derived_arms`]
    /// says.
    ///
    /// # Arguments
    ///
    /// * `kbe`    - The derived container's own BinaryEncoding, if any.
    /// * `base`   - The key of the abstract container it derives from.
    /// * `k`      - The derived container's key.
    /// * `where_` - What includes them, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, as above.
    fn derived_arm_encoding(
        &self,
        kbe: Bin<'_>,
        base: &Key,
        k: &Key,
        where_: &str,
    ) -> Result<()> {
        let Some(be) = kbe else {
            return Ok(());
        };
        let (bbe, _) = self.sized(base);
        let (k, base) = (qname(k), qname(base));
        if !edc_items(kbe).is_empty() || has_transform(kbe) {
            return unsupported(format!(
                "{where_}: container {k}, derived from abstract container \
                 {base} that it includes, has a BinaryEncoding with \
                 ErrorDetectCorrect checks or transform algorithms, which \
                 tcs-xtce doesn't yet place in the union of the derived \
                 containers (contradictory 22)"
            ));
        }
        if be.size_in_bits.is_none() {
            return Ok(());
        }
        let whole = self.resolve.is(INHERITED_SIZE, "whole-packet");
        if whole && bbe.is_some_and(|b| b.size_in_bits.is_some()) {
            return unsupported(format!(
                "{where_}: container {k}, derived from abstract container \
                 {base} that it includes, has a SizeInBits, and so does \
                 {base} or a container it derives from, which \
                 \x02--resolve-open inherited-size:whole-packet reads as \
                 the size of the whole included container, whichever \
                 derived container is taken, beside {k}'s own: give the \
                 size to one of them only, or give inherited-size \
                 inherit-literally or not-inherited, under which {base}'s \
                 size counts only where none of those derived from it is \
                 taken"
            ));
        }
        Ok(())
    }

    /// Compiles the entries of a container included once or repeated,
    /// through its bases: each base's entries, then its own. A base with
    /// transform algorithms has its own entries transformed, as in a
    /// packet extending it, and its checks in its transform; each base's
    /// RestrictionCriteria must hold, asserted in a command.
    ///
    /// # Arguments
    ///
    /// * `chain`       - The container's chain, as
    ///                   [`Compiler::include_chain`] gives it.
    /// * `stack`       - The keys of the containers being compiled.
    /// * `m`           - The id of the Mark at the container's start.
    /// * `scope`       - The values read so far; grows.
    /// * `where_`      - What it is, for error messages.
    /// * `conditional` - Whether it is inside an IncludeCondition.
    /// * `tc`          - Whether it is one a command may include, whose
    ///                   bases may have no checks or transform algorithms.
    /// * `cover_last`  - Whether the container's own checks, when it has
    ///                   no transform algorithms, cover it with its
    ///                   bases', rather than being made by its caller.
    /// * `own_last`    - Whether the container's own transform algorithms
    ///                   cover only its own entries, as a base's do
    ///                   (`--resolve-open derived-transform-span:own-entries`,
    ///                   undefined 160), rather than being applied by its
    ///                   caller to the whole container.
    /// * `sized_last`  - Whether the size that sizes the container, as
    ///                   [`Compiler::sizing`] finds it, counts its own
    ///                   entries only.
    ///
    /// # Returns
    ///
    /// The items; the ErrorDetectCorrect of each container of the chain
    /// whose checks cover the container: its BinaryEncoding, the key of
    /// its SpaceSystem and its qualified name; and the id of the Mark at
    /// the start of the container's own entries, where `sized_last` says
    /// its size counts those only. A base's own SizeInBits, which counts
    /// its own entries only (the user's decision Q-dp-4, 2026-12-31),
    /// gets a Mark at their start too, from which its end is measured.
    ///
    /// # Errors
    ///
    /// Unsupported, for a command's base with checks or transform
    /// algorithms (undefined 81); otherwise as [`Compiler::tm_items`] and
    /// [`Compiler::match_`].
    #[allow(clippy::too_many_arguments)] // a chain and the packet's context
    fn chain_items(
        &mut self,
        chain: &[(Key, &'a x::SequenceContainerType, Key)],
        stack: &[Key],
        m: i64,
        scope: &mut Vec<Shared<Local>>,
        where_: &str,
        conditional: bool,
        tc: bool,
        cover_last: bool,
        own_last: bool,
        sized_last: bool,
    ) -> Result<(Vec<Item>, Vec<Covering<'a>>, Option<i64>)> {
        let mut items = Vec::new();
        let mut covering: Vec<Covering<'a>> = Vec::new();
        let mut last_mark = None;
        for (i, (kp, kc, kkey)) in chain.iter().enumerate() {
            let kbe = kc.binary_encoding.as_ref();
            let base = i + 1 < chain.len();
            if tc && base && !edc_items(kbe).is_empty() {
                return super::commands::base_check_transform(
                    where_,
                    &qname(kkey),
                    "ErrorDetectCorrect",
                );
            }
            if tc && base && has_transform(kbe) {
                return super::commands::base_check_transform(
                    where_,
                    &qname(kkey),
                    "transform algorithms",
                );
            }
            let mut st = stack.to_vec();
            st.push(kkey.clone());
            if (base || own_last) && has_transform(kbe) {
                // A base's own entries are transformed, as in a packet
                // extending it, and so are the container's own under
                // derived-transform-span:own-entries; its checks are in
                // its transform.
                let mk = self.next_id();
                let before = scope.len();
                let mut own = vec![Item::Mark(Mark { id: mk })];
                own.extend(self.tm_items(
                    kc,
                    kp,
                    &st,
                    mk,
                    Some(mk),
                    scope,
                    conditional,
                )?);
                let outer = scope[..before].to_vec();
                items.extend(self.wrap_transform(
                    kbe,
                    own,
                    mk,
                    where_,
                    kp,
                    &qname(kkey),
                    Some((&outer, None)),
                    &outer,
                )?);
            } else {
                // Its own size counts its own entries only, from a Mark
                // at their start (Q-dp-4), as does an inherited one that
                // `sized_last` says does.
                let own_size = i > 0
                    && kbe.is_some_and(|b| b.size_in_bits.is_some())
                    && !has_transform(kbe);
                let own = (own_size || (!base && sized_last && i > 0))
                    .then(|| self.next_id());
                if let Some(id) = own {
                    items.push(Item::Mark(Mark { id }));
                }
                if !base {
                    last_mark = own;
                }
                items.extend(self.tm_items(
                    kc,
                    kp,
                    &st,
                    m,
                    own,
                    scope,
                    conditional,
                )?);
                if (base || cover_last)
                    && !has_transform(kbe)
                    && !edc_items(kbe).is_empty()
                {
                    covering.push((kbe, kp.clone(), qname(kkey)));
                }
            }
            let Some(rc) = kc
                .base_container
                .as_ref()
                .and_then(|b| b.restriction_criteria.as_ref())
            else {
                continue;
            };
            // A command's are not a telemetry packet's, which the Green
            // Book's reading of a reference no entry answers is of.
            let terms = if tc {
                self.match_(CritRef::restriction(rc), kp, scope, where_, None)?
            } else {
                self.restriction_terms(rc, kp, scope, where_)?
            };
            if tc {
                self.command_criteria(&terms, &qname(kkey), where_)?;
                // A container of a CommandContainerSet is in
                // CommandMetaData; one of telemetry's isn't, though a
                // command includes it.
                let in_cmd = self.containers.get(kkey).is_none();
                items.extend(asserted(terms, qname(kkey), in_cmd, &self.recs));
            } else {
                let text = and_text(&terms, &self.recs);
                items.push(Item::Require(Require {
                    criteria: terms,
                    container: qname(kkey),
                    text,
                    fixes: false,
                    late: false,
                    in_command_metadata: false,
                    assigned: Vec::new(),
                }));
            }
        }
        Ok((items, covering, last_mark))
    }

    /// Compiles the ErrorDetectCorrect checks of a container included once,
    /// which cover it, from its start to its end: where it ends, if it is
    /// inside an IncludeCondition, or else with the packet's checks. Those
    /// of a container with transform algorithms are in its Transform.
    ///
    /// # Arguments
    ///
    /// * `be`          - The container's BinaryEncoding.
    /// * `path`        - The key of the SpaceSystem it is defined in.
    /// * `name`        - Its qualified name.
    /// * `start`       - The id of the Mark at its start.
    /// * `scope`       - The values decoded by its end.
    /// * `conditional` - Whether it is inside an IncludeCondition.
    /// * `where_`      - What includes it, for error messages.
    ///
    /// # Returns
    ///
    /// The items to follow it: a Mark where it ends, and a Verify for each
    /// check if it is conditional; nothing if it has no checks.
    ///
    /// # Errors
    ///
    /// As [`Compiler::check`].
    #[allow(clippy::too_many_arguments)] // the checks and where they apply
    pub(crate) fn included_edc(
        &mut self,
        be: Bin<'a>,
        path: &Key,
        name: &str,
        start: i64,
        scope: &[Shared<Local>],
        conditional: bool,
        where_: &str,
    ) -> Result<Vec<Item>> {
        if edc_items(be).is_empty() || has_transform(be) {
            return Ok(Vec::new());
        }
        let end = self.next_id();
        let mut out = vec![Item::Mark(Mark { id: end })];
        if conditional {
            // Checked where the container ends, when it is there.
            for (n, v) in edc_items(be) {
                let c = self.check(
                    n,
                    v,
                    path,
                    scope,
                    start,
                    Some(end),
                    name,
                    where_,
                    false,
                )?;
                out.push(Item::Verify(Verify { check: c }));
            }
        } else {
            self.included_checks.push(Included {
                container: be,
                path: path.clone(),
                start,
                end,
                scope: scope.to_vec(),
                key: name.into(),
            });
        }
        Ok(out)
    }

    /// Gives the items for a segment entry. The segments of a parameter in
    /// one entry list that make up its whole encoding (at most 64 bits)
    /// are assembled into the value, the copies of a repeated entry among
    /// them, as are those of one entry with an IncludeCondition that make
    /// up all of it; the segments of a container the entry list holds the
    /// whole of put it back together; other segments, and every stream
    /// segment, are fields of their own.
    ///
    /// # Arguments
    ///
    /// * `e`       - The entry.
    /// * `path`    - The key of the SpaceSystem it is in.
    /// * `where_`  - What it is in, for error messages.
    /// * `segs`    - The entry list's incomplete parameters and counts.
    /// * `terms`   - The entry's IncludeCondition, compiled, if it has one.
    /// * `scope`   - The values read so far; grows.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// The items for the entry.
    ///
    /// # Errors
    ///
    /// Invalid, if its order is below 1; Unsupported, if a repeated
    /// segment has a Count that isn't positive, a segment is invalid, the
    /// copies of a parameter's entry without an order are repeated or
    /// spaced as a value says.
    #[allow(clippy::too_many_arguments)] // a segment and the packet's context
    pub(crate) fn segment(
        &mut self,
        e: SegRef<'_>,
        path: &Key,
        where_: &str,
        segs: &mut Segs,
        terms: Option<&[Term]>,
        scope: &mut Vec<Shared<Local>>,
        arg_key: ArgKey<'_>,
    ) -> Result<Vec<Item>> {
        let cond = terms.is_some();
        // The schema makes order a PositiveLongType, at least 1, though
        // its annotations call the first segment order="0" (contradictory
        // 20).
        if let Some(o) = e.order().filter(|o| *o < 1) {
            return invalid(format!(
                "{where_}: a segment entry with order=\"{o}\", but the \
                 schema makes order a positive integer, at least 1, though \
                 its annotations call the first segment order=\"0\" \
                 (contradictory 20); number the segments from 1"
            ));
        }
        self.note_container_segment(e, path, where_)?;
        if let Some(got) =
            self.planned_segment(e, path, where_, segs, scope, terms)?
        {
            return Ok(got);
        }
        let Some(rp) = e.repeat() else {
            let whole = self.whole_under_condition(e, path, segs, cond, 1)?;
            return self.one_segment(
                e,
                path,
                where_,
                segs,
                cond && !whole,
                scope,
                e.order().map(|o| (o, 0)),
            );
        };
        let (count, gap) = self.repeat_values(rp, path, where_)?;
        // The bits of the value the copies may make up, for an entry
        // without an order attribute: which parts of the value the
        // copies of one with an order are is undefined 87's.
        let total = match e.parameter_ref().filter(|_| e.order().is_none()) {
            Some(pref) => {
                let local = self.param_local(pref, path)?;
                segment_total(local.get(&self.recs).vt()).filter(|t| *t <= 64)
            }
            None => None,
        };
        // A parameter's copies, without an order attribute, are
        // successive segments of its value, in packet order (the
        // annotation of ParameterSegmentRefEntryType, XTCE 1.3 schema,
        // line 631: "parameter segments happen sequentially in time");
        // the bits of an Offset between them aren't the value's. Copies
        // with an Offset are segments so only of a value they can make
        // up; others stay a list of raw segments.
        if let (IntValue::Int(c), IntValue::Int(g)) = (&count, &gap) {
            let (c, g) = (*c, *g);
            let whole = self.whole_under_condition(e, path, segs, cond, c)?;
            let cond = cond && !whole;
            if g == 0 || (g > 0 && total.is_some() && !cond) {
                let mut out = Vec::new();
                self.refuse_segment_repeat_order(e, c, cond, where_)?;
                for i in 0..c {
                    if i > 0 && g > 0 {
                        out.push(Item::Pad(Pad { bits: g }));
                    }
                    let order = e.order().map(|o| (o, i));
                    out.extend(self.one_segment(
                        e, path, where_, segs, cond, scope, order,
                    )?);
                }
                return Ok(out);
            }
        }
        let varies = match (&count, &gap) {
            (IntValue::Int(_), IntValue::Int(_)) => None,
            (IntValue::Int(_), _) => Some("as far apart as a value says"),
            _ => Some("as many times as a value says"),
        };
        if let (Some(total), Some(varies)) = (total, varies) {
            return unsupported(format!(
                "{where_}: segments of {} repeated {varies}: XTCE makes the \
                 repeats successive segments of its {total}-bit value, \
                 which tcs-xtce doesn't yet put together when how many \
                 there are, or how far apart, is known only when the \
                 packet is decoded; give the RepeatEntry a FixedValue \
                 Count and Offset",
                self.segment_ref(e, path)?
            ));
        }
        let r = self.segment_ref(e, path)?;
        let k0 = *segs.counts.get(&r).unwrap_or(&0);
        segs.counts.insert(r.clone(), k0 + 1);
        let k = e.order().unwrap_or(k0);
        let lc = self.raw_segment(&r, k, e.size_in_bits(), where_)?;
        let lc = self.repeat_segment(lc, rp, path, where_)?;
        let lc = self.bind(lc, scope, where_, arg_key)?;
        scope.push(lc);
        Ok(vec![Item::Value(Value {
            local: lc,
            assembled: 0,
        })])
    }

    /// Tells whether a parameter's segment entry under an IncludeCondition
    /// holds the whole of the parameter's value by itself: its copies add
    /// up to exactly the bits of its encoding, of at most 64 bits, and
    /// the entry list has no segments of it before. The value is then
    /// put together under that one condition, as one without a condition
    /// is.
    ///
    /// # Arguments
    ///
    /// * `e`      - The entry.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `segs`   - The entry list's segments so far.
    /// * `cond`   - Whether the entry has an IncludeCondition.
    /// * `copies` - How many copies of it there are.
    ///
    /// # Returns
    ///
    /// Whether it does; false for an entry with no condition.
    ///
    /// # Errors
    ///
    /// Unsupported, if its parameterRef doesn't resolve.
    fn whole_under_condition(
        &mut self,
        e: SegRef<'_>,
        path: &Key,
        segs: &Segs,
        cond: bool,
        copies: i64,
    ) -> Result<bool> {
        let Some(pref) = e.parameter_ref().filter(|_| cond) else {
            return Ok(false);
        };
        let r = self.segment_ref(e, path)?;
        if segs.counts.get(&r).is_some_and(|n| *n > 0) {
            return Ok(false);
        }
        let local = self.param_local(pref, path)?;
        let total = segment_total(local.get(&self.recs).vt());
        Ok(total.is_some_and(|t| t <= 64 && t == copies * e.size_in_bits()))
    }

    /// Refuses, under `--resolve-open segment-repeat-order:reject`, a
    /// parameter's segment entry repeated more than once with an order
    /// attribute, whose repeats XTCE doesn't say which parts of the value
    /// are (undefined 87). Other segments are fields of their own, which
    /// the order only names.
    ///
    /// # Arguments
    ///
    /// * `e`      - The entry.
    /// * `count`  - How many times it is repeated.
    /// * `cond`   - Whether the entry has an IncludeCondition.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, for such an entry.
    fn refuse_segment_repeat_order(
        &self,
        e: SegRef<'_>,
        count: i64,
        cond: bool,
        where_: &str,
    ) -> Result<()> {
        let (Some(o), Some(p)) = (e.order(), e.parameter_ref()) else {
            return Ok(());
        };
        if count < 2
            || cond
            || !self.resolve.is("segment-repeat-order", "reject")
        {
            return Ok(());
        }
        crate::resolve::rejected(
            "segment-repeat-order",
            where_,
            &format!(
                "a segment entry of {p} with order=\"{o}\" is repeated \
                 {count} times, and XTCE doesn't say which parts of the \
                 value the repeats are (undefined 87): give each segment an \
                 entry and an order of its own"
            ),
        )
    }

    /// Notes a ContainerSegmentRefEntry, once, for
    /// [`Compiler::check_container_segments`] to check against its
    /// container's size when every container is compiled. Other segment
    /// entries are left alone.
    ///
    /// # Arguments
    ///
    /// * `e`      - The entry.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if its containerRef doesn't resolve.
    fn note_container_segment(
        &mut self,
        e: SegRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<()> {
        let (r, at) = match e {
            SegRef::Container(c) => (&c.container_ref, c.at),
            SegRef::AContainer(c) => (&c.container_ref, c.at),
            _ => return Ok(()),
        };
        let noted = (
            self.place(path, at),
            self.container_key(r, path)?,
            e.size_in_bits(),
            where_.to_string(),
        );
        // A container compiled more than once has its entries noted once.
        if !self.container_segments.contains(&noted) {
            self.container_segments.push(noted);
        }
        Ok(())
    }

    /// Refuses, as an issue, each ContainerSegmentRefEntry with more bits
    /// than the container it is a segment of, as a parameter's segments
    /// with more bits than its encoding are refused: the Green Book
    /// (4.3.4.8.6, pp. 4-143 and 4-144) asks for an error when "the
    /// referenced container's size underflows the specified segment". A
    /// container whose size is known only when decoding, or that can't be
    /// compiled, isn't checked.
    pub(crate) fn check_container_segments(&mut self) {
        for (place, ckey, bits, where_) in
            std::mem::take(&mut self.container_segments)
        {
            let Some(n) = self.nodes.get(&ckey) else {
                continue;
            };
            if n.get(&self.recs).error.is_some() {
                continue;
            }
            let items = n.packet_items(&self.recs);
            let Some((pos, extent)) = static_end(&items, 0, &self.recs) else {
                continue;
            };
            let size = pos.max(extent);
            if bits > size {
                let r = qname(&ckey);
                self.invalid.push(Issue::at(
                    place,
                    format!(
                        "{where_}: a segment of container {r} has {bits} \
                         bits, but the container has only {size}; give the \
                         ContainerSegmentRefEntry a sizeInBits of at most \
                         {size}"
                    ),
                ));
            }
        }
    }

    /// Measures the bits that a segment entry takes, its repeats and the
    /// gaps between them too, for a location from the container's end.
    /// A segment of a container put back together from its segments
    /// takes the bits of the container it holds, fewer than its
    /// sizeInBits where `--resolve-open container-segment-bits` leaves it
    /// short, and none where it is cut to no bits.
    ///
    /// # Arguments
    ///
    /// * `e`      - The entry.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `where_` - What it is in, for error messages.
    /// * `segs`   - The entry list's segments, with the plans.
    /// * `got`    - The entry's items.
    ///
    /// # Returns
    ///
    /// The bits, or `None` when its count or offset varies.
    ///
    /// # Errors
    ///
    /// Unsupported, if its count or offset is out of range.
    pub(crate) fn segment_bits(
        &mut self,
        e: SegRef<'_>,
        path: &Key,
        where_: &str,
        segs: &Segs,
        got: &[Item],
    ) -> Result<Option<i64>> {
        let bits = match e.repeat() {
            None => Some(e.size_in_bits()),
            Some(rp) => match self.repeat_values(rp, path, where_)? {
                (IntValue::Int(c), IntValue::Int(g)) => {
                    Some(c * e.size_in_bits() + (c - 1) * g)
                }
                _ => None,
            },
        };
        let planned = matches!(e, SegRef::Container(_))
            && segs.planned.contains_key(&self.segment_ref(e, path)?);
        if !planned {
            return Ok(bits);
        }
        let Some((held, _)) = static_end(got, 0, &self.recs) else {
            return Ok(bits);
        };
        Ok(Some(held))
    }

    /// Finds what a segment entry is a segment of.
    ///
    /// # Arguments
    ///
    /// * `e`    - The entry.
    /// * `path` - The key of the SpaceSystem it is in.
    ///
    /// # Returns
    ///
    /// The qualified name of the parameter or container, or the stream
    /// reference as written.
    ///
    /// # Errors
    ///
    /// Unsupported, if a reference doesn't resolve.
    pub(crate) fn segment_ref(
        &self,
        e: SegRef<'_>,
        path: &Key,
    ) -> Result<String> {
        match e {
            SegRef::Param(_) | SegRef::AParam(_) => Ok(qname(
                &self.resolve_param(e.parameter_ref().unwrap(), path)?,
            )),
            SegRef::Container(c) => {
                Ok(qname(&self.container_key(&c.container_ref, path)?))
            }
            SegRef::AContainer(c) => {
                Ok(qname(&self.container_key(&c.container_ref, path)?))
            }
            SegRef::Stream(s) => Ok(s.stream_ref.clone()),
            SegRef::AStream(s) => Ok(s.stream_ref.clone()),
        }
    }

    /// Compiles one segment of an entry. A parameter's segments are
    /// collected until they make up its encoding, when the value is
    /// assembled; other segments are raw fields of their own.
    ///
    /// # Arguments
    ///
    /// * `e`      - The entry.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `where_` - What it is in, for error messages.
    /// * `segs`   - The entry list's incomplete parameters and counts.
    /// * `cond`   - Whether the entry has an IncludeCondition.
    /// * `scope`  - The values read so far; grows.
    /// * `order`  - Which part of the thing it is a segment of: the order
    ///              attribute and which repeat of its entry it is, from
    ///              0; or `None`, without an order attribute.
    ///
    /// # Returns
    ///
    /// The Segment, followed by the parameter's Value once it is complete;
    /// or the Value of a raw field.
    ///
    /// # Errors
    ///
    /// Unsupported, if a parameter's segments have more bits than its
    /// encoding, or a raw segment is too big.
    #[allow(clippy::too_many_arguments)] // a segment and the packet's context
    fn one_segment(
        &mut self,
        e: SegRef<'_>,
        path: &Key,
        where_: &str,
        segs: &mut Segs,
        cond: bool,
        scope: &mut Vec<Shared<Local>>,
        order: Option<(i64, i64)>,
    ) -> Result<Vec<Item>> {
        let bits = e.size_in_bits();
        let r = self.segment_ref(e, path)?;
        let k0 = *segs.counts.get(&r).unwrap_or(&0);
        segs.counts.insert(r.clone(), k0 + 1);
        // Repeats count up from the order for names, and under count-up
        // for assembling too; under same, all take the order, in packet
        // order.
        let k = order.map_or(k0, |(o, i)| o + i);
        let same = self.resolve.is("segment-repeat-order", "same");
        let order = order.map(|(o, i)| if same { o } else { o + i });
        if let (Some(pref), false) = (e.parameter_ref(), cond) {
            let gi = match segs.groups.iter().position(|g| g.0 == r) {
                Some(i) => i,
                None => {
                    let local = self.param_local(pref, path)?;
                    self.segmented.insert(local.get(&self.recs).id);
                    let total = segment_total(local.get(&self.recs).vt());
                    segs.groups.push((r.clone(), local, total, Vec::new()));
                    segs.groups.len() - 1
                }
            };
            let (local, total) = (segs.groups[gi].1, segs.groups[gi].2);
            let seg = Mut::new(
                &mut self.recs,
                Segment {
                    local,
                    bits,
                    total: total.unwrap_or(0),
                    shift: 0,
                    first: false,
                },
            );
            segs.groups[gi].3.push((seg, order, k));
            let got: i64 = segs.groups[gi]
                .3
                .iter()
                .map(|s| s.0.get(&self.recs).bits)
                .sum();
            if let Some(total) = total.filter(|t| *t <= 64 && got >= *t) {
                if got > total {
                    return invalid(format!(
                        "{where_}: the segments of {r} have {got} bits, and \
                         its encoding {total}"
                    ));
                }
                let parts = segs.groups.remove(gi).3;
                assemble(&parts, where_, &r, same, &mut self.recs)?;
                scope.push(local);
                return Ok(vec![
                    Item::Segment(seg),
                    Item::Value(Value {
                        local,
                        assembled: total,
                    }),
                ]);
            }
            return Ok(vec![Item::Segment(seg)]);
        }
        let lc = self.raw_segment(&r, k, bits, where_)?;
        scope.push(lc);
        Ok(vec![Item::Value(Value {
            local: lc,
            assembled: 0,
        })])
    }

    /// Makes a field that holds a segment's bits as they are.
    ///
    /// # Arguments
    ///
    /// * `r`      - What it is a segment of.
    /// * `k`      - Which segment of it this is, from 0.
    /// * `bits`   - Its size in bits.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The Local: an integer of up to 64 bits, or else binary data.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is bigger than a field may be.
    pub(crate) fn raw_segment(
        &mut self,
        r: &str,
        k: i64,
        bits: i64,
        where_: &str,
    ) -> Result<Shared<Local>> {
        let key = format!("{r} segment");
        let name = format!("segment of {r}");
        let mut vt = if bits <= 64 {
            VType::new(
                &key,
                &name,
                "int",
                Encoding::Int(IntEnc {
                    bits,
                    encoding: "unsigned".into(),
                    order: crate::model::Order::Be,
                    lsb: false,
                }),
            )
        } else if bits <= MAX_FIELD_BITS {
            // Right-aligned when it isn't whole bytes (undefined 5).
            VType::new(
                &key,
                &name,
                "binary",
                Encoding::Binary(BinaryEnc::new(bits)),
            )
        } else {
            return unsupported(format!(
                "{where_}: a {bits}-bit segment of {r}"
            ));
        };
        vt.doc = format!("segment {k} of {r}, its bits as they are");
        let short = r.rsplit('/').next().unwrap_or(r);
        Ok(self.local(
            &format!("{short}Segment{k}"),
            &format!("{r}#segment{k}"),
            Arc::new(vt),
        ))
    }

    /// Makes fields of the segments of values that an entry list holds
    /// only part of.
    ///
    /// # Arguments
    ///
    /// * `items` - The entry list's items; each such Segment is replaced by the
    ///             Value of a raw field.
    /// * `segs`  - The incomplete parameters.
    /// * `scope` - The values read so far; grows by the new fields.
    ///
    /// # Errors
    ///
    /// Unsupported, if a segment can't be a raw field.
    pub(crate) fn raw_segments(
        &mut self,
        items: &mut [Item],
        segs: Segs,
        scope: &mut Vec<Shared<Local>>,
    ) -> Result<()> {
        for (r, _, _, parts) in segs.groups {
            for (seg, _, k) in parts {
                let bits = seg.get(&self.recs).bits;
                let lc = self.raw_segment(&r, k, bits, "")?;
                let i = items
                    .iter()
                    .position(
                        |it| matches!(it, Item::Segment(s) if s.same(&seg)),
                    )
                    .expect("the segment among the items");
                items[i] = Item::Value(Value {
                    local: lc,
                    assembled: 0,
                });
                scope.push(lc);
            }
        }
        Ok(())
    }

    /// Compiles an IndirectParameterRefEntry: the parameter that the value
    /// of its ParameterInstance names. Each parameter it can name becomes
    /// a field, present when the value names it.
    ///
    /// # Arguments
    ///
    /// * `e`       - The entry's aliasNameSpace, its RepeatEntry, if any,
    ///               and its ParameterInstance.
    /// * `path`    - The key of the SpaceSystem it is in.
    /// * `scope`   - The values read so far; grows by the parameters it can
    ///               select.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// A Require that the value selects a parameter, then a Cond for each
    /// parameter it can select.
    ///
    /// # Errors
    ///
    /// Unsupported, if the selector's kind can't name
    /// parameters, it can select none, or one it must select can't be
    /// read here.
    pub(crate) fn indirect(
        &mut self,
        e: Indirect<'_>,
        path: &Key,
        scope: &mut Vec<Shared<Local>>,
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Vec<Item>> {
        let (alias, rp, instance) = e;
        if let Some(r) = rp {
            // A RepeatEntry that can't be compiled fails the entry, rather
            // than leaving out a parameter it repeats.
            self.repeat_values(r, path, where_)?;
        }
        let sel = XRef::param(instance);
        let (_, _, vt, pkey) = self.value_ref_whole(
            &sel,
            path,
            scope,
            where_,
            arg_key,
            "an IndirectParameterRefEntry's ParameterInstance naming",
        )?;
        let time = vt.doc.contains(" time, seconds ");
        if matches!(
            vt.kind.as_str(),
            "float" | "binary" | "array" | "aggregate"
        ) {
            // The value must be a parameter's name or alias (XTCE 1.3
            // schema line 574; Element Description, 4.3.4.8.8), which
            // none of these can be; but only documentation says so, so
            // the document is valid.
            let kind = if time { "time" } else { vt.kind.as_str() };
            return super::valid_but_unusable(
                &format!(
                    "{where_}: an IndirectParameterRefEntry chosen by {kind} \
                     value {pkey}, which can't be a parameter's name or \
                     alias"
                ),
                "the schema says only, in a documentation annotation, that \
                 the value must be a parameter's name or alias (XTCE 1.3 \
                 schema line 574; XTCE 1.2 line 537), as the Element \
                 Description does (CCSDS 660.1-G-2, 4.3.4.8.8)",
                "choose a parameter by a value that can't name one",
                "choose it by an integer, a string, an enumeration or a \
                 boolean",
            );
        }
        // Nothing says how a boolean names a parameter (undefined 33):
        // refused, or by its oneStringValue or zeroStringValue.
        if vt.kind == "bool" && self.resolve.is("indirect-boolean", "reject") {
            return crate::resolve::rejected(
                "indirect-boolean",
                where_,
                &format!(
                    "an IndirectParameterRefEntry chosen by boolean value \
                     {pkey}, which XTCE doesn't say names a parameter by its \
                     strings (undefined 33)"
                ),
            );
        }
        let Some(named) = self.nameable(alias, &vt, path) else {
            return unsupported(format!(
                "{where_}: an IndirectParameterRefEntry chosen by {} value \
                 {pkey}",
                vt.kind
            ));
        };
        let mut choices: Vec<(Vec<String>, Key)> = Vec::new();
        for (texts, found) in named {
            // A label that names no parameter could never select one, as
            // the Element Description (4.3.4.8.8) has the value be a
            // parameter's name or alias: no validation rule requires the
            // parameter to exist, so it is refused as unsupported.
            let Some(key) = found else {
                let what = if vt.kind == "bool" { "string" } else { "label" };
                return super::unresolved(
                    &format!("in {where_}"),
                    "parameter",
                    &texts[0],
                    None,
                    &format!(
                        "; it is a {what} of {pkey}, the value that chooses \
                         the IndirectParameterRefEntry's parameter by its \
                         name"
                    ),
                );
            };
            choices.push((texts, key));
        }
        let mut out: Vec<Item> = Vec::new();
        let group = self.next_id();
        // Only one choice is there, so each sees only the values before
        // the entry.
        let before = scope.clone();
        let mut chosen = Vec::new();
        let mut crits: Vec<Term> = Vec::new();
        // Whether a choice names a parameter whose dataSource refuses it
        // (undefined 170): it names one, though choosing it fails.
        let mut sourced_out = false;
        for (texts, key) in &choices {
            let mut terms = Vec::new();
            for t in texts {
                // A boolean's string chooses by the value it names, which
                // a comparison writes as an xs:boolean (ambiguous 8).
                let t = match vt.kind.as_str() {
                    "bool" if *t == vt.one_string => "true",
                    "bool" if *t == vt.zero_string => "false",
                    _ => t.as_str(),
                };
                terms.push(self.comparison(
                    &sel,
                    "==",
                    Some(t),
                    path,
                    &before,
                    where_,
                    arg_key,
                    None,
                )?);
            }
            let crit = if terms.len() == 1 {
                terms[0].clone()
            } else {
                let text: Vec<String> =
                    terms.iter().map(|t| t.text(&self.recs)).collect();
                Term::AnyOf(Shared::new(
                    &mut self.recs,
                    AnyOf {
                        terms,
                        text: text.join(" or "),
                    },
                ))
            };
            crits.push(crit.clone());
            // A parameter not telemetered (undefined 170), which fails
            // when it is chosen.
            if let Some(text) = self.chosen_source(&pkey, key) {
                out.push(never_chosen(
                    &mut self.recs,
                    crit,
                    where_,
                    text,
                    group,
                    &pkey,
                    key,
                ));
                sourced_out = true;
                continue;
            }
            let tried: Result<Shared<Local>> = (|| {
                let lc = self.param_local(&qname(key), &[])?;
                // Repeated, the parameter chosen once is that many copies.
                let lc = self.repeat(lc, rp, path, where_)?;
                let lc = self.bind(lc, &before, where_, arg_key)?;
                Ok(lc)
            })();
            let lc = match tried {
                Ok(lc) => lc,
                Err(Error::Unsupported(xmsg)) => {
                    if vt.kind == "enum" || alias.is_some() {
                        return Err(Error::Unsupported(xmsg));
                    }
                    // Any parameter in the mission can be named: one that
                    // can't be decoded here fails decoding when it is.
                    let text = format!(
                        "{pkey} names {}, which can't be read here",
                        qname(key)
                    );
                    let text = format!("{text} ({xmsg})");
                    out.push(never_chosen(
                        &mut self.recs,
                        crit,
                        where_,
                        text,
                        group,
                        &pkey,
                        key,
                    ));
                    continue;
                }
                Err(e) => return Err(e),
            };
            lc.get_mut(&mut self.recs).optional = true;
            self.chosen.insert(lc.index());
            out.push(Item::Cond(Cond {
                criteria: vec![crit],
                items: vec![Item::Value(Value {
                    local: lc,
                    assembled: 0,
                })],
                group,
                choice: Choice::Exclusive,
                alt: Alt::Parameter {
                    selector: pkey.clone(),
                    parameter: qname(key),
                },
                forward: false,
            }));
            chosen.push(lc);
        }
        scope.extend(chosen);
        let any_value = out.iter().any(|it| {
            let Item::Cond(c) = it else { return false };
            matches!(c.items.first(), Some(Item::Value(_)))
        });
        if !any_value && !sourced_out {
            // Every value would name no parameter, which fails: the
            // packet could never be read or written. No validation rule
            // requires a parameter the value names to exist, so it is
            // refused as unsupported.
            if vt.kind == "int" && alias.is_none() {
                return unsupported(format!(
                    "{where_}: no parameter has a name that integer {pkey} can \
                     hold, so it can never select one, and tcs-xtce can't \
                     use an IndirectParameterRefEntry that names no \
                     parameter. No validation rule of XTCE requires the \
                     parameters it names to exist, so the document is \
                     valid: give the entry an aliasNameSpace whose aliases \
                     are numbers, or make the selector an enumeration of \
                     parameter names or a string"
                ));
            }
            return unsupported(format!(
                "{where_}: no label of {pkey} names a parameter, so it can \
                 never select one, and tcs-xtce can't use an \
                 IndirectParameterRefEntry that names no parameter. No \
                 validation rule of XTCE requires the parameters it names \
                 to exist, so the document is valid: give {pkey} labels \
                 that are parameters' names"
            ));
        }
        // A selector must be one of its labels, or name a parameter: one
        // that isn't fails, before anything after it is read.
        let why = if vt.kind == "enum" {
            let mut c = Vec::new();
            for lab in &vt.labels {
                c.push(self.comparison(
                    &sel,
                    "==",
                    Some(&lab.label),
                    path,
                    &before,
                    where_,
                    arg_key,
                    None,
                )?);
            }
            crits = c;
            "is none of its labels"
        } else {
            "names no parameter"
        };
        out.insert(
            0,
            Item::Require(Require {
                criteria: vec![Term::AnyOf(Shared::new(
                    &mut self.recs,
                    AnyOf {
                        terms: crits,
                        text: format!("not {pkey} {why}"),
                    },
                ))],
                container: where_.into(),
                text: format!("{pkey} {why}"),
                fixes: false,
                late: false,
                in_command_metadata: false,
                assigned: Vec::new(),
            }),
        );
        Ok(out)
    }

    /// Lists what the value of an IndirectParameterRefEntry's
    /// ParameterInstance can name, as [`Self::indirect`] compiles the
    /// entry: an enumeration's labels, or a boolean's strings, each the
    /// name of a parameter, or its alias in the entry's aliasNameSpace;
    /// an integer's or a string's values that are aliases in the
    /// aliasNameSpace, or, without one, names of parameters (see
    /// [`Self::named_by`]). The Element Description (4.3.4.8.8) has the
    /// value be a parameter's name or alias.
    ///
    /// # Arguments
    ///
    /// * `alias` - The entry's aliasNameSpace, if it has one.
    /// * `vt`    - The type of the value.
    /// * `path`  - The key of the SpaceSystem the entry is in.
    ///
    /// # Returns
    ///
    /// Each choice, in order: the values that name it, and the key of
    /// the parameter named, or `None` for a label or string that names
    /// none, each label once; `None` where the value is of a kind that
    /// names no parameter so.
    #[allow(clippy::type_complexity)] // a list of choices, or none
    pub(crate) fn nameable(
        &self,
        alias: Option<&str>,
        vt: &VType,
        path: &Key,
    ) -> Option<Vec<(Vec<String>, Option<Key>)>> {
        let aliases = alias.map(|s| self.aliases(s));
        let labels: Vec<String> = match vt.kind.as_str() {
            "enum" => vt.labels.iter().map(|l| l.label.clone()).collect(),
            "bool" => vec![vt.one_string.clone(), vt.zero_string.clone()],
            _ => Vec::new(),
        };
        if !labels.is_empty() {
            let mut out: Vec<(Vec<String>, Option<Key>)> = Vec::new();
            for label in labels {
                // A label listed twice, as several Enumerations may give
                // it, chooses one parameter.
                if out.iter().any(|(t, _)| t[0] == label) {
                    continue;
                }
                let found = match &aliases {
                    Some(a) => {
                        a.iter().find(|x| x.0 == label).map(|x| x.1.clone())
                    }
                    None => self.resolve_param(&label, path).ok(),
                };
                out.push((vec![label], found));
            }
            return Some(out);
        }
        if vt.kind != "int" && vt.kind != "string" {
            return None;
        }
        Some(match aliases {
            Some(a) => a
                .into_iter()
                .filter(|(a, _)| vt.kind == "string" || is_int_text(a))
                .map(|(a, k)| (vec![a], Some(k)))
                .collect(),
            None => self
                .named_by(vt, path)
                .into_iter()
                .map(|(t, k)| (t, Some(k)))
                .collect(),
        })
    }

    /// Finds the parameters that a string or integer value can name: by
    /// its full path, and by its own name when that finds it from the
    /// SpaceSystem, as references do.
    ///
    /// # Arguments
    ///
    /// * `vt`   - The type of the value.
    /// * `path` - The key of the SpaceSystem the entry is in.
    ///
    /// # Returns
    ///
    /// (names, parameter key) for each parameter it can name.
    fn named_by(&self, vt: &VType, path: &Key) -> Vec<(Vec<String>, Key)> {
        let mut limit: Option<i64> = None;
        let mut charset = String::new();
        if let Encoding::String(e) = &vt.enc {
            // The most bits of content: without the size tag or terminator.
            let fixed = e.fixed_bits.filter(|b| *b != 0);
            limit = Some(fixed.unwrap_or_else(|| {
                e.max_bits
                    - match e.size_tag_bits {
                        Some(t) => t,
                        None => {
                            8 * e
                                .terminator
                                .as_ref()
                                .map_or(0, |t| t.len() as i64)
                        }
                    }
            }));
            charset = e.charset.clone();
        }
        let mut out = Vec::new();
        for key in self.params.keys() {
            let mut names = Vec::new();
            let last = key.last().unwrap();
            if self.resolve_param(last, path).ok().as_ref() == Some(key) {
                names.push(last.clone());
            }
            names.push(qname(key));
            if vt.kind == "int" {
                let (lo, hi) = int_bounds(vt);
                names.retain(|n| {
                    is_int_text(n)
                        && n.parse::<num_bigint::BigInt>()
                            .is_ok_and(|v| lo <= v && v <= hi)
                });
            } else if let Some(limit) = limit {
                names.retain(|n| {
                    crate::text::encode_text(n, &charset)
                        .is_some_and(|b| 8 * b.len() as i64 <= limit)
                });
            }
            if !names.is_empty() {
                out.push((names, key.clone()));
            }
        }
        out
    }

    /// Collects the parameter aliases in a name space.
    ///
    /// # Arguments
    ///
    /// * `space` - The name space.
    ///
    /// # Returns
    ///
    /// Each alias in it, with the key of the first parameter that has it,
    /// in the order first found.
    fn aliases(&self, space: &str) -> Vec<(String, Key)> {
        let mut out: Vec<(String, Key)> = Vec::new();
        for (key, (_, p)) in self.params.iter() {
            for a in p.alias_set.iter().flat_map(|s| s.alias.iter()) {
                if a.name_space == space && !out.iter().any(|x| x.0 == a.alias)
                {
                    out.push((a.alias.clone(), key.clone()));
                }
            }
        }
        out
    }

    /// Lists an included container and its bases, recording that
    /// compiling a packet reached each.
    ///
    /// # Arguments
    ///
    /// * `ckey`   - The included container's key.
    /// * `stack`  - The keys of the containers being compiled.
    /// * `where_` - What includes it, for error messages.
    /// * `tc`     - Whether the container is one a command may include, in
    ///              `tc_containers`, rather than telemetry's.
    ///
    /// # Returns
    ///
    /// (SpaceSystem key, container, key) of each, the root first.
    ///
    /// # Errors
    ///
    /// Cycle, if a container includes itself; Unsupported, if a base
    /// doesn't resolve, or is a meta-command's CommandContainer, which is
    /// private to its meta-command.
    pub(crate) fn include_chain(
        &mut self,
        ckey: &Key,
        stack: &[Key],
        where_: &str,
        tc: bool,
    ) -> Result<Vec<(Key, &'a x::SequenceContainerType, Key)>> {
        let got = self.chain_of(ckey, stack, where_, tc)?;
        for (_, _, k) in &got {
            self.reach(super::Checked::Container, k);
        }
        Ok(got)
    }

    /// Lists an included container and its bases, for
    /// [`Compiler::include_chain`].
    ///
    /// # Arguments
    ///
    /// * `ckey`   - The included container's key.
    /// * `stack`  - The keys of the containers being compiled.
    /// * `where_` - What includes it, for error messages.
    /// * `tc`     - Whether the container is one a command may include.
    ///
    /// # Returns
    ///
    /// As [`Compiler::include_chain`].
    ///
    /// # Errors
    ///
    /// As [`Compiler::include_chain`].
    fn chain_of(
        &self,
        ckey: &Key,
        stack: &[Key],
        where_: &str,
        tc: bool,
    ) -> Result<Vec<(Key, &'a x::SequenceContainerType, Key)>> {
        let table = self.container_table(tc);
        let mut chain: Vec<(Key, &'a x::SequenceContainerType, Key)> =
            Vec::new();
        let mut key = ckey.clone();
        loop {
            let (path, c) = table.get(&key).unwrap().clone();
            if stack.contains(&key) || chain.iter().any(|c| c.2 == key) {
                return Err(self.cycle(
                    &key,
                    c.at,
                    &format!(
                        "{where_}: container {} includes itself, a loop",
                        qname(&key)
                    ),
                ));
            }
            chain.push((path.clone(), c, key.clone()));
            match &c.base_container {
                None => {
                    chain.reverse();
                    return Ok(chain);
                }
                Some(b) if tc => {
                    let k = self.any_container_key(&b.container_ref, &path)?;
                    if self.mc_containers.contains_key(&k) {
                        return self.private_container(
                            &k,
                            &format!("container {}", qname(&key)),
                        );
                    }
                    key = k;
                }
                Some(b) => key = self.container_key(&b.container_ref, &path)?,
            }
        }
    }

    /// Refuses a reference to a meta-command's CommandContainer from
    /// anywhere but a meta-command whose BaseMetaCommand names that
    /// meta-command: the schema makes the container private to it, "not
    /// visible to other containers" (XTCE 1.3 schema, line 2039;
    /// contradictory 23, undefined 73). The rule is documentation, so the
    /// document is not invalid, but the reference names nothing XTCE
    /// lets it name, and has no meaning.
    ///
    /// # Arguments
    ///
    /// * `bc`     - The key of the CommandContainer named.
    /// * `where_` - What names it, for the message.
    ///
    /// # Returns
    ///
    /// Never a value: the result is always the error below, typed to fit
    /// whatever its caller returns.
    ///
    /// # Errors
    ///
    /// Always Unsupported, saying the container is private.
    pub(crate) fn private_container<T>(
        &self,
        bc: &Key,
        where_: &str,
    ) -> Result<T> {
        unsupported(format!(
            "{where_} names {}, the CommandContainer of meta-command {}, \
             which is private to that meta-command: XTCE lets only a \
             meta-command whose BaseMetaCommand names it extend it, and no \
             other container refer to it (XTCE 1.3 schema, line 2039); \
             name a container of a CommandContainerSet instead",
            qname(bc),
            qname(self.mc_containers.get(bc).unwrap())
        ))
    }

    /// Gives the Seek that ends an entry `es.offset` bits before the end
    /// of its container, and the items to follow it.
    ///
    /// # Arguments
    ///
    /// * `es`      - The entry's EndSeek.
    /// * `be`      - The XTCE container's BinaryEncoding.
    /// * `sized`   - What the entry's size is.
    /// * `where_`  - What the container is, for error messages.
    /// * `scope`   - The values decoded before the entry, or `None` if a size
    ///               another value gives can't be used.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// The Seek or TailSeek, and the items to follow the entry.
    ///
    /// # Errors
    ///
    /// Unsupported, if the entry's size varies in a way values decoded
    /// before it don't give, or the container is an included one whose
    /// size varies.
    #[allow(clippy::too_many_arguments)] // an entry and the packet's context
    pub(crate) fn end_seek(
        &mut self,
        es: &EndSeek,
        be: Bin<'_>,
        sized: EndSized,
        where_: &str,
        scope: Option<&[Shared<Local>]>,
        path: &Key,
        arg_key: ArgKey<'_>,
    ) -> Result<(Item, Vec<Item>)> {
        let (bits, span) = match sized {
            EndSized::Bits(n) => (n, None),
            EndSized::Span(sp) => (0, Some(*sp)),
            EndSized::Value(l) => {
                let vt = l.get(&self.recs).vt().clone();
                match (fixed_bits(&vt), span_of(&vt)) {
                    (Some(n), _) => (n, None),
                    (None, Some(sp)) => (0, Some(sp)),
                    // Its start can't be found from its end; reading it
                    // after the entry before it, ending short of the
                    // place, would contradict the schema, whose place is
                    // the entry's end (undefined 28).
                    (None, None) => {
                        return crate::resolve::rejected_only(
                            "end-self-sized",
                            where_,
                            &format!(
                                "a location from the container's end for \
                                 {}, whose size only decoding it tells, so \
                                 that its start can't be found from its end \
                                 (undefined 28)",
                                l.get(&self.recs).name
                            ),
                        );
                    }
                }
            }
        };
        // The distance from the end: bits known now, and what a value
        // gives.
        let (fixed, dist) = match &es.offset {
            Count::Int(o) => (*o, None),
            Count::Dyn(d) => (0, Some((**d).clone())),
        };
        let size = if has_transform(be) {
            // Its end is that of its bytes before the transform.
            None
        } else {
            match be.and_then(|b| b.size_in_bits.as_ref()) {
                Some(s) => Some(self.int_value(
                    IntValueRef::P(s),
                    path,
                    "container SizeInBits",
                    where_,
                )?),
                None => None,
            }
        };
        // Whether a place before the position fails with BadPosition: where
        // a value gives the distance or the entry's size, which overlap
        // doesn't cover (the user's decision Q-333-1, 2026-12-27), a size
        // that includes that of copies a value counts, whose span `span`
        // then holds (the user's decision Q-ov-1, 2026-12-31), and under
        // overlap:runtime-error.
        let ahead = span.is_some()
            || dist.is_some()
            || self.resolve.is("overlap", "runtime-error");
        let (place, after) = match size {
            Some(IntValue::Int(size)) => (
                Item::Seek(Box::new(Seek {
                    from_start: Some(es.start),
                    offset: Count::Int(size - fixed - bits),
                    back: 0,
                    ahead,
                    spans: span.into_iter().collect(),
                    dists: dist.into_iter().collect(),
                    before_next: false,
                })),
                Vec::new(),
            ),
            Some(IntValue::Dyn(d)) if scope.is_some() => {
                let (mut off, rng) =
                    self.bind_dyn(&d, scope.unwrap(), where_, arg_key)?;
                off.max = dyn_units(&off, &rng, MAX_FIELD_BITS);
                (
                    Item::Seek(Box::new(Seek {
                        from_start: Some(es.start),
                        offset: Count::Dyn(Box::new(off)),
                        back: fixed + bits,
                        ahead: true,
                        spans: span.into_iter().collect(),
                        dists: dist.into_iter().collect(),
                        before_next: false,
                    })),
                    Vec::new(),
                )
            }
            Some(_) => {
                return unsupported(format!(
                    "{where_}: a location from the end of a repeated \
                     container whose size another value gives"
                ))
            }
            None => {
                if es.start != 0
                    && !has_transform(be)
                    && !self.resolve.is("end-unsized-container", "packet-end")
                {
                    return unsupported(format!(
                        "{where_}: a location from the end of an included \
                         container whose size varies, which has no end but \
                         its entries' (\x02--resolve-open \
                         end-unsized-container:packet-end takes the \
                         packet's end)"
                    ));
                }
                // Under overlap:overwrite, decoding may go back over
                // bits already read, as the packet's end, which only the
                // packet gives, says, where the distance back from it is
                // fixed (the user, 2026-12-27). Where a value gives the
                // distance, or the entry's size, overlap doesn't cover the
                // place (the user's decision Q-333-1, 2026-12-27): one
                // before the position fails with BadPosition under every
                // reading, as a Seek's does.
                let place = Item::TailSeek(Box::new(TailSeek {
                    back: fixed + bits,
                    ahead,
                    spans: span.into_iter().collect(),
                    dists: dist.into_iter().collect(),
                }));
                let after = self.tail_after(es, where_);
                (place, after)
            }
        };
        Ok((place, after))
    }

    /// Gives the items after an entry located from the end of a packet
    /// whose size varies: its distance from the end, as zeros; or, under
    /// `--resolve-open end-not-last:fit`, a Mark, and a Fill to that
    /// distance after it at the end of the entry list, which the entries
    /// that follow must fit before.
    ///
    /// # Arguments
    ///
    /// * `es`     - The entry's EndSeek.
    /// * `where_` - What the container is, for error messages.
    ///
    /// # Returns
    ///
    /// The items.
    fn tail_after(&mut self, es: &EndSeek, where_: &str) -> Vec<Item> {
        if !self.resolve.is("end-not-last", "fit") {
            return vec![Item::TailPad(TailPad {
                bits: es.offset.clone(),
            })];
        }
        let id = self.next_id();
        self.tail_fills.push(Fill {
            start: id,
            size: es.offset.clone(),
            container: where_.into(),
            fit: Fit::Exact,
        });
        vec![Item::Mark(Mark { id })]
    }

    /// Adds an entry's items to a container's, placing them from the
    /// container's end when the location before them, the last of `out`,
    /// says so.
    ///
    /// # Arguments
    ///
    /// * `out`     - The items of the entry's location; the entry's are
    ///               added.
    /// * `got`     - The entry's items.
    /// * `sized`   - Gives what the entry's size is, when it is needed.
    /// * `be`      - The XTCE container's BinaryEncoding.
    /// * `where_`  - What the container is, for error messages.
    /// * `scope`   - The values decoded before the entry.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Errors
    ///
    /// As [`Compiler::end_seek`]'s, or `sized`'s.
    #[allow(clippy::too_many_arguments)] // an entry and the packet's context
    pub(crate) fn end_place(
        &mut self,
        out: &mut Vec<Item>,
        got: Vec<Item>,
        sized: impl FnOnce(&Self, &[Item]) -> Result<EndSized>,
        be: Bin<'_>,
        where_: &str,
        scope: &[Shared<Local>],
        path: &Key,
        arg_key: ArgKey<'_>,
    ) -> Result<()> {
        let Some(Item::EndSeek(es)) = out.last() else {
            out.extend(got);
            return Ok(());
        };
        let es = es.clone();
        let sized = sized(self, &got)?;
        let (s, after) =
            self.end_seek(&es, be, sized, where_, Some(scope), path, arg_key)?;
        put_place(out, s);
        out.extend(got);
        out.extend(after);
        Ok(())
    }

    /// Places each parameter an indirect entry can select from the end of
    /// its container, when the location before it, the last of `out`,
    /// says so: each has its own size. Under `--resolve-open
    /// end-not-last:fit`, where the entries after it are fitted before
    /// the packet's end, the Mark that ends it, and from which the Fill
    /// at the end of the entry list counts, comes once after its choices,
    /// as it must be seen from there: each choice ends at the same place,
    /// so one Mark serves them all.
    ///
    /// # Arguments
    ///
    /// * `out`     - The items of the entry's location; the entry's are
    ///               added.
    /// * `got`     - The entry's items, as [`Compiler::indirect`] gives
    ///               them.
    /// * `be`      - The XTCE container's BinaryEncoding.
    /// * `where_`  - What the container is, for error messages.
    /// * `scope`   - The values decoded before the entry.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Errors
    ///
    /// As [`Compiler::end_seek`]'s.
    #[allow(clippy::too_many_arguments)] // an entry and the packet's context
    pub(crate) fn end_indirect(
        &mut self,
        out: &mut Vec<Item>,
        got: Vec<Item>,
        be: Bin<'_>,
        where_: &str,
        scope: &[Shared<Local>],
        path: &Key,
        arg_key: ArgKey<'_>,
    ) -> Result<()> {
        let Some(Item::EndSeek(es)) = out.last() else {
            out.extend(got);
            return Ok(());
        };
        let es = es.clone();
        out.pop();
        let first = out.len();
        let fills = self.tail_fills.len();
        for it in got {
            let Item::Cond(mut c) = it else {
                out.push(it);
                continue;
            };
            if let [Item::Value(v)] = &c.items[..] {
                let local = v.local;
                let (s, after) = self.end_seek(
                    &es,
                    be,
                    EndSized::Value(local),
                    where_,
                    Some(scope),
                    path,
                    arg_key,
                )?;
                c.items.insert(0, s);
                c.items.extend(after);
            }
            out.push(Item::Cond(c));
        }
        self.hoist_tail_mark(out, first, fills);
        Ok(())
    }

    /// Moves the Marks that end the choices of an indirect entry located
    /// from the end of its packet, under `--resolve-open
    /// end-not-last:fit`, out of the choices to one Mark after them,
    /// with one Fill counting from it in place of each choice's: a Fill
    /// after the choices must see the Mark it counts from, and the
    /// choice taken ends where any of them would.
    ///
    /// # Arguments
    ///
    /// * `out`    - The items, ending with the choices.
    /// * `first`  - Where the choices start in `out`.
    /// * `fills`  - How many Fills there were before the choices made
    ///              theirs.
    fn hoist_tail_mark(
        &mut self,
        out: &mut Vec<Item>,
        first: usize,
        fills: usize,
    ) {
        let made: Vec<Fill> = self.tail_fills.drain(fills..).collect();
        let Some(one) = made.first() else {
            return;
        };
        let marks: HashSet<i64> = made.iter().map(|f| f.start).collect();
        for it in &mut out[first..] {
            if let Item::Cond(c) = it {
                c.items.retain(
                    |i| !matches!(i, Item::Mark(m) if marks.contains(&m.id)),
                );
            }
        }
        let id = self.next_id();
        out.push(Item::Mark(Mark { id }));
        self.tail_fills.push(Fill {
            start: id,
            ..one.clone()
        });
    }

    /// Makes a command container's SizeInBits padding, as
    /// [`Compiler::size_pad`] does, unless `--match-implementation
    /// container-size:yamcs` leaves it out, as Yamcs does.
    ///
    /// # Arguments
    ///
    /// * `be`     - The XTCE container's BinaryEncoding.
    /// * `items`  - Its entries' items.
    /// * `at`     - Where they start, and where its size counts from.
    /// * `where_` - What it is, for error messages.
    /// * `scope`  - As [`Compiler::size_pad`]'s.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    ///
    /// # Returns
    ///
    /// The items to put after its entries.
    ///
    /// # Errors
    ///
    /// As [`Compiler::size_pad`]'s.
    pub(crate) fn tc_size_pad(
        &mut self,
        be: Bin<'_>,
        items: &[Item],
        at: Measure,
        where_: &str,
        scope: &[Shared<Local>],
        path: &Key,
    ) -> Result<Vec<Item>> {
        if self.resolve.departs("container-size").is_some() {
            return Ok(Vec::new());
        }
        self.size_pad(be, items, at, where_, where_, scope, path)
    }

    /// Makes the padding that makes a container with a BinaryEncoding
    /// occupy its SizeInBits, from [`Compiler::container_size`]'s size.
    /// Entries that end before the size are padded to it, which
    /// `unused-bits` governs.
    ///
    /// # Arguments
    ///
    /// * `be`     - The XTCE container's BinaryEncoding.
    /// * `items`  - Its entries' items.
    /// * `at`     - Where they start, and where its size counts from.
    /// * `where_` - What it is in, for error messages at run time.
    /// * `named`  - What it is, for refusals.
    /// * `scope`  - The values decoded before its end.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    ///
    /// # Returns
    ///
    /// None, a Seek past entries that overlap, a Pad, or a Fill done when
    /// the packet is decoded or encoded.
    ///
    /// # Errors
    ///
    /// As [`Compiler::container_size`].
    #[allow(clippy::too_many_arguments)] // a container and its context
    pub(crate) fn size_pad(
        &mut self,
        be: Bin<'_>,
        items: &[Item],
        at: Measure,
        where_: &str,
        named: &str,
        scope: &[Shared<Local>],
        path: &Key,
    ) -> Result<Vec<Item>> {
        let sized = self.container_size(be, items, at, named, scope, path)?;
        let Some(SizeFit { size, fixed, .. }) = sized else {
            return Ok(Vec::new());
        };
        let (Count::Int(size), Some((pos, extent))) = (&size, fixed) else {
            // Where the entries end varies, or the size: pad up to the
            // size at run time.
            return Ok(vec![Item::Fill(Fill {
                start: at.from,
                size,
                container: where_.into(),
                fit: Fit::Exact,
            })]);
        };
        let mut out = Vec::new();
        if pos != extent {
            // Entries that overlap end before the furthest bit they
            // reach: the size is still from the container's start, so
            // move past what they wrote, rather than pad over it.
            out.push(Item::Seek(Box::new(Seek::new(
                None,
                Count::Int(extent - pos),
            ))));
        }
        if *size > extent {
            out.push(Item::Pad(Pad {
                bits: size - extent,
            }));
        }
        Ok(out)
    }

    /// Finds the size a container's BinaryEncoding gives it, and how its
    /// entries fit it. Entries that may run past the size are read as
    /// `--resolve-open size-overrun` says (incomplete 36): refused under
    /// `reject`; failing with BadSize where they do under
    /// `runtime-error`. Entries that run past a fixed size in every
    /// packet are refused under both, as no reading reads them (the
    /// user's decisions Q-178-1, 2026-12-30, and Q-dp-1, 2026-12-31).
    ///
    /// # Arguments
    ///
    /// * `be`    - The XTCE container's BinaryEncoding.
    /// * `items` - Its entries' items.
    /// * `at`    - Where they start, and where its size counts from.
    /// * `named` - What it is, for refusals.
    /// * `scope` - The values decoded before its end.
    /// * `path`  - The key of the SpaceSystem it is defined in.
    ///
    /// # Returns
    ///
    /// The size, or `None` for no BinaryEncoding, no SizeInBits, or a
    /// SizeInBits that is the transformed size.
    ///
    /// # Errors
    ///
    /// Invalid, if the size is negative; Unsupported, if `size-overrun`
    /// refuses the entries, as above.
    fn container_size(
        &mut self,
        be: Bin<'_>,
        items: &[Item],
        at: Measure,
        named: &str,
        scope: &[Shared<Local>],
        path: &Key,
    ) -> Result<Option<SizeFit>> {
        let Some(be) = be else {
            return Ok(None);
        };
        if be.from_binary_transform_algorithm.is_some()
            || be.to_binary_transform_algorithm.is_some()
        {
            // Its SizeInBits is its transformed size.
            return Ok(None);
        }
        let Some(sib) = &be.size_in_bits else {
            return Ok(None);
        };
        let size = self.int_value(
            IntValueRef::P(sib),
            path,
            "container SizeInBits",
            named,
        )?;
        let fixed = static_end_from(items, at.start, at.from, &self.recs);
        // The furthest bit the entries may reach.
        let most = match fixed {
            Some((_, extent)) => extent,
            None => max_extent_from(items, at.start, at.from, &self.recs),
        };
        let (size, least) = match size {
            IntValue::Dyn(d) => {
                let (mut off, rng) = self.bind_dyn(&d, scope, named, None)?;
                off.max = dyn_units(&off, &rng, MAX_FIELD_BITS);
                let least = dyn_least(&off, &rng);
                (Count::Dyn(Box::new(off)), least)
            }
            IntValue::Int(s) if s < 0 => {
                return invalid(format!(
                    "{named}: container size {s} is negative"
                ));
            }
            IntValue::Int(s) => (Count::Int(s), s),
        };
        let holds = most <= least;
        if !holds {
            self.overrun(&size, fixed, most, least, named)?;
        }
        Ok(Some(SizeFit { size, fixed, holds }))
    }

    /// Settles entries that may run past their container's SizeInBits,
    /// as `--resolve-open size-overrun` says (incomplete 36); see
    /// [`Compiler::container_size`].
    ///
    /// # Arguments
    ///
    /// * `size`   - The size, fixed or from a value.
    /// * `fixed`  - Where the entries end and the furthest bit they reach,
    ///              where that doesn't depend on the data.
    /// * `most`   - The furthest bit the entries may reach.
    /// * `least`  - The least the size may be.
    /// * `where_` - What the container is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, and under `runtime-error` if the
    /// entries run past a fixed size in every packet; otherwise, under
    /// `runtime-error`, entries that run past the size fail with BadSize
    /// where they do.
    fn overrun(
        &self,
        size: &Count,
        fixed: Option<(i64, i64)>,
        most: i64,
        least: i64,
        where_: &str,
    ) -> Result<()> {
        let given = match size {
            Count::Int(s) => format!("its SizeInBits is {s}"),
            Count::Dyn(d) => format!(
                "its SizeInBits, from {}, may be as little as {least}",
                repr(&d.name)
            ),
        };
        // Entries that run past a fixed size in every packet, which no
        // reading reads (D1).
        let always = matches!(size, Count::Int(_)) && fixed.is_some();
        let reading = self.resolve.get(SIZE_OVERRUN);
        if always {
            let what = format!(
                "its entries take {most} bits in every packet, and {given}, \
                 though the Element Description, 4.3.4.8.2, says the two \
                 should match (incomplete 36)"
            );
            if reading == "reject" {
                return crate::resolve::rejected_only(
                    SIZE_OVERRUN,
                    where_,
                    &what,
                );
            }
            return unsupported(format!(
                "{where_}: {what}; \x02--resolve-open \
                 size-overrun:{reading} fails every such packet, and so \
                 refuses it: change the document, making the size at least \
                 {most} bits or the entries fewer"
            ));
        }
        if reading == "runtime-error" {
            return Ok(());
        }
        crate::resolve::rejected(
            SIZE_OVERRUN,
            where_,
            &format!(
                "its entries may take up to {most} bits, and {given}; \
                 the Element Description, 4.3.4.8.2, says the two should \
                 match, without saying what a packet whose entries run \
                 past the size is (incomplete 36)"
            ),
        )
    }

    /// Compiles a repeated container as one value, an array of the
    /// aggregate of its entries.
    ///
    /// # Arguments
    ///
    /// * `ckey`    - The container's key.
    /// * `tc`      - Whether the container is one a command may include,
    ///               in `tc_containers`, rather than telemetry's.
    /// * `rp`      - How it repeats.
    /// * `path`    - The path of the SpaceSystem the entry is in.
    /// * `where_`  - What repeats it, for error messages.
    /// * `stack`   - The keys of the containers being compiled.
    /// * `values`  - The values so far; it is added to them.
    /// * `arg_key` - Finds an argument a size names, in a command.
    ///
    /// # Returns
    ///
    /// The value's item.
    ///
    /// # Errors
    ///
    /// Unsupported, if its entries can't be the members of an aggregate.
    #[allow(clippy::too_many_arguments)] // a copy and the packet's context
    pub(crate) fn repeated_container(
        &mut self,
        ckey: &Key,
        tc: bool,
        rp: Option<RepeatRef<'_>>,
        path: &Key,
        where_: &str,
        stack: &[Key],
        values: &mut Vec<Shared<Local>>,
        arg_key: ArgKey<'_>,
    ) -> Result<Item> {
        let table = self.container_table(tc);
        let name = table.get(ckey).unwrap().1.name.clone();
        let vt = self.container_type(ckey, stack, where_, tc, values)?;
        let local = self.local(&name, &qname(ckey), vt);
        self.repeated(local, rp, path, where_, values, arg_key)
    }

    /// Repeats and binds the value a repeated container is, and adds it to
    /// the values. Its copies start with their values' initial values,
    /// as `--resolve-open repeat-initial` reads them (undefined 64).
    ///
    /// # Arguments
    ///
    /// * `local`   - The value, of one copy's type.
    /// * `rp`      - How it repeats.
    /// * `path`    - The path of the SpaceSystem the entry is in.
    /// * `where_`  - What repeats it, for error messages.
    /// * `values`  - The values so far; it is added to them.
    /// * `arg_key` - Finds an argument a size names, in a command.
    ///
    /// # Returns
    ///
    /// The value's item.
    ///
    /// # Errors
    ///
    /// Invalid or Unsupported, if its count or sizes can't be compiled.
    pub(crate) fn repeated(
        &mut self,
        local: Shared<Local>,
        rp: Option<RepeatRef<'_>>,
        path: &Key,
        where_: &str,
        values: &mut Vec<Shared<Local>>,
        arg_key: ArgKey<'_>,
    ) -> Result<Item> {
        let start = self.copy_initial(local.get(&self.recs).vt(), &mut vec![]);
        local.get_mut(&mut self.recs).initial = start;
        let local = self.repeat(local, rp, path, where_)?;
        let local = self.bind(local, values, where_, arg_key)?;
        values.push(local);
        Ok(Item::Value(Value {
            local,
            assembled: 0,
        }))
    }

    /// Compiles the aggregate holding one copy of a repeated container's
    /// entries: once, when its entries read no value outside it; else for
    /// each container that includes it, with the values decoded before.
    ///
    /// # Arguments
    ///
    /// * `ckey`   - The container's key.
    /// * `stack`  - The keys of the containers being compiled.
    /// * `where_` - What repeats it, for error messages.
    /// * `tc`     - Whether the container is one a command may include, in
    ///              `tc_containers`, rather than telemetry's.
    /// * `outer`  - The values decoded before it, which its entries may
    ///              read.
    ///
    /// # Returns
    ///
    /// The aggregate type.
    ///
    /// # Errors
    ///
    /// Unsupported, if its entries can't be the members of an aggregate.
    pub(crate) fn container_type(
        &mut self,
        ckey: &Key,
        stack: &[Key],
        where_: &str,
        tc: bool,
        outer: &[Shared<Local>],
    ) -> Result<Arc<VType>> {
        if let Some(t) = self.ctypes.get(ckey) {
            return Ok(t.clone());
        }
        let pending = self.included_checks.len();
        let first = self.copy_type(ckey, stack, where_, tc, Vec::new());
        // A copy that failed leaves no checks of its included containers.
        self.included_checks.truncate(pending);
        match first {
            Ok(vt) => {
                self.ctypes.insert(ckey.clone(), vt.clone());
                Ok(vt)
            }
            // Entries that read values outside the copy, which are those
            // of the container including it.
            Err(_) if !outer.is_empty() => {
                let vt =
                    self.copy_type(ckey, stack, where_, tc, outer.to_vec())?;
                let Some(first) = self.copy_origins.get(ckey).cloned() else {
                    self.copy_origins.insert(ckey.clone(), vt.clone());
                    return Ok(vt);
                };
                // One struct for every copy of the container.
                let vt = Arc::new(VType {
                    origin: Some(first),
                    ..(*vt).clone()
                });
                if let Encoding::Aggregate(AggregateEnc {
                    this: Some(t), ..
                }) = &vt.enc
                {
                    t.get_mut(&mut self.recs).vtype = Some(vt.clone());
                }
                Ok(vt)
            }
            Err(e) => Err(e),
        }
    }

    /// Compiles the aggregate holding one copy of a repeated container's
    /// entries, for [`Self::container_type`].
    ///
    /// # Arguments
    ///
    /// * `ckey`   - The container's key.
    /// * `stack`  - The keys of the containers being compiled.
    /// * `where_` - What repeats it, for error messages.
    /// * `tc`     - Whether the container is one a command may include.
    /// * `scope`  - The values its entries may read besides their own.
    ///
    /// # Returns
    ///
    /// The aggregate type.
    ///
    /// # Errors
    ///
    /// Unsupported, if its entries can't be the members of an aggregate.
    fn copy_type(
        &mut self,
        ckey: &Key,
        stack: &[Key],
        where_: &str,
        tc: bool,
        mut scope: Vec<Shared<Local>>,
    ) -> Result<Arc<VType>> {
        let table = self.container_table(tc);
        let (cpath, inc) = table.get(ckey).unwrap().clone();
        let what = format!("{where_}: repeated container {}", qname(ckey));
        let m = self.next_id();
        // A derived container's copy is its bases' entries, then its own,
        // and each base's RestrictionCriteria must hold of it, as for a
        // container included once.
        let chain = self.include_chain(ckey, stack, where_, tc)?;
        // The checks of the containers included in a copy, which cover
        // the copy's bytes, not the packet's.
        let pending = self.included_checks.len();
        // The values decoded before the copies, which a transform's size
        // may come from; the copy's own follow them.
        let outer = scope.len();
        let be = inc.binary_encoding.as_ref();
        let inherits = inherits_entries(&chain);
        // Under derived-transform-span:own-entries its transform covers
        // its own entries in each copy only, as a base's does (undefined
        // 160).
        let own = self.own_transform(be, inherits, false, true, &what)?;
        if own {
            self.base_checks_into_own(&chain, &what)?;
        }
        // The ErrorDetectCorrect of each container of the chain whose
        // entries aren't transformed on their own, which covers the copy.
        // No inherited size under whole-packet: a copy isn't a packet, and
        // tcs-xtce 0 gave it none (Q-dp-25).
        let sz = self.sizing(ckey, tc, &what, false)?;
        let (mut items, mut covering, own_mark) = self.chain_items(
            &chain, stack, m, &mut scope, &what, false, tc, true, own, sz.own,
        )?;
        // A copy transformed as a whole.
        let transformed = has_transform(be) && !own;
        if transformed && !edc_items(be).is_empty() {
            self.check_in_transform(&what)?;
        }
        if transformed && !edc_items(be).is_empty() {
            // Its checks cover its entries before the transform
            // (undefined 27), as a packet's do.
            covering.push((be, cpath.clone(), qname(ckey)));
        }
        if !transformed {
            // A size that varies, or with entries whose size varies, is a
            // Fill, which pads each copy up to it.
            let at = Measure::from(m, own_mark);
            let pad = self
                .size_pad(sz.be, &items, at, where_, &what, &scope, &sz.path)?;
            items.extend(pad);
        }
        let inside = self.included_checks.split_off(pending);
        self.copy_checks(&mut items, covering, inside, m, &scope, &what)?;
        if own {
            // Its own entries' transform is limited as a copy's is: no
            // inputs, and no size from a value of the copy itself.
            self.own_copy_transform(be, &cpath, &scope, outer, &what)?;
        }
        let xf = if own {
            None
        } else {
            self.copy_transform(be, &items, &what, &cpath, &scope, outer)?
        };
        let vt = self.aggregate_of(
            &items,
            m,
            &what,
            &qname(ckey),
            &inc.name,
            xf,
            crate::model::CONTAINER_COPY_DOC,
        )?;
        if tc {
            repeated_negative(&vt, &what)?;
        }
        Ok(vt)
    }

    /// Takes the transform algorithms a container's BinaryEncoding
    /// defines, each as [`Compiler::algorithm`] takes a definition.
    ///
    /// # Arguments
    ///
    /// * `be`     - The BinaryEncoding.
    /// * `path`   - The key of the SpaceSystem the container is written in.
    /// * `where_` - What the container is, for messages.
    ///
    /// # Returns
    ///
    /// The names of its from-binary and to-binary algorithms' functions,
    /// each `None` where it has none, and their InputSets.
    ///
    /// # Errors
    ///
    /// As [`Compiler::algorithm`].
    #[allow(clippy::type_complexity)] // two names and two InputSets
    fn container_transform_names<'b>(
        &mut self,
        be: &'b x::ContainerBinaryDataEncodingType,
        path: &Key,
        where_: &str,
    ) -> Result<(
        (Option<String>, Option<String>),
        (Option<&'b x::InputSetType>, Option<&'b x::InputSetType>),
    )> {
        let mut names = [None, None];
        let algs = [
            ("binary_from", &be.from_binary_transform_algorithm),
            ("binary_to", &be.to_binary_transform_algorithm),
        ];
        for (n, (kind, a)) in names.iter_mut().zip(algs) {
            if let Some(a) = a {
                *n = Some(self.algorithm(AlgorithmDef {
                    kind,
                    name: &a.name,
                    path,
                    def: format!("element {:p}", a),
                    external: a.external_algorithm_set.as_ref(),
                    where_,
                })?);
            }
        }
        let [fa, ta] = names;
        let set = |a: &'b Option<x::InputAlgorithmType>| {
            a.as_ref().and_then(|a| a.input_set.as_ref())
        };
        Ok((
            (fa, ta),
            (
                set(&be.from_binary_transform_algorithm),
                set(&be.to_binary_transform_algorithm),
            ),
        ))
    }

    /// Compiles the checks of a copy of a repeated container: those of the
    /// containers of its chain, which cover the copy, and those of the
    /// containers it includes, which cover theirs. Each is a Verify at
    /// the copy's end, as each copy is a whole instance of the container
    /// with its own field (undefined 31).
    ///
    /// # Arguments
    ///
    /// * `items`    - The copy's items; the checks are added at the end,
    ///                after a Mark where the copy ends.
    /// * `covering` - The BinaryEncoding of each container of the chain
    ///                whose checks cover the copy, the key of the
    ///                SpaceSystem it is written in, and its name.
    /// * `inside`   - The containers included in the copy that have
    ///                checks.
    /// * `start`    - The id of the Mark at the copy's start.
    /// * `scope`    - The values the copy holds, and those before it.
    /// * `what`     - What the copy is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if a check can't be compiled.
    pub(crate) fn copy_checks(
        &mut self,
        items: &mut Vec<Item>,
        covering: Vec<Covering<'a>>,
        inside: Vec<Included<'a>>,
        start: i64,
        scope: &[Shared<Local>],
        what: &str,
    ) -> Result<()> {
        let nested = walk(items, true, &self.recs)
            .iter()
            .any(|i| matches!(i, Item::Verify(_)));
        let any = nested
            || covering.iter().any(|c| !edc_items(c.0).is_empty())
            || inside.iter().any(|c| !edc_items(c.container).is_empty());
        if !any {
            return Ok(());
        }
        // Each copy is checked on its own: a check is "based on this
        // container", and each copy is a whole instance of it with its
        // own field (undefined 31).
        let end = self.next_id();
        let mut checks = vec![Item::Mark(Mark { id: end })];
        for (be, path, key) in &covering {
            for (n, v) in edc_items(*be) {
                let c = self.check(
                    n,
                    v,
                    path,
                    scope,
                    start,
                    Some(end),
                    key,
                    what,
                    false,
                )?;
                c.get_mut(&mut self.recs).verified = true;
                checks.push(Item::Verify(Verify { check: c }));
            }
        }
        for i in &inside {
            for (n, v) in edc_items(i.container) {
                let c = self.check(
                    n,
                    v,
                    &i.path,
                    &i.scope,
                    i.start,
                    Some(i.end),
                    &i.key,
                    what,
                    false,
                )?;
                c.get_mut(&mut self.recs).verified = true;
                checks.push(Item::Verify(Verify { check: c }));
            }
        }
        if checks.len() > 1 {
            items.extend(checks);
        }
        Ok(())
    }

    /// Compiles the transform of each copy of a repeated container, if its
    /// BinaryEncoding has transform algorithms.
    ///
    /// # Arguments
    ///
    /// * `bin`   - The XTCE container's BinaryEncoding.
    /// * `items` - Its entries' items.
    /// * `what`  - What it is, for error messages.
    /// * `path`  - The key of the SpaceSystem it is defined in.
    /// * `scope` - The values decoded before the copies, then those of
    ///             the copy.
    /// * `outer` - How many of `scope` are decoded before the copies,
    ///             which alone may give its SizeInBits.
    ///
    /// # Returns
    ///
    /// The XformEnc, or `None` if it has no transform algorithms.
    ///
    /// # Errors
    ///
    /// Unsupported, if it has no SizeInBits, a fixed one that isn't whole
    /// bytes, or one that a value of the copy itself gives.
    fn copy_transform(
        &mut self,
        bin: Bin<'_>,
        items: &[Item],
        what: &str,
        path: &Key,
        scope: &[Shared<Local>],
        outer: usize,
    ) -> Result<Option<XformEnc>> {
        let Some(be) = bin else {
            return Ok(None);
        };
        if container_transform(be).is_none() {
            return Ok(None);
        }
        let ((fa, ta), sets) =
            self.container_transform_names(be, path, what)?;
        refuse_copy_inputs(sets, what)?;
        let size = match &be.size_in_bits {
            Some(s) => Some(self.int_value(
                IntValueRef::P(s),
                path,
                "container SizeInBits",
                what,
            )?),
            None => None,
        };
        let (size, dyn_) =
            match size {
                Some(IntValue::Int(s)) if s % 8 == 0 && s >= 0 => (s / 8, None),
                Some(IntValue::Dyn(d)) => {
                    let b = self.copy_size(*d, scope, outer, what)?;
                    (b.max, Some(b))
                }
                _ => return crate::resolve::rejected(
                    "transform-size",
                    what,
                    "it has transform algorithms and no SizeInBits of whole \
                     bytes, and XTCE doesn't say how many bytes on the wire \
                     each copy's transform takes, or how it takes data that \
                     isn't whole bytes (undefined 30)",
                ),
            };
        let decode = fa.map(|n| self.hook("binary_from", &n, 0));
        let encode = ta.map(|n| self.hook("binary_to", &n, 0));
        Ok(Some(XformEnc {
            raw: size,
            dyn_,
            decode,
            encode,
            cap: (max_bits(items, &self.recs) + 7).div_euclid(8),
            time: false,
            rest: false,
            scale: 1.0,
            offset: 0.0,
            sets: (None, None),
            decode_inputs: Vec::new(),
            encode_inputs: Vec::new(),
        }))
    }

    /// Refuses in the transform algorithms of a repeated container that
    /// cover only its own entries (`--resolve-open
    /// derived-transform-span:own-entries`, undefined 160) what
    /// [`Compiler::copy_transform`] refuses in those of a whole copy:
    /// inputs, and a SizeInBits that a value of the copy gives.
    ///
    /// # Arguments
    ///
    /// * `bin`   - The container's BinaryEncoding.
    /// * `path`  - The key of the SpaceSystem it is defined in.
    /// * `scope` - The values decoded before the copies, then the copy's.
    /// * `outer` - How many of `scope` are decoded before the copies.
    /// * `what`  - What the container is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, for either.
    fn own_copy_transform(
        &mut self,
        bin: Bin<'_>,
        path: &Key,
        scope: &[Shared<Local>],
        outer: usize,
        what: &str,
    ) -> Result<()> {
        let Some(be) = bin else {
            return Ok(());
        };
        let from = &be.from_binary_transform_algorithm;
        let to = &be.to_binary_transform_algorithm;
        refuse_copy_inputs(
            (
                from.as_ref().and_then(|a| a.input_set.as_ref()),
                to.as_ref().and_then(|a| a.input_set.as_ref()),
            ),
            what,
        )?;
        let Some(s) = &be.size_in_bits else {
            return Ok(());
        };
        let size = self.int_value(
            IntValueRef::P(s),
            path,
            "container SizeInBits",
            what,
        )?;
        if let IntValue::Dyn(d) = size {
            self.copy_size(*d, scope, outer, what)?;
        }
        Ok(())
    }

    /// Binds the SizeInBits that another value gives a transformed
    /// repeated container, as [`Compiler::wrap_transform`] binds an
    /// included container's: in whole bytes, a size of bits that aren't
    /// failing with BadSize when the packet is decoded or encoded.
    ///
    /// # Arguments
    ///
    /// * `d`     - The size, unbound.
    /// * `scope` - The values decoded before the copies, then those of
    ///             the copy.
    /// * `outer` - How many of `scope` are decoded before the copies.
    /// * `what`  - What the container is, for error messages.
    ///
    /// # Returns
    ///
    /// The size bound to a value decoded before the copies, its `max` the
    /// most bytes it can give.
    ///
    /// # Errors
    ///
    /// As [`Compiler::bind_dyn`]'s, or Unsupported if the value is one
    /// of the copy's own, decoded before its transformed entries.
    fn copy_size(
        &mut self,
        mut d: DynSize,
        scope: &[Shared<Local>],
        outer: usize,
        what: &str,
    ) -> Result<DynSize> {
        d.unit = 8;
        let (mut b, rng) = self.bind_dyn(&d, scope, what, None)?;
        let inside = &scope[outer.min(scope.len())..];
        let mut reads: Vec<Shared<Local>> = b.local.iter().copied().collect();
        for (crit, _) in b.lookup.iter().flatten() {
            reads.extend(crit.iter().flat_map(|c| c.locals(&self.recs)));
        }
        if let Some(lc) = reads.iter().find(|l| inside.contains(l)) {
            return unsupported(format!(
                "{what} has transform algorithms and a SizeInBits that \
                 {} gives, a value of each copy itself; XTCE doesn't say \
                 which copy's value sizes which copy's bytes on the wire, \
                 nor how a value inside a container can give that \
                 container's own size, so tcs-xtce doesn't support it. \
                 Give the size by a value decoded before the copies, or a \
                 fixed SizeInBits",
                lc.get(&self.recs).name
            ));
        }
        b.max = dyn_units(&b, &rng, MAX_FIELD_BITS / 8);
        Ok(b)
    }

    /// Makes the aggregate of a repeated container's items. A size or
    /// count from an earlier value of the copy is that member's.
    ///
    /// # Arguments
    ///
    /// * `items`     - The items.
    /// * `m`         - The id of the Mark they start at.
    /// * `what`      - What the container is, for error messages.
    /// * `key`       - The aggregate's key.
    /// * `name`      - The aggregate's name.
    /// * `transform` - The transform of each copy, if any.
    /// * `doc`       - The aggregate's documentation.
    ///
    /// # Returns
    ///
    /// The aggregate type, its members the values with the bits to skip
    /// before each, and its restriction criteria as checks.
    ///
    /// # Errors
    ///
    /// Unsupported, if the items have something an aggregate can't hold;
    /// Invalid, if they have an entry located from the end of the packet,
    /// which every copy would place on the same bits, or an assignment
    /// fixes a size or count at a value no copy could have.
    #[allow(clippy::too_many_arguments)] // an aggregate's parts and context
    pub(crate) fn aggregate_of(
        &mut self,
        items: &[Item],
        m: i64,
        what: &str,
        key: &str,
        name: &str,
        transform: Option<XformEnc>,
        doc: &str,
    ) -> Result<Arc<VType>> {
        let this = Shared::new(
            &mut self.recs,
            Local {
                id: 0,
                name: name.into(),
                key: key.into(),
                vtype: None,
                optional: false,
                checksum: false,
                initial: None,
                fill: InitialFill::Element,
                copy: Vec::new(),
                raw: None,
                raw_members: Vec::new(),
                whole: None,
                withheld: false,
                zero_fill: false,
                constant: Vec::new(),
                table: None,
            },
        );
        // The member of each value so far, by its Local's address, in order.
        let mut idents: Vec<(usize, Member)> = Vec::new();
        let mut checks: Vec<Require> = Vec::new();
        let mut members: Vec<Member> = Vec::new();
        // Where each member is among the items' values.
        let mut fields: Vec<CopyField> = Vec::new();
        let mut names = Namer::default();
        // Where each entry is, and the copy's size, are the entries'
        // business: the codecs decode and encode a copy by them.
        for (it, optional) in with_conds(items) {
            match it {
                // Checked by the copy's entries when the condition holds.
                Item::Require(_) if optional => {}
                Item::Require(r) => {
                    if r.fixes
                        && self.resolve.is("included-assignment", "reject")
                    {
                        return crate::resolve::rejected(
                            "included-assignment",
                            what,
                            super::mission::INCLUDED_ASSIGNMENT,
                        );
                    }
                    let mut crit = Vec::new();
                    // Each criterion's argumentValue as written, for one
                    // an ArgumentAssignment makes.
                    let mut written = Vec::new();
                    let fixing = r.fixes
                        && self.resolve.is("included-assignment", "fixed");
                    for (ci, c) in r.criteria.iter().enumerate() {
                        let as_written: Vec<String> =
                            r.assigned.get(ci).cloned().into_iter().collect();
                        let inside =
                            c.paths(&self.recs).iter().all(|(l, _)| {
                                idents.iter().any(|i| i.0 == l.index())
                            });
                        // Criteria on values outside the copy, or other
                        // than a comparison with a value, are checked by
                        // the copy's entries alone, and a copy that breaks
                        // them is reported without the member it is about.
                        if !inside {
                            continue;
                        }
                        if fixing && matches!(c, Term::AllOf(_)) {
                            // An assignment to parts of an argument.
                            return unsupported(format!(
                                "{what}: an ArgumentAssignment to parts of \
                                 an argument ({}) in a container that is \
                                 included repeated isn't yet supported \
                                 under \x02--resolve-open \
                                 included-assignment:fixed; give \
                                 included-assignment:checked, or assign \
                                 the argument whole",
                                c.text(&self.recs)
                            ));
                        }
                        let simple = match c {
                            Term::Criterion(cr) => {
                                cr.get(&self.recs).other.is_none()
                            }
                            _ => false,
                        };
                        let Term::Criterion(cr) = c else {
                            continue;
                        };
                        let cr = cr.get(&self.recs);
                        if cr.raw {
                            // A copy's member keeps no raw value.
                            return unsupported(format!(
                                "{what} has a comparison of a raw value, \
                                 which a member doesn't keep: {}",
                                cr.text
                            ));
                        }
                        let mem =
                            idents.iter().find(|i| i.0 == cr.local.index());
                        let (Some((_, mem)), true) = (mem, simple) else {
                            continue;
                        };
                        if fixing && cr.path.is_empty() && !mem.optional {
                            // With included-assignment:fixed, a value an
                            // assignment fixes is no field of the copy:
                            // encoding writes it and decoding checks it.
                            let mem = mem.clone();
                            let value = cr.value.clone().expect("a value");
                            let text = cr.text.clone();
                            let fix = self.member_fix(
                                &this, value, text, &mem, r, as_written,
                            );
                            let ident = mem.ident;
                            members
                                .iter_mut()
                                .filter(|m| m.ident == ident)
                                .for_each(|m| m.fixed = Some(fix.clone()));
                            continue;
                        }
                        let mut p = vec![PathStep::Field(mem.ident.clone())];
                        p.extend(cr.path.iter().cloned());
                        let new = Criterion {
                            local: this,
                            op: cr.op.clone(),
                            value: cr.value.clone(),
                            text: cr.text.clone(),
                            path: p,
                            target: Some(
                                cr.target
                                    .clone()
                                    .unwrap_or_else(|| mem.vtype.clone()),
                            ),
                            other: None,
                            other_path: Vec::new(),
                            other_target: None,
                            raw: false,
                            other_raw: false,
                            fallback: Vec::new(),
                            other_fallback: Vec::new(),
                            copy_paths: Vec::new(),
                        };
                        let new = Shared::new(&mut self.recs, new);
                        crit.push(Term::Criterion(new));
                        written.extend(as_written);
                    }
                    if crit.is_empty() {
                        continue;
                    }
                    let text = if crit.len() == r.criteria.len() {
                        r.text.clone()
                    } else {
                        and_text(&crit, &self.recs)
                    };
                    checks.push(Require {
                        criteria: crit,
                        container: r.container.clone(),
                        text,
                        fixes: false,
                        late: false,
                        in_command_metadata: r.in_command_metadata,
                        assigned: written,
                    });
                }
                // Placed by the entries: sizes of the copy or of included
                // containers, locations, marks, padding, and segments of
                // a value, which the value's own entry assembles.
                Item::Fill(_)
                | Item::Seek(_)
                | Item::Mark(_)
                | Item::Pad(_)
                | Item::Segment(_) => {}
                // A check of the copy, which `copy_checks` allowed.
                Item::Verify(_) => {}
                Item::Transform(t) => {
                    // An included container whose entries are transformed:
                    // a member holding them, transformed as a repeated one
                    // is, and absent from a copy whose IncludeCondition
                    // doesn't hold. A copy, as making the member changes
                    // the model.
                    let t = t.get(&self.recs).clone();
                    if !t.decode_inputs.is_empty()
                        || !t.encode_inputs.is_empty()
                    {
                        return copy_inputs(&t.name, what);
                    }
                    let raw = t.raw.unwrap_or(0);
                    let short = t
                        .name
                        .rsplit('/')
                        .next()
                        .unwrap_or(&t.name)
                        .to_string();
                    let inner = self.aggregate_of(
                        &t.items,
                        t.start,
                        what,
                        &t.name,
                        &short,
                        Some(XformEnc {
                            raw,
                            dyn_: t.dyn_.clone(),
                            decode: t.decode,
                            encode: t.encode,
                            cap: t.cap,
                            time: false,
                            rest: false,
                            scale: 1.0,
                            offset: 0.0,
                            sets: (None, None),
                            decode_inputs: Vec::new(),
                            encode_inputs: Vec::new(),
                        }),
                        "an included container, transformed on the wire",
                    )?;
                    let Encoding::Aggregate(ie) = &inner.enc else {
                        unreachable!("an aggregate");
                    };
                    let body = ie.body.as_ref().expect("a copy's entries");
                    fields.push(CopyField::Members(body.fields.clone()));
                    members.push(Member {
                        name: inner.name.clone(),
                        ident: names.take(&[&snake(&inner.name)]),
                        vtype: inner,
                        initial: None,
                        copy: Vec::new(),
                        fixed: None,
                        key: String::new(),
                        optional,
                        fill: None,
                    });
                }
                Item::Value(Value { local, .. }) => {
                    let mut vt = local.get(&self.recs).vt().clone();
                    if vt.dyn_size().is_some() {
                        let name = local.get(&self.recs).name.clone();
                        // One from a value outside the copy, or that only
                        // the entries can work out, keeps its own.
                        vt = self
                            .member_bound(&vt, &idents, items, what, &name)
                            .unwrap_or(vt);
                    }
                    let mem = Member {
                        name: local.get(&self.recs).name.clone(),
                        ident: names
                            .take(&[&snake(&local.get(&self.recs).name)]),
                        vtype: vt.clone(),
                        initial: None,
                        copy: local.get(&self.recs).copy.clone(),
                        fixed: None,
                        key: local.get(&self.recs).key.clone(),
                        optional,
                        fill: None,
                    };
                    members.push(mem.clone());
                    fields.push(CopyField::Value(*local));
                    match idents.iter_mut().find(|i| i.0 == local.index()) {
                        Some(i) => i.1 = mem,
                        None => idents.push((local.index(), mem)),
                    }
                }
                // What --resolve-open end-unsized-container:packet-end
                // places from the end of the packet: every copy would
                // place its entry on the same bits: refused as an issue
                // with the document's content, not as something unbuilt.
                _ => {
                    return invalid(format!(
                        "{what} has an entry located from the end of the \
                         packet, under \x02--resolve-open \
                         end-unsized-container:packet-end, so every copy \
                         would place it on the same bits: locate it within \
                         the container, or move it out of the repeated \
                         container"
                    ))
                }
            }
        }
        // A copy with no entries, or none with a value, has no members:
        // each copy is its entries' bits alone, and the array keeps only
        // how many there are.
        // A member fixed by an assignment is no field of the copy: one
        // whose size or count it gives has the size its value gives.
        for i in 0..members.len() {
            let Some(d) = members[i].vtype.dyn_size() else {
                continue;
            };
            let by = members.iter().find(|m| {
                m.fixed.is_some() && d.member.as_deref() == Some(&m.ident)
            });
            if let Some(by) = by {
                let fix = by.fixed.as_ref().expect("fixed");
                // A size or count no copy could have: refused as an issue
                // with the document's content, not as something unbuilt.
                let vt = sized_by_fixed(&members[i].vtype, d, &fix.value)
                    .map_err(|why| {
                        Error::Invalid(
                            format!(
                                "{what}: {}, fixed by {}, gives the size or \
                                 count of {}: {why}; change the assignment, \
                                 or how {} gives the size or count",
                                by.name,
                                fix.check.text,
                                members[i].name,
                                by.name
                            )
                            .into(),
                        )
                    })?;
                members[i].vtype = Arc::new(vt);
                // The entry's value has the size too, so that it and the
                // member are of one type.
                if let CopyField::Value(lc) = &fields[i] {
                    lc.get_mut(&mut self.recs).vtype =
                        Some(members[i].vtype.clone());
                }
            }
        }
        // The copy's entries as codecs decode and encode them: from its
        // start, inside its transform if it has one, as a transformed
        // container's are.
        let mut body = items.to_vec();
        if !matches!(body.first(), Some(Item::Mark(k)) if k.id == m) {
            body.insert(0, Item::Mark(Mark { id: m }));
        }
        if let Some(x) = &transform {
            body = vec![Item::Transform(Mut::new(
                &mut self.recs,
                Transform {
                    items: body,
                    decode: x.decode,
                    encode: x.encode,
                    raw: x.dyn_.is_none().then_some(x.raw),
                    dyn_: x.dyn_.clone(),
                    cap: x.cap,
                    out_cap: x.raw,
                    name: key.into(),
                    start: m,
                    patches: Vec::new(),
                    keeps: false,
                    decode_inputs: Vec::new(),
                    encode_inputs: Vec::new(),
                },
            ))];
        }
        let (aligned, end8) = copy_alignment(&body, m, what, &self.recs)?;
        let (most, extent) = measure(&body, m, &self.recs);
        let mut vt = VType::new(
            key,
            name,
            "aggregate",
            Encoding::Aggregate(AggregateEnc {
                members,
                checks,
                this: Some(this),
                body: Some(Arc::new(CopyBody {
                    bits: static_end(&body, m, &self.recs).map(|e| e.0),
                    most,
                    work: (extent - most + 7).max(0) / 8,
                    aligned,
                    end8,
                    items: body,
                    fields,
                    start: m,
                })),
            }),
        );
        vt.doc = doc.into();
        let vt = Arc::new(vt);
        this.get_mut(&mut self.recs).vtype = Some(vt.clone());
        Ok(vt)
    }

    /// Makes what fixes a member of a repeated container's copy, from the
    /// criterion of an assignment that fixes it.
    ///
    /// # Arguments
    ///
    /// * `this`     - The copy's aggregate value.
    /// * `value`    - The value the criterion, `==` a constant, compares
    ///                the member's with.
    /// * `text`     - The criterion as written.
    /// * `mem`      - The member.
    /// * `r`        - The Require the criterion is in.
    /// * `assigned` - The argumentValue as written, for a criterion an
    ///                ArgumentAssignment makes; empty for another.
    ///
    /// # Returns
    ///
    /// The member's value and the criterion that checks it, on the
    /// member's value itself.
    fn member_fix(
        &mut self,
        this: &Shared<Local>,
        value: Lit,
        text: String,
        mem: &Member,
        r: &Require,
        assigned: Vec<String>,
    ) -> MemberFix {
        let check = Criterion {
            local: *this,
            op: "==".into(),
            value: Some(value.clone()),
            text: text.clone(),
            path: Vec::new(),
            target: Some(mem.vtype.clone()),
            other: None,
            other_path: Vec::new(),
            other_target: None,
            raw: false,
            other_raw: false,
            fallback: Vec::new(),
            other_fallback: Vec::new(),
            copy_paths: Vec::new(),
        };
        MemberFix {
            value,
            check: Require {
                criteria: vec![Term::Criterion(Shared::new(
                    &mut self.recs,
                    check,
                ))],
                container: r.container.clone(),
                text,
                fixes: true,
                late: false,
                in_command_metadata: r.in_command_metadata,
                assigned,
            },
        }
    }

    /// Binds a type whose size or count another value gives to the latest
    /// earlier member of a repeated container's copy that is that value.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The type.
    /// * `idents` - The member for each value so far, by its Local's address.
    /// * `items`  - The copy's items.
    /// * `what`   - What the container is, for error messages.
    /// * `name`   - The name of the value, for error messages.
    ///
    /// # Returns
    ///
    /// A bounded copy of `vt`.
    ///
    /// # Errors
    ///
    /// Unsupported, if the value isn't an earlier integer entry of the
    /// copy.
    fn member_bound(
        &mut self,
        vt: &Arc<VType>,
        idents: &[(usize, Member)],
        items: &[Item],
        what: &str,
        name: &str,
    ) -> Result<Arc<VType>> {
        let d = vt.dyn_size().unwrap().clone();
        let locs: Vec<Shared<Local>> = items
            .iter()
            .filter_map(|i| match i {
                Item::Value(v) => Some(v.local),
                _ => None,
            })
            .collect();
        let mut sib: Option<&Member> = None;
        for (addr, mem) in idents {
            let Some(lc) = locs.iter().find(|l| l.index() == *addr) else {
                continue;
            };
            let lc = lc.get(&self.recs);
            if d.key.as_ref() == Some(&lc.key)
                || d.arg.as_ref() == Some(&lc.name)
            {
                sib = Some(mem);
            }
        }
        let sib = match sib {
            Some(s)
                if d.table.is_none()
                    && d.members.is_empty()
                    && d.instance == 0 =>
            {
                s
            }
            _ => {
                return unsupported(format!(
                    "{what}: {name} has a size that another value gives, other \
                     than an earlier entry of the container"
                ))
            }
        };
        self.member_sized(vt, d, sib, "entry", what)
    }

    /// Puts a container's items (from Mark `start`, which must be first)
    /// in a Transform, if its BinaryEncoding has transform algorithms,
    /// with their checks as Verify items at its end.
    ///
    /// # Arguments
    ///
    /// * `bin`    - The XTCE container's BinaryEncoding.
    /// * `items`  - Its compiled items.
    /// * `start`  - The id of the Mark at its start.
    /// * `where_` - What it is, for error messages.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    /// * `name`   - Its name, given to the Transform and its checks.
    /// * `before` - For an included container, the values read before it,
    ///              which its size may come from, and how to find a
    ///              command's arguments; `None` for the packet itself.
    /// * `outer`  - The values read before it, which its algorithms'
    ///              inputs may be: for the packet itself, its base
    ///              containers'.
    ///
    /// # Returns
    ///
    /// The items as they are, or a list of the one Transform holding them.
    ///
    /// # Errors
    ///
    /// Unsupported, if its SizeInBits isn't a number of whole bytes, the
    /// packet's comes from another value, or an included container has
    /// none.
    #[allow(clippy::too_many_arguments)] // a transform and its context
    pub(crate) fn wrap_transform(
        &mut self,
        bin: Bin<'a>,
        items: Vec<Item>,
        start: i64,
        where_: &str,
        path: &Key,
        name: &str,
        before: Option<(&[Shared<Local>], ArgKey<'_>)>,
        outer: &[Shared<Local>],
    ) -> Result<Vec<Item>> {
        let packet = before.is_none();
        let Some(be) = bin else {
            return Ok(items);
        };
        if container_transform(be).is_none() {
            return Ok(items);
        }
        let ((fa, ta), (fs, ts)) =
            self.container_transform_names(be, path, where_)?;
        let mut items = items;
        let marks: Vec<i64> = walk(&items, true, &self.recs)
            .iter()
            .filter_map(|i| match i {
                Item::Mark(m) => Some(m.id),
                _ => None,
            })
            .collect();
        let (inside, rest): (Vec<Included<'a>>, Vec<Included<'a>>) = self
            .included_checks
            .drain(..)
            .partition(|c| marks.contains(&c.start));
        self.included_checks = rest;
        let checked = !edc_items(bin).is_empty()
            || inside.iter().any(|i| !edc_items(i.container).is_empty());
        if checked {
            self.check_in_transform(where_)?;
        }
        let mut checks = Vec::new();
        for inc in &inside {
            for (n, v) in edc_items(inc.container) {
                let c = self.check(
                    n,
                    v,
                    &inc.path,
                    &inc.scope,
                    inc.start,
                    Some(inc.end),
                    &inc.key,
                    where_,
                    false,
                )?;
                checks.push(Item::Verify(Verify { check: c }));
            }
        }
        if !edc_items(bin).is_empty() {
            let end = self.next_id();
            let scope: Vec<Shared<Local>> = walk(&items, true, &self.recs)
                .into_iter()
                .filter_map(|i| match i {
                    Item::Value(v) => Some(v.local),
                    _ => None,
                })
                .collect();
            let mut own = vec![Item::Mark(Mark { id: end })];
            own.extend(checks);
            for (n, v) in edc_items(bin) {
                let c = self.check(
                    n,
                    v,
                    path,
                    &scope,
                    start,
                    Some(end),
                    name,
                    where_,
                    false,
                )?;
                own.push(Item::Verify(Verify { check: c }));
            }
            checks = own;
        }
        items.extend(checks);
        let (mut raw, mut dyn_) = (None, None);
        if let Some(s) = &be.size_in_bits {
            let size = self.int_value(
                IntValueRef::P(s),
                path,
                "container SizeInBits",
                where_,
            )?;
            match (size, before) {
                (IntValue::Int(n), _) if n % 8 == 0 => raw = Some(n / 8),
                (IntValue::Int(n), _) => {
                    return crate::resolve::rejected(
                        "transform-size",
                        where_,
                        &format!(
                            "a transformed container whose SizeInBits, \
                             {n}, isn't whole bytes, and XTCE doesn't say \
                             how a transform algorithm takes data that \
                             isn't (undefined 30)"
                        ),
                    )
                }
                (IntValue::Dyn(mut d), Some((scope, ak))) => {
                    // Used in whole bytes: a size of bits that aren't
                    // fails with BadSize.
                    d.unit = 8;
                    let (mut b, rng) = self.bind_dyn(&d, scope, where_, ak)?;
                    b.max = dyn_units(&b, &rng, MAX_FIELD_BITS / 8);
                    dyn_ = Some(b);
                }
                (IntValue::Dyn(_), None) => {
                    return unsupported(format!(
                        "{where_}: a transformed container whose size another \
                         value gives, compiled as a packet of its own; give \
                         the SizeInBits of a container the packet includes \
                         instead, or mark this one abstract=\"true\" if it is \
                         only ever included"
                    ))
                }
            }
        } else if !packet {
            return crate::resolve::rejected(
                "transform-size",
                where_,
                "an included container with transform algorithms and no \
                 SizeInBits, and XTCE doesn't say how many bytes on the wire \
                 the transform takes (undefined 30)",
            );
        }
        let cap = (max_bits(&items, &self.recs) + 7).div_euclid(8);
        let out_cap = match &dyn_ {
            Some(d) => d.max,
            None => raw.unwrap_or(MAX_FIELD_BITS / 8),
        };
        let decode = fa.map(|n| self.hook("binary_from", &n, 0));
        let encode = ta.map(|n| self.hook("binary_to", &n, 0));
        let mut ins = [Vec::new(), Vec::new()];
        let algs = [
            (decode, fs, "FromBinaryTransformAlgorithm", "decoded"),
            (encode, ts, "ToBinaryTransformAlgorithm", "encoded"),
        ];
        for (out, (h, set, element, how)) in ins.iter_mut().zip(algs) {
            let Some(h) = h else {
                continue;
            };
            let runs = format!(
                "its {element} {} runs as its bytes are {how}",
                h.get(&self.recs).name
            );
            *out = self.bytes_hook_inputs(
                h,
                &set_inputs(set),
                path,
                outer,
                where_,
                before.and_then(|b| b.1),
                &runs,
            )?;
        }
        let [decode_inputs, encode_inputs] = ins;
        Ok(vec![Item::Transform(Mut::new(
            &mut self.recs,
            Transform {
                items,
                decode,
                encode,
                raw,
                dyn_,
                cap,
                out_cap,
                name: name.into(),
                start,
                patches: Vec::new(),
                keeps: false,
                decode_inputs,
                encode_inputs,
            },
        ))])
    }

    /// Gives the table of the containers that a reference resolved with
    /// [`Self::container_key`], or one a command makes, may name.
    ///
    /// # Arguments
    ///
    /// * `tc` - Whether the reference is a command's, which may name a
    ///          container of a CommandContainerSet.
    ///
    /// # Returns
    ///
    /// `tc_containers` for a command's reference, or while a container of
    /// a CommandContainerSet is compiled (`tc_family`); `containers`, for
    /// telemetry's, otherwise.
    pub(crate) fn container_table(
        &self,
        tc: bool,
    ) -> &Table<(Key, &'a x::SequenceContainerType)> {
        if tc || self.tc_family {
            &self.tc_containers
        } else {
            &self.containers
        }
    }

    /// Compiles a SequenceContainer, a telemetry container or one of a
    /// CommandContainerSet, and its bases, once.
    ///
    /// # Arguments
    ///
    /// * `key` - The container's key.
    ///
    /// # Returns
    ///
    /// Its Node; one that can't be compiled has an `error` saying why.
    ///
    /// # Errors
    ///
    /// Cycle, if its inheritance chain is a loop, or a container includes
    /// itself.
    pub(crate) fn tm_node(&mut self, key: &Key) -> Result<Shared<Node>> {
        if let Some(n) = self.nodes.get(key) {
            if n.get(&self.recs).building {
                let at = self.tc_containers.get(key).unwrap().1.at;
                return Err(self.cycle(
                    key,
                    at,
                    &format!(
                        "container inheritance loop through {}",
                        qname(key)
                    ),
                ));
            }
            return Ok(*n);
        }
        // tc_containers holds telemetry's containers as well as those of
        // CommandContainerSets.
        let (path, sc) = self.tc_containers.get(key).unwrap().clone();
        let node = Shared::new(
            &mut self.recs,
            Node {
                kind: "tm".into(),
                key: qname(key),
                name: sc.name.clone(),
                abstract_: sc.abstract_.unwrap_or(false),
                building: true,
                // One of a CommandContainerSet, not telemetry's.
                in_command_metadata: self.containers.get(key).is_none(),
                ..Node::default()
            },
        );
        self.nodes.insert(key.clone(), node);
        self.set_node_place(&node, key, sc.at);
        // Its references, and its bases', resolve as its own family's: a
        // telemetry base of a CommandContainerSet container is telemetry's.
        let family = !self.containers.contains(key);
        let outer = std::mem::replace(&mut self.tc_family, family);
        // A value its conditions read from the table is its.
        let outer_node = self.table_node.replace(node);
        let built = self.tm_build(&node, key, &path, sc);
        self.table_node = outer_node;
        self.tc_family = outer;
        match built {
            Ok(()) => {}
            Err(e) => {
                let m = self.node_failed(&node, e)?;
                let n = node.get_mut(&mut self.recs);
                n.error = Some(m);
                n.base = None;
            }
        }
        node.get_mut(&mut self.recs).building = false;
        self.order.push(node);
        Ok(node)
    }

    /// Builds a SequenceContainer's node, for `tm_node`.
    ///
    /// # Arguments
    ///
    /// * `node` - The node, being built.
    /// * `key`  - The container's key.
    /// * `path` - The key of the SpaceSystem it is defined in.
    /// * `sc`   - The container.
    ///
    /// # Errors
    ///
    /// Unsupported, if it can't be compiled; Cycle, for a loop.
    fn tm_build(
        &mut self,
        node: &Shared<Node>,
        key: &Key,
        path: &Key,
        sc: &'a x::SequenceContainerType,
    ) -> Result<()> {
        let nkey = node.get(&self.recs).key.clone();
        let where_ = format!("container {nkey}");
        if let Some(bc) = &sc.base_container {
            // The base is built first, with its own.
            let bkey = self.container_key(&bc.container_ref, path)?;
            self.tm_node(&bkey)?;
        }
        let mut ahead = HashSet::new();
        self.laid_out(sc, path, &mut vec![key.clone()], &mut ahead);
        let outer = std::mem::replace(&mut self.ahead, ahead);
        let built = self.tm_build_with(node, key, path, sc, &where_);
        self.ahead = outer;
        built
    }

    /// Lists the parameters a container's entries lay out, those of the
    /// containers it includes too, for [`Compiler::ahead`]. A reference
    /// that doesn't resolve, or a container that includes itself, is
    /// left for compiling the entries to report.
    ///
    /// # Arguments
    ///
    /// * `sc`    - The container.
    /// * `path`  - The key of the SpaceSystem it is in.
    /// * `stack` - The keys of the containers being walked, to stop at a
    ///             loop.
    /// * `out`   - The parameters' qualified names.
    fn laid_out(
        &self,
        sc: &'a x::SequenceContainerType,
        path: &Key,
        stack: &mut Vec<Key>,
        out: &mut HashSet<String>,
    ) {
        for ch in &sc.entry_list.items {
            self.laid_out_entry(ch, path, stack, out);
        }
    }

    /// Lists the parameters one entry lays out, those of the container
    /// it includes too, as [`Compiler::laid_out`] does for a container.
    ///
    /// # Arguments
    ///
    /// * `ch`    - The entry.
    /// * `path`  - The key of the SpaceSystem it is in.
    /// * `stack` - The keys of the containers being walked, to stop at a
    ///             loop.
    /// * `out`   - The parameters' qualified names.
    fn laid_out_entry(
        &self,
        ch: &'a x::EntryListChoice,
        path: &Key,
        stack: &mut Vec<Key>,
        out: &mut HashSet<String>,
    ) {
        use x::EntryListChoice as E;
        let pref = match ch {
            E::ParameterRefEntry(e) => Some(&e.parameter_ref),
            E::ArrayParameterRefEntry(e) => Some(&e.parameter_ref),
            E::ParameterSegmentRefEntry(e) => Some(&e.parameter_ref),
            _ => None,
        };
        if let Some(r) = pref {
            if let Ok((k, _)) = self.param_ref(r, path) {
                out.insert(qname(&k));
            }
        }
        // A repeated container's values are held in its copies, not as
        // values of the packet a criterion can name.
        let cref = match ch {
            E::ContainerRefEntry(e) if e.repeat_entry.is_none() => {
                Some(&e.container_ref)
            }
            E::ContainerSegmentRefEntry(e) if e.repeat_entry.is_none() => {
                Some(&e.container_ref)
            }
            _ => None,
        };
        let Some(ckey) = cref.and_then(|r| self.container_key(r, path).ok())
        else {
            return;
        };
        if stack.contains(&ckey) {
            return;
        }
        let Some((cpath, inc)) =
            self.container_table(false).get(&ckey).cloned()
        else {
            return;
        };
        stack.push(ckey);
        if let Some(bkey) = inc
            .base_container
            .as_ref()
            .and_then(|b| self.container_key(&b.container_ref, &cpath).ok())
        {
            if let Some((bpath, b)) =
                self.container_table(false).get(&bkey).cloned()
            {
                if !stack.contains(&bkey) {
                    stack.push(bkey);
                    self.laid_out(b, &bpath, stack, out);
                    stack.pop();
                }
            }
        }
        self.laid_out(inc, &cpath, stack, out);
        stack.pop();
    }

    /// Builds a SequenceContainer's node, for `tm_build`, with
    /// [`Compiler::ahead`] set to what it lays out.
    ///
    /// # Arguments
    ///
    /// * `node`   - The node, being built.
    /// * `key`    - The container's key.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    /// * `sc`     - The container.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if it can't be compiled; Cycle, for a loop.
    fn tm_build_with(
        &mut self,
        node: &Shared<Node>,
        key: &Key,
        path: &Key,
        sc: &'a x::SequenceContainerType,
        where_: &str,
    ) -> Result<()> {
        let where_ = where_.to_string();
        if let Some(p) = &sc.idle_pattern {
            if idle_pattern(p, &where_)? != num_bigint::BigInt::from(0) {
                self.idle.insert(node.index());
            }
        }
        let nkey = node.get(&self.recs).key.clone();
        let mut base = None;
        let mut scope: Vec<Shared<Local>> = Vec::new();
        // RestrictionCriteria compiled after its own entries.
        let mut deferred = None;
        if let Some(bc) = &sc.base_container {
            let bkey = self.container_key(&bc.container_ref, path)?;
            let b = self.tm_node(&bkey)?;
            if b.get(&self.recs).error.is_some() {
                return unsupported(format!(
                    "base container {} is not supported",
                    b.get(&self.recs).key
                ));
            }
            node.get_mut(&mut self.recs).base = Some(b);
            scope = b.scope(&self.recs);
            if let Some(rc) = &bc.restriction_criteria {
                if let Some(nc) = &rc.next_container {
                    if !self.resolve.is("next-container", "direct-only") {
                        return crate::resolve::rejected(
                            "next-container",
                            &where_,
                            &format!(
                                "a NextContainer in its \
                                 RestrictionCriteria, naming {} as the \
                                 container that must follow it in a \
                                 stream (contradictory 18): XTCE leaves \
                                 unsaid which packet must follow it and \
                                 what happens when another does; leave \
                                 the NextContainer out, or, to decode \
                                 this container only when it is asked \
                                 for by name and never through its base, \
                                 choose direct-only",
                                nc.container_ref
                            ),
                        );
                    }
                }
                self.restricting = true;
                let crit = self.restriction_terms(rc, path, &scope, &where_);
                self.restricting = false;
                match crit {
                    Ok(crit) => node.get_mut(&mut self.recs).criteria = crit,
                    // Criteria on its own entries are compiled once they
                    // are, the entries decoded first and the criteria
                    // tested then, as the Green Book reads them (5.8.3,
                    // p. 5-29; contradictory 17); any other fault is
                    // found again then.
                    Err(_) => deferred = Some(rc),
                }
                if let Some(nc) = &rc.next_container {
                    // It also depends on the container that follows it in
                    // a stream: under --resolve-open
                    // next-container:direct-only, decoding its base never
                    // picks it (contradictory 18).
                    node.get_mut(&mut self.recs).next_container =
                        Some(nc.container_ref.clone());
                }
            }
            base = Some(b);
        }
        let be = sc.binary_encoding.as_ref();
        if sc.base_container.is_some() {
            // Its checks cover the packet from its start, and its transform
            // only its own entries (undefined 159 and 160).
            let chain = self.chain_of(key, &[], &where_, false)?;
            let inherits = inherits_entries(&chain);
            if has_transform(be) {
                self.own_transform(be, inherits, false, false, &where_)?;
                self.base_checks_into_own(&chain, &where_)?;
            }
        }
        self.node_edc.insert(node.index(), Some((be, path.clone())));
        self.included_checks = Vec::new();
        if has_transform(be) {
            // Its checks are in its Transform.
            self.node_edc.insert(node.index(), None);
            // Its own entries are transformed: they start at the start of
            // what the transform gives.
            let m = self.next_id();
            let mut items = vec![Item::Mark(Mark { id: m })];
            let outer = scope.clone();
            items.extend(self.tm_items(
                sc,
                path,
                std::slice::from_ref(key),
                m,
                Some(m),
                &mut scope,
                false,
            )?);
            let wrapped = self.wrap_transform(
                be, items, m, &where_, path, &nkey, None, &outer,
            )?;
            node.get_mut(&mut self.recs).items = wrapped;
        } else {
            // A Mark at the start of its own entries, where its size
            // counts those only (the user's decisions Q-dp-4, 2026-12-31,
            // and Q-dp-6, 2027-01-01).
            let own = self.own_mark(key, sc, node, &where_)?;
            let mut items: Vec<Item> =
                own.map(|id| Item::Mark(Mark { id })).into_iter().collect();
            items.extend(self.tm_items(
                sc,
                path,
                std::slice::from_ref(key),
                0,
                own,
                &mut scope,
                false,
            )?);
            node.get_mut(&mut self.recs).items = items;
            let pad = self.packet_pad(key, node, own, &where_, &scope)?;
            node.get_mut(&mut self.recs).items.extend(pad);
        }
        if let Some(rc) = deferred {
            // Its criteria compare its own entries: they are tested once
            // those are decoded.
            let crit = self.restriction_terms(rc, path, &scope, &where_)?;
            let n = node.get_mut(&mut self.recs);
            n.criteria = crit;
            n.criteria_after = true;
        }
        let inc = std::mem::take(&mut self.included_checks);
        self.node_included.insert(node.index(), inc);
        self.check_rest(node, &where_)?;
        let fit = self.resolve.is("end-not-last", "fit");
        check_tail(node, &where_, fit, &self.recs)?;
        check_aligned(&node.all_items(&self.recs), &where_, &self.recs)?;
        if let Err(e) = self.reject_layout(node, &where_) {
            self.layout_refused.insert(node.index());
            return Err(e);
        }
        if !node.get(&self.recs).abstract_ {
            let checks = self.node_checks(node, &where_)?;
            node.get_mut(&mut self.recs).checks = checks;
        }
        // A container of a CommandContainerSet that extends telemetry's is
        // never a packet that decoding its telemetry base picks.
        let telemetry_base = sc
            .base_container
            .as_ref()
            .and_then(|bc| self.container_key(&bc.container_ref, path).ok())
            .is_some_and(|k| self.containers.contains(&k));
        if let Some(b) = base {
            if node.get(&self.recs).next_container.is_none()
                && !(self.tc_family && telemetry_base)
            {
                let table = self.container_table(false);
                let pos = table.position(key).unwrap();
                let len = table.keys().len();
                self.adopt(&b, node, pos, len);
            }
        }
        Ok(())
    }
}

/// Reads a container's idlePattern, an XTCE `FixedIntegerValueType`: an
/// xs:integer, base 10 digits with an optional sign, or a
/// `HexadecimalType` (`0[xX][0-9a-fA-F]+`), `OctalType` (`0[oO][0-7]+`)
/// or `BinaryType` (`0[bB][0-1]+`). White space around it is dropped, as
/// XML Schema collapses an integer's.
///
/// # Arguments
///
/// * `text`   - The attribute's text.
/// * `where_` - What the container is, for the message.
///
/// # Returns
///
/// Its value.
///
/// # Errors
///
/// Invalid, if it isn't in one of those forms.
fn idle_pattern(text: &str, where_: &str) -> Result<num_bigint::BigInt> {
    let s = text.trim();
    let b = s.as_bytes();
    let radix = match b {
        [b'0', b'x' | b'X', _, ..] => 16,
        [b'0', b'o' | b'O', _, ..] => 8,
        [b'0', b'b' | b'B', _, ..] => 2,
        _ => 10,
    };
    let v = if radix == 10 {
        let body = s.strip_prefix(['+', '-']).unwrap_or(s);
        super::plain_digits(body, 10).map(|v| {
            if s.starts_with('-') {
                -v
            } else {
                v
            }
        })
    } else {
        super::plain_digits(&s[2..], radix)
    };
    match v {
        Some(v) => Ok(v),
        None => invalid(format!(
            "{where_}: idlePattern {} is not an integer as XTCE writes one: \
             base 10 digits with an optional sign, or hexadecimal digits \
             after 0x, octal after 0o, or binary after 0b",
            repr(text)
        )),
    }
}

/// Says whether text is an integer, as the Python's `-?\d+` says.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// Whether it is.
fn is_int_text(s: &str) -> bool {
    let d = s.strip_prefix('-').unwrap_or(s);
    !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())
}

/// Places each Segment of a value in its encoding: by their order
/// attributes, or in document order without them, the first holding the
/// first bits of the value's encoded bits, its most significant before
/// its encoding is applied (contradictory 20): the schema's segment
/// entries say the first part of the value comes first. Sets each one's
/// shift, and marks the first in the document.
///
/// # Arguments
///
/// * `parts`  - Each of the value's segments, in document order.
/// * `where_` - What they are in, for error messages.
/// * `r`      - What they are segments of, for error messages.
/// * `same`   - Whether the repeats of an entry share its order, as
///              `--resolve-open segment-repeat-order:same` reads them
///              (undefined 87), taken in packet order.
/// * `recs`   - The records of the model.
///
/// # Errors
///
/// Unsupported, if some but not all have an order, or an order is
/// repeated.
fn assemble(
    parts: &[Part],
    where_: &str,
    r: &str,
    same: bool,
    recs: &mut Records,
) -> Result<()> {
    // Under same, a repeat is told apart by its place among its entry's
    // repeats, which counts up from the order.
    let rank = |p: &Part| (p.1, if same { p.2 } else { 0 });
    let orders: Vec<Option<i64>> = parts.iter().map(|p| p.1).collect();
    let ranked: Vec<Mut<Segment>> = if orders.iter().all(|o| o.is_none()) {
        parts.iter().map(|p| p.0).collect()
    } else {
        let mut seen = std::collections::HashSet::new();
        if parts.iter().any(|p| p.1.is_none() || !seen.insert(rank(p))) {
            return invalid(format!(
                "{where_}: segments of {r} whose order is missing or repeated"
            ));
        }
        let mut sorted: Vec<&Part> = parts.iter().collect();
        sorted.sort_by_key(|p| rank(p));
        sorted.into_iter().map(|p| p.0).collect()
    };
    let mut left = parts[0].0.get(recs).total;
    for s in ranked {
        let s = s.get_mut(recs);
        left -= s.bits;
        s.shift = left;
    }
    parts[0].0.get_mut(recs).first = true;
    Ok(())
}

/// Checks that an entry located from the end of a packet whose size
/// varies, or of a transformed container's bytes, is its last: only
/// others located from the end under IncludeConditions, and checks, may
/// follow it.
///
/// # Arguments
///
/// * `node`   - The packet.
/// * `where_` - What it is, for error messages.
/// * `fit`    - Whether `--resolve-open end-not-last:fit` lets entries
///              follow one without an IncludeCondition, which the
///              refusal of one with a condition then says.
/// * `recs`   - The records of the model.
///
/// # Errors
///
/// Unsupported, if such an entry isn't last.
pub(crate) fn check_tail(
    node: &Shared<Node>,
    where_: &str,
    fit: bool,
    recs: &Records,
) -> Result<()> {
    /// Checks the entries located from the end of a list of items and of
    /// the Transforms in it.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items.
    /// * `what`   - What they make up, for error messages.
    /// * `where_` - What the packet is, for error messages.
    /// * `fit`    - Whether `end-not-last:fit` is in effect.
    /// * `choice` - Whether the items are a choice of an indirect entry,
    ///              whose Mark and Fill under `end-not-last:fit` come
    ///              after the choices.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// Unsupported, if such an entry isn't last, or another such entry
    /// follows one without an IncludeCondition.
    fn last(
        items: &[Item],
        what: &str,
        where_: &str,
        fit: bool,
        choice: bool,
        recs: &Records,
    ) -> Result<()> {
        let tailed = |it: &Item| match it {
            Item::TailSeek(_) => true,
            Item::Cond(c) => walk(&c.items, false, recs)
                .iter()
                .any(|x| matches!(x, Item::TailSeek(_))),
            _ => false,
        };
        let checks = |its: &[Item]| {
            its.iter().all(|i| {
                matches!(i, Item::Require(_) | Item::Mark(_) | Item::Verify(_))
            })
        };
        // Whether the entry placed has an IncludeCondition of its own.
        let mut conditional = false;
        let not_last = |conditional: bool| {
            // end-not-last:fit lets entries follow one located from the
            // end only when it is always there (undefined 28).
            let why = if fit && conditional {
                "; \x02--resolve-open end-not-last:fit lets entries follow \
                 one located from the end, but not one with an \
                 IncludeCondition, as the packet ends that far after it \
                 only when it is there: make the entry the last, or give \
                 it no IncludeCondition"
            } else {
                ""
            };
            unsupported(format!(
                "{where_}: an entry located from the end of a {what} is not \
                 its last{why}"
            ))
        };
        // From the first entry located from the end on there may be only
        // that entry, checks, and the other choices of an indirect entry,
        // of which only one is there to end the packet.
        let Some(mut i) = items.iter().position(tailed) else {
            return transformed(items, where_, fit, recs);
        };
        // The group of the choices, once an entry is placed.
        let mut placed: Option<i64> = None;
        while i < items.len() {
            match &items[i] {
                Item::TailSeek(_) => {
                    if placed.is_some() {
                        return not_last(conditional);
                    }
                    placed = Some(0);
                    // The entry is everything up to its TailPad; or, under
                    // end-not-last:fit, up to the Fill from the Mark after
                    // it, the entries between fitted before the Fill. In
                    // a choice of an indirect entry under fit, the Mark
                    // and the Fill come after the choices, where the list
                    // that holds them is checked.
                    let end = (i + 1..items.len()).find(|&k| match &items[k] {
                        Item::TailPad(_) => true,
                        Item::Fill(f) => items[i..k].iter().any(
                            |m| matches!(m, Item::Mark(m) if m.id == f.start),
                        ),
                        _ => false,
                    });
                    let end = match end {
                        Some(end) => end,
                        None if choice && fit => items.len(),
                        // Compiling the entry left no end to it here, a
                        // layout tcs-xtce doesn't know how to check: it is
                        // refused rather than laid out unchecked.
                        None => return unplaced(where_),
                    };
                    if items[i + 1..end].iter().any(tailed) {
                        return not_last(conditional);
                    }
                    i = end + 1;
                }
                Item::Cond(c) if tailed(&items[i]) => {
                    if placed.is_some_and(|g| g == 0 || g != c.group) {
                        return not_last(conditional);
                    }
                    placed = Some(c.group);
                    conditional = matches!(c.alt, Alt::Entry);
                    let choice = matches!(c.alt, Alt::Parameter { .. });
                    last(&c.items, what, where_, fit, choice, recs)?;
                    i += 1;
                }
                // Under end-not-last:fit, the Mark after the choices of
                // an indirect entry placed from the end, and the entries
                // fitted before the Fill from it.
                Item::Mark(m) if placed.is_some_and(|g| g != 0) => {
                    let fill = (i + 1..items.len()).find(|&k| {
                        matches!(&items[k], Item::Fill(f) if f.start == m.id)
                    });
                    let end = fill.unwrap_or(i);
                    if items[i + 1..end].iter().any(tailed) {
                        return not_last(conditional);
                    }
                    i = end + 1;
                }
                Item::Cond(c) if checks(&c.items) => i += 1,
                it if checks(std::slice::from_ref(it)) => i += 1,
                _ => return not_last(conditional),
            }
        }
        transformed(items, where_, fit, recs)
    }

    /// Refuses an entry located from the end of a packet whose items
    /// don't show where the entry ends: a layout compiling it isn't
    /// meant to make, which is refused rather than laid out unchecked.
    ///
    /// # Arguments
    ///
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, always.
    fn unplaced(where_: &str) -> Result<()> {
        unsupported(format!(
            "{where_}: an entry located from the end of a packet whose \
             size varies, in a layout tcs-xtce can't check: it can't find \
             where the entry ends among those after it, so it can't tell \
             whether they fit before the packet's end. This is a fault in \
             tcs-xtce; please report it with the document. Until it is \
             fixed, make the entry its packet's last"
        ))
    }

    /// Checks the entries located from the end of the Transforms in a
    /// list of items.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items.
    /// * `where_` - What the packet is, for error messages.
    /// * `fit`    - Whether `end-not-last:fit` is in effect.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// As `last`'s.
    fn transformed(
        items: &[Item],
        where_: &str,
        fit: bool,
        recs: &Records,
    ) -> Result<()> {
        for it in walk(items, false, recs) {
            if let Item::Transform(t) = it {
                last(
                    &t.get(recs).items,
                    "transformed container",
                    where_,
                    fit,
                    false,
                    recs,
                )?;
            }
        }
        Ok(())
    }
    last(
        &node.all_items(recs),
        "packet whose size varies",
        where_,
        fit,
        false,
        recs,
    )
}

/// Makes a type whose size or count an earlier member gives the fixed
/// size it has when that member is fixed at a value, as
/// `--resolve-open included-assignment:fixed` fixes it.
///
/// # Arguments
///
/// * `vt`    - The type: an array, string or binary data.
/// * `d`     - Its size or count, from the member.
/// * `value` - The value the member is fixed at.
///
/// # Returns
///
/// The type, of a fixed size.
///
/// # Errors
///
/// Why the value gives no size the type allows: not an integer, negative,
/// not whole in the size's units, or more than its largest.
fn sized_by_fixed(
    vt: &VType,
    d: &DynSize,
    value: &Lit,
) -> std::result::Result<VType, String> {
    // Binary data whose size need not be whole bytes is sized in bits.
    let bits;
    let d = match &vt.enc {
        Encoding::Binary(e) if e.dyn_bits => {
            bits = d.in_bits();
            &bits
        }
        _ => d,
    };
    let x = match value {
        Lit::Int(i) => {
            num_traits::ToPrimitive::to_f64(i).unwrap_or(f64::INFINITY)
        }
        _ => return Err("not an integer".into()),
    };
    let y = d.slope * x + d.intercept;
    let unit = d.unit.max(1) as f64;
    if y.is_nan() || y < 0.0 || y.fract() != 0.0 || (y / unit).fract() != 0.0 {
        return Err(format!(
            "{y} isn't a whole, non-negative number of its units"
        ));
    }
    let units = y / unit;
    if units > d.max as f64 {
        return Err(format!("{units} is more than its largest, {}", d.max));
    }
    let n = units as i64;
    let enc = match &vt.enc {
        Encoding::Array(e) => {
            let sizes: Vec<Option<i64>> =
                e.sizes.iter().map(|s| Some(s.unwrap_or(n))).collect();
            Encoding::Array(Box::new(ArrayEnc {
                count: Count::Int(n * d.factor.max(1)),
                shape: sizes.iter().map(|s| s.unwrap_or(n)).collect(),
                sizes,
                ..*e.clone()
            }))
        }
        Encoding::String(e) => Encoding::String(StringEnc {
            fixed_bits: Some(n * 8),
            max_bits: n * 8,
            dyn_: None,
            ..e.clone()
        }),
        // A size in bits: of a fixed size that may not be whole bytes,
        // occupying its bits alone (incomplete 6).
        Encoding::Binary(e) if e.dyn_bits => Encoding::Binary(BinaryEnc {
            bits: n,
            dyn_: None,
            pad: 0,
            dyn_bits: false,
            ..e.clone()
        }),
        Encoding::Binary(e) => Encoding::Binary(BinaryEnc {
            bits: n * 8,
            dyn_: None,
            ..e.clone()
        }),
        _ => return Err("its type has no size".into()),
    };
    Ok(VType { enc, ..vt.clone() })
}

/// Lists items with those the IncludeConditions among them hold spliced
/// in, recursively, each with whether a condition holds it.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// Each item that is no condition, and whether it is inside one.
fn with_conds(items: &[Item]) -> Vec<(&Item, bool)> {
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::Cond(c) => out
                .extend(with_conds(&c.items).into_iter().map(|x| (x.0, true))),
            _ => out.push((it, false)),
        }
    }
    out
}

/// Refuses the inputs of a repeated container's transform algorithms,
/// which tcs-xtce doesn't pass.
///
/// # Arguments
///
/// * `sets` - The InputSets of its FromBinaryTransformAlgorithm and
///            ToBinaryTransformAlgorithm.
/// * `what` - What the container is, for error messages.
///
/// # Errors
///
/// Unsupported, if either has an input.
fn refuse_copy_inputs(
    sets: (Option<&x::InputSetType>, Option<&x::InputSetType>),
    what: &str,
) -> Result<()> {
    if super::has_inputs(sets.0) || super::has_inputs(sets.1) {
        return copy_inputs("the container", what);
    }
    Ok(())
}

/// Refuses the inputs of a transform algorithm of a container that is
/// repeated, or included in a repeated one, which tcs-xtce doesn't pass.
///
/// # Arguments
///
/// * `name` - The container.
/// * `what` - What holds it, for error messages.
///
/// # Returns
///
/// The error, always.
fn copy_inputs<T>(name: &str, what: &str) -> Result<T> {
    unsupported(format!(
        "{what}: the transform algorithms of {name} have an InputSet, and \
         the container is repeated or is in a repeated container, where \
         tcs-xtce doesn't pass a transform algorithm its inputs (see \
         Limitations in the manual): remove the InputSet, or don't repeat \
         the container"
    ))
}

/// Finds the first member an aggregate initialValue gives no value, at
/// any depth, for `--resolve-open constant-changed:runtime-error`
/// (undefined 176), whose current value must be whole.
///
/// # Arguments
///
/// * `vt` - The type of the value.
/// * `v`  - The initialValue.
///
/// # Returns
///
/// The member's path from the value, its members' names joined by `.`
/// and an element's index in brackets, such as `Hi` or `[1].Hi`, or
/// `None` if every member has a value.
fn unset_member(vt: &VType, v: &Lit) -> Option<String> {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Lit::Aggregate(ms)) => {
            e.members.iter().zip(ms).find_map(|(m, x)| match x {
                None => Some(m.name.clone()),
                Some(x) => unset_member(&m.vtype, x)
                    .map(|rest| join_member(&m.name, &rest)),
            })
        }
        (Encoding::Array(e), Lit::Array(xs)) => {
            xs.iter().enumerate().find_map(|(i, x)| {
                unset_member(&e.elem, x)
                    .map(|rest| join_member(&format!("[{i}]"), &rest))
            })
        }
        _ => None,
    }
}

/// Joins a step of a member's path to the rest of it.
///
/// # Arguments
///
/// * `step` - The step: a member's name or an element's index.
/// * `rest` - The rest of the path.
///
/// # Returns
///
/// The path: `rest` after `step`, with a `.` between them where `rest`
/// names a member.
fn join_member(step: &str, rest: &str) -> String {
    if rest.starts_with('[') {
        format!("{step}{rest}")
    } else {
        format!("{step}.{rest}")
    }
}

/// Makes the checks decoding makes of a constant parameter's value,
/// under `--resolve-open constant-changed:runtime-error` (undefined 176):
/// one of the whole value where its initialValue gives every member, or,
/// where an aggregate's leaves some without a value, one of each member
/// it gives (the user, 2026-12-26), at any depth.
///
/// # Arguments
///
/// * `vt`      - The type of the value or member.
/// * `initial` - Its initialValue, or the member's part of it.
/// * `held`    - What an error names it, and how encoding rounds a float
///               to an integer.
/// * `at`      - The path to it, each member's place in its MemberList.
/// * `out`     - Where the checks go.
///
/// # Errors
///
/// Why the check can't be made, worded to follow "whose
/// ParameterProperties give dataSource=\"constant\", ": a member of an
/// array's element without a value, which isn't supported yet, or a
/// float as [`float_rounded`] refuses it.
fn constant_checks(
    vt: &VType,
    initial: &Lit,
    held: Held<'_>,
    at: &mut Vec<usize>,
    out: &mut Vec<crate::model::ConstantCheck>,
) -> std::result::Result<(), Refusal> {
    match (&vt.enc, initial) {
        (Encoding::Aggregate(e), Lit::Aggregate(ms))
            if unset_member(vt, initial).is_some() =>
        {
            for (j, (m, x)) in e.members.iter().zip(ms).enumerate() {
                let Some(x) = x else {
                    continue;
                };
                at.push(j);
                let name = format!("{}.{}", held.name, m.name);
                let r = constant_checks(
                    &m.vtype,
                    x,
                    Held {
                        name: &name,
                        ..held
                    },
                    at,
                    out,
                );
                at.pop();
                r?;
            }
            Ok(())
        }
        _ => {
            let name = held.name;
            if let Some(gap) = unset_member(vt, initial) {
                return Err(Refusal::Unsupported(format!(
                    "whose initialValue gives member {name}{gap} no value, \
                     inside an array's element, where tcs-xtce doesn't yet \
                     check the members given one by one"
                )));
            }
            let lit = float_rounded(vt, initial, held)?;
            let mut v = crate::dynxtce::interp::template(vt);
            crate::dynxtce::interp::lit_assign(&mut v, vt, &lit);
            let mut expected = String::new();
            crate::dynxtce::interp::describe(vt, &v, &mut expected);
            out.push(crate::model::ConstantCheck {
                members: at.clone(),
                name: name.to_string(),
                expected,
            });
            Ok(())
        }
    }
}

/// Rounds each float in a constant's initialValue to what its encoding
/// holds, for `--resolve-open constant-changed:runtime-error` (undefined
/// 176), so that a decimal initialValue the encoding can't hold exactly,
/// such as 0.1 in 32 bits, is compared as the value a packet holds for it
/// (the user, 2026-12-26); one of a type without a calibrator in an
/// integer encoding is rounded to an integer as encoding rounds it. The
/// float or integer of a calibrated type, whose encoding holds the raw
/// value, is taken back through the calibrator to its raw value, rounded
/// to what the encoding holds, and calibrated again, an integer then
/// rounded as decoding rounds it, giving the value a packet holds for it
/// (the user, 2026-12-26), where `--resolve-open
/// calibrator-inverse:invert` lets the calibrator be taken back (undefined
/// 158; the user, 2026-12-28).
///
/// # Arguments
///
/// * `vt`      - The type of the value.
/// * `initial` - Its initialValue.
/// * `held`    - What it is, for the message: the parameter's name, and
///               the members' on the path to it, each after a `.`; and
///               the rules of the mission's readings, which say how
///               encoding rounds a float to an integer and how a
///               calibrator is computed.
///
/// # Returns
///
/// The initialValue, each float rounded.
///
/// # Errors
///
/// Why it can't be compared, worded to follow "whose ParameterProperties
/// give dataSource=\"constant\", ": a float outside what its encoding
/// holds, which no packet can then hold; the float or integer of a
/// calibrated type, as [`calibrated_rounded`] refuses it.
fn float_rounded(
    vt: &VType,
    initial: &Lit,
    held: Held<'_>,
) -> std::result::Result<Lit, Refusal> {
    let name = held.name;
    match (&vt.enc, initial) {
        (Encoding::Aggregate(e), Lit::Aggregate(ms)) => {
            let mut out = Vec::with_capacity(ms.len());
            for (m, x) in e.members.iter().zip(ms) {
                out.push(match x {
                    Some(x) => {
                        let name = format!("{name}.{}", m.name);
                        let held = Held {
                            name: &name,
                            ..held
                        };
                        Some(float_rounded(&m.vtype, x, held)?)
                    }
                    None => None,
                });
            }
            Ok(Lit::Aggregate(out))
        }
        (Encoding::Array(e), Lit::Array(xs)) => {
            let mut out = Vec::with_capacity(xs.len());
            for (i, x) in xs.iter().enumerate() {
                let name = format!("{name}[{i}]");
                let held = Held {
                    name: &name,
                    ..held
                };
                out.push(float_rounded(&e.elem, x, held)?);
            }
            Ok(Lit::Array(out))
        }
        (Encoding::Float(_) | Encoding::Int(_), Lit::Float(x))
            if vt.kind == "float" && vt.calibrator.is_some() =>
        {
            calibrated_rounded(vt, *x, held).map(Lit::Float)
        }
        (Encoding::Float(_) | Encoding::Int(_), Lit::Int(i))
            if vt.kind == "int" && vt.calibrator.is_some() =>
        {
            use num_traits::{FromPrimitive, ToPrimitive};
            let x = i.to_f64().unwrap_or(f64::INFINITY);
            let h = calibrated_rounded(vt, x, held)?;
            // A whole number inside the type's bounds, which an Int holds.
            Ok(Lit::Int(crate::model::Int::from_f64(h).unwrap_or_default()))
        }
        (Encoding::Float(e), Lit::Float(x)) => {
            match crate::dynxtce::interp::float_held(e, *x) {
                Some(h) if h.is_finite() || !x.is_finite() => Ok(Lit::Float(h)),
                _ => Err(Refusal::Unsupported(format!(
                    "whose initialValue gives {name} {x}, outside what its \
                     {} encoding of {} bits holds, so no packet can hold it",
                    e.fmt, e.bits
                ))),
            }
        }
        (Encoding::Int(e), Lit::Float(x))
            if vt.kind == "float" && vt.calibrator.is_none() =>
        {
            let round = crate::resolve::rounding(held.rules.round_all, false);
            match crate::dynxtce::interp::int_held(vt, *x, round) {
                Some(h) => Ok(Lit::Float(h)),
                None => Err(Refusal::Unsupported(format!(
                    "whose initialValue gives {name} {x}, outside what its \
                     {} integer encoding of {} bits holds, so no packet \
                     can hold it",
                    e.encoding, e.bits
                ))),
            }
        }
        _ => Ok(initial.clone()),
    }
}

/// Gives the value a packet holds for a float or integer initialValue of
/// a calibrated type, which [`float_rounded`] compares: the value taken
/// back through the calibrator to its raw value, rounded to what the
/// encoding holds, and calibrated again, an integer type's value then
/// rounded to an integer (the user, 2026-12-26), as
/// `--resolve-open calibrator-inverse:invert` takes a calibrator back
/// (undefined 158; the user, 2026-12-28). A command's type, whose
/// calibrator encoding always takes back (contradictory 57), is taken
/// back under either reading of `calibrator-inverse`.
///
/// # Arguments
///
/// * `vt`   - The type, a float or integer type with a calibrator, in a
///            float or integer encoding.
/// * `x`    - The initialValue, as a double.
/// * `held` - What it is, for the message, and the rules of the
///            mission's readings.
///
/// # Returns
///
/// The value a packet holds for it.
///
/// # Errors
///
/// Inverse, where `calibrator-inverse:reject` refuses to take the
/// calibrator back; Unsupported, for a ContextCalibratorList, whose
/// calibrator the packet's values choose, a calibrator tcs-xtce can't
/// take back, a value outside a spline's calibrated values, a raw value
/// outside what the encoding holds, and an integer type's calibrated
/// value that, rounded, is outside what the type holds.
fn calibrated_rounded(
    vt: &VType,
    x: f64,
    held: Held<'_>,
) -> std::result::Result<f64, Refusal> {
    use crate::model::Calibrator as C;
    use crate::packet::PacketError;
    let name = held.name;
    if let Some(C::Context(_)) = &vt.calibrator {
        return Err(Refusal::Unsupported(format!(
            "whose initialValue gives {name}, of a calibrated type, {x}, \
             and its type's ContextCalibratorList chooses the calibrator by \
             the packet's values, so that the value a packet holds for the \
             initialValue isn't known until the packet is decoded, where \
             tcs-xtce doesn't yet find it"
        )));
    }
    if vt.refuse_inverse {
        return Err(Refusal::Inverse(format!(
            "whose initialValue gives {name}, of a calibrated type, {x}: \
             the value a packet holds for it is found only by taking {x} \
             back through the calibrator to the raw value the encoding \
             holds, and calibrating that"
        )));
    }
    let e = match crate::dynxtce::interp::calibrated_held(vt, x, held.rules) {
        Ok(Some(h)) if h.is_finite() || !x.is_finite() => return Ok(h),
        Ok(_) => {
            return Err(Refusal::Unsupported(format!(
                "whose initialValue gives {name}, of a calibrated type, \
                 {x}, whose raw value lies outside what its {} holds, so \
                 no packet can hold it",
                encoding_text(&vt.enc)
            )))
        }
        Err(e) => e,
    };
    let why = match (&e, &vt.calibrator) {
        (PacketError::NotInvertible { .. }, Some(c)) => format!(
            "its type's {}, which tcs-xtce can't take back to a raw value: \
             only a PolynomialCalibrator of degree 1 and a SplineCalibrator \
             of order 1 whose calibrated values steadily rise or fall can \
             be; give the parameter a type with one of those, or one \
             without a calibrator",
            calibrator_text(c)
        ),
        (PacketError::Calibration { .. }, _) => "outside the calibrated \
             values of its type's SplineCalibrator, which doesn't \
             extrapolate, so no packet can hold it"
            .to_string(),
        (PacketError::OutOfRange { .. }, _) => "whose value calibrated \
             again from the raw value the encoding holds, rounded to an \
             integer, lies outside what its type holds, so no packet can \
             hold it"
            .to_string(),
        (PacketError::Missing { .. }, _) => "and its type's calibrator \
             reads other values of the packet, which tcs-xtce doesn't \
             take back"
            .to_string(),
        _ => format!(
            "which tcs-xtce can't take back through its type's calibrator \
             ({} error)",
            e.kind()
        ),
    };
    Err(Refusal::Unsupported(format!(
        "whose initialValue gives {name}, of a calibrated type, {x}, {why}"
    )))
}

/// Names a calibrator that can't be taken back, for a message.
///
/// # Arguments
///
/// * `c` - The calibrator.
///
/// # Returns
///
/// What it is, and why it can't be taken back.
fn calibrator_text(c: &crate::model::Calibrator) -> &'static str {
    use crate::model::Calibrator as C;
    match c {
        C::Poly(_) => {
            "PolynomialCalibrator, of a degree other than 1 or of slope 0"
        }
        C::Spline(_) => {
            "SplineCalibrator, of an order other than 1, or whose \
             calibrated values don't steadily rise or fall"
        }
        C::Math(_) => "MathOperationCalibrator",
        C::Context(_) => "ContextCalibratorList",
        C::Direct(_) => "calibrator",
    }
}

/// Names a float or integer encoding, for a message.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// Its format and size, such as `IEEE754 encoding of 32 bits`.
fn encoding_text(e: &Encoding) -> String {
    match e {
        Encoding::Float(e) => format!("{} encoding of {} bits", e.fmt, e.bits),
        Encoding::Int(e) => {
            format!("{} integer encoding of {} bits", e.encoding, e.bits)
        }
        _ => "encoding".to_string(),
    }
}

/// Why a constant's value can't be compared with each packet's.
enum Refusal {
    /// The comparison isn't supported yet: the message, worded to follow
    /// "whose ParameterProperties give dataSource=\"constant\", ".
    Unsupported(String),
    /// The comparison needs a calibrator taken back to the raw value,
    /// which `--resolve-open calibrator-inverse:reject` refuses (undefined
    /// 158): the message, worded as `Unsupported`'s.
    Inverse(String),
}

/// What a constant's checks need besides its type and initialValue.
#[derive(Clone, Copy)]
struct Held<'a> {
    /// What an error names the value: the parameter's name, then the
    /// members' on the path, each after a `.`.
    name: &'a str,
    /// The rules of the mission's readings: how encoding rounds a float
    /// to an integer (`--resolve-open calibrated-rounding`, undefined 14),
    /// and how a calibrator is computed.
    rules: crate::dynxtce::interp::Rules,
}

/// Makes the alternative of an IndirectParameterRefEntry that fails when
/// it is chosen, as the packet is decoded or encoded: a parameter that
/// can't be read where the entry is, or one whose dataSource
/// `--resolve-open packet-data-source:reject` refuses (undefined 170).
///
/// # Arguments
///
/// * `recs`      - The records of the model, where the Require's
///                 criterion, which never holds, is made.
/// * `crit`      - The criterion that chooses it.
/// * `container` - What the container is, for the error.
/// * `text`      - What the error says.
/// * `group`     - The number of the entry's alternatives.
/// * `selector`  - The value that chooses, as named.
/// * `key`       - The parameter's key.
///
/// # Returns
///
/// The alternative.
fn never_chosen(
    recs: &mut Records,
    crit: Term,
    container: &str,
    text: String,
    group: i64,
    selector: &str,
    key: &Key,
) -> Item {
    // An AnyOf of no terms, which never holds: the error then names the
    // Require's text, which says why, rather than a value a criterion
    // reads.
    let never = Term::AnyOf(Shared::new(
        recs,
        AnyOf {
            terms: Vec::new(),
            text: String::new(),
        },
    ));
    Item::Cond(Cond {
        criteria: vec![crit],
        items: vec![Item::Require(Require {
            criteria: vec![never],
            container: container.into(),
            text,
            fixes: false,
            late: false,
            in_command_metadata: false,
            assigned: Vec::new(),
        })],
        group,
        choice: Choice::Exclusive,
        alt: Alt::Parameter {
            selector: selector.to_string(),
            parameter: qname(key),
        },
        forward: false,
    })
}

/// Refuses binary data of a negative size, read as Yamcs 5.14.2 reads it
/// under `--match-implementation negative-size:yamcs` (undefined 52),
/// anywhere in a container a command repeats: Yamcs's
/// `MetaCommandContainerProcessor.encode` leaves out a RepeatEntry and
/// the containers a ContainerRefEntry names, so there is no behaviour of
/// its to copy (read, not copied). Telemetry's repeated containers
/// hold such data, each copy read as Yamcs's
/// `SequenceContainerProcessor.extract` reads it.
///
/// # Arguments
///
/// * `vt`   - The type of one copy, an aggregate.
/// * `what` - The repeated container, for the refusal.
///
/// # Errors
///
/// Unsupported, if the copy holds such data, at any depth.
pub(crate) fn repeated_negative(vt: &VType, what: &str) -> Result<()> {
    /// Finds the name of the first value of a negative size in a type.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// The name of the copy's member that holds it, if there is one.
    fn find(vt: &VType) -> Option<String> {
        match &vt.enc {
            e if e.yamcs_negative() => Some(vt.name.clone()),
            Encoding::Array(a) => find(&a.elem),
            Encoding::Aggregate(a) => a
                .members
                .iter()
                .find_map(|m| find(&m.vtype).map(|_| m.name.clone())),
            _ => None,
        }
    }
    match find(vt) {
        None => Ok(()),
        Some(name) => unsupported(format!(
            "{what}: {name} is binary data of a negative size, which \
             \x01--match-implementation negative-size:yamcs reads as \
             Yamcs 5.14.2 does, but Yamcs doesn't repeat a container in a \
             command (MetaCommandContainerProcessor.encode leaves a \
             RepeatEntry out), so there is nothing to copy: give it a size"
        )),
    }
}
