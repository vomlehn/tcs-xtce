//! The whole mission: every container, meta-command, message and stream
//! compiled, each concrete packet finished (the values its inheritance
//! fixes, the sizes derived from others, its fields, alarms, algorithms
//! and hooks), and the names the generated code defines, as the Python
//! parser's `compile`, `_finish`, `bind_alarms` and `bind_algorithms`
//! make them.

use std::collections::HashSet;
use std::sync::Arc;

use crate::generated as x;

use super::criteria::{
    computed, inputs_of, match_refs, set_inputs, CondOf, CritRef, InputRef,
    NoValueCtx, XRef,
};
use super::layout::{max_bits, tree};
use super::types::triggered_items;
use super::{
    issues_found, qname, AlgorithmDef, Checked, Compiler, TypeTable,
    UNSUPPORTED_HEADING,
};
use crate::dump::{Dict, Shared};
use crate::model::{
    copy_parts, invalid, unsupported, walk, walk_copies, Alarm, AlarmContext,
    AlarmCriteria, AlarmDef, AlarmSite, Algorithm, Count, CustomAlarm, DynSize,
    Encoding, Expr, Hook, Input, Issue, Item, Kind, Lit, Local, Mission, Node,
    Reason, Result, SiteStep, Spec, Term, VType, ValueRef, Watched,
    MAX_ALARM_RANK,
};
use crate::model::{CalCase, Calibrator, Dfa, Key, Member};
use crate::model::{Error, MAX_FIELD_BITS};
use crate::model::{OutForm, PathStep, Records};
use crate::names::{camel, snake, upper, Namer, RUNTIME_NAMES};
use crate::pyfmt::repr;
use crate::xml::Pos;

/// Why `included-assignment:reject` rejects a value an argument
/// assignment fixes in a conditional or repeated copy of an included
/// container.
pub(crate) const INCLUDED_ASSIGNMENT: &str =
    "a value an argument assignment fixes is in a conditional or repeated \
     copy of a container another meta-command includes, where it is a field \
     the codec checks by one reading and written by the codec alone by \
     another (undefined 39)";

/// How a packet uses one of its values, for `derived_sizes`.
#[derive(Clone)]
enum Use {
    /// It gives the size or count of a whole value that is always present:
    /// that value and the DynSize.
    Size(Shared<Local>, Box<DynSize>),
    /// A criterion, location or lookup reads it.
    Read,
    /// Any other use.
    Other,
}

/// What may trigger an algorithm in a packet, for
/// [`Compiler::triggered`].
#[derive(Debug, Default)]
struct Hits {
    /// Whether an OnContainerUpdateTrigger names the packet's own
    /// container.
    container: bool,
    /// The key of a container the packet's derives from that an
    /// OnContainerUpdateTrigger names.
    base: Option<String>,
    /// Whether the packet holds a parameter an OnParameterUpdateTrigger
    /// names.
    parameter: bool,
    /// Whether the packet holds an input of a CustomAlgorithm without a
    /// TriggerSet.
    input: bool,
}

/// Says whether a list of Locals holds one.
///
/// # Arguments
///
/// * `v`  - The list.
/// * `lc` - The Local.
///
/// # Returns
///
/// Whether it does.
fn holds(v: &[Shared<Local>], lc: &Shared<Local>) -> bool {
    v.iter().any(|x| x.same(lc))
}

/// Says whether a list of hooks holds one.
///
/// # Arguments
///
/// * `v` - The list.
/// * `h` - The hook.
///
/// # Returns
///
/// Whether it does.
fn has_hook(v: &[Shared<Hook>], h: &Shared<Hook>) -> bool {
    v.iter().any(|x| x.same(h))
}

/// Adds hooks to a list, each once.
///
/// # Arguments
///
/// * `out` - The list.
/// * `hs`  - The hooks to add.
fn add_hooks(
    out: &mut Vec<Shared<Hook>>,
    hs: impl IntoIterator<Item = Shared<Hook>>,
) {
    for h in hs {
        if !has_hook(out, &h) {
            out.push(h);
        }
    }
}

/// Finds the hooks a term calls.
///
/// # Arguments
///
/// * `t`    - The term.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The hooks of its Custom terms, in order.
pub fn term_hooks(t: &Term, recs: &Records) -> Vec<Shared<Hook>> {
    match t {
        Term::Custom(c) => vec![c.get(recs).hook],
        Term::Criterion(_) => Vec::new(),
        Term::AllOf(a) => a
            .get(recs)
            .terms
            .iter()
            .flat_map(|x| term_hooks(x, recs))
            .collect(),
        Term::AnyOf(a) => a
            .get(recs)
            .terms
            .iter()
            .flat_map(|x| term_hooks(x, recs))
            .collect(),
    }
}

/// Lists the hooks that criteria call.
///
/// # Arguments
///
/// * `terms` - The criteria.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Each hook they call, once, in the order they first call it.
pub fn terms_hooks(terms: &[Term], recs: &Records) -> Vec<Shared<Hook>> {
    let mut out = Vec::new();
    for t in terms {
        add_hooks(&mut out, term_hooks(t, recs));
    }
    out
}

/// Lists the hooks of custom checksums.
///
/// # Arguments
///
/// * `checks` - The checks.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// Each custom checksum's hook, once, in order.
pub fn checks_hooks(
    checks: &[Shared<crate::model::Check>],
    recs: &Records,
) -> Vec<Shared<Hook>> {
    let mut out = Vec::new();
    for c in checks {
        if let Spec::Custom(h) = &c.get(recs).spec {
            add_hooks(&mut out, [*h]);
        }
    }
    out
}

/// Gives the criteria of a conditional block and the blocks inside it.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// The criteria; none for an item that isn't a Cond.
fn conds(it: &Item) -> Vec<Term> {
    match it {
        Item::Cond(c) => {
            let mut out = c.criteria.clone();
            for i in &c.items {
                out.extend(conds(i));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Gives the DynSizes of a Count.
///
/// # Arguments
///
/// * `c` - The count.
///
/// # Returns
///
/// Its DynSize, if it is one.
fn count_dyn(c: &Count) -> Option<DynSize> {
    match c {
        Count::Dyn(d) => Some(*d.clone()),
        Count::Int(_) => None,
    }
}

/// Gives the DynSizes of a Span: its count's and its gap's.
///
/// # Arguments
///
/// * `s` - The spans.
///
/// # Returns
///
/// The DynSizes.
fn span_dyns(s: &[crate::model::Span]) -> Vec<DynSize> {
    s.iter()
        .flat_map(|s| count_dyn(&s.count).into_iter().chain(count_dyn(&s.gap)))
        .collect()
}

/// Gives the DynSizes an entry uses for its sizes, counts and
/// locations, the parts of compound ones not apart.
///
/// # Arguments
///
/// * `it`   - The entry.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The DynSizes.
pub(crate) fn item_dyns(it: &Item, recs: &Records) -> Vec<DynSize> {
    let mut dyns: Vec<DynSize> = Vec::new();
    match it {
        Item::Transform(t) => dyns.extend(t.get(recs).dyn_.iter().cloned()),
        Item::Seek(s) => {
            dyns.extend(count_dyn(&s.offset));
            dyns.extend(span_dyns(&s.spans));
            dyns.extend(s.dists.iter().cloned());
        }
        Item::TailSeek(s) => {
            dyns.extend(span_dyns(&s.spans));
            dyns.extend(s.dists.iter().cloned());
        }
        Item::TailPad(p) => dyns.extend(count_dyn(&p.bits)),
        Item::Fill(f) => dyns.extend(count_dyn(&f.size)),
        Item::Fixed(f) => {
            dyns.extend(count_dyn(&f.count));
            dyns.extend(count_dyn(&f.gap));
        }
        Item::Value(v) => {
            for t in tree(v.local.get(recs).vt()) {
                dyns.extend(t.dyn_size().cloned());
            }
        }
        _ => {}
    }
    dyns
}

/// Lists the hooks that reading or writing entries calls.
///
/// # Arguments
///
/// * `items` - The entries of a container or meta-command.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Each hook they call, once: first those that criteria call, then
/// custom checksums', then transforms'.
pub fn items_hooks(items: &[Item], recs: &Records) -> Vec<Shared<Hook>> {
    let mut terms: Vec<Term> = items.iter().flat_map(conds).collect();
    let mut checks = Vec::new();
    let mut transforms: Vec<Shared<Hook>> = Vec::new();
    // Copies of repeated containers too, whose entries have their own.
    for it in walk_copies(items, recs) {
        if let Item::Value(v) = &it {
            let vt = v.local.get(recs).vtype.as_deref();
            if let Some((_, _, body)) = vt.and_then(copy_parts) {
                terms.extend(body.items.iter().flat_map(conds));
            }
        }
        match &it {
            Item::Transform(t) => {
                let t = t.get(recs);
                transforms
                    .extend(t.decode.iter().chain(t.encode.iter()).cloned());
            }
            Item::Require(r) => terms.extend(r.criteria.iter().cloned()),
            Item::Verify(v) => checks.push(v.check),
            Item::Value(v) => {
                let vt = v.local.get(recs).vt().clone();
                for t in tree(&vt) {
                    if let Encoding::Xform(e) = &t.enc {
                        transforms.extend(
                            e.decode.iter().chain(e.encode.iter()).cloned(),
                        );
                    }
                }
            }
            _ => {}
        }
        let dyns = item_dyns(&it, recs);
        for d in dyns.iter().flat_map(|d| d.parts()) {
            for (crit, _) in d.lookup.iter().flatten() {
                terms.extend(crit.iter().cloned());
            }
        }
    }
    let mut out = terms_hooks(&terms, recs);
    add_hooks(&mut out, checks_hooks(&checks, recs));
    let mut unique: Vec<Shared<Hook>> = Vec::new();
    add_hooks(&mut unique, transforms);
    add_hooks(&mut out, unique);
    out
}

/// Lists the values that alternatives hold (the parameters an
/// IndirectParameterRefEntry can select).
///
/// # Arguments
///
/// * `items` - The items to search, conditions included.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The Locals.
pub(crate) fn chosen_locals(
    items: &[Item],
    recs: &Records,
) -> Vec<Shared<Local>> {
    let mut out = Vec::new();
    for it in items {
        if let Item::Cond(c) = it {
            if c.group != 0 {
                for x in walk(&c.items, true, recs) {
                    if let Item::Value(v) = x {
                        out.push(v.local);
                    }
                }
            } else {
                out.extend(chosen_locals(&c.items, recs));
            }
        }
    }
    out
}

/// Gives the values of a packet that the application sets: those its
/// inheritance doesn't fix, that aren't checksums and that encoding
/// doesn't compute from others' sizes.
///
/// # Arguments
///
/// * `n`    - The packet, its `fixed` and `derived` values already found.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The values, in the order of the packet.
fn set_values(n: &Shared<Node>, recs: &Records) -> Vec<Shared<Local>> {
    let nb = n.get(recs);
    walk(&n.packet_items(recs), true, recs)
        .into_iter()
        .filter_map(|it| match it {
            Item::Value(v) => Some(v.local),
            _ => None,
        })
        .filter(|lc| {
            !nb.fixed.0.iter().any(|e| e.0.same(lc))
                && !lc.get(recs).computed()
                && !nb.derived.0.iter().any(|e| e.0.same(lc))
        })
        .collect()
}

/// Says whether encoding a value that nothing has set sends something
/// the document never gave it, as tcs-xtce 0 read undefined 37: a scalar
/// with no starting value is sent as zero, or empty, and so is an array
/// whose count another value gives, and each element of an array of a
/// fixed size that has no starting value.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `initial` - The value it starts with, if any.
///
/// # Returns
///
/// Whether some part of it is sent without a value.
fn unvalued(vt: &VType, initial: Option<&Lit>) -> bool {
    match &vt.enc {
        Encoding::Aggregate(a) => {
            a.members.iter().enumerate().any(|(i, m)| {
                // The aggregate's own value gives the member's, where it
                // gives one, as the run-time codec's slots start.
                let mi = match initial {
                    Some(Lit::Aggregate(v)) => {
                        v.get(i).and_then(Option::as_ref)
                    }
                    _ => m.initial.as_ref(),
                };
                m.fixed.is_none() && unvalued(&m.vtype, mi)
            })
        }
        Encoding::Array(a) => match (initial, &a.count) {
            (Some(Lit::Array(v)), _) => {
                v.iter().any(|e| unvalued(&a.elem, Some(e)))
            }
            (Some(_), _) => false,
            (None, Count::Int(n)) => {
                *n > 0
                    && unvalued(&a.elem, super::fit::starting(&a.elem).as_ref())
            }
            (None, Count::Dyn(_)) => true,
        },
        _ => initial.is_none(),
    }
}

/// Gives the value a part of a parameter or argument starts with: its
/// initialValue, else its type's, followed down a path of members and
/// elements.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `initial` - The value it starts with, if any.
/// * `path`    - The members and elements to follow.
///
/// # Returns
///
/// The value there, or `None` where it starts with none, or where an
/// element's place another value gives.
fn start_at(
    vt: &VType,
    initial: Option<&Lit>,
    path: &[PathStep],
) -> Option<Lit> {
    let here = initial.cloned().or_else(|| super::fit::starting(vt))?;
    let Some((step, rest)) = path.split_first() else {
        return Some(here);
    };
    match (step, &vt.enc, &here) {
        (PathStep::Field(f), Encoding::Aggregate(e), Lit::Aggregate(v)) => {
            let i = e
                .members
                .iter()
                .position(|m| m.ident == *f || m.name == *f)?;
            let m = &e.members[i];
            let mi = v.get(i).cloned().flatten().or_else(|| m.initial.clone());
            start_at(&m.vtype, mi.as_ref(), rest)
        }
        (PathStep::Index(x), Encoding::Array(e), Lit::Array(v))
            if x.stride == 0 =>
        {
            let at = usize::try_from(x.i).ok()?;
            start_at(&e.elem, v.get(at), rest)
        }
        _ => None,
    }
}

/// Says whether two literals are the same value, an integer and a float
/// being compared as numbers.
///
/// # Arguments
///
/// * `a` - One.
/// * `b` - The other.
///
/// # Returns
///
/// Whether they are.
fn same_lit(a: &Lit, b: &Lit) -> bool {
    use num_traits::ToPrimitive;
    match (a, b) {
        (Lit::Int(i), Lit::Float(f)) | (Lit::Float(f), Lit::Int(i)) => {
            i.to_f64() == Some(*f)
        }
        _ => a == b,
    }
}

/// Writes a literal briefly, for an error message.
///
/// # Arguments
///
/// * `v` - The literal.
///
/// # Returns
///
/// A number, boolean or string as XTCE writes it, or a word saying what
/// it is for a value of several parts.
fn brief_lit(v: &Lit) -> String {
    match v {
        Lit::Int(i) => i.to_string(),
        Lit::Float(f) => f.to_string(),
        Lit::Bool(b) => b.to_string(),
        Lit::Str(s) => format!("\"{s}\""),
        Lit::Bytes(b) => b.iter().map(|x| format!("{x:02x}")).collect(),
        Lit::Array(_) => "an array".into(),
        Lit::Aggregate(_) => "an aggregate".into(),
    }
}

/// Finds the values of a packet that encoding computes: each one, with
/// the value whose size or count it gives and that DynSize.
///
/// # Arguments
///
/// * `n`    - The packet, its `fixed` values already found.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The values, in the order of the packet.
fn derived_sizes(
    n: &Shared<Node>,
    recs: &Records,
) -> Dict<Shared<Local>, (Shared<Local>, DynSize)> {
    let all = n.all_items(recs);
    let items = walk(&all, true, recs);
    let fixed: Vec<Shared<Local>> =
        n.get(recs).fixed.0.iter().map(|f| f.0).collect();
    let mut uses: Vec<(Shared<Local>, Vec<Use>)> = Vec::new();
    let mut add = |lc: &Shared<Local>, u: Use| match uses
        .iter_mut()
        .find(|e| e.0.same(lc))
    {
        Some(e) => e.1.push(u),
        None => uses.push((*lc, vec![u])),
    };
    /// Records the use of a value as a size or count.
    ///
    /// # Arguments
    ///
    /// * `add`      - Records one use.
    /// * `d`        - The DynSize.
    /// * `consumer` - The value it sizes, when that is a whole value that is
    ///                always present.
    /// * `read`     - Whether it is a location's offset, which only reads the
    ///                value.
    /// * `recs`     - The records of the model.
    fn dyn_uses(
        add: &mut dyn FnMut(&Shared<Local>, Use),
        d: &DynSize,
        consumer: Option<Shared<Local>>,
        read: bool,
        recs: &Records,
    ) {
        if d.compound() {
            // Encoding can't work out one of several values from the
            // count they make together: each stays a field that is set.
            let single = DynSize {
                minus: None,
                times: Vec::new(),
                ..d.clone()
            };
            dyn_uses(add, &single, None, false, recs);
            for part in d.minus.as_deref().into_iter().chain(&d.times) {
                dyn_uses(add, part, None, false, recs);
            }
            return;
        }
        if let Some(lk) = &d.lookup {
            for (crit, _) in lk {
                for lc in crit.iter().flat_map(|c| c.locals(recs)) {
                    add(&lc, Use::Read);
                }
            }
        } else if let Some(l) = &d.local {
            if read && d.path.is_empty() {
                add(l, Use::Read);
            } else {
                match consumer.filter(|_| d.path.is_empty()) {
                    Some(c) => add(l, Use::Size(c, Box::new(d.clone()))),
                    None => add(l, Use::Other),
                }
            }
        }
    }
    let mut crits = n.all_criteria(recs);
    for it in &all {
        crits.extend(conds(it));
    }
    for c in &crits {
        for lc in c.locals(recs) {
            add(&lc, Use::Read);
        }
    }
    for it in &items {
        match it {
            Item::Seek(s) => {
                if let Count::Dyn(d) = &s.offset {
                    dyn_uses(&mut add, d, None, true, recs);
                }
                for d in span_dyns(&s.spans).iter().chain(&s.dists) {
                    dyn_uses(&mut add, d, None, true, recs);
                }
            }
            Item::TailSeek(s) => {
                for d in span_dyns(&s.spans).iter().chain(&s.dists) {
                    dyn_uses(&mut add, d, None, true, recs);
                }
            }
            // Transformed data's length on the wire isn't known until it
            // is transformed: its size stays a field the application sets.
            Item::Transform(t) => {
                if let Some(d) = &t.get(recs).dyn_ {
                    dyn_uses(&mut add, d, None, true, recs);
                }
            }
            // A fixed value's repeats only read their count: there is no
            // data to compute it from.
            Item::Fixed(f) => {
                for d in count_dyn(&f.count).iter().chain(&count_dyn(&f.gap)) {
                    dyn_uses(&mut add, d, None, true, recs);
                }
            }
            Item::Value(v) => {
                let lc = &v.local;
                let vt = lc.get(recs).vt().clone();
                for t in tree(&vt) {
                    let Some(d) = t.dyn_size() else { continue };
                    // Transformed data's length on the wire isn't known
                    // until it is transformed: its size stays a field. So
                    // does the count of copies that encoding writes one
                    // value into (repeat-encode:same-value), whose length
                    // is 1.
                    // So does a size in bits that need not be whole bytes,
                    // which the bytes holding the data don't tell (the
                    // user's decision Q-bs-1, 2026-12-31).
                    let top = Arc::ptr_eq(&t, &vt)
                        && (t.kind == "array" || t.kind == "binary")
                        && !matches!(t.enc, Encoding::Xform(_))
                        && !matches!(&t.enc, Encoding::Array(a) if a.same)
                        && !matches!(
                            &t.enc,
                            Encoding::Binary(b) if b.dyn_bits
                        );
                    let consumer =
                        (top && !lc.get(recs).optional && !holds(&fixed, lc))
                            .then_some(*lc);
                    dyn_uses(&mut add, d, consumer, false, recs);
                }
            }
            _ => {}
        }
    }
    let mut derived: Dict<Shared<Local>, (Shared<Local>, DynSize)> =
        Dict::default();
    for it in &items {
        let Item::Value(v) = it else { continue };
        let lc = &v.local;
        let vt = lc.get(recs).vt().clone();
        // A wide one stays a field the application sets, which encoding
        // checks against what it sizes.
        if lc.get(recs).optional
            || holds(&fixed, lc)
            || lc.get(recs).computed()
            || vt.kind != "int"
            || vt.calibrator.is_some()
            || vt.wide()
        {
            continue;
        }
        let found: Vec<Use> = uses
            .iter()
            .find(|e| e.0.same(lc))
            .map(|e| e.1.clone())
            .unwrap_or_default();
        let first = found.iter().find_map(|u| match u {
            Use::Size(c, d) => Some((*c, (**d).clone())),
            _ => None,
        });
        let other = found.iter().any(|u| matches!(u, Use::Other));
        if let (Some(s), false) = (first, other) {
            match derived.0.iter_mut().find(|e| e.0.same(lc)) {
                Some(e) => e.1 = s,
                None => derived.0.push((*lc, s)),
            }
        }
    }
    derived
}

/// Gives the input Locals of a custom algorithm.
///
/// # Arguments
///
/// * `inputs` - Its inputs.
///
/// # Returns
///
/// The Locals of its value inputs, in order.
fn input_locals(inputs: &[Input]) -> Vec<Shared<Local>> {
    inputs
        .iter()
        .filter_map(|i| match i {
            Input::Value(l, ..) => Some(*l),
            Input::Const(_) => None,
        })
        .collect()
}

/// Gives the values of the packet a bound calibrator reads: its contexts'
/// criteria's, and those its math operations use.
///
/// # Arguments
///
/// * `cal`  - The calibrator, bound.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The Locals, repeats included.
fn cal_locals(cal: &Calibrator, recs: &Records) -> Vec<Shared<Local>> {
    let mut out = Vec::new();
    match cal {
        Calibrator::Context(c) => {
            for case in &c.cases {
                if let CalCase::Bound(terms, k) = case {
                    for t in terms {
                        out.extend(t.locals(recs));
                    }
                    out.extend(cal_locals(k, recs));
                }
            }
            if let Some(d) = &c.default {
                out.extend(cal_locals(d, recs));
            }
        }
        Calibrator::Math(m) => {
            let mut refs = Vec::new();
            super::bind::expr_refs(&m.expr, &mut refs);
            out.extend(refs.iter().filter_map(|r| r.get(recs).local));
        }
        Calibrator::Direct(d) => out.extend(cal_locals(&d.curve, recs)),
        Calibrator::Poly(_) | Calibrator::Spline(_) => {}
    }
    out
}

/// Joins phrases into an English list: `a`, `a and b`, `a, b and c`.
///
/// # Arguments
///
/// * `items` - The phrases.
///
/// # Returns
///
/// The list.
fn and_list(items: &[String]) -> String {
    match items.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// Gives the values an algorithm is given: those its MathOperation uses,
/// or its custom algorithm's inputs.
///
/// # Arguments
///
/// * `alg`  - The algorithm, bound.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Their Locals, repeats included.
fn algorithm_inputs(alg: &Algorithm, recs: &Records) -> Vec<Shared<Local>> {
    let mut out = input_locals(&alg.inputs);
    if let Some(e) = &alg.expr {
        let mut refs = Vec::new();
        super::bind::expr_refs(e, &mut refs);
        out.extend(refs.iter().filter_map(|r| r.get(recs).local));
    }
    out
}

/// Gives every value an algorithm reads: its inputs, and those its
/// output's calibrator reads.
///
/// # Arguments
///
/// * `alg`  - The algorithm, bound.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Their Locals, repeats included.
fn algorithm_reads(alg: &Algorithm, recs: &Records) -> Vec<Shared<Local>> {
    let mut out = algorithm_inputs(alg, recs);
    if let Some(c) = &alg.cal {
        out.extend(cal_locals(c, recs));
    }
    out
}

/// Gives the values the matches of a bound calibrator's context
/// calibrators read, those nested in its cases' calibrators too.
///
/// # Arguments
///
/// * `cal`  - The calibrator, bound.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The Locals, repeats included.
fn match_reads(cal: &Calibrator, recs: &Records) -> Vec<Shared<Local>> {
    let mut out = Vec::new();
    match cal {
        Calibrator::Context(c) => {
            for case in &c.cases {
                if let CalCase::Bound(terms, k) = case {
                    for t in terms {
                        out.extend(t.locals(recs));
                    }
                    out.extend(match_reads(k, recs));
                }
            }
            if let Some(d) = &c.default {
                out.extend(match_reads(d, recs));
            }
        }
        Calibrator::Direct(d) => out.extend(match_reads(&d.curve, recs)),
        Calibrator::Math(_) | Calibrator::Poly(_) | Calibrator::Spline(_) => {}
    }
    out
}

/// Looks for a loop through a node of a graph, depth first.
///
/// # Arguments
///
/// * `i`     - The node.
/// * `edges` - Each node's successors.
/// * `state` - Each node's state: 0 unseen, 1 on the path, 2 done.
/// * `path`  - The nodes on the path, in order.
///
/// # Returns
///
/// The node on the path that a loop goes back to, `path` then holding
/// the loop's nodes from it; `None` if there is no loop.
fn find_loop(
    i: usize,
    edges: &[Vec<usize>],
    state: &mut [u8],
    path: &mut Vec<usize>,
) -> Option<usize> {
    match state[i] {
        1 => return Some(i),
        2 => return None,
        _ => {}
    }
    state[i] = 1;
    path.push(i);
    for &j in &edges[i] {
        if let Some(back) = find_loop(j, edges, state, path) {
            return Some(back);
        }
    }
    path.pop();
    state[i] = 2;
    None
}

/// Makes the error for ValidityConditions that read one another in a
/// loop, which `--resolve-open validity-effect:withhold` and
/// `withhold-calibration` can't evaluate: each condition sees the others'
/// values withheld or not by their own conditions.
///
/// # Arguments
///
/// * `where_` - Where the loop was found, for the message.
/// * `stack`  - The values whose conditions read the next's, in order.
/// * `back`   - The value the last condition reads, already in `stack`.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The error, naming each link.
pub(super) fn validity_loop(
    where_: &str,
    stack: &[Shared<Local>],
    back: Shared<Local>,
    recs: &Records,
) -> Error {
    let from = stack.iter().position(|x| *x == back).unwrap_or(0);
    let names: Vec<String> = stack[from..]
        .iter()
        .chain(std::iter::once(&back))
        .map(|x| x.get(recs).name.clone())
        .collect();
    Error::Cycle(
        format!(
            "{where_}: a loop: the ValidityConditions of {} each read the \
             next parameter, which under \x02--resolve-open \
             validity-effect:withhold or withhold-calibration is absent to \
             them when its own condition doesn't hold, so each condition \
             depends on itself; break the loop, or give \x01--resolve-open \
             validity-effect:no-alarm or \x01--resolve-open \
             validity-effect:mark-only",
            names.join(" -> ")
        )
        .into(),
    )
}

/// Gives the last part of a qualified name.
///
/// # Arguments
///
/// * `key` - The name.
///
/// # Returns
///
/// What follows its last `/`.
pub(super) fn last(key: &str) -> &str {
    key.rsplit('/').next().unwrap_or(key)
}

/// Adds a type to a list by identity, keeping the place of one already
/// there.
///
/// # Arguments
///
/// * `v`  - The list.
/// * `vt` - The type.
fn add_type(v: &mut Vec<Arc<VType>>, vt: &Arc<VType>) {
    if !v.iter().any(|t| Arc::ptr_eq(t, vt)) {
        v.push(vt.clone());
    }
}

impl<'a> Compiler<'a> {
    /// Checks every parameter type, argument type, parameter, algorithm
    /// and service once, used or not, so that an issue in one that nothing
    /// uses fails the run as one in a packet does, and what tcs-xtce
    /// refuses in one is refused where no packet reaches it (see
    /// [`Compiler::unreached_refusals`]). Everything compiling them makes
    /// is undone, so that compiling the packets goes as without it.
    ///
    /// # Errors
    ///
    /// Cycle, for a loop; the issues go on `invalid`.
    fn check_all(&mut self) -> Result<()> {
        let (hooks, warnings, ids) =
            (self.hook_order.len(), self.warnings.len(), self.ids);
        let cached: HashSet<(TypeTable, super::Key)> =
            self.vtypes.keys().cloned().collect();
        self.checking = true;
        let r = self.check_each();
        self.checking = false;
        r?;
        for h in self.hook_order.drain(hooks..) {
            let h = h.get(&self.recs);
            self.hooks.remove(&(h.kind.clone(), h.name.clone()));
        }
        self.warnings.truncate(warnings);
        self.ids = ids;
        self.vtypes.retain(|k, _| cached.contains(k));
        Ok(())
    }

    /// Checks each parameter type, argument type, parameter, algorithm
    /// and service, for [`Compiler::check_all`].
    ///
    /// # Errors
    ///
    /// Cycle, for a loop; the issues go on `invalid`.
    fn check_each(&mut self) -> Result<()> {
        for key in self.ptypes.keys().to_vec() {
            let at = self.ptypes.get(&key).unwrap().1.at();
            let r = self.vtype(&key, TypeTable::Param);
            self.keep_issue(r, Checked::Type(TypeTable::Param), &key, at)?;
        }
        for key in self.atypes.keys().to_vec() {
            let at = self.atypes.get(&key).unwrap().1.at();
            let r = self.vtype(&key, TypeTable::Arg);
            self.keep_issue(r, Checked::Type(TypeTable::Arg), &key, at)?;
        }
        for key in self.params.keys().to_vec() {
            let at = self.params.get(&key).unwrap().1.at;
            let r = self.param_parts(&key);
            self.keep_issue(r, Checked::Param, &key, at)?;
        }
        for key in self.algorithms.keys().to_vec() {
            let at = algorithm_at(self.algorithms.get(&key).unwrap().1);
            let r = self.check_algorithm(&key);
            self.keep_issue(r, Checked::Algorithm, &key, at)?;
        }
        for key in self.services.keys().to_vec() {
            let at = self.services.get(&key).unwrap().1.at;
            let r = self.service_containers(&key);
            self.keep_issue(r, Checked::Service, &key, at)?;
        }
        Ok(())
    }

    /// Keeps an issue or a refusal that checking found, for `compile` to
    /// refuse.
    ///
    /// # Arguments
    ///
    /// * `r`    - What checking gave.
    /// * `kind` - What kind of definition was checked.
    /// * `key`  - The key of what was checked.
    /// * `at`   - Where its element starts.
    ///
    /// # Errors
    ///
    /// Cycle, for a loop; an issue goes on `invalid`, and what isn't
    /// supported on `unused_refusals`, which `compile` reports where no
    /// packet reports it.
    fn keep_issue<T>(
        &mut self,
        r: Result<T>,
        kind: Checked,
        key: &super::Key,
        at: Pos,
    ) -> Result<()> {
        match r {
            Err(Error::Invalid(m)) => {
                let place = self.place(key, at);
                self.invalid.extend(
                    m.into_issues()
                        .into_iter()
                        .map(|i| i.located(place.clone())),
                );
            }
            // What only laying a type out refuses is left for a packet.
            Err(Error::Unsupported(_)) if self.unlaid => {}
            Err(Error::Unsupported(m)) => {
                let m = m.located(self.place(key, at));
                self.unused_refusals.push((kind, key.clone(), m));
            }
            Err(e @ Error::Cycle(_)) => return Err(e),
            Ok(_) => {}
        }
        self.unlaid = false;
        Ok(())
    }

    /// Lists what `check_all` refused as unsupported in definitions that
    /// compiling the packets didn't reach, which no packet's refusal
    /// names: a type, parameter or algorithm that nothing uses is refused
    /// as one a packet uses is.
    ///
    /// # Returns
    ///
    /// Each refusal once, in the order checked.
    fn unreached_refusals(&mut self) -> Vec<Issue> {
        let found = std::mem::take(&mut self.unused_refusals);
        let unreached: Vec<Issue> = found
            .into_iter()
            .filter(|(kind, key, _)| {
                !self.reached.get(kind).is_some_and(|s| s.contains(key))
            })
            .flat_map(|(_, _, m)| m.into_issues())
            .collect();
        // A type's refusal is met again at each parameter of the type.
        super::merged(&unreached)
    }

    /// Checks what an algorithm names, whether or not a packet triggers
    /// it: its outputs and what each becomes, the inputs of a
    /// CustomAlgorithm, and the operation of a MathAlgorithm.
    ///
    /// # Arguments
    ///
    /// * `key` - The algorithm's key.
    ///
    /// # Errors
    ///
    /// Invalid, for a reference that names nothing or an operation that
    /// is wrong; Unsupported, for what isn't supported.
    fn check_algorithm(&mut self, key: &super::Key) -> Result<()> {
        let (path, alg) = self.algorithms.get(key).unwrap().clone();
        match alg {
            x::AlgorithmSetChoice::MathAlgorithm(m) => {
                let mo = &m.math_operation;
                let pkey =
                    self.resolve_param(&mo.output_parameter_ref, &path)?;
                let where_ = format!("MathAlgorithm {}", qname(key));
                self.output_form(&pkey, &where_)?;
                let m =
                    self.math_operation(&triggered_items(mo), &path, &where_)?;
                self.reject_open_operators(
                    &m.expr,
                    super::types::Sign::Unknown,
                    &where_,
                )?;
            }
            x::AlgorithmSetChoice::CustomAlgorithm(c) => {
                let where_ = format!("CustomAlgorithm {}", qname(key));
                for o in c
                    .output_set
                    .iter()
                    .flat_map(|s| s.output_parameter_ref.iter())
                {
                    let pkey = self.resolve_param(&o.parameter_ref, &path)?;
                    self.output_form(&pkey, &where_)?;
                }
                for i in set_inputs(c.input_set.as_ref()) {
                    if let InputRef::Param(p) = i {
                        self.param_ref(&p.parameter_ref, &path)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Refuses, in a build without the `behaviour` feature, the elements
    /// holding behaviour that `allow_behaviour` doesn't allow, naming
    /// where each is.
    ///
    /// # Errors
    ///
    /// Unsupported, listing each element refused.
    fn refuse_behaviour(&self) -> Result<()> {
        let found = self.sources.iter().enumerate().flat_map(|(d, s)| {
            s.behaviour
                .iter()
                .map(move |f| (*f, Some(s.location(d, f.offset))))
        });
        match crate::behaviour::refusal(found, self.allow_behaviour) {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// Lists the containers of CommandContainerSets, leaving out
    /// telemetry's, which `tc_containers` holds too.
    ///
    /// # Returns
    ///
    /// Their keys, in document order.
    pub(crate) fn tc_only_keys(&self) -> Vec<Key> {
        self.tc_containers
            .keys()
            .iter()
            .filter(|k| !self.containers.contains(k))
            .cloned()
            .collect()
    }

    /// Refuses a Unit whose text starts or ends with XML white space
    /// (space, tab, carriage return or line feed), in any parameter or
    /// argument type of the documents, under `--resolve-open
    /// unit-text-space:reject`, the default: XTCE leaves unsaid whether
    /// the white space belongs to the unit (the user, 2026-12-24, Q396).
    /// `as-written` keeps it, and `trim` drops it.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the type, the Unit and the readings.
    fn refuse_unit_text_space(&self) -> Result<()> {
        if !self.resolve.is("unit-text-space", "reject") {
            return Ok(());
        }
        for table in [TypeTable::Param, TypeTable::Arg] {
            for (key, (_, t)) in self.types(table).iter() {
                let units = t.unit_set().map_or(&[][..], |s| &s.unit[..]);
                for u in units {
                    let v = &u.value;
                    if !v.starts_with(crate::model::XML_SPACE)
                        && !v.ends_with(crate::model::XML_SPACE)
                    {
                        continue;
                    }
                    let e = crate::resolve::rejected::<()>(
                        "unit-text-space",
                        &format!("type {}", qname(key)),
                        &format!(
                            "a Unit whose text, {v:?}, starts or ends with \
                             white space, which XTCE leaves unsaid whether \
                             the unit includes: remove the white space, or, \
                             to keep the text as written, choose \
                             as-written, or, to drop the white space at \
                             either end, trim"
                        ),
                    );
                    return e.map_err(|e| self.locate(e, key, u.at));
                }
            }
        }
        Ok(())
    }

    /// Compiles every container, meta-command, message and stream, and
    /// names what the generated code defines.
    ///
    /// # Returns
    ///
    /// The mission, without those left out when `skip_unsupported` is set
    /// (`skipped` lists them and why).
    ///
    /// # Errors
    ///
    /// Unsupported, if something can't be compiled and `skip_unsupported`
    /// isn't set, the message listing the root causes, or whatever it is
    /// set to if a SpaceSystem has AncillaryData of a removed tcs-xtce
    /// extension; Cycle, for a loop in the documents. Unsupported too,
    /// whatever `skip_unsupported` says, in a build without the
    /// `behaviour` feature, for behaviour `allow_behaviour` doesn't allow.
    pub fn compile(&mut self) -> Result<Mission> {
        self.refuse_behaviour()?;
        // Both rest on the resolutions, which are known only now.
        self.refuse_block_clashes()?;
        self.import_commands()?;
        self.import_parameters()?;
        self.refuse_moved_imports()?;
        self.check_namespaces()?;
        self.refuse_name_characters()?;
        self.refuse_space_systems()?;
        self.refuse_unit_text_space()?;
        self.check_all()?;
        // Those reached only as candidates of an included abstract
        // container aren't packets of their own.
        let candidates = self.candidate_keys().clone();
        for key in self.containers.keys().to_vec() {
            if !candidates.contains(&key) {
                self.tm_node(&key)?;
            }
        }
        // Those of CommandContainerSets decode as packets too.
        let tc_only = self.tc_only_keys();
        for key in &tc_only {
            self.tm_node(key)?;
        }
        for key in self.mcs.keys().to_vec() {
            self.tc_node(&key)?;
        }
        self.check_container_segments();
        // Compiling a derived command may move its bases' assignments.
        for n in self.order.clone() {
            if n.get(&self.recs).kind == "tc"
                && n.get(&self.recs).error.is_none()
            {
                self.place_assignments(&n);
            }
        }
        if self.resolve.is("argument-no-value", "reject") {
            for n in self.order.clone() {
                self.reject_unvalued(&n);
            }
        }
        // The pin tcsxtce-0 reads the issue as zero, but tcs-xtce 0's
        // generated code started an array of a fixed size whose elements
        // have no starting value empty, which the pin still does.
        if self.resolve.is("argument-no-value", "zero")
            && self.resolve.pinned("argument-no-value").is_none()
        {
            for n in self.order.clone() {
                self.zero_fill_arguments(&n);
            }
        }
        if self.resolve.is("assignment-initial", "reject") {
            for n in self.order.clone() {
                self.reject_assignment_initial(&n);
            }
        }
        if self.resolve.is("absent-initial", "reject") {
            for n in self.order.clone() {
                self.reject_absent_initial(&n);
            }
        }
        if self.resolve.is("included-assignment", "reject") {
            for n in self.order.clone() {
                self.reject_included_assignment(&n);
            }
        }
        // A concrete container a derived one's criteria may match too
        // (ambiguous 24): refused, or, under non-abstract-base:base, the
        // packet, decoding going no further down.
        for n in self.order.clone() {
            self.non_abstract_base(&n);
        }
        if self.resolve.is("derived-match", "reject") {
            for n in self.order.clone() {
                self.reject_derived_overlap(&n);
            }
        }
        for key in self.messages.keys().to_vec() {
            self.msg_node(&key)?;
        }
        self.check_unused_abstract();
        // Binary data sized in bits that more of its value follows is
        // refused at once under binary-span:reject (incomplete 6).
        self.mark_binary_spans();
        // A node whose base failed fails too. Errors list the root causes
        // only; skipping names every node left out, root causes first.
        // The containers others derive from, messages among them: a
        // message is a packet derived from its container.
        let mut bases: Vec<String> = Vec::new();
        for (_, (path, sc)) in self.containers.iter() {
            if let Some(b) = &sc.base_container {
                if let Ok(k) = self.container_key(&b.container_ref, path) {
                    bases.push(qname(&k));
                }
            }
        }
        for (_, (path, m)) in self.messages.iter() {
            let r = &m.container_ref.container_ref;
            if let Ok(k) = self.container_key(r, path) {
                bases.push(qname(&k));
            }
        }
        let mut roots: Vec<Issue> = Vec::new();
        let mut derived: Vec<Issue> = Vec::new();
        for n in &self.order {
            let n_index = n.index();
            let n = n.get(&self.recs);
            // An abstract container that nothing derives from is compiled
            // with what surrounds it where it is included, and a
            // CommandContainerSet container where a command includes it,
            // which reports what it can't use: what compiling it on its
            // own refuses may need what surrounds it. One that nothing
            // includes is refused only for the layout of its own entries,
            // as an unused definition is for what it holds.
            let included = n.kind == "tm"
                && ((n.abstract_ && !bases.contains(&n.key))
                    || tc_only.iter().any(|k| qname(k) == n.key));
            let reached = self
                .reached
                .get(&Checked::Container)
                .is_some_and(|s| s.contains(&super::unqname(&n.key)));
            if n.error.is_some()
                && included
                && (reached || !self.layout_refused.contains(&n_index))
            {
                continue;
            }
            if let Some(e) = &n.error {
                let at = self
                    .node_at
                    .get(&n_index)
                    .and_then(|&(doc, at)| self.spot(doc, at));
                let m = Issue::at(at, format!("{}: {e}", n.key));
                if e.starts_with("base ") {
                    derived.push(m);
                } else {
                    roots.push(m);
                }
            }
        }
        let mut compiled = Vec::new();
        for key in self.streams.keys().to_vec() {
            match self.stream(&key) {
                Ok(s) => compiled.push(s),
                Err(e) => {
                    let at = stream_at(self.streams.get(&key).unwrap().1);
                    let e = self.locate(e, &key, at);
                    let m = self.caught(e)?;
                    roots.extend(m.into_issues());
                }
            }
        }
        let streams = self.link_streams(&compiled, &mut roots)?;
        for key in self.algorithms.keys().to_vec() {
            let at = algorithm_at(self.algorithms.get(&key).unwrap().1);
            // XTCE allows "no dangling name references": an issue.
            if let Some(why) = self.trigger_error(&key) {
                self.invalid.push(Issue::at(self.place(&key, at), why));
            }
            if let Err(e) = self.periodic_rates(&key) {
                let e = self.locate(e, &key, at);
                let m = self.caught(e)?;
                roots.extend(m.into_issues());
            }
        }
        let mut blocks = Vec::new();
        for key in self.blocks.keys().to_vec() {
            match self.block(&key) {
                Ok(b) => blocks.push(b),
                Err(e) => {
                    let at = self.blocks.get(&key).unwrap().1.at;
                    let e = self.locate(e, &key, at);
                    let m = self.caught(e)?;
                    roots.extend(m.into_issues());
                }
            }
        }
        // What nothing reached is refused as what a packet reaches is.
        roots.extend(self.unreached_refusals());
        // Issues are refused before what is unsupported is listed.
        if !self.invalid.is_empty() {
            return Err(issues_found(&self.invalid));
        }
        let mut msgs: Vec<String> =
            roots.iter().chain(&derived).map(Issue::marked).collect();
        if !msgs.is_empty() && !self.skip_unsupported {
            if !derived.is_empty() {
                // Not an issue of its own: a count of those left unlisted.
                roots.push(Issue::new(format!(
                    "and {} containers or meta-commands derived from them",
                    derived.len()
                )));
            }
            return Err(Error::Unsupported(Reason::list(
                UNSUPPORTED_HEADING,
                roots,
            )));
        }
        let pos = |n: &Shared<Node>, me: &Self| {
            me.nodes
                .iter()
                .position(|(_, m)| m.same(n))
                .unwrap_or(usize::MAX)
        };
        let mut ok: Vec<Shared<Node>> = self
            .order
            .iter()
            .filter(|n| n.get(&self.recs).error.is_none())
            .cloned()
            .collect();
        let mut keyed: Vec<(bool, usize, Shared<Node>)> = ok
            .drain(..)
            .map(|n| {
                let tc = n.get(&self.recs).kind != "tm";
                (tc, pos(&n, self), n)
            })
            .collect();
        keyed.sort_by_key(|k| (k.0, k.1));
        let ok: Vec<Shared<Node>> = keyed.into_iter().map(|k| k.2).collect();
        let mut names = Namer::with_reserved(RUNTIME_NAMES.iter().copied());
        for n in &ok {
            if !n.get(&self.recs).abstract_ {
                let (cn, ck) = (
                    camel(&n.get(&self.recs).name),
                    camel(&n.get(&self.recs).key),
                );
                n.get_mut(&mut self.recs).ident = names.take(&[&cn, &ck]);
            }
        }
        for st in &streams {
            let key = st.get(&self.recs).key.clone();
            let a = camel(last(&key)) + "Stream";
            let b = camel(&key) + "Stream";
            st.get_mut(&mut self.recs).ident = names.take(&[&a, &b]);
        }
        let tree_roots: Vec<Shared<Node>> = ok
            .iter()
            .filter(|n| {
                n.get(&self.recs).base.is_none()
                    && !n.get(&self.recs).children.is_empty()
            })
            .cloned()
            .collect();
        let mut kinds: Vec<Shared<Kind>> = Vec::new();
        for r in &tree_roots {
            let mut members = vec![*r];
            members.extend(r.descendants(&self.recs));
            members.retain(|m| !m.get(&self.recs).abstract_);
            if !members.is_empty() {
                let a = camel(&r.get(&self.recs).name) + "Kind";
                let b = camel(&r.get(&self.recs).key) + "Kind";
                kinds.push(Shared::new(
                    &mut self.recs,
                    Kind {
                        ident: names.take(&[&a, &b]),
                        root: *r,
                        members,
                        max_bytes: 0,
                    },
                ));
            }
        }
        let concrete: Vec<Shared<Node>> = ok
            .iter()
            .filter(|n| !n.get(&self.recs).abstract_)
            .cloned()
            .collect();
        let mut used: Vec<Arc<VType>> = Vec::new();
        let mut aggregates: Vec<Arc<VType>> = Vec::new();
        // The integer and float types with a ToString's NumberFormat.
        let mut formats: Vec<Arc<VType>> = Vec::new();
        let mut copies: Vec<Arc<VType>> = Vec::new();
        // The automata of the strings' restrictionPatterns, each once.
        let mut patterns: Vec<Arc<Dfa>> = Vec::new();
        // Each monitored value's key, history and elements.
        let mut monitored: Vec<(String, i64, i64)> = Vec::new();
        for n in &concrete {
            self.finish(n);
        }
        // What each telemetry packet holds, which binding alarms asks.
        self.packet_values = concrete
            .iter()
            .filter(|n| n.get(&self.recs).kind == "tm")
            .map(|n| {
                self.known(n)
                    .iter()
                    .map(|l| l.get(&self.recs).key.clone())
                    .collect()
            })
            .collect();
        self.refuse_unheld_validity()?;
        self.reject_unheld_reevaluation()?;
        for n in &concrete {
            self.fit_initials(n)?;
            // A value its alarms and ValidityConditions read from the
            // table is its.
            self.table_node = Some(*n);
            let bound =
                self.bind_alarms(n).and_then(|()| self.bind_validity(n));
            self.table_node = None;
            bound?;
            self.bind_algorithms(n)?;
            self.settle_validity(n)?;
            for site in n.get(&self.recs).alarms.iter() {
                let a = &site.alarm;
                if a.stateful() {
                    let h = a.history().max(0);
                    let k = if site.in_array() { site.room } else { 0 };
                    match monitored.iter_mut().find(|m| m.0 == a.key) {
                        Some(m) => {
                            m.1 = m.1.max(h);
                            m.2 = m.2.max(k);
                        }
                        None => monitored.push((a.key.clone(), h, k)),
                    }
                }
            }
            for it in walk(&n.all_items(&self.recs), true, &self.recs) {
                let Item::Value(v) = it else { continue };
                for vt in tree(&v.local.get(&self.recs).vt().clone()) {
                    if let Some(p) = &vt.pattern {
                        if !patterns.iter().any(|q| Arc::ptr_eq(q, p)) {
                            patterns.push(p.clone());
                        }
                    }
                    if vt.format.is_some() {
                        add_type(&mut formats, &vt);
                    }
                    if vt.kind == "enum" {
                        add_type(&mut used, &vt);
                    } else if vt.kind == "aggregate" {
                        match &vt.origin {
                            Some(o) => {
                                copies.push(vt.clone());
                                add_type(&mut aggregates, o);
                            }
                            None => add_type(&mut aggregates, &vt),
                        }
                    }
                }
            }
        }
        // Errors in the documents are refused whatever the options.
        if !self.invalid.is_empty() {
            return Err(issues_found(&self.invalid));
        }
        // Criteria a packet can't evaluate are refused, or under
        // skip_unsupported dropped and listed with what was skipped.
        let dropped: Vec<Issue> = concrete
            .iter()
            .flat_map(|n| n.get(&self.recs).dropped.clone())
            .collect();
        if !dropped.is_empty() && !self.skip_unsupported {
            return Err(Error::Unsupported(Reason::list(
                UNSUPPORTED_HEADING,
                dropped,
            )));
        }
        msgs.extend(dropped.iter().map(Issue::marked));
        for vt in &used {
            let id = names.take(&[&camel(&vt.name), &camel(&vt.key)]);
            vt.ident.set(id).expect("a type is named once");
        }
        for vt in &aggregates {
            // A repeated container is often a packet too.
            let a = camel(&vt.name);
            let b = a.clone() + "Item";
            let id = names.take(&[&a, &b, &camel(&vt.key)]);
            vt.ident.set(id).expect("a type is named once");
        }
        for vt in &formats {
            let a = upper(&vt.name) + "_FORMAT";
            let b = upper(&vt.key) + "_FORMAT";
            let id = names.take(&[&a, &b]);
            vt.ident.set(id).expect("a type is named once");
        }
        for vt in &copies {
            let id = vt.origin.as_ref().unwrap().ident.get().cloned();
            let id = id.unwrap_or_default();
            vt.ident.set(id).expect("a type is named once");
        }
        for k in &kinds {
            let m = k
                .get(&self.recs)
                .members
                .iter()
                .map(|m| m.get(&self.recs).max_bytes)
                .max()
                .unwrap_or(0);
            k.get_mut(&mut self.recs).max_bytes = m;
        }
        for st in &streams {
            let keys = {
                let s = st.get(&self.recs);
                if s.service.is_empty() {
                    vec![s.container.clone()]
                } else {
                    s.service.clone()
                }
            };
            let mut sizes: Vec<i64> = kinds
                .iter()
                .filter(|k| {
                    keys.contains(&k.get(&self.recs).root.get(&self.recs).key)
                })
                .map(|k| k.get(&self.recs).max_bytes)
                .collect();
            sizes.extend(
                concrete
                    .iter()
                    .filter(|n| keys.contains(&n.get(&self.recs).key))
                    .map(|n| n.get(&self.recs).max_bytes),
            );
            let most = sizes.into_iter().max().unwrap_or(MAX_FIELD_BITS / 8);
            st.get_mut(&mut self.recs).max_bits = 8 * most;
        }
        let mut mnames = Namer::default();
        let mut hnames = Namer::default();
        for h in &self.hook_order {
            let name = h.get(&self.recs).name.clone();
            let id = hnames.take(&[&snake(last(&name)), &snake(&name)]);
            h.get_mut(&mut self.recs).ident = id;
        }
        // The mission is named for its last document, which by convention
        // is its own: the documents it builds on come first.
        let monitored = monitored
            .into_iter()
            .map(|(key, history, elements)| {
                let id = mnames.take(&[&snake(last(&key)), &snake(&key)]);
                Watched {
                    key,
                    ident: id,
                    history,
                    elements,
                }
            })
            .collect();
        if self.leap.used_expired(today()) {
            let w = self.leap.marked_expiry_warning();
            self.warn(w);
        }
        Ok(Mission {
            name: self.roots.last().unwrap().name.clone(),
            spaces: self.roots.iter().map(|r| r.name.clone()).collect(),
            source: String::new(),
            types: used,
            aggregates,
            formats,
            nodes: concrete,
            kinds,
            roots: tree_roots,
            skipped: msgs,
            warnings: self.warnings.clone(),
            monitored,
            streams,
            hooks: self.hook_order.clone(),
            // The model's records go with it: the parser is done.
            recs: std::mem::take(&mut self.recs),
            // Not part of the model the parsers compare: the generated
            // header names them.
            resolve_open: self.resolve.changed(),
            resolve_named: self.resolve.named(),
            match_named: self.resolve.matched(),
            patterns,
            blocks,
            command_refs: self
                .mc_refs
                .keys()
                .iter()
                .filter_map(|k| {
                    self.mc_imports.get(k).map(|t| (k.clone(), t.clone()))
                })
                .collect(),
            table_reads: std::mem::take(&mut self.table_reads),
        })
    }

    /// Says whether a value's key names an argument: one of the form
    /// `owner#name` whose owner is a meta-command of the mission, rather
    /// than a parameter.
    ///
    /// # Arguments
    ///
    /// * `key` - The value's key.
    ///
    /// # Returns
    ///
    /// Whether it is an argument.
    fn is_argument(&self, key: &str) -> bool {
        key.rsplit_once('#').is_some_and(|(owner, _)| {
            self.mcs.keys().iter().any(|k| qname(k) == owner)
        })
    }

    /// Rejects, as `--resolve-open argument-no-value:reject` asks, a
    /// concrete meta-command that sends an argument the application may
    /// leave unset with no value the document gives: no initialValue, its
    /// own or its type's, and no assignment or `==` criterion fixing it,
    /// which the readings of undefined 37 send as zero or refuse. The
    /// meta-command fails, and so does each command derived from it.
    ///
    /// # Arguments
    ///
    /// * `n` - The node, which is left alone unless it is a concrete
    ///         meta-command that compiled.
    fn reject_unvalued(&mut self, n: &Shared<Node>) {
        let nb = n.get(&self.recs);
        if nb.kind != "tc" || nb.abstract_ || nb.error.is_some() {
            return;
        }
        let fixed = self.fixed_of(n);
        n.get_mut(&mut self.recs).fixed = fixed;
        let derived = derived_sizes(n, &self.recs);
        n.get_mut(&mut self.recs).derived = derived;
        let unset = set_values(n, &self.recs).into_iter().find(|lc| {
            let l = lc.get(&self.recs);
            let argument = self.is_argument(&l.key);
            argument && unvalued(l.vt(), l.initial.as_ref())
        });
        let Some(lc) = unset else {
            return;
        };
        let key = n.get(&self.recs).key.clone();
        let Err(e) = crate::resolve::rejected::<()>(
            "argument-no-value",
            &format!("meta-command {key}"),
            &format!(
                "it sends argument {} with no value when the application \
                 sets none: neither it nor its type has an initialValue \
                 for all of it (an array's elements and an aggregate's \
                 members included), and no ArgumentAssignment fixes it, \
                 and XTCE doesn't say whether it is then sent as zero or \
                 the command can't be sent (undefined 37)",
                lc.get(&self.recs).key
            ),
        ) else {
            return;
        };
        self.refuse_node(n, &e, &format!("base meta-command {key}"));
    }

    /// Marks each argument a packet holds as starting, in the generated
    /// code, with zero, or empty, in every part the document gives no
    /// starting value, as `--resolve-open argument-no-value:zero` reads
    /// undefined 37 (see [`Local::zero_fill`]).
    ///
    /// # Arguments
    ///
    /// * `n` - The node; one that isn't a meta-command is left alone.
    fn zero_fill_arguments(&mut self, n: &Shared<Node>) {
        if n.get(&self.recs).kind != "tc" {
            return;
        }
        let items = walk(&n.packet_items(&self.recs), true, &self.recs);
        for it in items {
            let Item::Value(v) = it else { continue };
            if self.is_argument(&v.local.get(&self.recs).key) {
                v.local.get_mut(&mut self.recs).zero_fill = true;
            }
        }
    }

    /// Rejects, as `--resolve-open assignment-initial:reject` asks, a
    /// meta-command whose BaseMetaCommand's ArgumentAssignment gives an
    /// argument a value other than the one the argument starts with, its
    /// own initialValue or its type's (undefined 37): the readings differ
    /// there, the codec refusing to send the initialValue against the
    /// assignment, or the assignment fixing the value. The meta-command
    /// fails, and so does each one derived from it; one whose
    /// assignment agrees with the initialValue is left alone.
    ///
    /// # Arguments
    ///
    /// * `n` - The node; one that isn't a meta-command, has no
    ///         assignments or is already refused is left alone.
    fn reject_assignment_initial(&mut self, n: &Shared<Node>) {
        let nb = n.get(&self.recs);
        if nb.kind != "tc" || nb.error.is_some() {
            return;
        }
        let Some(a) = self.node_assign.get(&n.index()) else {
            return;
        };
        // Each assignment once, by the criterion it makes.
        // An assignment to parts of an argument makes a comparison for
        // each element and member, each with its path.
        let found = a.assigned.iter().find_map(|asg| {
            let t = a.gate.get(&asg.akey).or_else(|| a.own.get(&asg.akey))?;
            t.all_criteria(&self.recs).into_iter().find_map(|c| {
                let c = c.get(&self.recs);
                let want = c.value.as_ref()?;
                let l = c.local.get(&self.recs);
                let start = start_at(l.vt(), l.initial.as_ref(), &c.path)?;
                (!same_lit(&start, want))
                    .then(|| (l.key.clone(), brief_lit(&start), c.text.clone()))
            })
        });
        let Some((akey, start, text)) = found else {
            return;
        };
        let key = nb.key.clone();
        let Err(e) = crate::resolve::rejected::<()>(
            "assignment-initial",
            &format!("meta-command {key}"),
            &format!(
                "argument {akey} starts with its initialValue, {start}, \
                 but meta-command {key}'s ArgumentAssignment gives it \
                 another value ({text}), and XTCE doesn't say whether the \
                 assignment fixes the value, the initialValue being only \
                 where it starts, or the two disagree (undefined 37)"
            ),
        ) else {
            return;
        };
        self.refuse_node(n, &e, &format!("base meta-command {key}"));
    }

    /// Rejects, as `--resolve-open absent-initial:reject` asks, a
    /// packet that holds a parameter with a starting value -- its own
    /// initialValue, its type's, or its members' or elements' -- in an
    /// entry the packet may leave out: one with an IncludeCondition, in a
    /// container included under one, or an alternative an indirect entry
    /// may not choose. The readings of undefined 37 differ there: the
    /// packet gives such a parameter no value, or its initialValue. The
    /// packet fails, and so does each one derived from it.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet; one already refused is left alone.
    fn reject_absent_initial(&mut self, n: &Shared<Node>) {
        if n.get(&self.recs).error.is_some() {
            return;
        }
        let items = walk(&n.packet_items(&self.recs), true, &self.recs);
        let found = items.into_iter().find_map(|it| {
            let Item::Value(v) = it else {
                return None;
            };
            let l = v.local.get(&self.recs);
            let argument = self.is_argument(&l.key);
            let starts =
                l.initial.is_some() || super::fit::starting(l.vt()).is_some();
            (l.optional && !argument && starts).then(|| l.key.clone())
        });
        let Some(key) = found else {
            return;
        };
        let nb = n.get(&self.recs);
        let what = if nb.kind == "tm" {
            "container"
        } else {
            "meta-command"
        };
        let node = nb.key.clone();
        let Err(e) = crate::resolve::rejected::<()>(
            "absent-initial",
            &format!("{what} {node}"),
            &format!(
                "it holds parameter {key}, which has an initialValue, in \
                 an entry a packet may leave out, such as one whose \
                 IncludeCondition doesn't hold, and XTCE doesn't say \
                 whether a packet that leaves it out gives it no value or \
                 its initialValue (undefined 37)"
            ),
        ) else {
            return;
        };
        self.refuse_node(n, &e, &format!("base {what} {node}"));
    }

    /// Refuses a packet whose value an argument assignment fixes in a
    /// conditional or repeated copy of an included container, as
    /// `--resolve-open included-assignment:reject` does (undefined 39):
    /// the readings differ there.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet; one already refused, or abstract, is left.
    fn reject_included_assignment(&mut self, n: &Shared<Node>) {
        let nb = n.get(&self.recs);
        if nb.error.is_some() || nb.abstract_ {
            return;
        }
        let all = walk(&n.all_items(&self.recs), false, &self.recs);
        let optional = all.iter().any(|it| match it {
            Item::Require(r) if r.fixes => r.criteria.iter().any(|c| {
                matches!(c, Term::Criterion(c)
                    if c.get(&self.recs).local.get(&self.recs).optional)
            }),
            _ => false,
        });
        if !optional {
            return;
        }
        let key = n.get(&self.recs).key.clone();
        let what = if n.get(&self.recs).kind == "tm" {
            "container"
        } else {
            "meta-command"
        };
        let Err(e) = crate::resolve::rejected::<()>(
            "included-assignment",
            &format!("{what} {key}"),
            INCLUDED_ASSIGNMENT,
        ) else {
            return;
        };
        self.refuse_node(n, &e, &format!("base {what} {key}"));
    }

    /// Refuses, under `--resolve-open derived-match:reject`, each
    /// container or meta-command derived from a packet whose criteria may
    /// hold together with those of one before it, derived from the same
    /// packet (undefined 24 and 36): the readings take the first, or fail
    /// when both hold. Criteria are known to exclude each other as
    /// [`Compiler::exclusive_in`] says; one with no criteria excludes none.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet whose derived ones are compared; one refused is
    ///         left.
    fn reject_derived_overlap(&mut self, n: &Shared<Node>) {
        if n.get(&self.recs).error.is_some() {
            return;
        }
        let kids: Vec<Shared<Node>> = n
            .get(&self.recs)
            .children
            .iter()
            .filter(|c| {
                let c = c.get(&self.recs);
                c.error.is_none() && !c.message
            })
            .copied()
            .collect();
        let what = if n.get(&self.recs).kind == "tm" {
            "container"
        } else {
            "meta-command"
        };
        let mut kept: Vec<Shared<Node>> = Vec::new();
        for k in kids {
            let earlier = kept.iter().find(|e| {
                let (a, b) = (e.get(&self.recs), k.get(&self.recs));
                !self.exclusive_in(&a.criteria, Some(e), &b.criteria, Some(&k))
            });
            let Some(e) = earlier else {
                kept.push(k);
                continue;
            };
            let (key, ekey) =
                (k.get(&self.recs).key.clone(), e.get(&self.recs).key.clone());
            let base = n.get(&self.recs).key.clone();
            let Err(err) = crate::resolve::rejected::<()>(
                "derived-match",
                &format!("{what} {key}"),
                &format!(
                    "it and {what} {ekey}, both derived from {base}, may \
                     both match a packet, and XTCE doesn't say which that \
                     packet is then (undefined {}); tcs-xtce takes two \
                     sets of criteria as never both holding only where \
                     they compare one value with constants that no value \
                     can meet together, such as X == 1 and X == 2, X > 10 \
                     and X <= 10, or ranges that don't overlap, an entry of \
                     each at the same place with the same type counting as \
                     one value",
                    if what == "container" { 24 } else { 36 }
                ),
            ) else {
                return;
            };
            self.refuse_node(&k, &err, &format!("base {what} {key}"));
        }
    }

    /// Reads a container that isn't abstract and that others derive from,
    /// as `--resolve-open non-abstract-base` says (ambiguous 24): refused
    /// under `reject`, with every container derived from it; under
    /// `derived` left as it is, a packet that a derived container's
    /// criteria match being that container; and under `base` the packet
    /// whenever its own criteria hold, its derived containers never tried
    /// in decoding, though they are still encoded; and under `both` left
    /// as under `derived`, the run-time codec also naming the base as a
    /// container the packet is (`Mission::also`).
    ///
    /// # Arguments
    ///
    /// * `n` - The node, a container or a meta-command.
    fn non_abstract_base(&mut self, n: &Shared<Node>) {
        let node = n.get(&self.recs);
        // One the document marks abstract is never a concrete base, even
        // where abstract-packet:pack makes it a packet (contradictory 61).
        if node.kind != "tm" || node.declared_abstract() || node.error.is_some()
        {
            return;
        }
        let derived: Vec<String> = node
            .children
            .iter()
            .map(|c| c.get(&self.recs))
            .filter(|c| !c.message)
            .map(|c| c.key.clone())
            .collect();
        let Some(first) = derived.first() else {
            return;
        };
        let key = node.key.clone();
        match self.resolve.get("non-abstract-base") {
            "derived" | "both" => {}
            "base" => {
                let recs = &self.recs;
                let kids: Vec<Shared<Node>> = n
                    .get(recs)
                    .children
                    .iter()
                    .filter(|c| c.get(recs).message)
                    .copied()
                    .collect();
                n.get_mut(&mut self.recs).children = kids;
            }
            _ => {
                let Err(err) = crate::resolve::rejected::<()>(
                    "non-abstract-base",
                    &format!("container {key}"),
                    &format!(
                        "it isn't abstract, and container {first} derives \
                         from it, so a packet that {first}'s criteria match \
                         may be either, and XTCE doesn't say which \
                         (ambiguous 24); make {key} abstract"
                    ),
                ) else {
                    return;
                };
                self.refuse_node(n, &err, &format!("base container {key}"));
            }
        }
    }

    /// Refuses what a packet's layout would refuse in an abstract
    /// container that nothing derives from or includes, and in an
    /// abstract meta-command that nothing derives from, which no packet
    /// lays out: their content is refused as an unused definition's is.
    fn check_unused_abstract(&mut self) {
        for n in self.order.clone() {
            let nb = n.get(&self.recs);
            if !nb.abstract_
                || nb.error.is_some()
                || !nb.children.is_empty()
                || self
                    .reached
                    .get(&Checked::Container)
                    .is_some_and(|s| s.contains(&super::unqname(&nb.key)))
            {
                continue;
            }
            let what = if nb.kind == "tm" {
                "container"
            } else {
                "meta-command"
            };
            let where_ = format!("{what} {}", nb.key);
            if let Err(e) = self.layout_refusals(&n, &where_) {
                let base = format!("base {where_}");
                match e {
                    Error::Invalid(_) => {
                        let _ = self.node_failed(&n, e);
                    }
                    e => {
                        self.layout_refused.insert(n.index());
                        self.refuse_node(&n, &e, &base);
                    }
                }
            }
        }
    }

    /// Marks a packet refused as unsupported, and every packet derived
    /// from it, so that it is listed with what isn't supported, or left
    /// out under `skip_unsupported`.
    ///
    /// # Arguments
    ///
    /// * `n`    - The packet.
    /// * `e`    - Why it is refused.
    /// * `base` - The packet as its derived packets' message names it,
    ///            such as `base meta-command /Sat/Cmd`.
    fn refuse_node(&mut self, n: &Shared<Node>, e: &Error, base: &str) {
        n.get_mut(&mut self.recs).error = Some(e.marked());
        let why = format!("{base} is not supported");
        for d in n.descendants(&self.recs) {
            let db = d.get_mut(&mut self.recs);
            if db.error.is_none() {
                db.error = Some(why.clone());
            }
        }
    }

    /// Finds the values a packet's inheritance fixes: those its criteria
    /// compare with `==` with a constant, and those an included
    /// meta-command's argument assignments fix, as
    /// `--resolve-open included-assignment` reads them.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Returns
    ///
    /// Each value fixed, with its value.
    fn fixed_of(&self, n: &Shared<Node>) -> Dict<Shared<Local>, Lit> {
        let mut fixed: Dict<Shared<Local>, Lit> = Dict::default();
        let has = |f: &Dict<Shared<Local>, Lit>, l: &Shared<Local>| {
            f.0.iter().any(|e| e.0.same(l))
        };
        for c in n.all_criteria(&self.recs) {
            // An assignment to every part of an argument fixes it whole.
            if let Term::AllOf(a) = &c {
                if self.part_assignments.contains(&a.index()) {
                    if let Some((l, v)) = self.parts_fixed(&c) {
                        if !has(&fixed, &l) {
                            fixed.0.push((l, v));
                        }
                    }
                }
            }
            if let Term::Criterion(c) = c {
                let c = c.get(&self.recs);
                // A raw value fixes nothing the packet holds.
                // Nor does one on a checksum field, which encoding
                // computes, or one whose value is read in its place where
                // the packet leaves it out, as which one it is depends on
                // what the packet holds.
                let fixes = c.op == "=="
                    && c.path.is_empty()
                    && c.other.is_none()
                    && !c.raw
                    && !c.picks()
                    && !c.local.get(&self.recs).computed();
                if fixes && !has(&fixed, &c.local) {
                    fixed.0.push((c.local, c.value.clone().unwrap()));
                }
            }
        }
        // An included meta-command's argument assignments, unless inside a
        // Cond (which walk would splice in), as included-assignment:checked
        // has it; with included-assignment:fixed, those inside one too,
        // which encoding writes only when its condition holds.
        let conds = self.resolve.is("included-assignment", "fixed");
        let items = if conds {
            walk(&n.all_items(&self.recs), false, &self.recs)
        } else {
            n.all_items(&self.recs)
        };
        for it in items {
            if let Item::Require(r) = it {
                if r.fixes {
                    for c in &r.criteria {
                        // An assignment to every part of an argument.
                        if let Some((lc, v)) = self.parts_fixed(c) {
                            let l = lc.get(&self.recs);
                            if !has(&fixed, &lc)
                                && (conds || !l.optional)
                                && !l.computed()
                            {
                                fixed.0.push((lc, v));
                            }
                        }
                        if let Term::Criterion(c) = c {
                            let c = c.get(&self.recs);
                            let l = c.local.get(&self.recs);
                            if !has(&fixed, &c.local)
                                && (conds || !l.optional)
                                && !l.computed()
                            {
                                fixed
                                    .0
                                    .push((c.local, c.value.clone().unwrap()));
                            }
                        }
                    }
                }
            }
        }
        fixed
    }

    /// Gives the value that an argument assignment to every part of an
    /// argument fixes: an AllOf of an `==` comparison of each element and
    /// member of one value with a constant.
    ///
    /// # Arguments
    ///
    /// * `t` - The assignment's criterion.
    ///
    /// # Returns
    ///
    /// The value and what it is fixed at; `None` for any other term, or
    /// one that leaves a part out, or a checksum's, which encoding
    /// computes.
    fn parts_fixed(&self, t: &Term) -> Option<(Shared<Local>, Lit)> {
        let Term::AllOf(_) = t else {
            return None;
        };
        let all = t.all_criteria(&self.recs);
        let first = all.first()?.get(&self.recs).local;
        let mut leaves = Vec::with_capacity(all.len());
        for c in &all {
            let c = c.get(&self.recs);
            if c.op != "=="
                || c.path.is_empty()
                || c.other.is_some()
                || c.raw
                || !c.local.same(&first)
            {
                return None;
            }
            leaves.push((c.path.clone(), c.value.clone()?));
        }
        let l = first.get(&self.recs);
        if l.computed() {
            return None;
        }
        let v = super::commands::compose(l.vt(), &leaves, 0)?;
        Some((first, v))
    }

    /// Completes a concrete packet: the values its inheritance fixes, the
    /// sizes derived from others, its fields and their names, its largest
    /// size and the hooks it calls.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    fn finish(&mut self, n: &Shared<Node>) {
        let fixed = self.fixed_of(n);
        n.get_mut(&mut self.recs).fixed = fixed;
        let derived = derived_sizes(n, &self.recs);
        n.get_mut(&mut self.recs).derived = derived;
        let all = n.packet_items(&self.recs);
        let mut values = set_values(n, &self.recs);
        // The arguments the program gives that no entry places, which a
        // condition compares (undefined 171): its own and its bases', but
        // those an ArgumentAssignment fixes.
        for lc in n.never_held(&self.recs) {
            let fixed = n.get(&self.recs).fixed.contains_key(&lc);
            if !fixed && !values.iter().any(|v| v.same(&lc)) {
                values.push(lc);
            }
        }
        // The values an IndirectParameterRefEntry can select are named
        // last, so the packet's own keep their names.
        let chosen = chosen_locals(&all, &self.recs);
        let mut names = Namer::default();
        let mut idents: Vec<(Shared<Local>, String)> = Vec::new();
        let mut name_them =
            |pick: bool, idents: &mut Vec<(Shared<Local>, String)>| {
                for lc in &values {
                    if holds(&chosen, lc) == pick {
                        let id =
                            names.take(&[&snake(&lc.get(&self.recs).name)]);
                        match idents.iter_mut().find(|e| e.0.same(lc)) {
                            Some(e) => e.1 = id,
                            None => idents.push((*lc, id)),
                        }
                    }
                }
            };
        name_them(false, &mut idents);
        name_them(true, &mut idents);
        let fields: Vec<(String, Shared<Local>)> = values
            .iter()
            .map(|lc| {
                let id =
                    idents.iter().find(|e| e.0.same(lc)).unwrap().1.clone();
                (id, *lc)
            })
            .collect();
        n.get_mut(&mut self.recs).fields = fields;
        // A late check puts the container's bytes after the packet's, and
        // what the transform makes of them after those.
        let late: i64 = n
            .get(&self.recs)
            .checks
            .iter()
            .filter_map(|c| c.get(&self.recs).late)
            .map(|t| t.get(&self.recs).cap + t.get(&self.recs).out_cap)
            .max()
            .unwrap_or(0);
        n.get_mut(&mut self.recs).max_bytes =
            (max_bits(&all, &self.recs) + 7).div_euclid(8) + late;
        let mut hooks = terms_hooks(&n.all_criteria(&self.recs), &self.recs);
        let mut more = items_hooks(&all, &self.recs);
        more.extend(checks_hooks(&n.get(&self.recs).checks, &self.recs));
        add_hooks(&mut hooks, more);
        n.get_mut(&mut self.recs).hooks = hooks;
    }

    /// Fits the initialValues of a packet's values whose size or count
    /// another value gives to the values the packet's others start with,
    /// as `--resolve-open initial-binary-size:current` and
    /// `initial-array-count:current` read them (see [`super::fit`]); one
    /// whose size or count encoding computes from its length stays whole.
    /// A fixed-size array whose elements vary starts with its elements'
    /// initial values, fitted, where fitting changes them.
    /// A value repeated as many times as another value gives starts with
    /// that many copies of its initialValue, under `--resolve-open
    /// repeat-initial:each` (see [`crate::model::Local::fill`]).
    ///
    /// # Arguments
    ///
    /// * `n` - The packet, finished.
    ///
    /// # Errors
    ///
    /// As [`super::fit::fit`]'s; Unsupported, if packets that share a
    /// value fit its initialValue differently.
    fn fit_initials(&mut self, n: &Shared<Node>) -> Result<()> {
        let nkey = n.get(&self.recs).key.clone();
        for it in walk(&n.all_items(&self.recs), true, &self.recs) {
            let Item::Value(v) = it else { continue };
            let lc = v.local;
            let vt = lc.get(&self.recs).vt().clone();
            if !super::fit::varies(&vt) {
                continue;
            }
            let l = lc.get(&self.recs);
            let read = match self.fitted.get(&lc.index()) {
                Some(f) => f.0.clone(),
                None => match l.initial.clone() {
                    Some(r) => r,
                    None => match super::fit::starting(&vt) {
                        Some(r) => r,
                        None => continue,
                    },
                },
            };
            let what = if l.key.contains('#') {
                "argument"
            } else {
                "parameter"
            };
            let here = format!("{nkey}: {what} {}'s initialValue", l.key);
            let nb = n.get(&self.recs);
            let whole = nb.derived.0.iter().any(|e| e.1 .0.same(&lc));
            let src = super::fit::InPacket {
                recs: &self.recs,
                fixed: &nb.fixed,
                derived: &nb.derived,
                value: lc,
                pad: self.resolve.is(super::fit::SHORT_ISSUE, "pad"),
            };
            let fill = l.fill.clone();
            let got = super::fit::fit(&vt, &read, whole, &fill, &src, &here)?;
            if let Some((_, first, by)) = self.fitted.get(&lc.index()) {
                if *first != got {
                    return unsupported(format!(
                        "{here}: packets {by} and {nkey} share the value, and \
                         fit its initialValue to different sizes, as one \
                         computes its size or count from its length and the \
                         other from another value's initialValue: give the \
                         initialValue the size both give it"
                    ));
                }
                continue;
            }
            self.fitted
                .insert(lc.index(), (read.clone(), got.clone(), nkey.clone()));
            // A value fitting leaves as it was is left as it was read, so
            // that the generated code doesn't change for it.
            let l = lc.get_mut(&mut self.recs);
            if l.initial.is_some() || got != read {
                l.initial = Some(got);
            }
        }
        Ok(())
    }

    /// Adds the values of a packet with alarms to its `alarms`: its fields,
    /// and the members and elements inside them, their criteria bound to
    /// its values. A context that can't be evaluated is dropped (see
    /// `terms_or_drop`), as is an alarm whose conditions or CustomAlarm
    /// inputs can't be, one in arrays nested more than
    /// [`MAX_ALARM_RANK`] deep, one with change ranges inside an array,
    /// and a context, condition or input of a member's or element's alarm
    /// that reads the field it is in.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Errors
    ///
    /// Cycle, if compiling a criterion finds a loop.
    fn bind_alarms(&mut self, n: &Shared<Node>) -> Result<()> {
        let field_list: Vec<(String, Shared<Local>)> =
            n.get(&self.recs).fields.clone();
        let known = self.known(n);
        let scope = n.scope(&self.recs);
        let nkey = n.get(&self.recs).key.clone();
        // A value its inheritance fixes has an alarm too, of that value.
        let mut names =
            Namer::with_reserved(field_list.iter().map(|f| f.0.as_str()));
        let mut all = field_list.clone();
        let fixed_locals: Vec<Shared<Local>> =
            n.get(&self.recs).fixed.0.iter().map(|f| f.0).collect();
        for lc in fixed_locals {
            let kind = lc.get(&self.recs).vt().clone().kind.clone();
            if matches!(kind.as_str(), "int" | "float" | "enum" | "bool") {
                let id = names.take(&[&snake(&lc.get(&self.recs).name)]);
                all.push((id, lc));
            }
        }
        // The names of the methods of members' and elements' alarms.
        let mut site_names =
            Namer::with_reserved(all.iter().map(|f| f.0.as_str()));
        for (name, lc) in all {
            let vt = lc.get(&self.recs).vt().clone();
            let lname = lc.get(&self.recs).name.clone();
            let mut found = Vec::new();
            let top = Found {
                steps: Vec::new(),
                pattern: name.clone(),
                xtce: lname.clone(),
                rank: 0,
                room: 1,
                wide: false,
                alarm: None,
            };
            find_sites(&vt, top, &mut found);
            for f in found {
                let Some(a) = f.alarm.clone() else { continue };
                if a.command {
                    if let Some(e) = self.command_alarm_refusal(n, &f.xtce) {
                        self.drop_failed(n, e)?;
                        continue;
                    }
                }
                let what = format!("{nkey}: alarm of {}", f.xtce);
                if !a.note.is_empty() {
                    self.drop_criteria(n, format!("{what}: {}", a.note));
                    continue;
                }
                if f.rank > MAX_ALARM_RANK as i64 {
                    self.drop_criteria(
                        n,
                        format!(
                            "{what}: in arrays of more than {MAX_ALARM_RANK} \
                             dimensions"
                        ),
                    );
                    continue;
                }
                if f.wide {
                    self.drop_criteria(
                        n,
                        format!("{what}: array indices past 32 bits"),
                    );
                    continue;
                }
                let prefix = array_prefix(&vt, &f.steps);
                let in_array = f.steps.contains(&SiteStep::Elements);
                if in_array && a.history() != 0 {
                    self.drop_criteria(
                        n,
                        format!("{what}: change ranges on an array"),
                    );
                    continue;
                }
                let own = Own {
                    local: &lc,
                    array: prefix.as_deref(),
                };
                let bound = self.bind_alarm(n, &a, own, &scope, &known, &what);
                let mut alarm = match bound {
                    Ok(b) => b,
                    // Conditions or CustomAlarm inputs it can't evaluate;
                    // an issue goes on `invalid` too.
                    Err(e) => {
                        self.drop_failed(n, e)?;
                        continue;
                    }
                };
                let key = lc.get(&self.recs).key.clone();
                alarm.key = format!("{key}{}", &f.xtce[lname.len()..]);
                // A field's own value, or its elements: its one site.
                let own_value =
                    f.steps.iter().all(|s| *s == SiteStep::Elements);
                let site = if own_value {
                    name.clone()
                } else {
                    let plain = f.pattern.replace("[]", "").replace('.', "_");
                    site_names.take(&[&plain])
                };
                n.get_mut(&mut self.recs).alarms.push(AlarmSite {
                    name: site,
                    local: lc,
                    steps: f.steps,
                    pattern: f.pattern,
                    xtce: f.xtce,
                    rank: f.rank,
                    room: f.room,
                    alarm,
                    mute_invalid: !self
                        .resolve
                        .is("validity-effect", "mark-only"),
                });
            }
        }
        Ok(())
    }

    /// Refuses, as `--resolve-open command-alarm-check:reject` asks, the
    /// alarm of a value of a container or meta-command of CommandMetaData
    /// whose type, one a CommandMetaData defines, has the alarm: the
    /// application sets that value to pack it, and XTCE doesn't say
    /// whether the alarm of a value set, rather than decoded, is checked
    /// (undefined 153). The caller drops the alarm, so that parsing
    /// refuses the document unless `skip_unsupported` is set.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `value` - The value's name from XTCE names, such as `Cmd.Level`.
    ///
    /// # Returns
    ///
    /// The refusal; `None` for a packet outside CommandMetaData, whose
    /// values only decoding gives, or under another reading.
    fn command_alarm_refusal(
        &self,
        n: &Shared<Node>,
        value: &str,
    ) -> Option<Error> {
        let nb = n.get(&self.recs);
        if !nb.in_command_metadata
            || !self.resolve.is("command-alarm-check", "reject")
        {
            return None;
        }
        let what = if nb.kind == "tm" {
            "container"
        } else {
            "meta-command"
        };
        crate::resolve::rejected::<()>(
            "command-alarm-check",
            &format!("{what} {}", nb.key),
            &format!(
                "the application sets {value}, whose type is a parameter \
                 type of CommandMetaData with an alarm, to pack it, and \
                 XTCE doesn't say whether the alarm of a value set rather \
                 than decoded is checked (undefined 153)"
            ),
        )
        .err()
    }

    /// Binds an alarm to a packet's values.
    ///
    /// # Arguments
    ///
    /// * `n`      - The packet.
    /// * `a`      - The alarm, of its value's type.
    /// * `own`    - The field the value is in.
    /// * `scope`  - The values its references may name.
    /// * `known`  - The values of the packet criteria may read.
    /// * `where_` - Names the alarm, for messages.
    ///
    /// # Returns
    ///
    /// The alarm, bound, without the contexts that were dropped.
    ///
    /// # Errors
    ///
    /// Unsupported, for conditions or CustomAlarm inputs that can't be
    /// evaluated or that read the field a member's or element's alarm is
    /// in; Cycle, if compiling a criterion finds a loop.
    #[allow(clippy::too_many_arguments)] // the alarm and its packet's values
    fn bind_alarm(
        &mut self,
        n: &Shared<Node>,
        a: &Alarm,
        own: Own<'_>,
        scope: &[Shared<Local>],
        known: &[Shared<Local>],
        where_: &str,
    ) -> Result<Alarm> {
        let default = match &a.default {
            Some(d) => Some(self.bound_def(d, a, own, scope, known, where_)?),
            None => None,
        };
        let mut contexts = Vec::new();
        for (i, (mc, d)) in a.contexts.iter().enumerate() {
            let w = format!("{where_}: context {}", i + 1);
            let terms = match mc {
                AlarmContext::Unbound(e) => {
                    match self.terms_or_drop(
                        n,
                        CritRef::context(&e.value),
                        &a.path,
                        scope,
                        &w,
                        judged(NoValueCtx::Context, own.local, &self.recs),
                    )? {
                        Some(t) => t,
                        None => continue,
                    }
                }
                AlarmContext::Bound(t) => t.clone(),
            };
            if let Some(why) = self.same_instance(&terms, own, &w) {
                self.drop_criteria(n, why);
                continue;
            }
            self.reject_reevaluation(&terms, own.local, "an alarm", &w)?;
            let d = self.bound_def(d, a, own, scope, known, where_)?;
            contexts.push((AlarmContext::Bound(terms), d));
        }
        if self.resolve.is("context-alarms", "reject") {
            self.reject_context_alarms(&contexts, default.is_some(), where_)?;
        }
        if default.is_none() && self.resolve.is("context-none-active", "reject")
        {
            self.reject_unmatched(&contexts, where_)?;
        }
        Ok(Alarm {
            path: a.path.clone(),
            default,
            contexts,
            note: String::new(),
            key: String::new(),
            command: a.command,
        })
    }

    /// Refuses, under `--resolve-open context-none-active:reject`, an
    /// alarm with no DefaultAlarm whose contexts' criteria may all fail to
    /// hold, where XTCE doesn't say whether the value then has the level
    /// normal or no level (incomplete 42). The contexts are known always
    /// to match only as `always_matches` finds them; an alarm with no
    /// contexts left has no definition at all, and is let through.
    ///
    /// # Arguments
    ///
    /// * `contexts` - The alarm's contexts, bound.
    /// * `where_`   - Names the alarm, for messages.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the flag, for an alarm the readings differ on.
    fn reject_unmatched(
        &self,
        contexts: &[(AlarmContext, AlarmDef)],
        where_: &str,
    ) -> Result<()> {
        let terms: Vec<&[Term]> = contexts
            .iter()
            .filter_map(|(c, _)| match c {
                AlarmContext::Bound(t) => Some(t.as_slice()),
                AlarmContext::Unbound(_) => None,
            })
            .collect();
        if contexts.is_empty() || self.always_matches(&terms) {
            return Ok(());
        }
        crate::resolve::rejected(
            "context-none-active",
            where_,
            "it has context alarms and no DefaultAlarm, and none of the \
             contexts' criteria may hold: XTCE doesn't say whether the \
             value then has the level normal or no level at all \
             (incomplete 42); give a DefaultAlarm, or contexts that compare \
             one value with a constant by == and by !=",
        )
    }

    /// Refuses, under `--resolve-open context-alarms:reject`, an alarm
    /// whose level the readings of contradictory 82 may give differently:
    /// one with two contexts whose criteria may hold at once, which
    /// `first-active` and `most-severe` read differently, or one with a
    /// context and a DefaultAlarm, which `fall-through` reads differently
    /// from both when the context's criteria hold and it raises nothing.
    /// Two contexts can't both hold where each compares the same value
    /// with a constant by `==`, the constants differing, or one by `==`
    /// and the other by `!=` with the same constant; any others may. A
    /// disabled context whose criteria hold ends the search with no alarm
    /// under every reading, so it differs neither from a DefaultAlarm
    /// nor from a context after it.
    ///
    /// # Arguments
    ///
    /// * `contexts`    - The alarm's contexts, bound.
    /// * `has_default` - Whether it has a DefaultAlarm.
    /// * `where_`      - Names the alarm, for messages.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the flag, for an alarm the readings differ on.
    fn reject_context_alarms(
        &self,
        contexts: &[(AlarmContext, AlarmDef)],
        has_default: bool,
        where_: &str,
    ) -> Result<()> {
        let terms: Vec<(&[Term], bool)> = contexts
            .iter()
            .filter_map(|(c, d)| match c {
                AlarmContext::Bound(t) => Some((t.as_slice(), d.disabled)),
                AlarmContext::Unbound(_) => None,
            })
            .collect();
        if terms.iter().any(|(_, off)| !off) && has_default {
            return crate::resolve::rejected(
                "context-alarms",
                where_,
                "it has a ContextAlarm and a DefaultAlarm, and when the \
                 context's criteria hold and its own alarm finds nothing \
                 wrong, one reading uses the context alone and another goes \
                 on to the default (contradictory 82)",
            );
        }
        for (i, (a, a_off)) in terms.iter().enumerate() {
            for (j, (b, _)) in terms.iter().enumerate().skip(i + 1) {
                if !a_off && !self.exclusive(a, b) {
                    return crate::resolve::rejected(
                        "context-alarms",
                        where_,
                        &format!(
                            "the criteria of its context alarms {} and {} \
                             may hold at once, and one reading uses the \
                             first, another the most severe level of both, \
                             and another goes on to the next when the first \
                             finds nothing wrong (contradictory 82); \
                             tcs-xtce takes criteria as never holding at \
                             once only where they compare one parameter \
                             with constants that no value can meet \
                             together, such as X == 1 and X == 2, or X > 10 \
                             and X <= 10",
                            i + 1,
                            j + 1
                        ),
                    );
                }
            }
        }
        Ok(())
    }

    /// Refuses, under `--resolve-open alarm-reevaluation:reject`
    /// (incomplete 17), criteria of an alarm or a ValidityCondition that
    /// read another parameter which some packet holds without the value
    /// judged: there, judging them again on each update of a parameter
    /// they name would judge them where the value isn't, which judging
    /// them on the value's own updates, with its own packet's values,
    /// doesn't. The user ruled on 2026-12-22 (Q186) that the point takes
    /// in a ValidityCondition.
    ///
    /// # Arguments
    ///
    /// * `terms`  - The criteria, bound.
    /// * `own`    - The field the value judged is in.
    /// * `of`     - What the criteria are of, `an alarm` or
    ///              `a ValidityCondition`, for messages.
    /// * `where_` - Names the criteria, for messages.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the flag and the parameter.
    fn reject_reevaluation(
        &self,
        terms: &[Term],
        own: &Shared<Local>,
        of: &str,
        where_: &str,
    ) -> Result<()> {
        if !self.resolve.is("alarm-reevaluation", "reject") {
            return Ok(());
        }
        let mine = own.get(&self.recs).key.clone();
        for t in terms {
            for l in t.locals(&self.recs) {
                let other = l.get(&self.recs).key.clone();
                if self.apart(&other, &mine) {
                    return reevaluation_refused(
                        where_,
                        &l.get(&self.recs).name,
                        &own.get(&self.recs).name,
                        of,
                    );
                }
            }
        }
        Ok(())
    }

    /// Refuses, under `--resolve-open alarm-reevaluation:reject`
    /// (incomplete 17), the ValidityCondition of a parameter that no
    /// telemetry packet holds where it reads another parameter that a
    /// packet holds. [`Self::reject_reevaluation`] judges the conditions
    /// of the parameters packets hold, as each packet is bound, and so
    /// never meets these. Such a parameter's value is one set, or its
    /// initialValue (Q480), and whether its condition is judged again
    /// when a packet brings the parameter it reads is the same question.
    /// Under `validity-without-packet:never` such a condition is never
    /// judged, and so the question doesn't arise (the user, 2026-12-30,
    /// Q-vwp-2): nothing is refused here. It is reached so only under
    /// `on-set` and `on-set-and-initial`, which judge the condition but
    /// aren't built yet; `reject` refuses the parameter before it.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the flag and the parameter read.
    pub(crate) fn reject_unheld_reevaluation(&self) -> Result<()> {
        if !self.resolve.is("alarm-reevaluation", "reject")
            || self.resolve.is("validity-without-packet", "never")
        {
            return Ok(());
        }
        for key in self.params.keys() {
            let mine = qname(key);
            if self.packet_values.iter().any(|p| p.contains(&mine)) {
                continue;
            }
            let Some((ppath, mc)) = self.validity_condition(&mine) else {
                continue;
            };
            let own = self.params.get(key).map(|(_, p)| p.name.as_str());
            let own = own.unwrap_or(&mine);
            for r in match_refs(mc) {
                // A reference that names nothing is refused where the
                // document's references are checked.
                let Ok((rkey, _)) = self.param_ref(&r.name, &ppath) else {
                    continue;
                };
                if self.apart(&qname(&rkey), &mine) {
                    return reevaluation_refused(
                        &format!("validity condition of {own}"),
                        &r.name,
                        own,
                        "a ValidityCondition",
                    );
                }
            }
        }
        Ok(())
    }

    /// Says whether a parameter comes in a telemetry packet without
    /// another, the question `--resolve-open alarm-reevaluation`
    /// (incomplete 17) asks of a parameter that an alarm or a
    /// ValidityCondition reads and the parameter judged.
    ///
    /// # Arguments
    ///
    /// * `other` - The key of the parameter read, as a Local gives it.
    /// * `mine`  - The key of the parameter judged.
    ///
    /// # Returns
    ///
    /// Whether some packet holds `other` and not `mine`; false where they
    /// are one parameter.
    pub(crate) fn apart(&self, other: &str, mine: &str) -> bool {
        other != mine
            && self
                .packet_values
                .iter()
                .any(|p| p.contains(other) && !p.contains(mine))
    }

    /// Finds whether criteria of an element's alarm, or of a member's of
    /// an element, read the array the value is in through an index, which
    /// XTCE gives no meaning relative to the value ("the same index"):
    /// such references are refused as unsupported. A path to one member,
    /// a sibling of the value's included, through no such array names
    /// exactly one value and is evaluated as any other.
    ///
    /// # Arguments
    ///
    /// * `terms`  - The criteria.
    /// * `own`    - The field the value is in.
    /// * `where_` - Names the criteria, for messages.
    ///
    /// # Returns
    ///
    /// Why they are refused, or `None` if they aren't.
    fn same_instance(
        &self,
        terms: &[Term],
        own: Own<'_>,
        where_: &str,
    ) -> Option<String> {
        let reads = terms
            .iter()
            .flat_map(|t| t.reads(&self.recs))
            .any(|(l, p)| own.same_instance(&l, &p));
        reads.then(|| self.same_instance_why(where_, own.local))
    }

    /// Says why an alarm inside an array is refused for reading an element
    /// of that array, as `--resolve-open alarm-own-array:reject` says
    /// (undefined 82).
    ///
    /// # Arguments
    ///
    /// * `where_` - Names what reads it, for messages.
    /// * `field`  - The field.
    ///
    /// # Returns
    ///
    /// The reason, naming the issue.
    fn same_instance_why(&self, where_: &str, field: &Shared<Local>) -> String {
        crate::resolve::rejection(
            "alarm-own-array",
            where_,
            &format!(
                "it reads an element of {}'s array that the value is in, \
                 by index, and XTCE doesn't say whether that means the \
                 element at that index or the value's own, nor when one \
                 decoded after the value is read (undefined 82)",
                field.get(&self.recs).name
            ),
        )
    }

    /// Lists the values of a packet that criteria evaluated after decoding
    /// may read: its fields and the values it fixes.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Returns
    ///
    /// Their Locals.
    fn known(&self, n: &Shared<Node>) -> Vec<Shared<Local>> {
        let nb = n.get(&self.recs);
        nb.fields
            .iter()
            .map(|f| f.1)
            .chain(nb.fixed.0.iter().map(|f| f.0))
            .collect()
    }

    /// Adds the ValidityCondition of each field's parameter to a packet's
    /// `validity`, its criteria bound to the packet's values. One that
    /// can't be evaluated is dropped (see `terms_or_drop`), as is one on
    /// a value the packet only fixes or holds inside an aggregate or
    /// array, which `validity()` doesn't list.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Errors
    ///
    /// Cycle, if compiling a criterion finds a loop.
    fn bind_validity(&mut self, n: &Shared<Node>) -> Result<()> {
        let field_list: Vec<(String, Shared<Local>)> =
            n.get(&self.recs).fields.clone();
        let scope = n.scope(&self.recs);
        let nkey = n.get(&self.recs).key.clone();
        for (name, lc) in &field_list {
            let (lkey, lname, vt) = {
                let l = lc.get(&self.recs);
                (l.key.clone(), l.name.clone(), l.vt().clone())
            };
            let mut inside = Vec::new();
            members_with_keys(&vt, &mut inside);
            for m in inside {
                if self.validity_condition(&m.key).is_some() {
                    self.drop_criteria(
                        n,
                        format!(
                            "{nkey}: validity condition of {}: inside \
                             {lname}, an aggregate or array",
                            m.name
                        ),
                    );
                }
            }
            let Some((ppath, mc)) = self.validity_condition(&lkey) else {
                continue;
            };
            let where_ = format!("{nkey}: validity condition of {lname}");
            if let Some(terms) = self.terms_or_drop(
                n,
                CritRef::match_criteria(mc),
                &ppath,
                &scope,
                &where_,
                judged(NoValueCtx::Validity, lc, &self.recs),
            )? {
                // As an alarm's are, with --skip-unsupported dropping it.
                let reread = self.reject_reevaluation(
                    &terms,
                    lc,
                    "a ValidityCondition",
                    &where_,
                );
                if let Err(e) = reread {
                    self.drop_failed(n, e)?;
                    continue;
                }
                n.get_mut(&mut self.recs).validity.push((
                    name.clone(),
                    *lc,
                    terms,
                ));
            }
        }
        let fixed: Vec<Shared<Local>> =
            n.get(&self.recs).fixed.0.iter().map(|f| f.0).collect();
        for lc in fixed {
            let (lkey, lname) = {
                let l = lc.get(&self.recs);
                (l.key.clone(), l.name.clone())
            };
            if self.validity_condition(&lkey).is_some() {
                self.drop_criteria(
                    n,
                    format!(
                        "{nkey}: validity condition of {lname}: a value the \
                         packet only fixes"
                    ),
                );
            }
        }
        Ok(())
    }

    /// Settles what a false ValidityCondition does in a packet, as
    /// `--resolve-open validity-effect` reads it (undefined 119), once its
    /// alarms, conditions and algorithms are bound. Under `reject` one on
    /// a parameter that feeds what the readings evaluate apart is dropped
    /// (see [`Compiler::validity_feeds`]). Under `withhold` and
    /// `withhold-calibration` each field with one is marked
    /// [`Local::withheld`], after refusing what isn't read yet: a value
    /// that feeds another parameter's AlarmConditions or CustomAlarm, or a
    /// custom criterion; conditions that read one another in a loop; and,
    /// under `--resolve-open withheld-input:reject`, an algorithm given a
    /// value that may be withheld.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Errors
    ///
    /// Cycle, if ValidityConditions read one another in a loop under a
    /// withhold reading.
    fn settle_validity(&mut self, n: &Shared<Node>) -> Result<()> {
        let reject = self.resolve.is("validity-effect", "reject");
        let reading = if self.resolve.is("validity-effect", "withhold") {
            Some("withhold")
        } else if self.resolve.is("validity-effect", "withhold-calibration") {
            Some("withhold-calibration")
        } else {
            None
        };
        if !reject && reading.is_none() {
            return Ok(());
        }
        let nkey = n.get(&self.recs).key.clone();
        let all = n.get(&self.recs).validity.clone();
        let mut keep = Vec::new();
        for v in all {
            let lname = v.1.get(&self.recs).name.clone();
            let where_ = format!("{nkey}: validity condition of {lname}");
            if reject {
                let feeds = self.validity_feeds(n, &v.1);
                if !feeds.is_empty() {
                    let why = crate::resolve::rejection(
                        "validity-effect",
                        &where_,
                        &format!(
                            "a ValidityCondition on parameter {lname}, which \
                             feeds {}, and XTCE says only that the value is \
                             invalid when the condition is false, not what \
                             that does to what it feeds (undefined 119)",
                            and_list(&feeds)
                        ),
                    );
                    self.drop_criteria(n, why);
                    continue;
                }
            } else if let Some(r) = reading {
                if let Some(what) = self.unread_feed(n, &v.1) {
                    let why = format!(
                        "{where_}: parameter {lname}, which has a \
                         ValidityCondition, feeds {what}: under \
                         \x02--resolve-open validity-effect:{r} a value \
                         whose condition doesn't hold is withheld (undefined \
                         119), a value that isn't there, and XTCE doesn't \
                         say how an alarm is evaluated without one \
                         (undefined 129). \x02--resolve-open \
                         no-value-yet-alarm:reject, the default, rejects it, \
                         and tcs-xtce doesn't implement its other readings \
                         yet; give \
                         \x01--resolve-open validity-effect:no-alarm or \
                         \x01--resolve-open validity-effect:mark-only"
                    );
                    self.drop_criteria(n, why);
                    continue;
                }
            }
            keep.push(v);
        }
        n.get_mut(&mut self.recs).validity = keep;
        if reading.is_none() {
            return Ok(());
        }
        self.check_withheld_reads(n)?;
        self.withheld_inputs(n);
        let held: Vec<Shared<Local>> =
            n.get(&self.recs).validity.iter().map(|v| v.1).collect();
        for lc in held {
            lc.get_mut(&mut self.recs).withheld = true;
        }
        Ok(())
    }

    /// Lists what a value feeds that the readings of `--resolve-open
    /// validity-effect` evaluate apart when its ValidityCondition doesn't
    /// hold (undefined 119): its own alarm, an algorithm, another
    /// parameter's alarm context or ValidityCondition, or a context
    /// calibrator's match.
    ///
    /// # Arguments
    ///
    /// * `n`  - The packet.
    /// * `lc` - The value.
    ///
    /// # Returns
    ///
    /// What it feeds, each as the refusal names it.
    fn validity_feeds(
        &self,
        n: &Shared<Node>,
        lc: &Shared<Local>,
    ) -> Vec<String> {
        let recs = &self.recs;
        let nb = n.get(recs);
        let mut out = Vec::new();
        if nb.alarms.iter().any(|a| a.local == *lc) {
            out.push("its own alarm".to_string());
        }
        for alg in &nb.algorithms {
            if algorithm_reads(alg, recs).contains(lc) {
                out.push(format!("the algorithm giving {}", alg.output_name()));
            }
        }
        for site in nb.alarms.iter().filter(|a| a.local != *lc) {
            let reads = site.alarm.contexts.iter().any(|(c, _)| match c {
                AlarmContext::Bound(ts) => {
                    ts.iter().any(|t| t.locals(recs).contains(lc))
                }
                AlarmContext::Unbound(_) => false,
            });
            if reads {
                out.push(format!(
                    "the alarm context of {}",
                    site.local.get(recs).name
                ));
            }
        }
        for (_, other, ts) in &nb.validity {
            if other != lc && ts.iter().any(|t| t.locals(recs).contains(lc)) {
                out.push(format!(
                    "the ValidityCondition of {}",
                    other.get(recs).name
                ));
            }
        }
        for (_, f) in &nb.fields {
            let fl = f.get(recs);
            let reads = tree(fl.vt()).iter().any(|t| {
                t.calibrator
                    .as_ref()
                    .is_some_and(|c| match_reads(c, recs).contains(lc))
            });
            if reads {
                out.push(format!("the context calibrator of {}", fl.name));
            }
        }
        for alg in &nb.algorithms {
            if alg
                .cal
                .as_ref()
                .is_some_and(|c| match_reads(c, recs).contains(lc))
            {
                out.push(format!(
                    "the context calibrator of algorithm output {}",
                    alg.output_name()
                ));
            }
        }
        out
    }

    /// Finds what a value with a ValidityCondition feeds that the
    /// readings `--resolve-open validity-effect:withhold` and
    /// `withhold-calibration` don't read yet (undefined 119): another
    /// parameter's AlarmConditions or CustomAlarm.
    ///
    /// # Arguments
    ///
    /// * `n`  - The packet.
    /// * `lc` - The value.
    ///
    /// # Returns
    ///
    /// The first, as the refusal names it, or `None`.
    fn unread_feed(
        &self,
        n: &Shared<Node>,
        lc: &Shared<Local>,
    ) -> Option<String> {
        let recs = &self.recs;
        for site in n.get(recs).alarms.iter().filter(|a| a.local != *lc) {
            let name = &site.local.get(recs).name;
            for d in site.alarm.defs() {
                let cond = d.conditions.iter().any(|(_, c)| match c {
                    AlarmCriteria::Bound(ts) => {
                        ts.iter().any(|t| t.locals(recs).contains(lc))
                    }
                    AlarmCriteria::Unbound(_) => false,
                });
                if cond {
                    return Some(format!("the AlarmConditions of {name}"));
                }
                if let Some(CustomAlarm::Bound(_, inputs)) = &d.custom {
                    if input_locals(inputs).contains(lc) {
                        return Some(format!("the CustomAlarm of {name}"));
                    }
                }
            }
        }
        None
    }

    /// Refuses, under `--resolve-open validity-effect:withhold` and
    /// `withhold-calibration`, a custom criterion given a value that may
    /// be withheld in another parameter's alarm context or
    /// ValidityCondition, and finds a loop of ValidityConditions that read
    /// one another.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Errors
    ///
    /// Cycle, if there is a loop.
    fn check_withheld_reads(&mut self, n: &Shared<Node>) -> Result<()> {
        let nkey = n.get(&self.recs).key.clone();
        let mut contexts: Vec<(String, Term)> = Vec::new();
        for site in n.get(&self.recs).alarms.iter() {
            let name = site.local.get(&self.recs).name.clone();
            for (c, _) in &site.alarm.contexts {
                if let AlarmContext::Bound(ts) = c {
                    for t in ts {
                        let w = format!("{nkey}: alarm context of {name}");
                        contexts.push((w, t.clone()));
                    }
                }
            }
        }
        let validity = n.get(&self.recs).validity.clone();
        for (_, lc, ts) in &validity {
            let name = lc.get(&self.recs).name.clone();
            for t in ts {
                let w = format!("{nkey}: validity condition of {name}");
                contexts.push((w, t.clone()));
            }
        }
        let mut bad = None;
        for (w, t) in &contexts {
            let what = if w.contains(": alarm context of ") {
                "an alarm context"
            } else {
                "a ValidityCondition"
            };
            if let Err(e) = self.no_custom_withheld(t, w, what) {
                bad = Some(e);
                break;
            }
        }
        if let Some(e) = bad {
            self.drop_error(n, e)?;
        }
        // Each condition's reads of the other fields with one, to find a
        // loop.
        let keys: Vec<Shared<Local>> = validity.iter().map(|v| v.1).collect();
        let edges: Vec<Vec<usize>> = validity
            .iter()
            .map(|(_, lc, ts)| {
                let reads: Vec<Shared<Local>> =
                    ts.iter().flat_map(|t| t.locals(&self.recs)).collect();
                keys.iter()
                    .enumerate()
                    .filter(|(_, k)| *k != lc && reads.contains(k))
                    .map(|(i, _)| i)
                    .collect()
            })
            .collect();
        // 0 unseen, 1 on the path, 2 done.
        let mut state = vec![0u8; keys.len()];
        let mut path = Vec::new();
        for i in 0..keys.len() {
            if let Some(back) = find_loop(i, &edges, &mut state, &mut path) {
                let stack: Vec<Shared<Local>> =
                    path.iter().map(|&j| keys[j]).collect();
                let where_ = format!("{nkey}: validity conditions");
                return Err(validity_loop(
                    &where_, &stack, keys[back], &self.recs,
                ));
            }
        }
        Ok(())
    }

    /// Settles each algorithm given a value whose ValidityCondition may
    /// withhold it, as `--resolve-open withheld-input` reads it
    /// (undefined 119): dropped under `reject`, as an algorithm the packet
    /// can't evaluate is; given the value as absent under `absent`, a
    /// custom algorithm's input then optional; not run under `skip`.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    fn withheld_inputs(&mut self, n: &Shared<Node>) {
        let held: Vec<Shared<Local>> =
            n.get(&self.recs).validity.iter().map(|v| v.1).collect();
        let nkey = n.get(&self.recs).key.clone();
        let algs = std::mem::take(&mut n.get_mut(&mut self.recs).algorithms);
        let mut keep = Vec::new();
        for alg in algs {
            let reads = algorithm_inputs(&alg, &self.recs);
            let Some(first) = reads.iter().find(|l| held.contains(l)) else {
                keep.push(alg);
                continue;
            };
            if self.resolve.is("withheld-input", "reject") {
                let pname = first.get(&self.recs).name.clone();
                let why = crate::resolve::rejection(
                    "withheld-input",
                    &format!(
                        "{nkey}: the algorithm giving {}",
                        alg.output_name()
                    ),
                    &format!(
                        "it is given parameter {pname}, whose \
                         ValidityCondition withholds it when it doesn't \
                         hold, and XTCE doesn't \
                         say whether an algorithm then runs without it or \
                         doesn't run (undefined 119)"
                    ),
                );
                self.drop_criteria(n, why);
                continue;
            }
            if self.resolve.is("withheld-input", "skip") {
                n.get_mut(&mut self.recs).skip_withheld = true;
            } else if let Some(h) = alg.hook {
                for (i, input) in alg.inputs.iter().enumerate() {
                    if let Input::Value(l, ..) = input {
                        if held.contains(l) {
                            if let Some(hi) =
                                h.get_mut(&mut self.recs).inputs.get_mut(i)
                            {
                                hi.optional = true;
                            }
                        }
                    }
                }
            }
            keep.push(alg);
        }
        n.get_mut(&mut self.recs).algorithms = keep;
    }

    /// Binds, for a context calibrator under `--resolve-open
    /// validity-effect:withhold-calibration` (undefined 119), the
    /// ValidityConditions of the values its cases read, and of those
    /// these conditions read in turn, to the values decoded before the
    /// value calibrated, for its cases to see a value whose condition
    /// doesn't hold as absent. Each such value is marked
    /// [`Local::withheld`].
    ///
    /// # Arguments
    ///
    /// * `cases`   - The calibrator's cases' criteria, bound.
    /// * `scope`   - The values decoded before the value calibrated.
    /// * `where_`  - What the calibrator is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// The conditions, each value's once; empty under any other reading.
    ///
    /// # Errors
    ///
    /// Unsupported, if a condition can't be evaluated when the value is
    /// calibrated, or a custom criterion is given a value that may be
    /// withheld; Cycle, if the conditions read one another in a loop.
    pub(super) fn held_validity(
        &mut self,
        cases: &[Term],
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: super::criteria::ArgKey<'_>,
    ) -> Result<Vec<crate::model::Validity>> {
        let mut out = Vec::new();
        if !self.resolve.is("validity-effect", "withhold-calibration") {
            return Ok(out);
        }
        let mut stack = Vec::new();
        for t in cases {
            self.no_custom_withheld(t, where_, "a context calibrator's match")?;
            for lc in t.locals(&self.recs) {
                self.hold(lc, scope, where_, arg_key, &mut stack, &mut out)?;
            }
        }
        Ok(out)
    }

    /// Adds a value's ValidityCondition, bound to a calibrator's scope, to
    /// those its cases see, then those of the values it reads in turn;
    /// see [`Compiler::held_validity`].
    ///
    /// # Arguments
    ///
    /// * `lc`      - The value.
    /// * `scope`   - The values decoded before the value calibrated.
    /// * `where_`  - What the calibrator is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    /// * `stack`   - The values whose conditions are being bound, to find
    ///               a loop.
    /// * `out`     - The conditions so far.
    ///
    /// # Errors
    ///
    /// As [`Compiler::held_validity`].
    fn hold(
        &mut self,
        lc: Shared<Local>,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: super::criteria::ArgKey<'_>,
        stack: &mut Vec<Shared<Local>>,
        out: &mut Vec<crate::model::Validity>,
    ) -> Result<()> {
        if out.iter().any(|v| v.1 == lc) {
            return Ok(());
        }
        let (key, name) = {
            let l = lc.get(&self.recs);
            (l.key.clone(), l.name.clone())
        };
        let Some((ppath, mc)) = self.validity_condition(&key) else {
            return Ok(());
        };
        if stack.contains(&lc) {
            return Err(validity_loop(where_, stack, lc, &self.recs));
        }
        let at = format!("{where_}: validity condition of {name}");
        let terms = match self.match_(
            CritRef::match_criteria(mc),
            &ppath,
            scope,
            &at,
            arg_key,
        ) {
            Ok(t) => t,
            Err(Error::Unsupported(r)) => {
                return unsupported(format!(
                    "{where_}: a context calibrator's match reads parameter \
                     {name}, whose ValidityCondition can't be evaluated \
                     when the value is calibrated, so whether {name} is \
                     withheld under \x02--resolve-open \
                     validity-effect:withhold-calibration isn't known \
                     then: {}; give \x01--resolve-open \
                     validity-effect:withhold, which leaves context \
                     calibrators' matches alone",
                    r.marked()
                ))
            }
            Err(e) => return Err(e),
        };
        stack.push(lc);
        for t in &terms {
            self.no_custom_withheld(t, &at, "a ValidityCondition")?;
            for x in t.locals(&self.recs) {
                if x != lc {
                    self.hold(x, scope, where_, arg_key, stack, out)?;
                }
            }
        }
        stack.pop();
        lc.get_mut(&mut self.recs).withheld = true;
        out.push((name, lc, terms));
        Ok(())
    }

    /// Refuses a custom criterion given a value whose ValidityCondition
    /// may withhold it, under `--resolve-open validity-effect:withhold`
    /// or `withhold-calibration`: what the function is given then is
    /// open.
    ///
    /// # Arguments
    ///
    /// * `t`      - The criteria.
    /// * `where_` - What they are in, for error messages.
    /// * `what`   - What the criteria are, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if one is.
    fn no_custom_withheld(
        &self,
        t: &Term,
        where_: &str,
        what: &str,
    ) -> Result<()> {
        for x in t.custom_reads(&self.recs) {
            let l = x.get(&self.recs);
            if self.validity_condition(&l.key).is_some() {
                return unsupported(format!(
                    "{where_}: a custom criterion in {what} is given \
                     parameter {}, which has a ValidityCondition: under \
                     \x02--resolve-open validity-effect:{} a value whose \
                     condition doesn't hold is withheld (undefined 119), a \
                     value that isn't there, and XTCE doesn't say what a \
                     custom algorithm is then given (undefined 129). \
                     \x02--resolve-open no-value-yet-criterion:reject, the \
                     default, rejects it, and tcs-xtce doesn't implement \
                     its other readings yet; give \
                     \x01--resolve-open validity-effect:no-alarm or \
                     \x01--resolve-open validity-effect:mark-only",
                    l.name,
                    if self.resolve.is("validity-effect", "withhold") {
                        "withhold"
                    } else {
                        "withhold-calibration"
                    }
                ));
            }
        }
        Ok(())
    }

    /// Finds the ValidityCondition of the parameter a value holds.
    ///
    /// # Arguments
    ///
    /// * `lkey` - The value's key: a parameter's, or an argument's (which
    ///            holds a `#` and has no properties), or empty.
    ///
    /// # Returns
    ///
    /// The key of the SpaceSystem the parameter is in and its condition,
    /// or None if it has none.
    pub(super) fn validity_condition(
        &self,
        lkey: &str,
    ) -> Option<(Key, &'a x::MatchCriteriaType)> {
        if lkey.is_empty() {
            return None;
        }
        let key = super::unqname(lkey);
        let (ppath, p) = self.params.get(&key)?.clone();
        let mc = p
            .parameter_properties
            .as_ref()?
            .validity_condition
            .as_ref()?;
        Some((ppath, mc))
    }

    /// Drops what a packet can't evaluate, criteria, an alarm or an
    /// algorithm: its `dropped` says why, for `compile` to refuse it
    /// unless `skip_unsupported` is set.
    ///
    /// # Arguments
    ///
    /// * `n`   - The packet.
    /// * `why` - What they are and why they can't be evaluated, which is
    ///           said after where the packet is.
    fn drop_criteria(&mut self, n: &Shared<Node>, why: String) {
        let why = Issue::at(self.node_place(n), why);
        n.get_mut(&mut self.recs).dropped.push(why);
    }

    /// Drops what a packet can't evaluate, as [`Compiler::drop_criteria`]
    /// does, for an error that says where it is; an issue goes on
    /// `invalid` too.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    /// * `e` - Why it can't be evaluated.
    ///
    /// # Errors
    ///
    /// Cycle, for a loop.
    fn drop_error(&mut self, n: &Shared<Node>, e: Error) -> Result<()> {
        let m = self.caught(e)?;
        n.get_mut(&mut self.recs).dropped.extend(m.into_issues());
        Ok(())
    }

    /// Drops what a packet can't evaluate, as [`Compiler::drop_error`]
    /// does, for an error that says where the packet is.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    /// * `e` - Why it can't be evaluated, which doesn't say where.
    ///
    /// # Errors
    ///
    /// Cycle, for a loop.
    fn drop_failed(&mut self, n: &Shared<Node>, e: Error) -> Result<()> {
        let place = self.node_place(n);
        let e = match e {
            e @ Error::Cycle(_) => e,
            e => e.map_reason(|r| r.located(place)),
        };
        self.drop_error(n, e)
    }

    /// Compiles criteria that a packet must be able to evaluate, an alarm
    /// context or a ValidityCondition. If it can't, they are dropped and
    /// the packet's `dropped` says why, for `compile` to refuse them
    /// unless `skip_unsupported` is set.
    ///
    /// # Arguments
    ///
    /// * `n`      - The packet.
    /// * `mc`     - The XTCE match criteria.
    /// * `path`   - The key of the SpaceSystem they are written in.
    /// * `scope`  - The packet's values.
    /// * `where_` - What the criteria are of, for error messages.
    /// * `of`     - What they are, as `judged` gives it.
    ///
    /// # Returns
    ///
    /// Their terms, or None if they were dropped.
    ///
    /// # Errors
    ///
    /// Cycle, if compiling a criterion finds a loop.
    fn terms_or_drop(
        &mut self,
        n: &Shared<Node>,
        mc: CritRef<'_>,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        of: CondOf,
    ) -> Result<Option<Vec<Term>>> {
        // The packet's fields and the values it fixes.
        let known = self.known(n);
        let terms = self.alarm_terms(mc, path, scope, &known, where_, of);
        match terms {
            Ok(terms) => Ok(Some(terms)),
            Err(e) => {
                // An issue goes on `invalid` too.
                self.drop_failed(n, e)?;
                Ok(None)
            }
        }
    }

    /// Compiles an alarm's context or condition on a packet.
    ///
    /// # Arguments
    ///
    /// * `mc`     - The XTCE match criteria.
    /// * `path`   - The key of the SpaceSystem they are written in.
    /// * `scope`  - The packet's values.
    /// * `known`  - The packet's fields and the values it fixes.
    /// * `where_` - What the criteria are of, for error messages.
    /// * `of`     - What they are, as `judged` gives it.
    ///
    /// # Returns
    ///
    /// Its terms.
    ///
    /// # Errors
    ///
    /// Unsupported, if they use a value the packet computes.
    fn alarm_terms(
        &mut self,
        mc: CritRef<'_>,
        path: &Key,
        scope: &[Shared<Local>],
        known: &[Shared<Local>],
        where_: &str,
        of: CondOf,
    ) -> Result<Vec<Term>> {
        // A checksum field is read as received, which decoding keeps in
        // the packet's record, as a raw value compared is (see
        // Node::record_raws): it equals the value the check computes, or
        // decoding fails with BadChecksum.
        self.received = true;
        // One on a parameter the packet doesn't carry is refused as not
        // yet supported (undefined 168).
        self.condition = Some(of);
        let ts = self.match_(mc, path, scope, where_, None);
        self.condition = None;
        self.received = false;
        let ts = ts?;
        for t in &ts {
            for x in t.locals(&self.recs) {
                // A value read from the current value table is no
                // packet's.
                let table = x.get(&self.recs).table.is_some();
                if !holds(known, &x) && !x.get(&self.recs).computed() && !table
                {
                    let what =
                        format!("criteria on {}", x.get(&self.recs).name);
                    return computed(where_, &what);
                }
            }
        }
        Ok(ts)
    }

    /// Binds an alarm definition to a packet.
    ///
    /// # Arguments
    ///
    /// * `d`      - The definition.
    /// * `a`      - The alarm it is of.
    /// * `own`    - The value the alarm is of.
    /// * `scope`  - The packet's values.
    /// * `known`  - The packet's fields and the values it fixes.
    /// * `where_` - What the alarm is, for error messages.
    ///
    /// # Returns
    ///
    /// A copy with its conditions and its custom alarm's inputs bound.
    ///
    /// # Errors
    ///
    /// Unsupported, if they use a value the packet doesn't hold or
    /// computes, its custom alarm has an input it can't take (another
    /// value that may be absent, a value or constant that isn't a number,
    /// or too many inputs), or they have an error, which `invalid` lists
    /// too.
    fn bound_def(
        &mut self,
        d: &AlarmDef,
        a: &Alarm,
        own: Own<'_>,
        scope: &[Shared<Local>],
        known: &[Shared<Local>],
        where_: &str,
    ) -> Result<AlarmDef> {
        let custom = match &d.custom {
            None => None,
            Some(CustomAlarm::Bound(h, i)) => {
                Some(CustomAlarm::Bound(*h, i.clone()))
            }
            Some(CustomAlarm::Unbound(h, e)) => {
                let refs = inputs_of(&e.value);
                for ch in &refs {
                    let found = self.input_local(ch, &a.path, scope, where_);
                    let Some(x) = found? else {
                        continue;
                    };
                    // A checksum field is read as received, as in
                    // alarm_terms.
                    if !holds(known, &x) && !x.get(&self.recs).computed() {
                        let what = format!("input {}", x.get(&self.recs).name);
                        return computed(where_, &what);
                    }
                }
                self.received = true;
                let inputs = self.hook_inputs(
                    *h,
                    &refs,
                    &a.path,
                    scope,
                    where_,
                    None,
                    Some(own.local),
                );
                self.received = false;
                let inputs = inputs?;
                let reads = inputs.iter().any(|i| match i {
                    Input::Value(l, p, ..) => own.same_instance(l, p),
                    Input::Const(_) => false,
                });
                if reads {
                    let w = format!("{where_}: CustomAlarm input");
                    let why = self.same_instance_why(&w, own.local);
                    return unsupported(why);
                }
                Some(CustomAlarm::Bound(*h, inputs))
            }
        };
        let mut conditions = Vec::new();
        for (lv, mc) in &d.conditions {
            let terms = match mc {
                AlarmCriteria::Unbound(e) => {
                    let terms = self.alarm_terms(
                        CritRef::match_criteria(&e.value),
                        &a.path,
                        scope,
                        known,
                        where_,
                        judged(NoValueCtx::Alarm, own.local, &self.recs),
                    );
                    terms?
                }
                AlarmCriteria::Bound(t) => t.clone(),
            };
            let w = format!("{where_}: AlarmConditions");
            if let Some(why) = self.same_instance(&terms, own, &w) {
                return unsupported(why);
            }
            self.reject_reevaluation(&terms, own.local, "an alarm", &w)?;
            conditions.push((*lv, AlarmCriteria::Bound(terms)));
        }
        Ok(AlarmDef {
            conditions,
            custom,
            ..d.clone()
        })
    }

    /// Checks that an algorithm's triggers name what exists: XTCE says
    /// "All name references must resolve to a named item (i.e. no dangling
    /// name references)" (XTCE 1.3 schema, line 5360).
    ///
    /// # Arguments
    ///
    /// * `key` - The algorithm's key.
    ///
    /// # Returns
    ///
    /// Why one of them doesn't, or None if they all do.
    fn trigger_error(&self, key: &[String]) -> Option<String> {
        let (path, alg) = self.algorithms.get(key).unwrap().clone();
        let (what, triggers) = match alg {
            x::AlgorithmSetChoice::CustomAlgorithm(c) => {
                ("CustomAlgorithm", c.trigger_set.as_ref())
            }
            x::AlgorithmSetChoice::MathAlgorithm(m) => {
                ("MathAlgorithm", Some(&m.math_operation.trigger_set))
            }
        };
        for ch in triggers.iter().flat_map(|t| t.items.iter()) {
            let (name, got) = match ch {
                x::TriggerSetChoice::OnParameterUpdateTrigger(t) => (
                    "OnParameterUpdateTrigger",
                    self.param_ref(&t.parameter_ref, &path).map(|_| ()),
                ),
                x::TriggerSetChoice::OnContainerUpdateTrigger(t) => (
                    "OnContainerUpdateTrigger",
                    self.any_container_key(&t.container_ref, &path).map(|_| ()),
                ),
                x::TriggerSetChoice::OnPeriodicRateTrigger(_) => continue,
            };
            if let Err(e) = got {
                return Some(format!(
                    "{what} {}: its {name}: {}",
                    qname(key),
                    e.marked()
                ));
            }
        }
        None
    }

    /// Refuses an algorithm's OnPeriodicRateTrigger whose
    /// fireRateInSeconds isn't a finite number above 0, under
    /// `--resolve-open periodic-rate-value:reject`, its only resolution
    /// (incomplete 38): the schema makes it an xs:double, so that 0, a
    /// negative number, NaN and INF are valid, and nothing says when such
    /// a period would run the algorithm.
    ///
    /// # Arguments
    ///
    /// * `key` - The algorithm's key.
    ///
    /// # Errors
    ///
    /// Unsupported, naming `periodic-rate-value`, for the first such
    /// trigger.
    fn periodic_rates(&self, key: &[String]) -> Result<()> {
        let (_, alg) = self.algorithms.get(key).unwrap();
        let (what, triggers) = match alg {
            x::AlgorithmSetChoice::CustomAlgorithm(c) => {
                ("CustomAlgorithm", c.trigger_set.as_ref())
            }
            x::AlgorithmSetChoice::MathAlgorithm(m) => {
                ("MathAlgorithm", Some(&m.math_operation.trigger_set))
            }
        };
        for ch in triggers.iter().flat_map(|t| t.items.iter()) {
            let x::TriggerSetChoice::OnPeriodicRateTrigger(t) = ch else {
                continue;
            };
            let rate = t.fire_rate_in_seconds;
            if rate.is_finite() && rate > 0.0 {
                continue;
            }
            // Written as XML Schema writes a double, NaN and INF too.
            let mut text = String::new();
            tcsxtce::value::format_double(rate, &mut text);
            return crate::resolve::rejected_only(
                "periodic-rate-value",
                &format!("{what} {}", qname(key)),
                &format!(
                    "its OnPeriodicRateTrigger has fireRateInSeconds \
                     {text}, which the schema allows, as an xs:double, but \
                     nothing in XTCE says when a period that isn't a finite \
                     number above 0 runs the algorithm (incomplete 38); \
                     give a number of seconds above 0"
                ),
            );
        }
        Ok(())
    }

    /// Finds how a packet may trigger an algorithm, by each of its
    /// triggers, or, for a CustomAlgorithm without a TriggerSet, by its
    /// inputs.
    ///
    /// # Arguments
    ///
    /// * `alg`   - The algorithm.
    /// * `path`  - The key of the SpaceSystem it is defined in.
    /// * `keys`  - The keys of the packet's values.
    /// * `chain` - The keys of the packet's container and those it
    ///             derives from.
    /// * `nkey`  - The key of the packet's own container.
    ///
    /// # Returns
    ///
    /// What triggers it in the packet.
    ///
    /// # Errors
    ///
    /// What resolving an OnParameterUpdateTrigger's parameter gives.
    fn trigger_hits(
        &self,
        alg: &x::AlgorithmSetChoice,
        path: &super::Key,
        keys: &[String],
        chain: &[String],
        nkey: &str,
    ) -> Result<Hits> {
        let mut hits = Hits::default();
        let triggers = match alg {
            x::AlgorithmSetChoice::CustomAlgorithm(c) => {
                let Some(t) = c.trigger_set.as_ref() else {
                    for i in set_inputs(c.input_set.as_ref()) {
                        let InputRef::Param(p) = i else { continue };
                        if let Ok((k, _)) =
                            self.param_ref(&p.parameter_ref, path)
                        {
                            hits.input |= keys.contains(&qname(&k));
                        }
                    }
                    return Ok(hits);
                };
                t
            }
            x::AlgorithmSetChoice::MathAlgorithm(m) => {
                &m.math_operation.trigger_set
            }
        };
        for ch in &triggers.items {
            match ch {
                x::TriggerSetChoice::OnParameterUpdateTrigger(t) => {
                    let (k, _) = self.param_ref(&t.parameter_ref, path)?;
                    hits.parameter |= keys.contains(&qname(&k));
                }
                x::TriggerSetChoice::OnContainerUpdateTrigger(t) => {
                    if let Ok(k) = self.container_key(&t.container_ref, path) {
                        let k = qname(&k);
                        if k == nkey {
                            hits.container = true;
                        } else if chain.contains(&k) {
                            hits.base = Some(k);
                        }
                    }
                }
                x::TriggerSetChoice::OnPeriodicRateTrigger(_) => {}
            }
        }
        Ok(hits)
    }

    /// Decides whether a packet triggers an algorithm, by the readings
    /// of what XTCE leaves open about triggers: trigger-abstract-container
    /// (ambiguous 105), trigger-none (undefined 127) and trigger-update
    /// (ambiguous 104).
    ///
    /// # Arguments
    ///
    /// * `hits`   - What triggers it in the packet.
    /// * `where_` - What the algorithm is, for messages.
    ///
    /// # Returns
    ///
    /// Whether the packet triggers it.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the flag, where an issue's `reject` refuses it:
    /// where the readings would trigger it differently.
    fn triggered(&self, hits: Hits, where_: &str) -> Result<bool> {
        if let Some(base) = &hits.base {
            match self.resolve.get("trigger-abstract-container") {
                "derived-too" => return Ok(true),
                "reject" if !hits.container => {
                    return crate::resolve::rejected(
                        "trigger-abstract-container",
                        where_,
                        &format!(
                            "its OnContainerUpdateTrigger names container \
                             {base}, which this packet's container derives \
                             from, and XTCE doesn't say whether a container \
                             derived from the one named triggers it \
                             (ambiguous 105)"
                        ),
                    );
                }
                _ => {}
            }
        }
        if hits.container {
            return Ok(true);
        }
        let mut parameter = hits.parameter;
        if hits.input {
            match self.resolve.get("trigger-none") {
                "never" => {}
                "any-input" => parameter = true,
                _ => {
                    return crate::resolve::rejected(
                        "trigger-none",
                        where_,
                        "it has no TriggerSet, and this packet holds one of \
                         its inputs, and XTCE doesn't say whether an \
                         algorithm without triggers runs on an update of \
                         its inputs or never (undefined 127)",
                    );
                }
            }
        }
        if !parameter {
            return Ok(false);
        }
        if self.resolve.is("trigger-update", "reject") {
            return crate::resolve::rejected_offering(
                "trigger-update",
                where_,
                "this packet triggers it only by updating a parameter, and \
                 XTCE doesn't say whether a value equal to the last one is \
                 an update (ambiguous 104)",
                &crate::resolve::implemented_others("trigger-update"),
            );
        }
        Ok(true)
    }

    /// Refuses, as `--resolve-open trigger-container:reject` does
    /// (ambiguous 106), a CustomAlgorithm with a triggerContainer, which
    /// XTCE calls the "First telemetry container from which the output
    /// parameter should be calculated" (XTCE 1.3 schema, line 2626) without
    /// saying what that does.
    ///
    /// # Arguments
    ///
    /// * `custom` - The algorithm, if it is a CustomAlgorithm.
    /// * `where_` - What it is, for messages.
    ///
    /// # Errors
    ///
    /// Unsupported, naming the flag, if it has one.
    fn reject_trigger_container(
        &self,
        custom: Option<&x::InputOutputTriggerAlgorithmType>,
        where_: &str,
    ) -> Result<()> {
        let Some(c) = custom.and_then(|c| c.trigger_container.as_ref()) else {
            return Ok(());
        };
        crate::resolve::rejected(
            "trigger-container",
            where_,
            &format!(
                "it has triggerContainer {}, which XTCE calls the first \
                 container from which its output is calculated, without \
                 saying whether that is a trigger, a container its inputs \
                 must come from or one to wait for (ambiguous 106); leave \
                 it out",
                repr(c)
            ),
        )
    }

    /// Lists the parameters an algorithm gives values to: a
    /// MathAlgorithm's output and a CustomAlgorithm's OutputSet.
    ///
    /// # Arguments
    ///
    /// * `key` - The algorithm's key.
    ///
    /// # Returns
    ///
    /// The key of each output parameter; a reference that names nothing,
    /// which compiling refuses elsewhere, is left out.
    fn outputs_of(&self, key: &[String]) -> Vec<super::Key> {
        let (path, alg) = self.algorithms.get(key).unwrap().clone();
        match alg {
            x::AlgorithmSetChoice::MathAlgorithm(m) => self
                .resolve_param(&m.math_operation.output_parameter_ref, &path)
                .ok()
                .into_iter()
                .collect(),
            x::AlgorithmSetChoice::CustomAlgorithm(c) => c
                .output_set
                .iter()
                .flat_map(|s| s.output_parameter_ref.iter())
                .filter_map(|o| {
                    self.resolve_param(&o.parameter_ref, &path).ok()
                })
                .collect(),
        }
    }

    /// Says whether an algorithm gives a parameter its values, so that
    /// its data encoding, which decoding doesn't use for it, says nothing
    /// of their signs.
    ///
    /// # Arguments
    ///
    /// * `pkey` - The parameter's key.
    ///
    /// # Returns
    ///
    /// Whether any algorithm lists it as an output.
    pub(super) fn is_algorithm_output(&self, pkey: &[String]) -> bool {
        self.algorithms
            .iter()
            .any(|(k, _)| self.outputs_of(k).iter().any(|o| o == pkey))
    }

    /// Lists the algorithms an algorithm's outputs trigger: those with an
    /// OnParameterUpdateTrigger on one of them, and, under `--resolve-open
    /// trigger-none:any-input`, the CustomAlgorithms without a TriggerSet
    /// that take one as an input.
    ///
    /// # Arguments
    ///
    /// * `key` - The algorithm's key.
    ///
    /// # Returns
    ///
    /// Each algorithm triggered, with the output that triggers it; a
    /// reference that names nothing, which compiling refuses elsewhere,
    /// triggers nothing.
    fn triggered_by(&self, key: &[String]) -> Vec<(super::Key, String)> {
        let outputs: Vec<String> =
            self.outputs_of(key).iter().map(|k| qname(k)).collect();
        let any_input = self.resolve.is("trigger-none", "any-input");
        let mut out = Vec::new();
        for (k, (p, a)) in self.algorithms.iter() {
            let mut refs: Vec<&str> = Vec::new();
            match a {
                x::AlgorithmSetChoice::MathAlgorithm(m) => {
                    for ch in &m.math_operation.trigger_set.items {
                        if let x::TriggerSetChoice::OnParameterUpdateTrigger(
                            t,
                        ) = ch
                        {
                            refs.push(&t.parameter_ref);
                        }
                    }
                }
                x::AlgorithmSetChoice::CustomAlgorithm(c) => {
                    match &c.trigger_set {
                        Some(t) => {
                            for ch in &t.items {
                                if let x::TriggerSetChoice::
                                    OnParameterUpdateTrigger(t) = ch
                                {
                                    refs.push(&t.parameter_ref);
                                }
                            }
                        }
                        None if any_input => {
                            for i in set_inputs(c.input_set.as_ref()) {
                                if let InputRef::Param(i) = i {
                                    refs.push(&i.parameter_ref);
                                }
                            }
                        }
                        None => {}
                    }
                }
            }
            for r in refs {
                let Ok((pk, _)) = self.param_ref(r, p) else {
                    continue;
                };
                let pk = qname(&pk);
                if outputs.contains(&pk) {
                    out.push((k.clone(), pk));
                    break;
                }
            }
        }
        out
    }

    /// Finds a loop of algorithms through an algorithm, each one's output
    /// triggering the next, the last's the first (undefined 130).
    ///
    /// # Arguments
    ///
    /// * `key` - The algorithm's key.
    ///
    /// # Returns
    ///
    /// The loop's links, each as "A's output P triggers B", the first
    /// from the algorithm itself; `None` if it is in no loop.
    fn algorithm_loop(&self, key: &[String]) -> Option<String> {
        // A breadth-first search from the algorithm, each algorithm
        // reached once, with the link it was first reached by.
        let mut came: Vec<(super::Key, String, super::Key)> = Vec::new();
        let mut seen: Vec<super::Key> = Vec::new();
        let mut queue: std::collections::VecDeque<super::Key> =
            std::collections::VecDeque::from([key.to_vec()]);
        while let Some(a) = queue.pop_front() {
            for (b, out) in self.triggered_by(&a) {
                if b.as_slice() == key {
                    // Back at the start: follow the links back.
                    let mut links = vec![(a.clone(), out, b)];
                    let mut at = a;
                    while at.as_slice() != key {
                        let (from, o, to) = came
                            .iter()
                            .find(|(_, _, to)| *to == at)
                            .cloned()
                            .expect("a link to each algorithm reached");
                        links.push((from.clone(), o, to));
                        at = from;
                    }
                    links.reverse();
                    let words: Vec<String> = links
                        .iter()
                        .map(|(f, o, t)| {
                            format!(
                                "{}'s output {o} triggers {}",
                                qname(f),
                                qname(t)
                            )
                        })
                        .collect();
                    return Some(words.join(", "));
                }
                if !seen.contains(&b) {
                    seen.push(b.clone());
                    came.push((a.clone(), out, b.clone()));
                    queue.push_back(b);
                }
            }
        }
        None
    }

    /// Finds the MathAlgorithms and CustomAlgorithms that a packet
    /// triggers, and adds them to its `algorithms`. One the packet can't
    /// compute is dropped, as criteria it can't evaluate are, and an
    /// issue in one goes on `invalid` too.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Errors
    ///
    /// Cycle, if compiling an expression finds a loop.
    fn bind_algorithms(&mut self, n: &Shared<Node>) -> Result<()> {
        let scope = n.scope(&self.recs);
        let mut known: Vec<Shared<Local>> =
            n.get(&self.recs).fields.iter().map(|f| f.1).collect();
        known.extend(n.get(&self.recs).fixed.0.iter().map(|f| f.0));
        let keys: Vec<String> = scope
            .iter()
            .map(|l| l.get(&self.recs).key.clone())
            .collect();
        let chain: Vec<String> = n
            .chain(&self.recs)
            .iter()
            .map(|x| x.get(&self.recs).key.clone())
            .collect();
        let nkey = n.get(&self.recs).key.clone();
        let mut names = Namer::default();
        let algs: Vec<(super::Key, (super::Key, &x::AlgorithmSetChoice))> =
            self.algorithms
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
        for (key, (path, alg)) in algs {
            let custom = match alg {
                x::AlgorithmSetChoice::CustomAlgorithm(c) => Some(c),
                x::AlgorithmSetChoice::MathAlgorithm(_) => None,
            };
            let where_ = format!(
                "{nkey}: {} {}",
                if custom.is_some() {
                    "CustomAlgorithm"
                } else {
                    "MathAlgorithm"
                },
                qname(&key)
            );
            // One with a trigger that names nothing, an issue that
            // compile refuses, is left out, as is one whose periodic
            // trigger's rate is refused as unsupported.
            if self.trigger_error(&key).is_some()
                || self.periodic_rates(&key).is_err()
            {
                continue;
            }
            let hits = self.trigger_hits(alg, &path, &keys, &chain, &nkey)?;
            let triggered = match self.triggered(hits, &where_) {
                Ok(t) => t,
                Err(e) => {
                    let at = algorithm_at(alg);
                    let e = self.locate(e, &key, at);
                    self.drop_error(n, e)?;
                    continue;
                }
            };
            if !triggered {
                continue;
            }
            self.reach(Checked::Algorithm, &key);
            if let Err(e) = self.reject_trigger_container(custom, &where_) {
                let e = self.locate(e, &key, algorithm_at(alg));
                self.drop_error(n, e)?;
                continue;
            }
            if self.resolve.is("algorithm-loop", "reject") {
                if let Some(links) = self.algorithm_loop(&key) {
                    let e = crate::resolve::rejected::<()>(
                        "algorithm-loop",
                        &where_,
                        &format!(
                            "it is in a loop of algorithms whose outputs \
                             trigger each other: {links}; and XTCE doesn't \
                             say how often such algorithms run (undefined \
                             130)"
                        ),
                    )
                    .unwrap_err();
                    let e = self.locate(e, &key, algorithm_at(alg));
                    self.drop_error(n, e)?;
                    continue;
                }
            }
            if let Some(c) = custom {
                self.custom_algorithm(
                    n, &key, &path, c, &scope, &known, &mut names, &where_,
                )?;
                continue;
            }
            let x::AlgorithmSetChoice::MathAlgorithm(m) = alg else {
                unreachable!("a MathAlgorithm")
            };
            let mo = &m.math_operation;
            type Got = (String, Expr, OutForm, Option<Calibrator>);
            let got: Result<Got> = (|| {
                let pkey =
                    self.resolve_param(&mo.output_parameter_ref, &path)?;
                let (form, cal) = self.output_form(&pkey, &where_)?;
                let cal =
                    self.output_cal(cal, &pkey, &scope, &known, &where_)?;
                let expr = self
                    .math_operation(&triggered_items(mo), &path, &where_)?
                    .expr;
                let expr = self.bind_inputs(&expr, &scope, &known, &where_)?;
                Ok((qname(&pkey), expr, form, cal))
            })();
            match got {
                Ok((out, expr, form, cal)) => {
                    let name = names.take(&[&snake(last(&out)), &snake(&out)]);
                    n.get_mut(&mut self.recs).algorithms.push(Algorithm {
                        key: out,
                        name,
                        expr: Some(expr),
                        hook: None,
                        inputs: Vec::new(),
                        index: 0,
                        form,
                        cal,
                    });
                }
                Err(e) => {
                    let e = self.locate(e, &key, m.at);
                    self.drop_error(n, e)?;
                }
            }
        }
        Ok(())
    }

    /// Adds the outputs of a CustomAlgorithm that a packet triggers to its
    /// `algorithms`; or, if it can't be computed, drops it, as criteria it
    /// can't evaluate are, an issue in it going on `invalid` too.
    ///
    /// # Arguments
    ///
    /// * `n`      - The packet.
    /// * `key`    - The algorithm's key.
    /// * `path`   - The key of the SpaceSystem it is defined in.
    /// * `alg`    - The XTCE algorithm.
    /// * `scope`  - The packet's values.
    /// * `known`  - The packet's fields and the values it fixes.
    /// * `names`  - The namer of the packet's algorithm identifiers.
    /// * `where_` - What the algorithm is, for messages.
    ///
    /// # Errors
    ///
    /// Cycle, if compiling an input finds a loop.
    #[allow(clippy::too_many_arguments)] // an algorithm and its packet's values
    fn custom_algorithm(
        &mut self,
        n: &Shared<Node>,
        key: &super::Key,
        path: &super::Key,
        alg: &x::InputOutputTriggerAlgorithmType,
        scope: &[Shared<Local>],
        known: &[Shared<Local>],
        names: &mut Namer,
        where_: &str,
    ) -> Result<()> {
        let outputs = alg
            .output_set
            .iter()
            .flat_map(|s| s.output_parameter_ref.iter())
            .count();
        let q = self.algorithm(AlgorithmDef {
            kind: "algorithm",
            name: &alg.name,
            path,
            def: format!("element {:p}", alg),
            external: alg.external_algorithm_set.as_ref(),
            where_,
        })?;
        let hook = self.hook("algorithm", &q, outputs as i64);
        let had = hook.get(&self.recs).outputs;
        if had != outputs as i64 {
            return unsupported(format!(
                "{where_}: algorithm {q} gives {outputs} outputs here, and \
                 {had} where it is defined first; algorithms of one name \
                 are one algorithm, whose one function gives one set of \
                 outputs: give them names of their own"
            ));
        }
        // Each output: its parameter's name, what it becomes, and the
        // calibrator its double goes through first.
        type Outs = Vec<(String, OutForm, Option<Calibrator>)>;
        let got: Result<(Vec<Input>, Outs)> = (|| {
            // An input that is the algorithm's own output, in this packet
            // (instance 0), is a value only running it gives: refused as
            // one the packet computes, before looking for it among the
            // values decoded, which haven't got it.
            let set = set_inputs(alg.input_set.as_ref());
            for o in alg
                .output_set
                .iter()
                .flat_map(|s| s.output_parameter_ref.iter())
            {
                let okey = self.resolve_param(&o.parameter_ref, path)?;
                for i in &set {
                    let InputRef::Param(p) = i else { continue };
                    if p.instance.unwrap_or(0) == 0
                        && self.resolve_param(&p.parameter_ref, path)? == okey
                    {
                        return unsupported(format!(
                            "{where_}: input {} is computed by the packet, \
                             as the algorithm's own output",
                            qname(&okey)
                        ));
                    }
                }
            }
            let inputs =
                self.hook_inputs(hook, &set, path, scope, where_, None, None)?;
            for x in input_locals(&inputs) {
                if !holds(known, &x) {
                    return unsupported(format!(
                        "{where_}: input {} is computed by the packet",
                        x.get(&self.recs).name
                    ));
                }
            }
            let mut outs = Vec::new();
            for o in alg
                .output_set
                .iter()
                .flat_map(|s| s.output_parameter_ref.iter())
            {
                let pkey = self.resolve_param(&o.parameter_ref, path)?;
                let (form, cal) = self.output_form(&pkey, where_)?;
                let cal = self.output_cal(cal, &pkey, scope, known, where_)?;
                outs.push((qname(&pkey), form, cal));
            }
            if outs.is_empty() {
                return invalid(format!("{where_}: no outputs"));
            }
            Ok((inputs, outs))
        })();
        let (inputs, outs) = match got {
            Ok(g) => g,
            Err(e) => {
                let e = self.locate(e, key, alg.at);
                self.drop_error(n, e)?;
                return Ok(());
            }
        };
        for (i, (out, form, cal)) in outs.into_iter().enumerate() {
            let name = names.take(&[&snake(last(&out)), &snake(&out)]);
            n.get_mut(&mut self.recs).algorithms.push(Algorithm {
                key: out,
                name,
                expr: None,
                hook: Some(hook),
                inputs: inputs.clone(),
                index: i as i64,
                form,
                cal,
            });
        }
        Ok(())
    }

    /// Binds the calibrator an algorithm's output goes through, under
    /// `--resolve-open algorithm-output-value:raw` (undefined 100), to the
    /// values of the packet, as a field's is bound.
    ///
    /// # Arguments
    ///
    /// * `cal`    - The calibrator, unbound, and the name of the type that
    ///              has it, if the output has one.
    /// * `pkey`   - The output parameter's key.
    /// * `scope`  - The packet's values.
    /// * `known`  - The packet's fields and the values it fixes.
    /// * `where_` - What the algorithm is, for messages.
    ///
    /// # Returns
    ///
    /// The calibrator, bound; `None` without one.
    ///
    /// # Errors
    ///
    /// As binding a field's calibrator gives; Unsupported, if the
    /// calibrator uses a value the packet computes.
    fn output_cal(
        &mut self,
        cal: Option<(Calibrator, String)>,
        pkey: &super::Key,
        scope: &[Shared<Local>],
        known: &[Shared<Local>],
        where_: &str,
    ) -> Result<Option<Calibrator>> {
        let Some((cal, ty)) = cal else {
            return Ok(None);
        };
        let own = qname(pkey);
        let cal =
            self.bind_cal(&cal, scope, where_, None, Some((&own, &ty)))?;
        for lc in cal_locals(&cal, &self.recs) {
            if !holds(known, &lc) {
                return unsupported(format!(
                    "{where_}: its output parameter's calibrator uses {}, \
                     which the packet computes",
                    lc.get(&self.recs).name
                ));
            }
        }
        Ok(Some(cal))
    }

    /// Binds a MathAlgorithm's expression to the fields of a packet.
    ///
    /// # Arguments
    ///
    /// * `e`      - The expression tree, or a subtree.
    /// * `scope`  - The packet's values.
    /// * `known`  - The packet's fields and the values it fixes.
    /// * `where_` - What the algorithm is, for error messages.
    ///
    /// # Returns
    ///
    /// A copy of the tree whose ValueRefs hold the Locals they use.
    ///
    /// # Errors
    ///
    /// Unsupported, if it uses the output's own earlier value, or an input
    /// the packet computes or that isn't a number.
    fn bind_inputs(
        &mut self,
        e: &Expr,
        scope: &[Shared<Local>],
        known: &[Shared<Local>],
        where_: &str,
    ) -> Result<Expr> {
        match e {
            Expr::Const(_) => Ok(e.clone()),
            Expr::Raw => unsupported(format!(
                "{where_}: ThisParameterOperand, the output's own earlier value"
            )),
            Expr::Op(op, args) => {
                let mut out = Vec::new();
                for a in args {
                    out.push(self.bind_inputs(a, scope, known, where_)?);
                }
                Ok(Expr::Op(op.clone(), out))
            }
            Expr::Value(r) => {
                // A copy, as binding it adds to the model.
                let r = r.get(&self.recs).clone();
                let xr = XRef::param(&r.ref_.value);
                // A whole array or aggregate is found, for math_operand to
                // refuse.
                let (local, member, vt, name) = self.value_ref_whole(
                    &xr,
                    &r.path,
                    scope,
                    where_,
                    None,
                    "a MathAlgorithm's ParameterInstanceRefOperand naming",
                )?;
                if !holds(known, &local) {
                    return unsupported(format!(
                        "{where_}: input {name} is computed by the packet"
                    ));
                }
                self.math_operand(
                    &vt,
                    r.ref_.value.use_calibrated_value != Some(false),
                    &name,
                    where_,
                )?;
                // Its raw value, where useCalibratedValue is false, as
                // a MathOperationCalibrator's operand reads it.
                let (vt, raw) = self.raw_operand(
                    r.ref_.value.use_calibrated_value,
                    vt,
                    &local,
                    &member,
                    &name,
                    where_,
                )?;
                Ok(Expr::Value(Shared::new(
                    &mut self.recs,
                    ValueRef {
                        ref_: r.ref_.clone(),
                        path: r.path.clone(),
                        local: Some(local),
                        member,
                        vtype: Some(vt),
                        raw,
                    },
                )))
            }
        }
    }
}

/// Lists the members of a type, at any depth inside aggregates and arrays,
/// that hold a parameter: those made from an included container's
/// entries.
///
/// # Arguments
///
/// * `vt`  - The type.
/// * `out` - Where to add them.
fn members_with_keys(vt: &VType, out: &mut Vec<Member>) {
    match &vt.enc {
        Encoding::Array(e) => members_with_keys(&e.elem, out),
        Encoding::Aggregate(e) => {
            for m in &e.members {
                if !m.key.is_empty() {
                    out.push(m.clone());
                }
                members_with_keys(&m.vtype, out);
            }
        }
        _ => {}
    }
}

/// Describes an alarm's criteria or a ValidityCondition, for compiling
/// them: what reads a parameter its packet doesn't carry, in which
/// context, judging which parameter's value.
///
/// # Arguments
///
/// * `ctx`  - The context they are read in, for a parameter they read
///            with no value yet.
/// * `own`  - The field the value judged is in.
/// * `recs` - The records the field is in.
///
/// # Returns
///
/// What they are.
fn judged(ctx: NoValueCtx, own: &Shared<Local>, recs: &Records) -> CondOf {
    CondOf::Named {
        what: "the condition".to_string(),
        ctx,
        judged: Some(own.get(recs).key.clone()),
    }
}

/// The field a value with an alarm is in.
#[derive(Clone, Copy)]
struct Own<'a> {
    /// The field.
    local: &'a Shared<Local>,
    /// When the value is in an array, the members' field names from the
    /// field to the outermost array the value is in.
    array: Option<&'a [String]>,
}

impl Own<'_> {
    /// Finds whether a reference reads an element of the outermost array
    /// the value is in, which only "the same index" could give a meaning.
    ///
    /// # Arguments
    ///
    /// * `l`    - The value referred to.
    /// * `path` - The path into it.
    ///
    /// # Returns
    ///
    /// Whether it does.
    fn same_instance(&self, l: &Shared<Local>, path: &[PathStep]) -> bool {
        let Some(prefix) = self.array else {
            return false;
        };
        if l != self.local || path.len() <= prefix.len() {
            return false;
        }
        let members = prefix
            .iter()
            .zip(path)
            .all(|(m, s)| matches!(s, PathStep::Field(f) if f == m));
        members && matches!(path[prefix.len()], PathStep::Index(_))
    }
}

/// Gives the members' field names from a field to the outermost array
/// that a site is in.
///
/// # Arguments
///
/// * `vt`    - The field's type.
/// * `steps` - The site's steps.
///
/// # Returns
///
/// The names, or `None` if the site is in no array.
fn array_prefix(mut vt: &VType, steps: &[SiteStep]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for s in steps {
        match (s, &vt.enc) {
            (SiteStep::Member(i), Encoding::Aggregate(ag)) => {
                let m = &ag.members[*i as usize];
                out.push(m.ident.clone());
                vt = &m.vtype;
            }
            (SiteStep::Elements, _) => return Some(out),
            _ => return None,
        }
    }
    None
}

/// A value inside a field that [`find_sites`] reaches: its steps and
/// names so far, and its alarm when it has one.
#[derive(Clone)]
struct Found {
    /// The steps from the field's value to it.
    steps: Vec<SiteStep>,
    /// Its name from field and member names, `[]` for each index.
    pattern: String,
    /// Its name from XTCE names, `[]` for each index.
    xtce: String,
    /// The indices it has.
    rank: i64,
    /// The most values of it there are.
    room: i64,
    /// Whether an array it is in has indices that don't fit 32 bits.
    wide: bool,
    /// Its alarm, unbound, when it has one.
    alarm: Option<Alarm>,
}

/// Finds the values with alarms in a value: itself, or the members and
/// elements of an aggregate or array, however deep. A member that a
/// copy fixes is no field, so has none.
///
/// # Arguments
///
/// * `vt`  - The value's type.
/// * `at`  - The value's steps and names.
/// * `out` - Gets each value with an alarm.
fn find_sites(vt: &Arc<VType>, at: Found, out: &mut Vec<Found>) {
    match &vt.enc {
        Encoding::Array(e) => {
            let mut f = at;
            f.steps.push(SiteStep::Elements);
            let dims = e.dims.max(1);
            for _ in 0..dims {
                f.pattern.push_str("[]");
                f.xtce.push_str("[]");
            }
            f.rank += dims;
            let most = e.count.max_total().max(0);
            f.room = f.room.saturating_mul(most);
            f.wide |= e
                .starts
                .iter()
                .any(|&s| s < 0 || s.saturating_add(most) > u32::MAX as i64);
            find_sites(&e.elem, f, out);
        }
        Encoding::Aggregate(e) => {
            for (i, m) in e.members.iter().enumerate() {
                // Only an ArgumentAssignment fixes a member of a copy
                // (with included-assignment:fixed), so a fixed member is
                // always an argument, and no XTCE argument type has an
                // alarm: no *ArgumentType of the 1.2 or 1.3 schema
                // has DefaultAlarm, ContextAlarmList or any other. It is
                // no field of the copy either, so it has no site.
                if m.fixed.is_some() {
                    continue;
                }
                let mut f = at.clone();
                f.steps.push(SiteStep::Member(i as i64));
                f.pattern = format!("{}.{}", f.pattern, m.ident);
                f.xtce = format!("{}.{}", f.xtce, m.name);
                find_sites(&m.vtype, f, out);
            }
        }
        _ => {
            if let Some(a) = &vt.alarm {
                out.push(Found {
                    alarm: Some(a.clone()),
                    ..at
                });
            }
        }
    }
}

/// Gives where an algorithm's element starts in its document.
///
/// # Arguments
///
/// * `a` - The algorithm.
///
/// # Returns
///
/// The position.
pub(super) fn algorithm_at(a: &x::AlgorithmSetChoice) -> Pos {
    match a {
        x::AlgorithmSetChoice::MathAlgorithm(m) => m.at,
        x::AlgorithmSetChoice::CustomAlgorithm(c) => c.at,
    }
}

/// Gives where a stream's element starts in its document.
///
/// # Arguments
///
/// * `s` - The stream.
///
/// # Returns
///
/// The position.
pub(super) fn stream_at(s: &x::StreamSetChoice) -> Pos {
    match s {
        x::StreamSetChoice::FixedFrameStream(f) => f.at,
        x::StreamSetChoice::VariableFrameStream(v) => v.at,
        x::StreamSetChoice::CustomStream(c) => c.at,
    }
}

/// Gives today's date, for whether the leap-second table has expired.
///
/// # Returns
///
/// Days since 1970-01-01, in UTC; 0 if the clock is before then.
fn today() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| (d.as_secs() / 86_400) as i64)
}

/// Refuses an alarm or ValidityCondition under `--resolve-open
/// alarm-reevaluation:reject` (incomplete 17), as reading a parameter
/// that comes in a packet without the one it judges.
///
/// # Arguments
///
/// * `where_` - Names the criteria, for messages.
/// * `read`   - The parameter they read.
/// * `judged` - The parameter they judge.
/// * `of`     - What the criteria are of, `an alarm` or
///              `a ValidityCondition`.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Unsupported, naming the flag, both parameters and the readings that
/// relax it.
fn reevaluation_refused(
    where_: &str,
    read: &str,
    judged: &str,
    of: &str,
) -> Result<()> {
    crate::resolve::rejected_offering(
        "alarm-reevaluation",
        where_,
        &format!(
            "they read {read}, which comes in a packet without {judged}, \
             and XTCE doesn't say whether such {of} is evaluated again \
             only when its own parameter is updated or also when one it \
             reads is (incomplete 17)"
        ),
        &crate::resolve::implemented_others("alarm-reevaluation"),
    )
}
