//! Fitting an initialValue to a size or count that another value gives,
//! as `--resolve-open initial-binary-size:current` (incomplete 1) and
//! `initial-array-count:current` (undefined 62) read it: every initial
//! value is set together when a value is first made, so what gives the
//! size has its own initial value then, and binary data is cut or padded
//! at the front, and an array cut or filled out with its element type's
//! initialValue, to fit it. Where encoding computes the size or count from
//! the data's length, the initial value is kept whole instead. A repeated
//! value whose count another value gives, under `--resolve-open
//! repeat-initial:each` (undefined 64), is filled out with the copies'
//! initialValue in the same way; an entry holding part of an array whose
//! size another value gives, under `subset-initial:indices` (undefined
//! 66), is only cut, as its initial value runs to the array's end.
//!
//! Reading an initialValue keeps such a value whole; it is fitted where
//! what gives the size is known: in a type, to an earlier member of the
//! same aggregate, and in a packet, to the packet's values.

use std::sync::Arc;

use num_traits::ToPrimitive;

use crate::dump::{Dict, Shared};
use crate::dynxtce::interp::{
    lit_assign, template, term, HookTable, Look, Rules, Val,
};
use crate::model::{
    invalid, unsupported, Count, DynSize, Encoding, InitialFill, Lit, Local,
    Member, PathStep, Records, Result, Term, VType,
};
use crate::pyfmt::repr;

/// The tag of the issue of binary data's initialValue.
pub(crate) const BINARY_ISSUE: &str = "initial-binary-size";

/// The tag of the issue of a binary initialValue shorter than its size.
pub(crate) const SHORT_ISSUE: &str = "initial-binary-short";

/// The tag of the issue of an array's initialValue.
pub(crate) const ARRAY_ISSUE: &str = "initial-array-count";

/// The tag of the issue of a repeated value's initialValue.
pub(crate) const REPEAT_ISSUE: &str = "repeat-initial";

/// The tag of the issue of encoding the copies of a repeated value.
pub(crate) const ENCODE_ISSUE: &str = "repeat-encode";

/// The tag of the issue of the initialValue of an entry that holds part
/// of an array.
pub(crate) const SUBSET_ISSUE: &str = "subset-initial";

/// Gives the current value of what a size or count comes from, at the
/// moment the initial values are set.
pub(crate) trait Sources {
    /// Gives the value a DynSize uses, other than an earlier member of
    /// the same aggregate, which fitting finds itself.
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize.
    /// * `issue` - The issue whose reading fits the value, for messages.
    /// * `here`  - Names the initialValue being fitted, for messages.
    ///
    /// # Returns
    ///
    /// The value, as a number, and what has it, for messages.
    ///
    /// # Errors
    ///
    /// Invalid or Unsupported, if it has no current value or can't be
    /// found.
    fn current(
        &self,
        d: &DynSize,
        issue: &str,
        here: &str,
    ) -> Result<(f64, String)>;

    /// Says whether a binary value shorter than its size is padded with
    /// zeros at the front, as `--resolve-open initial-binary-short:pad`
    /// says, rather than refused.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn pad(&self) -> bool;
}

/// The sources of a type's own initialValue, or a member's, which no
/// packet gives: only an earlier member of the same aggregate has a value.
pub(crate) struct InType {
    /// Whether a binary value shorter than its size is padded with zeros
    /// at the front (`--resolve-open initial-binary-short:pad`).
    pub(crate) pad: bool,
}

impl Sources for InType {
    fn pad(&self) -> bool {
        self.pad
    }

    fn current(
        &self,
        d: &DynSize,
        issue: &str,
        here: &str,
    ) -> Result<(f64, String)> {
        unsupported(format!(
            "{here}: it is fitted to a size or count that {} gives, outside \
             the aggregate it is in, whose value is known only in a packet \
             (\x02--resolve-open {issue}:current); give the initialValue to \
             the parameter or argument instead, which each packet fits, or \
             take the size from an earlier member of the aggregate",
            repr(&d.name)
        ))
    }
}

/// The sources of the initialValue of a value of a packet: the packet's
/// other values.
pub(crate) struct InPacket<'r> {
    /// The records of the model.
    pub(crate) recs: &'r Records,
    /// The packet's values that its inheritance fixes.
    pub(crate) fixed: &'r Dict<Shared<Local>, Lit>,
    /// The packet's values that encoding computes, each with the value
    /// whose size or count it gives.
    pub(crate) derived: &'r Dict<Shared<Local>, (Shared<Local>, DynSize)>,
    /// The value whose initialValue is fitted.
    pub(crate) value: Shared<Local>,
    /// Whether a binary value shorter than its size is padded with zeros
    /// at the front (`--resolve-open initial-binary-short:pad`).
    pub(crate) pad: bool,
}

impl InPacket<'_> {
    /// Gives the value another value of the packet holds when the initial
    /// values are set: its initialValue.
    ///
    /// # Arguments
    ///
    /// * `src`   - The other value.
    /// * `name`  - What gives the size or count, for messages.
    /// * `issue` - The issue whose reading fits the value, for messages.
    /// * `here`  - Names the initialValue being fitted, for messages.
    ///
    /// # Returns
    ///
    /// The other value's initialValue.
    ///
    /// # Errors
    ///
    /// Invalid, if it has none; Unsupported, if encoding computes it from
    /// another value's length, or the packet fixes it at another value.
    fn start_of(
        &self,
        src: Shared<Local>,
        name: &str,
        issue: &str,
        here: &str,
    ) -> Result<&Lit> {
        let computed = self
            .derived
            .0
            .iter()
            .find(|e| e.0.same(&src))
            .map(|e| e.1 .0);
        if let Some(c) = computed {
            if !c.same(&self.value) {
                return unsupported(format!(
                    "{here}: it is fitted to a size or count that {name} \
                     gives, from {}, which encoding computes from the length \
                     of {} (\x02--resolve-open {issue}:current): give the \
                     initialValue only to {}, or leave this one out",
                    src.get(self.recs).name,
                    c.get(self.recs).name,
                    c.get(self.recs).name
                ));
            }
        }
        let l = src.get(self.recs);
        let Some(start) = &l.initial else {
            return invalid(format!(
                "{here}: it is fitted to the size or count that {name} \
                 gives, from {}, which has no initialValue, and so no value \
                 when the initial values are set (\x02--resolve-open \
                 {issue}:current): give {} an initialValue, or leave this \
                 one out",
                l.name, l.name
            ));
        };
        if let Some(e) = self.fixed.0.iter().find(|e| e.0.same(&src)) {
            if e.1 != *start {
                return unsupported(format!(
                    "{here}: it is fitted to the size or count that {name} \
                     gives, from {}, whose initialValue the packet's \
                     restriction criteria or argument assignments fix at \
                     another value, and tcs-xtce doesn't choose between them \
                     (\x02--resolve-open {issue}:current): give {} the \
                     initialValue the packet fixes it at",
                    l.name, l.name
                ));
            }
        }
        Ok(start)
    }

    /// Gives the value a DiscreteLookupList gives when the initial values
    /// are set: that of its first entry whose comparisons hold on the
    /// initialValues of the values they read, else its defaultValue.
    ///
    /// # Arguments
    ///
    /// * `lookup`  - The list's entries, each its comparisons and value.
    /// * `default` - The list's defaultValue.
    /// * `issue`   - The issue whose reading fits the value, for messages.
    /// * `here`    - Names the initialValue being fitted, for messages.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Invalid, if a value a comparison reads has no initialValue or no
    /// element it reads; Unsupported, if a comparison
    /// is a custom algorithm's or reads a raw value, or as
    /// [`Self::start_of`] says.
    fn lookup(
        &self,
        lookup: &[(Vec<Term>, i64)],
        default: i64,
        issue: &str,
        here: &str,
    ) -> Result<f64> {
        let name = "a DiscreteLookupList";
        let mut vals = Starts {
            recs: self.recs,
            vals: std::collections::HashMap::new(),
            hooks: HookTable::default(),
        };
        for t in lookup.iter().flat_map(|e| &e.0) {
            if let Some(what) = not_on_initials(t, self.recs) {
                return unsupported(format!(
                    "{here}: it is fitted to the size or count that {name} \
                     gives, one of whose comparisons {what}, which initial \
                     values can't be compared with (\x02--resolve-open \
                     {issue}:current): give the size as a FixedValue or a \
                     DynamicValue, or leave out the initialValue"
                ));
            }
            for l in t.locals(self.recs) {
                let id = l.get(self.recs).id;
                if vals.vals.contains_key(&id) {
                    continue;
                }
                let start = self.start_of(l, name, issue, here)?;
                let vt = l.get(self.recs).vt();
                let mut v = template(vt);
                lit_assign(&mut v, vt, start);
                vals.vals.insert(id, v);
            }
        }
        for (crit, v) in lookup {
            let mut all = true;
            for t in crit {
                let holds = term(t, &vals).map_err(|_| {
                    crate::model::Error::Invalid(
                        format!(
                            "{here}: it is fitted to the size or count that \
                             {name} gives, one of whose comparisons reads an \
                             element that the initial value it reads doesn't \
                             have (\x02--resolve-open {issue}:current): give \
                             that value an initialValue that has it"
                        )
                        .into(),
                    )
                })?;
                if !holds {
                    all = false;
                    break;
                }
            }
            if all {
                return Ok(*v as f64);
            }
        }
        // "In the event that no lookup condition evaluates to true, then
        // this value will be used" (XTCE 1.3 schema, line 1481).
        Ok(default as f64)
    }
}

/// Says why comparisons can't be evaluated on initial values, if they
/// can't: initial values are engineering values, and no application
/// function runs when they are set.
///
/// # Arguments
///
/// * `t`    - The comparisons.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// What in them can't be, or `None` if they can be.
fn not_on_initials(t: &Term, recs: &Records) -> Option<&'static str> {
    match t {
        Term::Custom(_) => Some("is a custom algorithm's"),
        Term::AllOf(a) => a
            .get(recs)
            .terms
            .iter()
            .find_map(|t| not_on_initials(t, recs)),
        Term::AnyOf(a) => a
            .get(recs)
            .terms
            .iter()
            .find_map(|t| not_on_initials(t, recs)),
        Term::Criterion(c) => {
            let c = c.get(recs);
            (c.raw || c.other_raw).then_some("reads a raw value")
        }
    }
}

/// The initial values of a packet's values that a DiscreteLookupList's
/// comparisons read, as the run-time codec's comparisons take them.
struct Starts<'r> {
    /// The records of the model.
    recs: &'r Records,
    /// Each value's initial value, by the number of its Local.
    vals: std::collections::HashMap<i64, Val>,
    /// No functions: no custom algorithm is evaluated on initial values.
    hooks: HookTable,
}

impl Look for Starts<'_> {
    fn val(&self, id: i64) -> Option<&Val> {
        self.vals.get(&id)
    }

    fn raw(&self, _id: i64) -> Option<&Val> {
        // Initial values are engineering values; comparisons of raw
        // values are refused before evaluating (see not_on_initials).
        None
    }

    fn hooks(&self) -> &HookTable {
        &self.hooks
    }

    fn rules(&self) -> Rules {
        Rules::default()
    }

    fn recs(&self) -> &Records {
        self.recs
    }
}

impl Sources for InPacket<'_> {
    fn pad(&self) -> bool {
        self.pad
    }

    fn current(
        &self,
        d: &DynSize,
        issue: &str,
        here: &str,
    ) -> Result<(f64, String)> {
        let name = d.source(self.recs);
        if let Some(lookup) = &d.lookup {
            return Ok((self.lookup(lookup, d.default, issue, here)?, name));
        }
        let Some(src) = d.local else {
            return unsupported(format!(
                "{here}: it is fitted to a size or count that {} gives, \
                 which isn't bound to a value of the packet",
                repr(&name)
            ));
        };
        let start = self.start_of(src, &name, issue, here)?;
        let l = src.get(self.recs);
        let strided = d
            .path
            .iter()
            .any(|s| matches!(s, PathStep::Index(ix) if ix.stride != 0));
        if strided {
            return unsupported(format!(
                "{here}: it is fitted to the size or count that {name} \
                 gives, an element of an array whose size varies in a \
                 dimension after the first, which tcs-xtce doesn't find in \
                 an initial value (\x02--resolve-open {issue}:current): take \
                 the size from a value outside such an array, or leave this \
                 initialValue out"
            ));
        }
        let Some(v) = at_path(l.vt(), start, &d.path) else {
            return invalid(format!(
                "{here}: it is fitted to the size or count that {name} \
                 gives, which has no initial value there (\x02--resolve-open \
                 {issue}:current): give {} an initialValue that has it",
                l.name
            ));
        };
        match number(&v) {
            Some(x) => Ok((x, name)),
            None => invalid(format!(
                "{here}: the size or count it is fitted to comes from {name}, \
                 whose initial value isn't a number: give the size from a \
                 number"
            )),
        }
    }
}

/// Follows a path into a value.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `v`    - The value.
/// * `path` - The member and index steps into it.
///
/// # Returns
///
/// The value there, or `None` if the value has none there or an index
/// is into a dimension after the first that varies, which callers refuse
/// first.
fn at_path(vt: &Arc<VType>, v: &Lit, path: &[PathStep]) -> Option<Lit> {
    let mut vt = vt.clone();
    let mut v = v.clone();
    for step in path {
        match (step, &vt.enc.clone(), v) {
            (
                PathStep::Field(f),
                Encoding::Aggregate(e),
                Lit::Aggregate(vals),
            ) => {
                let i = e.members.iter().position(|m| m.ident == *f)?;
                v = vals.get(i).cloned().flatten()?;
                vt = e.members[i].vtype.clone();
            }
            (PathStep::Index(ix), Encoding::Array(a), Lit::Array(items))
                if ix.stride == 0 =>
            {
                v = items.get(usize::try_from(ix.i).ok()?)?.clone();
                vt = a.elem.clone();
            }
            _ => return None,
        }
    }
    Some(v)
}

/// Gives a value as a number, as a size takes it.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The number, or `None` for a value that isn't one.
fn number(v: &Lit) -> Option<f64> {
    match v {
        Lit::Int(i) => i.to_f64(),
        Lit::Float(x) => Some(*x),
        Lit::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }
}

/// Says whether a type has binary data or an array whose size or count
/// another value gives, whose initial value may need fitting.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it has.
pub(crate) fn varies(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Binary(e) => e.dyn_.is_some(),
        Encoding::Array(a) => {
            matches!(a.count, Count::Dyn(_)) || varies(&a.elem)
        }
        Encoding::Aggregate(e) => e.members.iter().any(|m| varies(&m.vtype)),
        _ => false,
    }
}

/// Gives the value a fixed-size array starts with when it has no
/// initialValue of its own, as the generated code does: each element its
/// type's starting value, where the element type gives one.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The value, or `None` where the type gives none.
pub(crate) fn starting(vt: &VType) -> Option<Lit> {
    if let Some(v) = &vt.initial {
        return Some(v.clone());
    }
    match &vt.enc {
        // The one value of copies that encoding writes one value into,
        // under `--resolve-open repeat-encode:same-value`, is the
        // program's to give.
        Encoding::Array(a) => match a.count {
            Count::Int(n) if n > 0 && !a.same => {
                let e = starting(&a.elem)?;
                Some(Lit::Array(vec![e; n as usize]))
            }
            _ => None,
        },
        Encoding::Aggregate(e) if vt.kind == "aggregate" => {
            let vals: Vec<Option<Lit>> =
                e.members.iter().map(|m| m.initial.clone()).collect();
            vals.iter()
                .any(Option::is_some)
                .then_some(Lit::Aggregate(vals))
        }
        _ => None,
    }
}

/// Fits an initial value to the sizes and counts other values give it.
///
/// # Arguments
///
/// * `vt`    - The value's type.
/// * `v`     - The value, as read, whole.
/// * `whole` - Whether encoding computes the value's own size or count
///             from its length, which then keeps it whole.
/// * `fill`  - What elements added to it start with (see
///             [`Local::fill`]).
/// * `src`   - Gives the current values of what sizes come from.
/// * `here`  - Names the initialValue, for messages.
///
/// # Returns
///
/// The value, fitted.
///
/// # Errors
///
/// Invalid, if a size isn't one the value can have, or what gives it has
/// no current value; Unsupported, as `src` says.
pub(crate) fn fit(
    vt: &VType,
    v: &Lit,
    whole: bool,
    fill: &InitialFill,
    src: &dyn Sources,
    here: &str,
) -> Result<Lit> {
    fit_in(vt, v, whole, fill, None, src, here)
}

/// Fits the initial values of an aggregate's members, each to the sizes
/// that earlier members' values give it.
///
/// # Arguments
///
/// * `members` - The members.
/// * `vals`    - Each member's initial value, as read.
/// * `src`     - Gives the current values of what sizes come from.
/// * `here`    - Names the aggregate's initialValue, for messages.
///
/// # Returns
///
/// The values, fitted.
///
/// # Errors
///
/// As [`fit`]'s.
pub(crate) fn fit_members(
    members: &[Member],
    vals: &[Option<Lit>],
    src: &dyn Sources,
    here: &str,
) -> Result<Vec<Option<Lit>>> {
    let mut out = vals.to_vec();
    for (i, m) in members.iter().enumerate() {
        let Some(x) = out[i].clone() else { continue };
        if !varies(&m.vtype) {
            continue;
        }
        let place = format!("{here}, member {}", m.name);
        out[i] = Some(fit_in(
            &m.vtype,
            &x,
            false,
            &InitialFill::Element,
            Some((members, &out)),
            src,
            &place,
        )?);
    }
    Ok(out)
}

/// Fits an initial value, as [`fit`] does, inside an aggregate.
///
/// # Arguments
///
/// * `vt`    - The value's type.
/// * `v`     - The value.
/// * `whole` - Whether its own size or count is computed from it.
/// * `fill`  - What elements added to it start with, as [`fit`] says.
/// * `inner` - The members of the aggregate it is a member of, and their
///             values so far, which its size may come from.
/// * `src`   - Gives the current values of what sizes come from.
/// * `here`  - Names the value, for messages.
///
/// # Returns
///
/// The value, fitted.
///
/// # Errors
///
/// As [`fit`]'s.
fn fit_in(
    vt: &VType,
    v: &Lit,
    whole: bool,
    fill: &InitialFill,
    inner: Option<(&[Member], &[Option<Lit>])>,
    src: &dyn Sources,
    here: &str,
) -> Result<Lit> {
    if !varies(vt) {
        return Ok(v.clone());
    }
    match (&vt.enc, v) {
        (Encoding::Binary(e), Lit::Bytes(b)) => {
            let Some(d) = &e.dyn_ else {
                return Ok(v.clone());
            };
            if whole {
                if b.len() as i64 > d.max {
                    return invalid(format!(
                        "{here}: value of {} bytes, more than the {} bytes \
                         that binary type {} can hold where {} gives its \
                         size: give a shorter initialValue",
                        b.len(),
                        d.max,
                        vt.key,
                        repr(&d.name)
                    ));
                }
                return Ok(v.clone());
            }
            // A size that need not be whole bytes is held right-aligned
            // in the bytes that hold its bits (binary-partial:
            // right-aligned, undefined 5).
            let (n, part) = if e.dyn_bits {
                let n = size(&d.in_bits(), inner, src, BINARY_ISSUE, here)?
                    as usize;
                (n.div_ceil(8), n % 8)
            } else {
                (size(d, inner, src, BINARY_ISSUE, here)? as usize, 0)
            };
            short(b.len(), n, &vt.key, src.pad(), here)?;
            // "Extra bits are truncated from the MSB (leftmost)" (XTCE 1.3
            // schema, line 3351), and a shorter value is padded with zeros
            // there, as a fixed size's is under initial-binary-short:pad.
            let mut out = if b.len() < n {
                let mut out = vec![0; n - b.len()];
                out.extend_from_slice(b);
                out
            } else {
                b[b.len() - n..].to_vec()
            };
            if let Some(first) = out.first_mut().filter(|_| part != 0) {
                *first &= (1u8 << part) - 1;
            }
            Ok(Lit::Bytes(out))
        }
        (Encoding::Array(a), Lit::Array(items)) => {
            let items = match &a.count {
                // One value for every copy, under `--resolve-open
                // repeat-encode:same-value`, whatever the count.
                Count::Dyn(_) if a.same => items.clone(),
                Count::Dyn(d) => {
                    let factor = d.factor.max(0);
                    let had = if factor > 0 {
                        items.len() as i64 / factor
                    } else {
                        0
                    };
                    // A repeated value's copies, or a part of an array,
                    // have no length of their own to keep: they follow
                    // the count's initial value even where encoding
                    // computes the count.
                    let want = if whole && *fill == InitialFill::Element {
                        if had > d.max || (d.positive && had == 0) {
                            return invalid(format!(
                                "{here}: value of {} elements, where the \
                                 count {} gives can be {} to {}: give an \
                                 initialValue of that many",
                                items.len(),
                                repr(&d.name),
                                if d.positive { factor } else { 0 },
                                factor * d.max
                            ));
                        }
                        had
                    } else {
                        size(d, inner, src, ARRAY_ISSUE, here)?
                    };
                    if want > had && *fill == InitialFill::Within {
                        return invalid(format!(
                            "{here}: the part of the array the entry holds \
                             starts with {want} elements, as the initial \
                             value of {} gives (\x02--resolve-open \
                             {SUBSET_ISSUE}:indices), more than the {had} \
                             from its first index to the array's end: give \
                             {} an initialValue within the array",
                            repr(&d.name),
                            repr(&d.name)
                        ));
                    }
                    if want == had {
                        items.clone()
                    } else {
                        resize(a, items, had, want, fill, src, here)?
                    }
                }
                Count::Int(_) => items.clone(),
            };
            let mut out = Vec::with_capacity(items.len());
            for (i, x) in items.iter().enumerate() {
                out.push(fit_in(
                    &a.elem,
                    x,
                    false,
                    &InitialFill::Element,
                    None,
                    src,
                    &format!("{here}, element {i}"),
                )?);
            }
            Ok(Lit::Array(out))
        }
        (Encoding::Aggregate(e), Lit::Aggregate(vals)) => {
            Ok(Lit::Aggregate(fit_members(&e.members, vals, src, here)?))
        }
        _ => Ok(v.clone()),
    }
}

/// Cuts an array's initial value, or fills it out with its element
/// type's initialValue (or, for a repeated value, the copies'), to the
/// size its dimension that varies now has; the others keep theirs.
///
/// # Arguments
///
/// * `a`     - The array's encoding.
/// * `items` - The elements, the last index fastest.
/// * `had`   - The size of the dimension that varies in `items`.
/// * `want`  - The size it is to have.
/// * `fill`  - What elements added start with: [`InitialFill::Copy`]'s value,
///             else the element type's initialValue.
/// * `src`   - Gives the current values of what sizes come from.
/// * `here`  - Names the value, for messages.
///
/// # Returns
///
/// The elements.
///
/// # Errors
///
/// Invalid, if elements must be added and the element type has no
/// initialValue; as [`fit`]'s for the element added.
fn resize(
    a: &crate::model::ArrayEnc,
    items: &[Lit],
    had: i64,
    want: i64,
    fill: &InitialFill,
    src: &dyn Sources,
    here: &str,
) -> Result<Vec<Lit>> {
    let fill = if want > had {
        let own = match fill {
            InitialFill::Copy(v) => Some(v),
            _ => a.elem.initial.as_ref(),
        };
        let Some(e) = own else {
            return invalid(format!(
                "{here}: an array of {had} where its size is now {want} \
                 (\x02--resolve-open {ARRAY_ISSUE}:current), and its element \
                 type {} has no initialValue to fill out the rest with: \
                 give the element type an initialValue, or give as many \
                 elements as the size",
                a.elem.key
            ));
        };
        Some(fit_in(
            &a.elem,
            e,
            false,
            &InitialFill::Element,
            None,
            src,
            here,
        )?)
    } else {
        None
    };
    // The size of each dimension, before and after; one varies.
    let k = a.sizes.iter().position(Option::is_none).unwrap_or(0);
    let dims = |n: i64| -> Vec<i64> {
        if a.sizes.len() <= 1 {
            vec![n]
        } else {
            a.sizes.iter().map(|s| s.unwrap_or(n)).collect()
        }
    };
    let (old, new) = (dims(had), dims(want));
    let total: i64 = new.iter().product();
    let mut out = Vec::with_capacity(total.max(0) as usize);
    let mut at = vec![0i64; new.len()];
    for _ in 0..total.max(0) {
        if at[k] < had {
            let mut flat = 0i64;
            for (i, s) in at.iter().zip(&old) {
                flat = flat * s + i;
            }
            out.push(items[flat as usize].clone());
        } else {
            out.push(fill.clone().expect("a fill where elements are added"));
        }
        // The last index fastest.
        for j in (0..at.len()).rev() {
            at[j] += 1;
            if at[j] < new[j] {
                break;
            }
            at[j] = 0;
        }
    }
    Ok(out)
}

/// Gives the size or count a DynSize gives when the initial values are
/// set: binary data's in bytes, an array's in elements of its dimension
/// that varies.
///
/// # Arguments
///
/// * `d`     - The DynSize.
/// * `inner` - The members of the aggregate the value is in, and their
///             values, which a member's size may come from.
/// * `src`   - Gives the current values of other values.
/// * `issue` - The issue whose reading fits the value, for messages.
/// * `here`  - Names the initialValue, for messages.
///
/// # Returns
///
/// The size.
///
/// # Errors
///
/// Invalid, if what gives it has no current value, or the size is
/// negative, not whole, not whole bytes, or more than the value can have.
fn size(
    d: &DynSize,
    inner: Option<(&[Member], &[Option<Lit>])>,
    src: &dyn Sources,
    issue: &str,
    here: &str,
) -> Result<i64> {
    let (x, name) = match &d.member {
        Some(m) => {
            let found = inner.and_then(|(ms, vals)| {
                let i = ms.iter().position(|x| x.ident == *m)?;
                Some((ms[i].name.clone(), vals.get(i).cloned().flatten()))
            });
            let (mname, val) = match found {
                Some(f) => f,
                None => (m.clone(), None),
            };
            let Some(val) = val else {
                return invalid(format!(
                    "{here}: it is fitted to the size or count that member \
                     {mname} gives, which has no initial value \
                     (\x02--resolve-open {issue}:current): give member {mname} \
                     an initialValue, or leave this one out"
                ));
            };
            let Some(x) = number(&val) else {
                return invalid(format!(
                    "{here}: the size or count it is fitted to comes from \
                     member {mname}, whose initial value isn't a number: \
                     give the size from a number"
                ));
            };
            (x, format!("member {mname}"))
        }
        None => src.current(d, issue, here)?,
    };
    let y = d.slope * x + d.intercept;
    let unit = d.unit.max(1) as f64;
    // A binary size is in bits, used in whole bytes or not.
    let bits = d.unit == 8 || issue == BINARY_ISSUE;
    let what = if bits { "bits" } else { "elements" };
    let from = format!(
        "{name}'s initial value {} gives {} {what}",
        crate::pyfmt::g(x),
        crate::pyfmt::g(y)
    );
    let fix = format!(
        "give {name} an initialValue that gives a size the value can have, \
         or leave this initialValue out"
    );
    if !y.is_finite() || y < 0.0 {
        return invalid(format!(
            "{here}: {from}, a negative size (\x02--resolve-open \
             {issue}:current): {fix}"
        ));
    }
    if y.fract() != 0.0 {
        return invalid(format!(
            "{here}: {from}, which isn't a whole number (\x02--resolve-open \
             {issue}:current): {fix}"
        ));
    }
    if (y / unit).fract() != 0.0 {
        return invalid(format!(
            "{here}: {from}, which isn't a whole number of bytes, as \
             tcs-xtce holds a binary value whose size varies \
             (\x02--resolve-open {issue}:current): {fix}"
        ));
    }
    let n = y / unit;
    if n > d.max as f64 {
        return invalid(format!(
            "{here}: {from}, more than the {} {} the value can have \
             (\x02--resolve-open {issue}:current): {fix}",
            d.max,
            match (d.unit, bits) {
                (8, _) => "bytes",
                (_, true) => "bits",
                _ => "elements",
            }
        ));
    }
    if d.positive && n == 0.0 {
        return invalid(format!(
            "{here}: {from}, a count of 0 where XTCE says it must be \
             positive (\x02--resolve-open {issue}:current): {fix}"
        ));
    }
    Ok(n as i64)
}

/// Refuses a binary initialValue shorter than the bytes it is fitted to,
/// unless `--resolve-open initial-binary-short:pad` pads it with zeros at
/// the front (incomplete 2).
///
/// # Arguments
///
/// * `len`  - The value's bytes.
/// * `n`    - The bytes it is fitted to.
/// * `key`  - The binary type's qualified name, for the message.
/// * `pad`  - Whether a shorter value is padded.
/// * `here` - Names the initialValue, for the message.
///
/// # Errors
///
/// Invalid, as `initial-binary-short:reject` rejects a shorter value.
pub(crate) fn short(
    len: usize,
    n: usize,
    key: &str,
    pad: bool,
    here: &str,
) -> Result<()> {
    if len >= n || pad {
        return Ok(());
    }
    crate::resolve::rejected(
        SHORT_ISSUE,
        here,
        &format!(
            "a value of {len} byte{} for binary type {key}, which holds {n}, \
             where XTCE says only that extra bits are truncated from the most \
             significant end, not what fills out a shorter value \
             (incomplete 2); give a value of {n} bytes",
            if len == 1 { "" } else { "s" }
        ),
    )
}
