//! Whether two sets of criteria can't hold for one packet: the test
//! `--resolve-open derived-match:reject` (undefined 24 and 36) and
//! `context-alarms:reject` (contradictory 82) refuse with, accepting only
//! criteria that are known to exclude each other.
//!
//! Criteria exclude each other where no value of what they compare can
//! meet the comparisons with constants of both: those of one value are
//! gathered across both sets, as `==`, `<`, `<=`, `>`, `>=` and `!=`
//! bounds, and found to leave nothing between them, such as `== 5` and
//! `> 10`, or `< 3` and `>= 3`. Comparisons are ordered as the run-time
//! codec orders them: integers exactly, an integer with a float too,
//! floats by their numeric order (NaN meeting `!=` alone), strings and
//! binary data byte by byte, and false before true. Nothing is assumed of
//! which values between two constants a value can take, so `> 1` and `< 2`
//! may hold together even of an integer: the test never takes criteria
//! that can hold together as exclusive, though it may miss some that
//! can't. An `OR` excludes the other set where each of its alternatives
//! does; a custom algorithm's criterion, and a comparison of two values
//! of the packet, may hold of any packet.

use std::cmp::Ordering;
use std::sync::Arc;

use super::Compiler;
use crate::dump::Shared;
use crate::model::{Count, Encoding, Item, Lit, Local, Node, PathStep, Term};

/// The most alternatives of the `OR`s in two sets of criteria the test
/// tries, one combination after another, before taking the sets as
/// possibly holding together.
const MOST_ALTERNATIVES: usize = 4096;

/// What a comparison reads: a value, or the bits a container derived
/// from the one being matched holds at one place.
#[derive(Debug, Clone, PartialEq)]
enum Site {
    /// A value, by its Local's index.
    Local(usize),
    /// A value at a fixed distance in bits from where the containers
    /// derived from one start, read with one type, by its distance and
    /// the type's address: every value read so holds the same.
    Place(i64, usize),
    /// A value read from the current value table, by its parameter's key
    /// and the path to the scalar: every read of it while one packet is
    /// decoded gives the same value, as the table is read once.
    Table(String, Vec<PathStep>),
}

/// One comparison of a value with a constant, as the test reads it.
#[derive(Debug, Clone)]
struct Leaf<'r> {
    /// What it reads.
    site: Site,
    /// The path into it.
    path: &'r [PathStep],
    /// Whether it reads the raw value.
    raw: bool,
    /// The operator: `==`, `!=`, `<`, `<=`, `>` or `>=`.
    op: &'r str,
    /// The constant.
    lit: &'r Lit,
}

impl Leaf<'_> {
    /// Says whether two comparisons read one value with constants of the
    /// same kind, and so bound it together.
    ///
    /// # Arguments
    ///
    /// * `other` - The other comparison.
    ///
    /// # Returns
    ///
    /// Whether they do.
    fn same_value(&self, other: &Leaf<'_>) -> bool {
        self.site == other.site
            && self.path == other.path
            && self.raw == other.raw
            && std::mem::discriminant(self.lit)
                == std::mem::discriminant(other.lit)
    }
}

/// Criteria as the test reads them.
#[derive(Debug)]
enum Form<'r> {
    /// A comparison of a value with a constant.
    Leaf(Leaf<'r>),
    /// Holds where all of its parts do.
    All(Vec<Form<'r>>),
    /// Holds where one of its parts does.
    Any(Vec<Form<'r>>),
    /// May hold of any packet, as far as the test knows.
    Free,
}

/// Orders two constants of the same kind as the run-time codec orders a
/// value against them.
///
/// # Arguments
///
/// * `a` - The first.
/// * `b` - The second.
///
/// # Returns
///
/// How the first compares with the second, or `None` for constants of
/// different kinds, of a kind with no order, or a NaN.
fn lit_cmp(a: &Lit, b: &Lit) -> Option<Ordering> {
    match (a, b) {
        (Lit::Int(x), Lit::Int(y)) => Some(x.cmp(y)),
        (Lit::Float(x), Lit::Float(y)) => x.partial_cmp(y),
        (Lit::Bool(x), Lit::Bool(y)) => Some(x.cmp(y)),
        (Lit::Str(x), Lit::Str(y)) => Some(x.as_bytes().cmp(y.as_bytes())),
        (Lit::Bytes(x), Lit::Bytes(y)) => Some(x.cmp(y)),
        _ => None,
    }
}

/// One end of the values comparisons with constants leave a value.
#[derive(Debug, Clone, Copy)]
struct End<'r> {
    /// The constant at the end.
    lit: &'r Lit,
    /// Whether the constant itself is among the values.
    incl: bool,
}

/// Narrows one end of a range to another bound where that leaves less.
///
/// # Arguments
///
/// * `end`  - The end so far, `None` for an open one.
/// * `new`  - The bound.
/// * `keep` - The ordering of the new constant against the old under which
///            the new bound leaves less: `Greater` for a lower end,
///            `Less` for an upper one.
fn narrow<'r>(end: &mut Option<End<'r>>, new: End<'r>, keep: Ordering) {
    let Some(old) = *end else {
        *end = Some(new);
        return;
    };
    match lit_cmp(new.lit, old.lit) {
        Some(Ordering::Equal) => {
            *end = Some(End {
                lit: old.lit,
                incl: old.incl && new.incl,
            });
        }
        Some(o) if o == keep => *end = Some(new),
        _ => {}
    }
}

/// Says whether a value could meet every one of some comparisons with
/// constants, all of the same kind; false only where none can. A value
/// that doesn't compare with the constants, as NaN doesn't, meets `!=`
/// alone.
///
/// # Arguments
///
/// * `group` - The comparisons.
///
/// # Returns
///
/// False if no value meets them all.
fn may_meet(group: &[&Leaf<'_>]) -> bool {
    if group.iter().any(|l| lit_cmp(l.lit, l.lit).is_none())
        || group.iter().all(|l| l.op == "!=")
    {
        return true;
    }
    let (mut lo, mut hi): (Option<End<'_>>, Option<End<'_>>) = (None, None);
    for l in group {
        let (incl, low, high) = match l.op {
            "==" => (true, true, true),
            ">" => (false, true, false),
            ">=" => (true, true, false),
            "<" => (false, false, true),
            "<=" => (true, false, true),
            "!=" => continue,
            _ => return true,
        };
        let end = End { lit: l.lit, incl };
        if low {
            narrow(&mut lo, end, Ordering::Greater);
        }
        if high {
            narrow(&mut hi, end, Ordering::Less);
        }
    }
    let (Some(lo), Some(hi)) = (lo, hi) else {
        return true;
    };
    match lit_cmp(lo.lit, hi.lit) {
        Some(Ordering::Greater) => false,
        Some(Ordering::Equal) => {
            lo.incl
                && hi.incl
                && !group.iter().any(|l| {
                    l.op == "!="
                        && lit_cmp(l.lit, lo.lit) == Some(Ordering::Equal)
                })
        }
        _ => true,
    }
}

/// Says whether comparisons with constants may all hold together: false
/// only where those of some one value leave it nothing.
///
/// # Arguments
///
/// * `leaves` - The comparisons.
///
/// # Returns
///
/// False if they can't all hold.
fn leaves_may_hold(leaves: &[Leaf<'_>]) -> bool {
    leaves.iter().enumerate().all(|(i, l)| {
        // Each value's comparisons, tested once, from the first of them.
        if leaves[..i].iter().any(|e| e.same_value(l)) {
            return true;
        }
        let group: Vec<&Leaf<'_>> =
            leaves[i..].iter().filter(|e| e.same_value(l)).collect();
        may_meet(&group)
    })
}

/// Says whether criteria, all of which must hold, may hold together:
/// false only where they are known not to.
///
/// # Arguments
///
/// * `leaves` - The comparisons gathered so far.
/// * `todo`   - The criteria still to gather.
/// * `budget` - How many more alternatives of an `OR` may be tried.
///
/// # Returns
///
/// False if they can't hold together.
fn may_hold<'r>(
    mut leaves: Vec<Leaf<'r>>,
    mut todo: Vec<&Form<'r>>,
    budget: &mut usize,
) -> bool {
    // The ORs, each tried an alternative at a time once the rest is in.
    let mut anys: Vec<(&Form<'r>, &[Form<'r>])> = Vec::new();
    while let Some(f) = todo.pop() {
        match f {
            Form::Leaf(l) => leaves.push(l.clone()),
            Form::All(parts) => todo.extend(parts.iter()),
            Form::Any(parts) => anys.push((f, parts)),
            Form::Free => {}
        }
    }
    if !leaves_may_hold(&leaves) {
        return false;
    }
    let Some(((_, alts), rest)) = anys.split_first() else {
        return true;
    };
    alts.iter().any(|alt| {
        if *budget == 0 {
            // Too many to try: they may hold.
            return true;
        }
        *budget -= 1;
        let mut next: Vec<&Form<'r>> = vec![alt];
        next.extend(rest.iter().map(|(f, _)| *f));
        may_hold(leaves.clone(), next, budget)
    })
}

/// Where a container derived from another reads a value it compares: the
/// container, the criteria being bound to its own entries, and so read
/// after them, as `--resolve-open forward-condition:decode-then-test`
/// reads them (contradictory 17).
type Within<'n> = Option<&'n Shared<Node>>;

impl Compiler<'_> {
    /// Says whether two sets of criteria, each holding when all its terms
    /// do, can't hold at once: where the comparisons with constants of
    /// both leave some one value nothing it can be, as the module says.
    ///
    /// # Arguments
    ///
    /// * `a` - The first's terms.
    /// * `b` - The second's.
    ///
    /// # Returns
    ///
    /// Whether they are known to exclude each other.
    pub(super) fn exclusive(&self, a: &[Term], b: &[Term]) -> bool {
        self.exclusive_in(a, None, b, None)
    }

    /// Says whether the criteria of two containers or meta-commands
    /// derived from one can't hold at once, as [`Compiler::exclusive`]
    /// does, taking an entry of each that lies the same number of bits
    /// from where the two start, before which each has only entries of a
    /// fixed size, and that has the same type, as one value: the two read
    /// the same bits of a packet the same way.
    ///
    /// # Arguments
    ///
    /// * `a`  - The first's terms.
    /// * `na` - The first, whose own entries its criteria may compare.
    /// * `b`  - The second's terms.
    /// * `nb` - The second.
    ///
    /// # Returns
    ///
    /// Whether they are known to exclude each other.
    pub(super) fn exclusive_in(
        &self,
        a: &[Term],
        na: Within<'_>,
        b: &[Term],
        nb: Within<'_>,
    ) -> bool {
        let fa = Form::All(a.iter().map(|t| self.form(t, na)).collect());
        let fb = Form::All(b.iter().map(|t| self.form(t, nb)).collect());
        let mut budget = MOST_ALTERNATIVES;
        !may_hold(Vec::new(), vec![&fa, &fb], &mut budget)
    }

    /// Reads a term as the test does.
    ///
    /// # Arguments
    ///
    /// * `t`  - The term.
    /// * `at` - The container whose own entries it may compare.
    ///
    /// # Returns
    ///
    /// The form.
    fn form<'r>(&'r self, t: &Term, at: Within<'_>) -> Form<'r> {
        match t {
            Term::Criterion(c) => {
                let c = c.get(&self.recs);
                let ordered = matches!(
                    c.op.as_str(),
                    "==" | "!=" | "<" | "<=" | ">" | ">="
                );
                // One whose value is read in its place where the packet
                // leaves it out reads one of several values. One read from
                // the current value table that holds while the table has
                // no value (no-value-yet-decode:true) may hold together
                // with any other.
                let always = c
                    .local
                    .get(&self.recs)
                    .table
                    .as_ref()
                    .is_some_and(|t| t.unset == crate::model::Unset::True);
                match &c.value {
                    Some(lit)
                        if c.other.is_none()
                            && ordered
                            && !c.picks()
                            && !always =>
                    {
                        Form::Leaf(Leaf {
                            site: self.site(&c.local, at),
                            path: &c.path,
                            raw: c.raw,
                            op: &c.op,
                            lit,
                        })
                    }
                    _ => Form::Free,
                }
            }
            Term::AllOf(x) => Form::All(
                x.get(&self.recs)
                    .terms
                    .iter()
                    .map(|t| self.form(t, at))
                    .collect(),
            ),
            Term::AnyOf(x) => {
                let terms = &x.get(&self.recs).terms;
                if terms.is_empty() {
                    Form::Free
                } else {
                    Form::Any(terms.iter().map(|t| self.form(t, at)).collect())
                }
            }
            Term::Custom(_) => Form::Free,
        }
    }

    /// Gives what a comparison of a value reads: the bits of its place,
    /// for one of a container's own entries whose place is fixed from
    /// where the container's own entries start, else the value itself.
    ///
    /// # Arguments
    ///
    /// * `l`  - The value.
    /// * `at` - The container whose own entries it may be among.
    ///
    /// # Returns
    ///
    /// The site.
    fn site(&self, l: &Shared<Local>, at: Within<'_>) -> Site {
        let lc = l.get(&self.recs);
        if let Some(t) = &lc.table {
            return Site::Table(lc.key.clone(), t.path.clone());
        }
        let place = at.and_then(|n| self.own_place(n, l));
        match (place, &l.get(&self.recs).vtype) {
            (Some(p), Some(vt)) => Site::Place(p, Arc::as_ptr(vt) as usize),
            _ => Site::Local(l.index()),
        }
    }

    /// Finds how many bits from where a container's own entries start
    /// one of them lies, where every entry before it, and it, has a fixed
    /// size, and nothing moves to a place given from elsewhere.
    ///
    /// # Arguments
    ///
    /// * `n` - The container.
    /// * `l` - The value.
    ///
    /// # Returns
    ///
    /// The bits, or `None` if it isn't such an entry.
    fn own_place(&self, n: &Shared<Node>, l: &Shared<Local>) -> Option<i64> {
        let fixed = |l: &Shared<Local>| {
            let l = l.get(&self.recs);
            match &l.vtype.as_ref()?.enc {
                Encoding::Int(e) if !l.optional => Some(e.bits),
                Encoding::Float(e) if !l.optional => Some(e.bits),
                _ => None,
            }
        };
        let mut at: i64 = 0;
        for it in &n.get(&self.recs).items {
            match it {
                Item::Value(v) if v.assembled == 0 => {
                    let bits = fixed(&v.local)?;
                    if v.local.same(l) {
                        return Some(at);
                    }
                    at = at.checked_add(bits)?;
                }
                Item::Pad(p) => at = at.checked_add(p.bits)?,
                Item::Fixed(f) => {
                    let (Count::Int(k), Count::Int(g)) = (&f.count, &f.gap)
                    else {
                        return None;
                    };
                    let all = k
                        .checked_mul(f.bits)?
                        .checked_add((k - 1).max(0).checked_mul(*g)?)?;
                    at = at.checked_add(all)?;
                }
                Item::Seek(s)
                    if s.from_start.is_none()
                        && s.back == 0
                        && s.spans.is_empty()
                        && s.dists.is_empty() =>
                {
                    let Count::Int(o) = s.offset else {
                        return None;
                    };
                    if o < 0 {
                        return None;
                    }
                    at = at.checked_add(o)?;
                }
                Item::Mark(_) | Item::Require(_) => {}
                _ => return None,
            }
        }
        None
    }
}
