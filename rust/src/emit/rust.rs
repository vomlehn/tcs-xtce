//! The Rust generator: writes a Rust module of a mission's packet codecs,
//! which run on `tcsxtce::packet`. Ported from the Python parser's
//! `emit_rust.py`, which it replaced, giving the same text.
//!
//! The text is written before rustfmt: the command line formats it.

use std::collections::{BTreeSet, HashMap, HashSet};

use num_bigint::BigInt;
use tcsxtce_parse::dump::{Mut, Shared};
use tcsxtce_parse::model::{
    stream_functions, AggregateEnc, AlarmDef, AlarmSite, Algorithm, Band,
    Check, Count, Criterion, Custom, Dfa, DynSize, Encoding, Fill, Fit, Fixed,
    FloatEnc, Hook, HookInput, Input, IntEnc, Item, Kind, Lit, Local, Member,
    MemberFill, Mission, Node, Num, Order, OutForm, PathStep, RawInput,
    Records, Require, Seek, Segment, Spec, Stream, TableRead, TailSeek, Term,
    Transform, VType, Watched, WholeArgument, NARROW_MAX_BYTES,
};
use tcsxtce_parse::packet::{PercentZero, SpanUse};

use super::alarm_plan::{
    context_steps, raises, site_plan, unmatched_no_level, Raise, Step, Walk,
};
use super::codec_plan::{
    all_transforms, element_is, guarded, kept_raws, may_be_missing, walk_read,
    walk_write, Alternative, At, Copies, CopyEntry, Dispatch, KeepAt, ReadCond,
    ReadItems, ReadValue, Source, Store, WriteCond, WriteCopies, WriteItems,
    WriteSegment, WriteSource, WriteValue,
};
use super::common::{
    alarms_return, alarms_summary, algorithms_summary, binary_cap, bound_call,
    bound_check, bytes_inputs, check_fields, check_fixed, check_unused,
    checks_hooks, checks_range, checksum_mask, committed, copy_struct,
    doc_header, empty, eng_bounds, field_comment, field_range, fixed_array,
    flt, format_fields, frames_given, from_table, has_inputs, header_lines,
    hex_items, hook_doc, ident, ignores_trailing, inputs, inputs_type,
    int_bytes, int_enc, int_encoding, int_role, int_width, invert_gives,
    inverter_inputs, invertible, items_hooks, kept_of, late_requires, lit_f64,
    lit_int, lit_truth, long_frames, lsb_bytes, mark, mask_hex, math_op,
    math_value, member_sources, monitor_summary, notes, num_lit, num_str,
    ordering, outward, past_type, patched_at, pattern_name, pick_words,
    post_place, py_opt, raw_call, raw_what, raws_field, raws_read, record_raws,
    refusal, refuses_excluded, refuses_overflow, region, region_skip, resolved,
    rounding, scaled_time, seek_call, site_alarm_summary, site_level_summary,
    site_state, size_args, skipped_by, starts_full, str_cap, stream_algorithm,
    stream_doc, stream_fn, stream_inputs, stream_inputs_type, string_spec,
    table_reads, terms_hooks, tf, unscaled_time, used_checked_name,
    validity_inputs, validity_of, wire_region, withholds, Doc, FormatValue,
    IntRole, IntWidth, Lang, Place, RawCall, RawEnc, RecordRaw, Ref, Refusal,
    RegionSyntax, Rounding, ALARMS_FAIL, CRITERIA_FAIL, MONITOR_FAILS,
    MONITOR_PARAMS,
};
use super::expr::{Amount, Exprs, ValueExprs};

/// Names a rounding as generated Rust names it.
///
/// # Arguments
///
/// * `r` - The rounding.
///
/// # Returns
///
/// The expression.
fn rounding_name(r: Rounding) -> &'static str {
    match r {
        Rounding::HalfAway => "pk::Rounding::HalfAway",
        Rounding::HalfUp => "pk::Rounding::HalfUp",
        Rounding::Trunc => "pk::Rounding::Trunc",
        Rounding::HalfEven => "pk::Rounding::HalfEven",
    }
}

/// Writes the expression that makes the double an algorithm gave what its
/// output becomes, as `--resolve-open algorithm-output` says.
///
/// # Arguments
///
/// * `alg` - The algorithm's output.
/// * `x`   - The expression of the double, an `Option<f64>`.
///
/// # Returns
///
/// The expression, a `pk::Derived`.
fn derive(alg: &Algorithm, x: &str) -> String {
    let mode =
        |r: &tcsxtce_parse::packet::Rounding| rounding_name(Rounding::of(*r));
    match &alg.form {
        OutForm::Double => format!("pk::Derived::float({x})"),
        OutForm::Int { lo, hi, rounding } => format!(
            "pk::derive_int({x}, {}, {}, {})",
            flt(Lang::Rust, *lo),
            flt(Lang::Rust, *hi),
            mode(rounding)
        ),
        OutForm::Enum { labels, rounding } => {
            let ls: Vec<String> = labels
                .iter()
                .map(|l| {
                    format!(
                        "({}, {}, {})",
                        l.value,
                        l.max_value,
                        rstr(&l.label)
                    )
                })
                .collect();
            format!(
                "pk::derive_enum({x}, {}, [{}])",
                mode(rounding),
                ls.join(", ")
            )
        }
        OutForm::Bool => format!("pk::derive_bool({x})"),
    }
}

/// Writes the expression that makes the double an algorithm gave its
/// output: through its output parameter type's calibrator first, under
/// `--resolve-open algorithm-output-value:raw` (undefined 100), and then
/// as [`derive`] does.
///
/// # Arguments
///
/// * `cx`    - The context.
/// * `alg`   - The algorithm's output.
/// * `x`     - The expression of the double, an `Option<f64>`.
/// * `place` - Gives the expression for a Local the calibrator uses.
///
/// # Returns
///
/// The expression, a `pk::Derived`.
fn output(cx: &Cx<'_>, alg: &Algorithm, x: &str, place: Place<'_>) -> String {
    let Some(cal) = &alg.cal else {
        return derive(alg, x);
    };
    let y = cx.apply_cal(Some(cal), "x", &rstr(&alg.name), place);
    format!(
        "pk::derive_calibrated({x}, |x: f64| -> pk::Result<f64> {{ \
         let y: f64 = {y}; Ok(y) }}, |y| {})",
        derive(alg, "y")
    )
}

/// What the statics holding strings' restrictionPattern automata are
/// named, each followed by its place in the mission's `patterns`.
const PATTERN: &str = "PATTERN";

/// Writes the statement that seeks a reader or writer.
///
/// # Arguments
///
/// * `rw`  - `r` for the reader, `w` for the writer.
/// * `s`   - The seek.
/// * `off` - The expression for its offset.
/// * `w`   - The container's name, as a string literal, for errors.
///
/// # Returns
///
/// The statement.
fn seek_stmt(rw: &str, s: &Seek, off: &str, w: &str) -> String {
    let (op, from) = seek_call(s, &format!("{rw}.position()"));
    format!("{rw}.{op}({from}{off}, {w})?;")
}

/// Quotes text as a Rust string literal.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The literal, with quotes and backslashes escaped and control characters
/// written as Rust Unicode escapes.
pub fn rstr(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
            out.push(c);
        } else if (c as u32) < 0x20 || c as u32 == 0x7f {
            out.push_str(&format!("\\u{{{:x}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out.push('"');
    out
}

/// Names the Rust type of a value's generated field.
///
/// # Arguments
///
/// * `vt`       - The value's type.
/// * `alloc`    - Whether the code may allocate; without it, arrays, strings
///                and binary values have fixed capacities, so they need no
///                heap.
/// * `optional` - Whether the field is present only when its include
///                condition holds, which makes it an `Option`.
///
/// # Returns
///
/// The Rust type.
pub fn field_type(vt: &VType, alloc: bool, optional: bool) -> String {
    if optional {
        return format!("Option<{}>", field_type(vt, alloc, false));
    }
    match vt.kind.as_str() {
        "array" => {
            let Encoding::Array(e) = &vt.enc else {
                panic!("an array without an ArrayEnc")
            };
            let elem = field_type(&e.elem, alloc, false);
            if alloc {
                format!("Vec<{elem}>")
            } else {
                format!("pk::FixedVec<{elem}, {}>", e.max_count())
            }
        }
        "aggregate" => ident(vt).into(),
        "int" => {
            format!("{}{}", if vt.signed() { 'i' } else { 'u' }, vt.width())
        }
        "string" if alloc => "String".into(),
        "string" => format!("pk::FixedString<{}>", str_cap(vt)),
        "binary" if alloc => "Vec<u8>".into(),
        "binary" => format!("pk::FixedBytes<{}>", binary_cap(vt)),
        "float" => "f64".into(),
        "bool" => "bool".into(),
        _ => ident(vt).into(),
    }
}

/// Writes the bytes of a number, most significant first, as a Rust byte
/// slice.
///
/// # Arguments
///
/// * `v`    - The number.
/// * `bits` - Its bits.
///
/// # Returns
///
/// The slice expression.
fn byte_slice(v: &BigInt, bits: i64) -> String {
    let b = int_bytes(v, ((bits + 7) / 8) as usize, false, false);
    format!("&[{}]", hex_items(&b))
}

/// Writes an f64 literal, infinities and NaN included.
///
/// # Arguments
///
/// * `x` - The value.
///
/// # Returns
///
/// The literal, typed `_f64`, or the f64 constant naming an infinity or
/// NaN.
fn rflt(x: f64) -> String {
    if x.is_finite() {
        flt(Lang::Rust, x) + "_f64"
    } else {
        flt(Lang::Rust, x)
    }
}

/// Names the Rust type of a hook's function.
///
/// # Arguments
///
/// * `h`     - The hook.
/// * `alloc` - Whether the code may allocate, which the types of its
///             inputs' fields depend on.
///
/// # Returns
///
/// The function type.
///
/// # Panics
///
/// For a kind of hook the parser doesn't make.
fn hook_type(h: &Hook, alloc: bool) -> String {
    let ins = || {
        let lt = if inputs_borrow(h, alloc) { "<'_>" } else { "" };
        format!("&{}{lt}", inputs_type(h))
    };
    // A function given bytes takes its inputs first, when it has some.
    let first = if bytes_inputs(h) {
        format!("{}, ", ins())
    } else {
        String::new()
    };
    match h.kind.as_str() {
        "criterion" => format!("fn({}) -> Option<bool>", ins()),
        "algorithm" => format!("fn({}, &mut [f64]) -> bool", ins()),
        "alarm" => format!("fn({}) -> Option<u8>", ins()),
        "checksum" => {
            format!("fn({first}&[u8], usize, usize) -> Option<u64>")
        }
        "binary_from" => {
            format!("fn({first}&[u8], &mut [u8]) -> Option<(usize, usize)>")
        }
        "binary_to" => {
            format!("fn({first}&[u8], &mut [u8]) -> Option<usize>")
        }
        "time_from" => format!("fn({first}&[u8]) -> Option<(usize, f64)>"),
        "time_to" => format!("fn({first}f64, &mut [u8]) -> Option<usize>"),
        k => panic!("unknown kind of hook {k}"),
    }
}

/// Names the Rust type of a field of a custom algorithm's inputs: a
/// number, boolean or enumeration by value, as the packet's field holds
/// it; a string, binary data or an array borrowed as a slice; an
/// aggregate by reference; text for a Constant or a boolean's raw value
/// held as text. One that some use may lack is an `Option`.
///
/// # Arguments
///
/// * `i`     - The input.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// The type, borrowing for `'a`.
fn input_type(i: &HookInput, alloc: bool) -> String {
    let t = match (&i.vtype, i.raw) {
        (None, _) | (_, Some(RawInput::Text)) => "&'a str".to_string(),
        (_, Some(RawInput::Bytes)) => "&'a [u8]".to_string(),
        (Some(vt), _) => match (vt.kind.as_str(), &vt.enc) {
            ("string", _) => "&'a str".into(),
            ("binary", _) => "&'a [u8]".into(),
            ("array", Encoding::Array(e)) => {
                format!("&'a [{}]", field_type(&e.elem, alloc, false))
            }
            ("aggregate", _) => format!("&'a {}", ident(vt)),
            _ => field_type(vt, alloc, false),
        },
    };
    if i.optional {
        format!("Option<{t}>")
    } else {
        t
    }
}

/// Lists the names of the generated module that the types of custom
/// algorithms' inputs use, which the `hooks` module inside it imports:
/// the runtime's `pk` and the module's own types, named in CamelCase.
///
/// # Arguments
///
/// * `types` - The types, as [`input_type`] writes them.
///
/// # Returns
///
/// The names, sorted, each once: `pk` first, then the types.
fn outer_names(types: &[String]) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for t in types {
        let mut after_path = false;
        let mut word = String::new();
        // Each identifier, and whether a path's `::` comes before it.
        for c in t.chars().chain([' ']) {
            if c.is_ascii_alphanumeric() || c == '_' {
                word.push(c);
                continue;
            }
            if !word.is_empty() && !after_path {
                let std = ["Option", "Vec", "String"].contains(&&*word);
                let upper = word.starts_with(|c: char| c.is_ascii_uppercase());
                if word == "pk" || (upper && !std) {
                    out.insert(word.clone());
                }
            }
            if !word.is_empty() || c != ':' {
                after_path = c == ':';
            }
            word.clear();
        }
    }
    let pk = out.remove("pk");
    pk.then(|| "pk".to_string())
        .into_iter()
        .chain(out)
        .collect()
}

/// Says whether a custom algorithm's inputs borrow from the packet, and
/// so their type has a lifetime.
///
/// # Arguments
///
/// * `h`     - The algorithm's hook.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// Whether a field's type borrows.
fn inputs_borrow(h: &Hook, alloc: bool) -> bool {
    h.inputs.iter().any(|i| input_type(i, alloc).contains("'a"))
}

/// Gives a value as a field of a custom algorithm's inputs holds it,
/// borrowing a string, binary data, an array or an aggregate.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `x`  - The expression for the value, a place.
///
/// # Returns
///
/// The expression.
fn input_borrow(vt: &VType, x: &str) -> String {
    match vt.kind.as_str() {
        "string" | "binary" | "array" => format!("&*{x}"),
        "aggregate" => format!("&{x}"),
        _ => x.to_string(),
    }
}

/// Names the Rust type an enumeration holds its value in.
///
/// # Arguments
///
/// * `vt` - The enumeration's type.
///
/// # Returns
///
/// `i64`, or for an integer encoding of more than 64 bits, the `i128`
/// or `u128` a wide integer of that encoding has.
fn enum_repr(vt: &VType) -> String {
    if !vt.wide() {
        return "i64".into();
    }
    format!("{}128", if vt.signed() { 'i' } else { 'u' })
}

/// Writes a Rust literal of an integer of more than 64 bits.
///
/// # Arguments
///
/// * `vt` - The integer's type.
/// * `v`  - The value, which the type holds.
///
/// # Returns
///
/// A `u128` or `i128` literal.
fn wide_literal(vt: &VType, v: &BigInt) -> String {
    format!("{v}{}128", if vt.signed() { 'i' } else { 'u' })
}

/// Writes the value a field or member is fixed at, as the place it is
/// written from.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - The value, as the type's kind needs.
///
/// # Returns
///
/// The literal, a binary value's byte slice in parentheses.
fn fixed_literal(vt: &VType, v: &Lit) -> String {
    let x = literal(vt, v);
    if vt.kind == "binary" {
        format!("({x})")
    } else {
        x
    }
}

/// Writes the expression of a value that a packet fixes: a literal; for
/// an array that argument assignments to its parts fix, an array of its
/// elements; for an aggregate, the expression of a value of its field's
/// type, in parentheses, so that a member can be taken of it anywhere.
///
/// # Arguments
///
/// * `vt`    - The type.
/// * `v`     - The value.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// The expression.
fn fixed_expr(vt: &VType, v: &Lit, alloc: bool) -> String {
    match (&vt.enc, v) {
        // An array of a fixed size, as an array, which needs no
        // allocation and is read as its field would be.
        (Encoding::Array(a), Lit::Array(items)) => {
            let items: Vec<String> = items
                .iter()
                .map(|x| start_expr(&a.elem, Some(x), alloc, false))
                .collect();
            format!("[{}]", items.join(", "))
        }
        (_, Lit::Aggregate(_)) => {
            format!("({})", start_expr(vt, Some(v), alloc, false))
        }
        _ => fixed_literal(vt, v),
    }
}

/// Writes a Rust literal of a value of a type.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - The value, as the type's kind needs; for an enumeration, its raw
///          value.
///
/// # Returns
///
/// The literal; for a binary value, a byte slice.
fn literal(vt: &VType, v: &Lit) -> String {
    match vt.kind.as_str() {
        "int" if vt.wide() => wide_literal(vt, &lit_int(v)),
        "int" => match v {
            Lit::Float(x) => tcsxtce_parse::dump::float(*x),
            Lit::Bool(b) => if *b { "True" } else { "False" }.into(),
            _ => lit_int(v).to_string(),
        },
        "float" => rflt(lit_f64(v)),
        "enum" => {
            let i = lit_int(v);
            let x = if vt.wide() {
                wide_literal(vt, &i)
            } else {
                i.to_string()
            };
            format!("{}({x})", ident(vt))
        }
        "bool" => tf(lit_truth(v)).into(),
        "string" => match v {
            Lit::Str(s) => rstr(s),
            _ => panic!("a string literal, not {v:?}"),
        },
        _ => match v {
            Lit::Bytes(b) => format!("&[{}][..]", hex_items(b)),
            _ => panic!("a bytes literal, not {v:?}"),
        },
    }
}

/// Writes the expression of a field's initialValue.
///
/// # Arguments
///
/// * `vt`    - The field's type, a scalar's.
/// * `v`     - The value, as the model holds it.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// The expression, of the field's type.
fn initial_expr(vt: &VType, v: &Lit, alloc: bool) -> String {
    match (vt.kind.as_str(), v) {
        ("string", Lit::Str(s)) if alloc => {
            format!("String::from({})", rstr(s))
        }
        ("string", Lit::Str(s)) => {
            format!("pk::FixedString::try_from({}).expect(\"fits\")", rstr(s))
        }
        ("binary", Lit::Bytes(b)) if alloc => format!("vec![{}]", hex_items(b)),
        ("binary", Lit::Bytes(b)) => format!(
            "pk::FixedBytes::try_from(&[{}][..]).expect(\"fits\")",
            hex_items(b)
        ),
        _ => literal(vt, v),
    }
}

/// Writes the expression of a field's starting value: its initialValue,
/// an array's or an aggregate's built from its elements' or members', a
/// fixed-size array's every element its type's where the document gives
/// them, or the type's Default where it has none.
///
/// # Arguments
///
/// * `vt`    - The field's type.
/// * `v`     - The value, as the model holds it, if it has one.
/// * `alloc` - Whether the code may allocate.
/// * `zero`  - Whether it is, or is part of, an argument that
///             `--resolve-open argument-no-value:zero` sends as zero where
///             the program sets nothing, whose fixed-size arrays start
///             full.
///
/// # Returns
///
/// The expression, of the field's type.
fn start_expr(vt: &VType, v: Option<&Lit>, alloc: bool, zero: bool) -> String {
    match (&vt.enc, v) {
        // A fixed-size array whose elements have starting values starts full,
        // each element with its type's starting value; any other starts
        // empty, but under zero, any of a fixed size starts full.
        (Encoding::Array(a), None) => match a.count {
            Count::Int(n) if starts_full(vt, zero) => {
                let elem =
                    start_expr(&a.elem, a.elem.initial.as_ref(), alloc, zero);
                if alloc {
                    format!("vec![{elem}; {n}]")
                } else {
                    format!("pk::FixedVec::filled({elem})")
                }
            }
            _ => "Default::default()".into(),
        },
        // Under zero, an aggregate's member arrays start full too.
        (Encoding::Aggregate(e), None) if zero && vt.kind == "aggregate" => {
            let own = Lit::Aggregate(
                e.members.iter().map(|m| m.initial.clone()).collect(),
            );
            start_expr(vt, Some(&own), alloc, zero)
        }
        (_, None) => "Default::default()".into(),
        // An array of another size than its fixed one, which
        // --match-implementation json-initial:yamcs starts empty.
        (Encoding::Array(_), Some(Lit::Array(items))) if items.is_empty() => {
            "Default::default()".into()
        }
        (Encoding::Array(a), Some(Lit::Array(items))) => {
            let items: Vec<String> = items
                .iter()
                .map(|x| start_expr(&a.elem, Some(x), alloc, zero))
                .collect();
            if alloc {
                format!("vec![{}]", items.join(", "))
            } else {
                format!(
                    "pk::FixedVec::try_from(&[{}][..]).expect(\"fits\")",
                    items.join(", ")
                )
            }
        }
        (Encoding::Aggregate(e), Some(Lit::Aggregate(vals)))
            if vt.kind == "aggregate" =>
        {
            let fields: Vec<String> = e
                .members
                .iter()
                .zip(vals)
                .filter(|(m, _)| m.fixed.is_none())
                .map(|(m, x)| {
                    let x = if m.optional {
                        "None".into()
                    } else {
                        start_expr(&m.vtype, x.as_ref(), alloc, zero)
                    };
                    format!("{}: {x}", m.ident)
                })
                .collect();
            format!("{} {{ {} }}", ident(vt), fields.join(", "))
        }
        (_, Some(v)) => initial_expr(vt, v, alloc),
    }
}

/// Writes a list of indexes into an array as a Rust array expression.
///
/// # Arguments
///
/// * `at` - The indexes.
///
/// # Returns
///
/// The expression, whose elements Rust infers to be `usize`.
fn index_list(at: &[usize]) -> String {
    let items: Vec<String> = at.iter().map(usize::to_string).collect();
    format!("[{}]", items.join(", "))
}

/// Writes the expression that puts the part of an argument a packet
/// holds into the whole argument its field holds (see
/// [`tcsxtce_parse::model::WholeArgument`]): the elements the packet
/// doesn't hold are those the field starts with, or each element type's
/// default where the argument has no starting value.
///
/// # Arguments
///
/// * `w`     - The whole argument.
/// * `part`  - The expression for the part decoded.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// The expression, of the field's type.
fn scatter(w: &WholeArgument, part: &str, alloc: bool) -> String {
    let start = if fixed_array(&w.vtype) || w.initial.is_some() {
        start_expr(&w.vtype, w.initial.as_ref(), alloc, false)
    } else if alloc {
        format!("vec![Default::default(); {}]", w.count())
    } else {
        "pk::FixedVec::filled(Default::default())".into()
    };
    format!(
        "{{ let mut whole = {start}; \
         for (&i, e) in {}.iter().zip({part}.iter().cloned()) {{ \
         whole[i] = e; }} whole }}",
        index_list(&w.at)
    )
}

/// A field of a generated struct, for its Default: its name, its type,
/// its initialValue, whether it is optional, and whether it is an
/// argument that `--resolve-open argument-no-value:zero` sends as zero
/// where the program sets nothing (see `Local::zero_fill`), whose
/// fixed-size arrays start full.
type InitField<'a> = (String, &'a VType, Option<&'a Lit>, bool, bool);

/// Says whether any of a struct's fields starts with other than its
/// type's Default: an initialValue, or a fixed-size array that starts
/// full, or, under `--resolve-open argument-no-value:zero`, an aggregate
/// whose arrays may.
///
/// # Arguments
///
/// * `fields` - The fields.
///
/// # Returns
///
/// Whether one does, which its Default must then give.
fn has_initial(fields: &[InitField<'_>]) -> bool {
    fields.iter().any(|(_, vt, v, opt, zero)| {
        !opt && (v.is_some()
            || starts_full(vt, *zero)
            || (*zero && vt.kind == "aggregate"))
    })
}

/// Joins conditions with `&&`.
///
/// # Arguments
///
/// * `conds` - The Rust boolean expressions.
///
/// # Returns
///
/// `true` for none, the one for one, else each in parentheses joined with
/// `&&`.
fn conjunction(conds: &[String]) -> String {
    match conds {
        [] => "true".into(),
        [c] => c.clone(),
        _ => conds
            .iter()
            .map(|c| format!("({c})"))
            .collect::<Vec<_>>()
            .join(" && "),
    }
}

/// Writes the expression for a member or element of a value.
///
/// # Arguments
///
/// * `x`    - The expression for the value.
/// * `path` - The member names and Indexes leading to it.
/// * `f`    - The name to give BadSize, as a Rust string literal.
///
/// # Returns
///
/// The expression; an element of an array whose count varies may be
/// missing, which fails with BadSize.
fn reach(x: &str, path: &[PathStep], f: &str) -> String {
    let mut x = x.to_string();
    for p in path {
        match p {
            PathStep::Field(n) => {
                x.push('.');
                x.push_str(n);
            }
            PathStep::Index(p) if p.stride != 0 => {
                x = format!(
                    "(*pk::element_at(&{x}, {}, {}, {}, {}, {f})?)",
                    p.i, p.stride, p.per, p.need
                );
            }
            PathStep::Index(p) if p.count.is_none() => {
                x = format!("(*pk::element(&{x}, {}, {f})?)", p.i);
            }
            PathStep::Index(p) => x.push_str(&format!("[{}]", p.i)),
        }
    }
    x
}

/// Writes a transform hook, or `None` for a way the document doesn't
/// give.
///
/// # Arguments
///
/// * `h`    - The hook, if any.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The expression giving the application's function, if it set one.
fn transform_hook(h: Option<&Shared<Hook>>, recs: &Records) -> String {
    match h {
        Some(h) => format!(
            "hooks::{}.get().copied()",
            h.get(recs).ident.to_uppercase()
        ),
        None => "None".into(),
    }
}

/// Writes an optional size as a Rust `Option`.
///
/// # Arguments
///
/// * `n` - The size, if any.
///
/// # Returns
///
/// `None`, or `Some(n)`.
fn opt_size(n: Option<i64>) -> String {
    n.map_or_else(|| "None".into(), |n| format!("Some({n})"))
}

/// Names the runtime's character set of an XTCE string encoding.
///
/// # Arguments
///
/// * `cs` - The XTCE encoding.
///
/// # Returns
///
/// The `pk::Charset` variant.
///
/// # Panics
///
/// For an encoding XTCE doesn't have.
fn charset(cs: &str) -> &'static str {
    match cs {
        "UTF-8" => "Utf8",
        "US-ASCII" => "Ascii",
        "ISO-8859-1" => "Latin1",
        "Windows-1252" => "Windows1252",
        "UTF-16" => "Utf16",
        "UTF-16/LE" => "Utf16BomLe",
        "UTF-16BE" => "Utf16Be",
        "UTF-16LE" => "Utf16Le",
        "UTF-32" => "Utf32",
        "UTF-32/LE" => "Utf32BomLe",
        "UTF-32BE" => "Utf32Be",
        "UTF-32LE" => "Utf32Le",
        "UTF-16/J" => "Utf16Java",
        "UTF-32/J" => "Utf32Java",
        c => panic!("unknown character set {c}"),
    }
}

/// Names the runtime's float format of an XTCE one.
///
/// # Arguments
///
/// * `fmt` - The XTCE format.
///
/// # Returns
///
/// The `pk::FloatFormat` variant.
///
/// # Panics
///
/// For a format XTCE doesn't have.
fn float_format(fmt: &str) -> &'static str {
    match fmt {
        "IEEE754" => "Ieee",
        "MILSTD_1750A" => "Mil1750a",
        "DEC" => "Dec",
        "IBM" => "Ibm",
        "TI" => "Ti",
        f => panic!("unknown float format {f}"),
    }
}

/// Writes the runtime's ByteOrder of an encoding.
///
/// # Arguments
///
/// * `e` - The integer or float encoding.
///
/// # Returns
///
/// `pk::ByteOrder::Big`, `Little`, or a list of the bytes' order.
fn byte_order(e: &impl RawEnc) -> String {
    let list = |items: Vec<String>| {
        format!("pk::ByteOrder::List(&[{}])", items.join(", "))
    };
    match e.order() {
        Order::Be => "pk::ByteOrder::Big".into(),
        Order::Le => "pk::ByteOrder::Little".into(),
        Order::List(v) => list(v.iter().map(i64::to_string).collect()),
        // The Python joins the characters of the order's name; the parser
        // never gives these to it.
        Order::LeSpp => list("le-spp".chars().map(String::from).collect()),
        Order::LeYamcs => list("le-yamcs".chars().map(String::from).collect()),
    }
}

/// Writes the expression reading the raw field of an integer encoding of
/// more than 64 bits with BitReader `r`.
///
/// # Arguments
///
/// * `e` - The encoding.
/// * `f` - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// A `u128` expression.
fn wide_read(e: &IntEnc, f: &str) -> String {
    if e.order == Order::LeSpp {
        return format!("r.le_spp_wide({}, {f})?", e.bits);
    }
    format!("r.wide({}, {}, {}, {f})?", e.bits, tf(e.lsb), byte_order(e))
}

/// Writes the statement writing the raw field of an integer encoding of
/// more than 64 bits with BitWriter `w`.
///
/// # Arguments
///
/// * `e`   - The encoding.
/// * `raw` - The `u128` expression for the raw field.
/// * `f`   - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The statement.
fn wide_write(e: &IntEnc, raw: &str, f: &str) -> String {
    if e.order == Order::LeSpp {
        return format!("w.le_spp_wide({}, {raw}, {f})?;", e.bits);
    }
    format!(
        "w.wide({}, {}, {}, &{raw}.to_le_bytes())?;",
        e.bits,
        tf(e.lsb),
        byte_order(e)
    )
}

/// Writes the expression reading the raw value of an integer or float
/// encoding with BitReader `r`.
///
/// # Arguments
///
/// * `e` - The encoding.
/// * `f` - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// A u64 expression, or a u128 one for more than 64 bits.
fn raw_read(e: &impl RawEnc, f: &str) -> String {
    let bits = e.bits();
    match raw_call(e) {
        RawCall::Fast(order) => {
            return format!("r.{order}({bits}, {f})?");
        }
        RawCall::LeSpp if bits > 64 => {
            return format!("r.le_spp_wide({bits}, {f})?");
        }
        RawCall::LeSpp => {
            return format!("r.le_spp({bits}, {f})?");
        }
        RawCall::LeYamcs => {
            return format!("r.le_yamcs({bits}, {f})?");
        }
        RawCall::Ordered => {}
    }
    let x = format!(
        "r.ordered({bits}, {}, {}, {f})?",
        tf(e.lsb()),
        byte_order(e)
    );
    if bits > 64 {
        x
    } else {
        format!("({x} as u64)")
    }
}

/// Writes the statement writing the raw value of an integer or float
/// encoding with BitWriter `w`.
///
/// # Arguments
///
/// * `e`   - The encoding.
/// * `raw` - The expression for the raw value: a u64, or a u128 for more
///           than 64 bits.
/// * `f`   - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The statement.
fn raw_write(e: &impl RawEnc, raw: &str, f: &str) -> String {
    let bits = e.bits();
    match raw_call(e) {
        RawCall::Fast(order) => {
            return format!("w.{order}({bits}, {raw})?;");
        }
        RawCall::LeSpp if bits > 64 => {
            return format!("w.le_spp_wide({bits}, {raw}, {f})?;");
        }
        RawCall::LeSpp => {
            return format!("w.le_spp({bits}, {raw}, {f})?;");
        }
        RawCall::LeYamcs => {
            return format!("w.le_yamcs({bits}, {raw})?;");
        }
        RawCall::Ordered => {}
    }
    let wide = if bits > 64 {
        raw.to_string()
    } else {
        format!("{raw} as u128")
    };
    format!(
        "w.ordered({bits}, {}, {}, {wide})?;",
        tf(e.lsb()),
        byte_order(e)
    )
}

/// Writes the expression reading a boolean whose integer encoding has more
/// than 64 bits.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is an IntEnc.
/// * `f`  - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The expression: true for any raw value but 0.
fn read_wide_flag(vt: &VType, f: &str) -> String {
    let e = int_encoding(vt);
    let mut raw = wide_read(e, f);
    if e.bcd() {
        raw = format!(
            "pk::wide_bcd_decode({raw}, {}, {}, {f})?",
            e.bits,
            tf(e.packed())
        );
    }
    flag(&raw, f)
}

/// Writes the expression giving a boolean its raw value, refusing a raw
/// value other than 0 and 1 with InvalidValue (undefined 13).
///
/// # Arguments
///
/// * `raw` - The expression for the raw value, an unsigned integer.
/// * `f`   - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The expression.
fn flag(raw: &str, f: &str) -> String {
    format!(
        "match {raw} {{ 0 => false, 1 => true, _ => return \
         Err(PacketError::InvalidValue {{ field: {f} }}) }}"
    )
}

/// Writes the statement writing a boolean whose integer encoding has more
/// than 64 bits, as 1 or 0.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is an IntEnc.
/// * `x`  - The value to write.
/// * `f`  - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The statement.
fn write_wide_flag(vt: &VType, x: &str, f: &str) -> String {
    let e = int_encoding(vt);
    let raw =
        format!("pk::wide_from_unsigned(u128::from({x}), {}, {f})?", e.bits);
    wide_write(e, &raw, f)
}

/// Gives the expression for a value that encoding reaches: an entry of
/// the copy of a repeated container being written, or else as
/// [`Cx::place`] gives it.
///
/// # Arguments
///
/// * `cx`     - The generator's context.
/// * `n`      - The packet being encoded.
/// * `lc`     - The value's Local.
/// * `names`  - The field name of each of the packet's Locals.
/// * `copied` - The expression for each value of the copy's entries.
///
/// # Returns
///
/// The expression.
fn written_place(
    cx: Cx<'_>,
    n: &Node,
    lc: &Shared<Local>,
    names: &HashMap<Shared<Local>, String>,
    copied: &HashMap<Shared<Local>, String>,
) -> String {
    match copied.get(lc) {
        Some(x) => x.clone(),
        None => cx.place(n, lc, names),
    }
}

/// Gives the expression for a value of a copy of a repeated container
/// that encoding writes: the copy's member holding it, which after a
/// member that may be absent is an Option of a reference to it.
///
/// # Arguments
///
/// * `copy` - The expression for the copy.
/// * `en`   - The value and the members leading to it.
///
/// # Returns
///
/// The expression, and whether it passes a member that may be absent.
fn member_path(copy: &str, en: &CopyEntry<'_>) -> (String, bool) {
    let (mut x, mut through) = (copy.to_string(), false);
    let last = en.path.len() - 1;
    for (i, m) in en.path.iter().enumerate() {
        let id = &m.ident;
        x = match (through, m.optional && i < last) {
            (false, false) => format!("{x}.{id}"),
            (false, true) => format!("{x}.{id}.as_ref()"),
            (true, _) if m.optional => {
                format!("{x}.and_then(|q| q.{id}.as_ref())")
            }
            (true, _) => format!("{x}.map(|q| &q.{id})"),
        };
        through |= m.optional && i < last;
    }
    (x, through)
}

/// Gives the statement keeping the bytes on the wire of data a transform
/// decodes or encodes, for a comparison of its raw value.
///
/// # Arguments
///
/// * `k`     - Where the raw value is kept.
/// * `src`   - The expression for the bytes.
/// * `f`     - The field's name, as a Rust string literal, for errors.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// The statement.
fn keep_bytes(k: &str, src: &str, f: &str, alloc: bool) -> String {
    if alloc {
        format!("{k}.clear(); {k}.extend_from_slice({src});")
    } else {
        format!("pk::keep_bytes(&mut {k}, {src}, {f})?;")
    }
}

/// Gives the Rust type of a raw value and the expression for its zero.
///
/// # Arguments
///
/// * `rt`    - The raw value's type.
/// * `alloc` - Whether the code may allocate.
///
/// # Returns
///
/// The type and the zero: bytes have no `as` cast, so their zero is
/// their Default.
fn raw_zero(rt: &VType, alloc: bool) -> (String, String) {
    let ty = field_type(rt, alloc, false);
    let zero = if rt.kind == "binary" {
        "Default::default()".to_string()
    } else {
        format!("0 as {ty}")
    };
    (ty, zero)
}

/// Writes the expression reading an integer of more than 64 bits.
///
/// # Arguments
///
/// * `vt` - The integer's type, whose encoding is an IntEnc.
/// * `f`  - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The expression: a `u128` or `i128`.
fn read_wide(vt: &VType, f: &str) -> String {
    let e = int_encoding(vt);
    let mut x = wide_read(e, f);
    if e.bcd() {
        x = format!(
            "pk::wide_bcd_decode({x}, {}, {}, {f})?",
            e.bits,
            tf(e.packed())
        );
    }
    wide_value(vt, &x)
}

/// Converts the `u128` that an integer of more than 64 bits is read into
/// to the value its generated field holds.
///
/// # Arguments
///
/// * `vt` - The integer's type, whose encoding is an IntEnc.
/// * `x`  - The expression for the `u128` of the bits it holds, after any
///          BCD decoding.
///
/// # Returns
///
/// The expression: a `u128` or `i128`.
fn wide_value(vt: &VType, x: &str) -> String {
    let e = int_encoding(vt);
    if !vt.signed() {
        return x.to_string();
    }
    format!(
        "pk::wide_to_signed({x}, {}, IntEncoding::{})",
        e.bits,
        int_enc(vt)
    )
}

/// Writes the statement writing an integer of more than 64 bits.
///
/// # Arguments
///
/// * `vt` - The integer's type, whose encoding is an IntEnc.
/// * `x`  - The expression for the value.
/// * `f`  - The field's name, as a Rust string literal, for errors.
///
/// # Returns
///
/// The statement, which fails with OutOfRange when the encoding can't hold
/// the value.
fn write_wide(vt: &VType, x: &str, f: &str) -> String {
    let e = int_encoding(vt);
    let v = if e.bcd() && vt.signed() {
        // BCD holds no sign: a negative value fails as out of range.
        format!(
            "u128::try_from({x}).map_err(|_| PacketError::OutOfRange \
             {{ field: {f} }})?"
        )
    } else {
        format!("({x})")
    };
    let raw = if e.bcd() {
        format!(
            "pk::wide_bcd_encode({v}, {}, {}, {f})?",
            e.bits,
            tf(e.packed())
        )
    } else if vt.signed() {
        format!(
            "pk::wide_from_signed({v}, {}, IntEncoding::{}, {f})?",
            e.bits,
            int_enc(vt)
        )
    } else {
        format!("pk::wide_from_unsigned({v}, {}, {f})?", e.bits)
    };
    wide_write(e, &raw, f)
}

/// Gives the pattern binding `e` to an element of a slice: by value when
/// it is Copy, so that `e` can be used like a field.
///
/// # Arguments
///
/// * `vt` - The element's type.
///
/// # Returns
///
/// `e` or `&e`.
fn elem_pattern(vt: &VType) -> &'static str {
    if matches!(
        vt.kind.as_str(),
        "string" | "binary" | "aggregate" | "array"
    ) {
        "e"
    } else {
        "&e"
    }
}

/// Writes the expression writing a value's canonical text to the
/// formatter `f`, without allocating.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `x`  - The expression for the value.
///
/// # Returns
///
/// The expression, which returns a formatting error from the function it
/// is in.
fn describe(vt: &VType, x: &str) -> String {
    match vt.kind.as_str() {
        "aggregate" => {
            let Encoding::Aggregate(e) = &vt.enc else {
                panic!("an aggregate without an AggregateEnc")
            };
            let mut parts = Vec::new();
            let fields = e.members.iter().filter(|m| m.fixed.is_none());
            for (i, m) in fields.enumerate() {
                let sep = if i > 0 { ", " } else { "" };
                parts.push(format!(
                    "f.write_str({})?;",
                    rstr(&format!("{sep}{}=", m.ident))
                ));
                let at = format!("({x}).{}", m.ident);
                if m.optional {
                    let o = format!("o_{}", m.ident);
                    parts.push(format!(
                        "match &{at} {{ Some({o}) => {}, None => \
                         f.write_str(\"none\")? }};",
                        describe(&m.vtype, &o)
                    ));
                } else {
                    parts.push(describe(&m.vtype, &at) + ";");
                }
            }
            format!(
                "{{ f.write_char('{{')?; {} f.write_char('}}')? }}",
                parts.join(" ")
            )
        }
        "array" => {
            let el = describe(vt.elem(), "e");
            let pat = elem_pattern(vt.elem());
            format!(
                "{{ f.write_char('[')?; for (i, {pat}) in \
                 ({x}).iter().enumerate() {{ if i > 0 {{ f.write_str(\", \
                 \")?; }} {el}; }} f.write_char(']')? }}"
            )
        }
        "float" => format!("pk::describe_f64({x}, f)?"),
        "string" => format!("pk::describe_str(&{x}, f)?"),
        "binary" => format!("pk::describe_bytes(&{x}, f)?"),
        _ => format!("write!(f, \"{{}}\", {x})?"),
    }
}

/// What a packet's describe leaves out, which its `scan` gives their
/// defaults: the raw values a decoded packet keeps.
const LEFT_OUT: &str = "the raw values decoding keeps";

/// Writes the expression reading a value from the canonical text its
/// describe writes, with the scanner `s`.
///
/// # Arguments
///
/// * `vt`       - The value's type.
/// * `alloc`    - Whether the code holds its arrays, strings and binary
///                values in `Vec` and `String`.
/// * `field`    - The field, member or element's name, for errors.
/// * `optional` - Whether the value may be absent, `none`.
///
/// # Returns
///
/// The expression, of the field's type.
fn scan(vt: &VType, alloc: bool, field: &str, optional: bool) -> String {
    let f = rstr(field);
    if optional {
        return format!(
            "if s.none() {{ None }} else {{ Some({}) }}",
            scan(vt, alloc, field, false)
        );
    }
    match vt.kind.as_str() {
        "aggregate" => {
            let Encoding::Aggregate(e) = &vt.enc else {
                panic!("an aggregate without an AggregateEnc")
            };
            let fields = e.members.iter().filter(|m| m.fixed.is_none());
            let mut parts = Vec::new();
            for (i, m) in fields.enumerate() {
                let sep = if i > 0 { ", " } else { "" };
                parts.push(format!(
                    "{}: {{ s.lit({}, {}); {} }},",
                    m.ident,
                    rstr(&format!("{sep}{}=", m.ident)),
                    rstr(&m.ident),
                    scan(&m.vtype, alloc, &m.ident, m.optional)
                ));
            }
            format!(
                "{{ s.lit(\"{{\", {f}); let a = {} {{ {} }}; \
                 s.lit(\"}}\", {f}); a }}",
                ident(vt),
                parts.join(" ")
            )
        }
        "array" => {
            let el = scan(vt.elem(), alloc, field, false);
            if alloc {
                format!("s.list({f}, |s| {el})")
            } else {
                format!("s.fixed_list({f}, |s| {el})")
            }
        }
        "int" => format!("s.int({f})"),
        "float" => format!("s.float({f})"),
        "bool" => format!("s.boolean({f})"),
        "string" if alloc => format!("s.string({f})"),
        "string" => format!("s.fixed_string({f})"),
        "binary" if alloc => format!("s.bytes({f})"),
        "binary" => format!("s.fixed_bytes({f})"),
        _ => format!(
            "{t}(s.enumerated({f}, {}, {t}::labels()))",
            rstr(&vt.key),
            t = ident(vt)
        ),
    }
}

/// Writes the runtime's Checksum for an ErrorDetectCorrect algorithm.
///
/// # Arguments
///
/// * `spec` - The algorithm, as the model gives it.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The `pk::Checksum` expression; a custom one's fails with NoAlgorithm
/// while its hook isn't set.
fn checksum_spec(spec: &Spec, recs: &Records) -> String {
    let name = |kind: &str| match kind {
        "sum" => "Sum",
        "unix_sum" => "UnixSum",
        "fletcher" => "Fletcher",
        "adler32" => "Adler32",
        "luhn" => "Luhn",
        "verhoeff" => "Verhoeff",
        "damm" => "Damm",
        "xor" => "Xor",
        "parity" => "Parity",
        "sum_ones" => "SumOnes",
        "unix_sum_sysv" => "UnixSumSysv",
        "fletcher_a_first" => "FletcherAFirst",
        "fletcher_le" => "FletcherLe",
        k => panic!("unknown checksum {k}"),
    };
    match spec {
        Spec::Crc(width, poly, init, fin, ref_in, ref_out, swap, le) => {
            let le = match le {
                None => "None".to_string(),
                Some(le) => format!(
                    "Some(pk::LittleEndian {{ word: pk::DataWord::{:?}, \
                     tail: pk::DataTail::{:?} }})",
                    le.word, le.tail
                ),
            };
            format!(
                "pk::Checksum::Crc {{ width: {width}, poly: 0x{poly:x}, \
                 init: 0x{init:x}, final_xor: 0x{fin:x}, reflect_data: {}, \
                 reflect_remainder: {}, swap_remainder: {}, \
                 little_endian: {le} }}",
                tf(*ref_in),
                tf(*ref_out),
                tf(*swap)
            )
        }
        Spec::Custom(h) => {
            let h = h.get(recs);
            format!(
                "pk::Checksum::Custom(*hooks::{}.get().ok_or(\
                 PacketError::NoAlgorithm {{ name: {} }})?, {})",
                h.ident.to_uppercase(),
                rstr(&h.ident),
                rstr(&h.name)
            )
        }
        Spec::Named(n, None) => format!("pk::Checksum::{}", name(n)),
        Spec::Named(n, Some(b)) => format!("pk::Checksum::{}({b})", name(n)),
        Spec::Xor(b) => format!("pk::Checksum::Xor({b})"),
        Spec::Parity(odd) => format!("pk::Checksum::Parity({})", tf(*odd)),
    }
}

/// How Rust writes a check's region.
struct RustRegion;

impl RegionSyntax for RustRegion {
    fn start(&self, base: &str, skip: Option<i64>) -> String {
        match skip {
            Some(n) => format!("{base} + {n}"),
            None => base.into(),
        }
    }

    fn packet_end(&self, rw: &str) -> String {
        format!("{rw}.packet_end()")
    }

    fn minus(&self, e: &str, n: i64) -> String {
        format!("{e}.saturating_sub({n})")
    }

    fn pick(&self, pos: &str, start: &str, end: &str) -> String {
        format!("if {pos} >= {start} {{ {pos} }} else {{ {end} }}")
    }
}

/// What the free-standing parts of the generator read: the mission and
/// whether the code may allocate.
#[derive(Clone, Copy)]
struct Cx<'m> {
    /// The compiled mission.
    m: &'m Mission,
    /// Its records, which its handles are indices into.
    recs: &'m Records,
    /// Whether the code may allocate.
    alloc: bool,
    /// The value whose raw value the expressions being written also put
    /// in `raw<id>`, for a comparison with `useCalibratedValue` false, or
    /// whose members' and elements' raw values they put in
    /// `raw<id>_<n>`.
    keep: Option<&'m Local>,
    /// Where the expressions being written stand among the members and
    /// elements whose raw values `keep` keeps.
    keep_at: Option<KeepAt>,
    /// How many aggregates the expressions being written are members of,
    /// which numbers the locals each aggregate's members are reached by.
    aggs: usize,
    /// Whether the criteria being written read a field marked
    /// [`Local::withheld`] as absent when its ValidityCondition doesn't
    /// hold (see [`Exprs::holding`]).
    held: bool,
    /// The field they read as it is all the same: the one whose own
    /// condition they are.
    except: Option<Shared<Local>>,
}

impl<'m> Cx<'m> {
    /// Gives a Cx whose expressions keep a value's raw value, when the
    /// value keeps one.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    ///
    /// # Returns
    ///
    /// The Cx.
    fn keeping(self, l: &'m Local) -> Self {
        Cx {
            keep: (l.raw.is_some() || !l.raw_members.is_empty()).then_some(l),
            keep_at: KeepAt::all(l),
            ..self
        }
    }

    /// Gives a Cx for a member of the aggregate being read or written,
    /// which keeps the raw values of the member's own members and
    /// elements that the aggregate keeps.
    ///
    /// # Arguments
    ///
    /// * `ident` - The member's field name.
    ///
    /// # Returns
    ///
    /// The Cx.
    fn into_member(self, ident: &str) -> Self {
        let keep_at = match (self.keep, self.keep_at) {
            (Some(l), Some(k)) => k.member(l, ident),
            _ => None,
        };
        Cx {
            keep_at,
            aggs: self.aggs + 1,
            ..self
        }
    }

    /// Gives the Cxs for the elements of the array being read or written:
    /// one for every element that keeps raw values, with the condition on
    /// `i` (and `n`) that the loop is at it, and one for the rest.
    ///
    /// # Returns
    ///
    /// The conditions and their Cxs, and the Cx for the other elements.
    fn elements(self) -> (Vec<(String, Self)>, Self) {
        let rest = Cx {
            keep_at: None,
            ..self
        };
        let (Some(l), Some(k)) = (self.keep, self.keep_at) else {
            return (Vec::new(), rest);
        };
        let each = k
            .elements(l)
            .into_iter()
            .map(|(ix, k)| {
                (
                    element_is(ix, "i", "n", "/"),
                    Cx {
                        keep_at: Some(k),
                        ..self
                    },
                )
            })
            .collect();
        (each, rest)
    }

    /// Gives where the scalar being read or written keeps its raw value,
    /// and that raw value's type.
    ///
    /// # Returns
    ///
    /// `raw<id>` or `raw<id>_<n>`, and the type, or `None` when it keeps
    /// none.
    fn kept_at(&self) -> Option<(String, &'m std::sync::Arc<VType>)> {
        let l = self.keep?;
        if let Some(rt) = &l.raw {
            return Some((format!("raw{}", l.id), rt));
        }
        let n = self.keep_at?.leaf(l)?;
        Some((format!("raw{}_{n}", l.id), &l.raw_members[n].1))
    }

    /// Gives `raw<id>`, where the value being read or written keeps its
    /// raw value, and the raw value's Rust type.
    ///
    /// # Returns
    ///
    /// The name and the type, or `None` when it keeps none.
    fn kept(&self) -> Option<(String, String)> {
        let (k, rt) = self.kept_at()?;
        Some((k, field_type(rt, self.alloc, false)))
    }

    /// Wraps the expression for the bits an integer encoding of 64 bits or
    /// fewer holds, before any BCD encoding, so that it also puts the raw
    /// value they hold where the value being read or written keeps it.
    ///
    /// # Arguments
    ///
    /// * `vt`   - The value's type.
    /// * `e`    - Its encoding.
    /// * `bits` - The expression for the bits, a u64.
    ///
    /// # Returns
    ///
    /// The expression, the bits.
    fn keep_int(&self, vt: &VType, e: &IntEnc, bits: String) -> String {
        let Some((k, ty)) = self.kept() else {
            return bits;
        };
        let x = if e.signed() {
            format!(
                "pk::to_signed(b, {}, IntEncoding::{})",
                e.bits,
                int_enc(vt)
            )
        } else {
            "b".into()
        };
        format!("{{ let b = {bits}; {k} = {x} as {ty}; b }}")
    }

    /// Wraps the expression for the `u128` of the bits an integer
    /// encoding of more than 64 bits holds, before any BCD encoding, so
    /// that it also puts the raw value they hold where the value being read
    /// or written keeps it.
    ///
    /// # Arguments
    ///
    /// * `bits` - The expression for the bits.
    ///
    /// # Returns
    ///
    /// The expression, the bits.
    fn keep_wide(&self, bits: String) -> String {
        let Some((k, rt)) = self.kept_at() else {
            return bits;
        };
        let x = wide_value(rt, "b");
        format!("{{ let b = {bits}; {k} = {x}; b }}")
    }

    /// Wraps the expression for the raw value of a float encoding so that
    /// it also puts it where the value being read keeps it.
    ///
    /// # Arguments
    ///
    /// * `x` - The expression for the raw value, an f64.
    ///
    /// # Returns
    ///
    /// The expression, the raw value.
    fn keep_float(&self, x: String) -> String {
        match self.kept() {
            Some((k, _)) => format!("{{ let x = {x}; {k} = x; x }}"),
            None => x,
        }
    }

    /// Runs `f` with how decoding reaches values: the locals it read.
    ///
    /// # Arguments
    ///
    /// * `f` - What to run.
    ///
    /// # Returns
    ///
    /// What `f` gives.
    fn with_read<T>(self, f: impl FnOnce(Ref<'_>) -> T) -> T {
        let place = |lc: &Shared<Local>| self.v(lc);
        let size = |d: &DynSize| self.source(d, &place);
        f(Ref {
            size: &size,
            place: &place,
        })
    }

    /// Gives a value's Local.
    ///
    /// # Arguments
    ///
    /// * `lc` - Its handle.
    ///
    /// # Returns
    ///
    /// The Local.
    fn local(&self, lc: &Shared<Local>) -> &'m Local {
        lc.get(self.recs)
    }

    /// Says whether the criteria being written may find a value absent:
    /// one with an IncludeCondition, one they read as withheld by its
    /// ValidityCondition, or one read from the table the generated code
    /// keeps, which may have no value of it yet.
    ///
    /// # Arguments
    ///
    /// * `lc` - The value.
    ///
    /// # Returns
    ///
    /// Whether they may.
    fn absent_able(&self, lc: &Shared<Local>) -> bool {
        self.local(lc).optional
            || self.held_read(lc)
            || from_table(self.local(lc))
    }

    /// Gives a value that may be absent as an `Option` of a reference to
    /// it.
    ///
    /// # Arguments
    ///
    /// * `lc`    - The value, one [`Cx::absent_able`] says may be absent.
    /// * `place` - Gives the expression for a Local: for one read as
    ///             withheld, or from the table the generated code keeps,
    ///             already such an `Option`.
    ///
    /// # Returns
    ///
    /// The expression.
    fn opt_ref(&self, lc: &Shared<Local>, place: Place<'_>) -> String {
        // A value read from the table is already such an `Option`.
        if self.held_read(lc) || from_table(self.local(lc)) {
            place(lc)
        } else {
            format!("{}.as_ref()", place(lc))
        }
    }

    /// Gives a value's type.
    ///
    /// # Arguments
    ///
    /// * `lc` - Its handle.
    ///
    /// # Returns
    ///
    /// The type.
    fn vt(&self, lc: &Shared<Local>) -> &'m VType {
        self.local(lc).vt()
    }

    /// Gives the decoded value of a Local's local variable.
    ///
    /// # Arguments
    ///
    /// * `lc` - The Local.
    ///
    /// # Returns
    ///
    /// `v` and its number.
    fn v(&self, lc: &Shared<Local>) -> String {
        format!("v{}", self.local(lc).id)
    }

    /// Writes the StringSpec of a string type.
    ///
    /// # Arguments
    ///
    /// * `vt`  - The type, whose encoding is a StringEnc.
    /// * `r`   - Gives the expression for the value that gives a dynamic size.
    /// * `f`   - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// A reference to the spec, sized by its dynamic size when it has one.
    fn spec(&self, vt: &VType, r: Ref<'_>, f: &str) -> String {
        let s = string_spec(vt);
        let fixed = s
            .fixed
            .map_or_else(|| "None".into(), |x| format!("Some({x})"));
        let term = s.term.map_or_else(
            || "None".into(),
            |t| format!("Some(&[{}])", hex_items(t)),
        );
        let Encoding::String(e) = &vt.enc else {
            unreachable!("string_spec checked it")
        };
        let text = format!(
            "StringSpec {{ fixed_bits: {fixed}, max_bits: {}, terminator: \
             {term}, size_tag_bits: {}, tag_little: {}, charset: \
             pk::Charset::{}, tag_unit: pk::TagUnit::{:?}, must_fill: {}, \
             always_terminated: {}, sized: false }}",
            s.max,
            s.tag,
            tf(s.tag_little),
            charset(&e.charset),
            s.tag_unit,
            tf(s.must_fill),
            tf(s.always_terminated)
        );
        match &e.dyn_ {
            Some(d) => {
                format!("&({text}).sized({})", self.size(d, r, f))
            }
            None => format!("&{text}"),
        }
    }

    /// Writes the expression reading one value with BitReader `r`.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `f`     - The field's name, as a Rust string literal, for errors.
    /// * `r`     - Gives the expression for the value that gives a size or
    ///             count (a DynSize).
    /// * `depth` - Numbers the locals of nested aggregates.
    ///
    /// # Returns
    ///
    /// The expression, which returns the decoding error from the function it
    /// is in.
    fn read_expr(
        &self,
        vt: &VType,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) -> String {
        let mut x = self.read_value_expr(vt, f, r, depth);
        if lsb_bytes(vt) {
            x = format!(
                "{{ r.set_lsb(true); let v = {x}; r.set_lsb(false); v }}"
            );
        }
        let check = self.value_check(vt, "v", f, false);
        if check.is_empty() {
            return x;
        }
        format!("{{ let v = {x}; {check} v }}")
    }

    /// Writes read_expr's expression, in the reader's usual bit order.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `f`     - The field's name, as a Rust string literal, for errors.
    /// * `r`     - Gives the expression for the value that gives a size or
    ///             count.
    /// * `depth` - Numbers the locals of nested aggregates.
    ///
    /// # Returns
    ///
    /// The expression.
    fn read_value_expr(
        &self,
        vt: &VType,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) -> String {
        let alloc = self.alloc;
        match &vt.enc {
            Encoding::Aggregate(e) => self.read_aggregate(vt, e, f, r, depth),
            Encoding::Array(e) => {
                let gap = if matches!(e.gap, Count::Int(0)) {
                    String::new()
                } else {
                    format!(
                        "if i > 0 {{ r.skip({}, {f})?; }}",
                        self.amount(&Amount::count(&e.gap), r, f, true)
                    )
                };
                let (each, rest) = self.elements();
                let mut elem = rest.read_expr(&e.elem, f, r, depth + 1);
                // The elements that keep raw values, read apart.
                for (cond, cx) in each.iter().rev() {
                    let x = cx.read_expr(&e.elem, f, r, depth + 1);
                    elem = format!("if {cond} {{ {x} }} else {{ {elem} }}");
                }
                let n = self.count(e, r, f);
                if alloc {
                    return format!(
                        "{{ let n = {n}; let mut a = Vec::with_capacity(n); \
                         for i in 0..n {{ {gap} a.push({elem}); }} a }}"
                    );
                }
                let full = format!(
                    "return Err(PacketError::BadSize {{ field: {f} }})"
                );
                format!(
                    "{{ let n = {n}; let mut a = pk::FixedVec::<{}, \
                     {}>::new(); \
                     for i in 0..n {{ {gap} if a.push({elem}).is_err() {{ \
                     {full} }} }} a }}",
                    field_type(&e.elem, alloc, false),
                    e.max_count()
                )
            }
            Encoding::Xform(e) => {
                let (params, args) = if e.time {
                    ("d: &[u8]", "d")
                } else {
                    ("d: &[u8], o: &mut [u8]", "d, o")
                };
                let (h, by) = self.bound_hook(
                    e.decode.as_ref(),
                    &e.decode_inputs,
                    r.place,
                    params,
                    args,
                );
                let (with, by, n) = if by {
                    ("_with", "_by", ", _")
                } else {
                    ("", "", "")
                };
                let raw = match &e.dyn_ {
                    Some(d) => format!("Some({})", self.size(d, r, f)),
                    // What the algorithm takes of the rest of the packet.
                    None if e.rest => opt_size(None),
                    None => opt_size(Some(e.raw)),
                };
                let x = if e.time {
                    scaled_time(
                        Lang::Rust,
                        e,
                        &format!("r.time_from{with}({h}, {raw}, {f})?"),
                    )
                } else if alloc {
                    format!(
                        "pk::read_binary_from{by}(&mut r, {h}, {raw}, {}, \
                         {f})?",
                        e.cap
                    )
                } else {
                    format!(
                        "pk::read_fixed_binary_from{by}::<{}{n}>(&mut r, \
                         {h}, {raw}, {f})?",
                        e.cap
                    )
                };
                match self.kept() {
                    // The bytes on the wire, for a raw comparison.
                    Some((k, _)) => format!(
                        "{{ let p = r.position(); let x = {x}; {} x }}",
                        keep_bytes(
                            &k,
                            "&r.data()[p / 8..r.position() / 8]",
                            f,
                            alloc
                        )
                    ),
                    None => x,
                }
            }
            Encoding::Int(e) => self.read_int(vt, e, f, r),
            Encoding::Float(e) => {
                let raw = raw_read(e, f);
                let x = if e.native() {
                    format!("pk::float_from_raw({raw}, {})", e.bits)
                } else {
                    let wide = if e.bits > 64 {
                        raw
                    } else {
                        format!("{raw} as u128")
                    };
                    format!(
                        "pk::float_decode(pk::FloatFormat::{}, {}, {wide}, \
                         {f})?",
                        float_format(&e.fmt),
                        e.bits
                    )
                };
                let y = self.apply_cal(
                    vt.calibrator.as_ref(),
                    &self.raw_checked(vt, &self.keep_float(x), f, false),
                    f,
                    r.place,
                );
                // A calibrated integer type in a float encoding (undefined
                // 65): rounded as one in an integer encoding is.
                if vt.kind == "int" {
                    return self.rounded(vt, &y, f);
                }
                y
            }
            Encoding::Binary(e) => {
                // A value that isn't whole bytes, or whose size another
                // value gives in bits, is read by its bits.
                let way = if e.partial() || e.dyn_bits {
                    "binary"
                } else {
                    "bytes"
                };
                let read = if alloc {
                    way.to_string()
                } else {
                    format!("fixed_{way}::<{}>", e.bytes())
                };
                let n = match &e.dyn_ {
                    // In bits, where it need not be whole bytes.
                    Some(d) if e.dyn_bits => self.size(&d.in_bits(), r, f),
                    Some(d) => self.size(d, r, f),
                    None if e.rest => {
                        // The rest of the packet
                        // (negative-size:rest-of-packet).
                        return format!(
                            "{{ let n = r.rest_bytes({}, {f})?; \
                             r.{read}(n, {f})? }}",
                            e.bits / 8
                        );
                    }
                    None if e.partial() => e.bits.to_string(),
                    None => (e.bits / 8).to_string(),
                };
                let b = format!("r.{read}({n}, {f})?");
                // The rest of its last byte, where it is padded
                // (incomplete 6): unused bits; for a size in bits, only
                // its bits, where it isn't whole bytes.
                let b = if e.dyn_bits {
                    format!(
                        "{{ let n = {n}; let b = r.{read}(n, {f})?; \
                         r.check_binary_layout(n, {f})?; b }}"
                    )
                } else if e.pad > 0 && !e.variable() {
                    format!("{{ let b = {b}; r.pad({}, {f})?; b }}", e.pad)
                } else {
                    b
                };
                if vt.kind != "string" {
                    return b;
                }
                let fixed = if alloc { "" } else { "fixed_" };
                format!("pk::{fixed}string_from_bytes({b}, {f})?")
            }
            Encoding::String(_)
                if matches!(vt.kind.as_str(), "int" | "float") =>
            {
                // A number held as text (number-text:decimal-text), read
                // without allocating.
                let text = format!(
                    "pk::read_fixed_string::<{}, {}>(&mut r, {}, {f})?\
                     .as_str().as_bytes()",
                    str_cap(vt),
                    wire_region(vt),
                    self.spec(vt, r, f)
                );
                if vt.kind == "float" {
                    return format!("pk::float_from_text({text}, {f})?");
                }
                format!(
                    "(pk::int_from_text({text}, {}, {}, {f})? as {})",
                    vt.width_bits(),
                    vt.signed(),
                    field_type(vt, alloc, false)
                )
            }
            Encoding::String(_) => {
                let read = if alloc {
                    "read_string".to_string()
                } else {
                    format!(
                        "read_fixed_string::<{}, {}>",
                        str_cap(vt),
                        wire_region(vt)
                    )
                };
                let s = format!(
                    "pk::{read}(&mut r, {}, {f})?",
                    self.spec(vt, r, f)
                );
                if vt.kind == "bool" {
                    let bad = format!(
                        "return Err(PacketError::OutOfRange {{ field: {f} }})"
                    );
                    return format!(
                        "match {s}.as_str() {{ {} => true, {} => false, _ => \
                         {bad} }}",
                        rstr(&vt.one_string),
                        rstr(&vt.zero_string)
                    );
                }
                s
            }
        }
    }

    /// Writes the expression reading an aggregate.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The aggregate's type.
    /// * `e`     - Its encoding.
    /// * `f`     - The field's name, as a Rust string literal, for errors.
    /// * `r`     - Gives the expression for the value that gives a size or
    ///             count.
    /// * `depth` - Numbers the locals of nested aggregates.
    ///
    /// # Returns
    ///
    /// The expression.
    fn read_aggregate(
        &self,
        vt: &VType,
        e: &AggregateEnc,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) -> String {
        let a = format!("a{depth}_");
        let size = |d: &DynSize| match &d.member {
            // A member of an aggregate enclosing this one's.
            Some(_) if d.up > 0 => r.call(&outward(d)),
            Some(m) if !m.is_empty() => format!("{a}{m}"),
            _ => r.call(d),
        };
        let inner = Ref {
            size: &size,
            place: r.place,
        };
        let reads: Vec<(String, String)> = e
            .members
            .iter()
            .map(|m| {
                let x = self.into_member(&m.ident).read_expr(
                    &m.vtype,
                    f,
                    inner,
                    depth + 1,
                );
                (m.ident.clone(), x)
            })
            .collect();
        // A member encoding may fill in is optional.
        let held = |i: &str, x: &str| match e
            .members
            .iter()
            .any(|m| m.ident == i && m.fill.is_some())
        {
            true => format!("Some({x})"),
            false => x.to_string(),
        };
        let vi = ident(vt);
        // A copy of a repeated container, the one aggregate with members it
        // is fixed at or criteria of its own, is built from its entries'
        // values instead.
        debug_assert!(
            e.checks.is_empty() && e.members.iter().all(|m| m.fixed.is_none())
        );
        if !member_sources(e).is_empty() {
            // Read members into locals, in order, so later ones, and those
            // of aggregates inside them, can use them.
            let lets: Vec<String> = reads
                .iter()
                .map(|(i, x)| format!("let {a}{i} = {x};"))
                .collect();
            let fields: Vec<String> = reads
                .iter()
                .map(|(i, _)| format!("{i}: {}", held(i, &format!("{a}{i}"))))
                .collect();
            format!("{{ {} {vi} {{ {} }} }}", lets.join(" "), fields.join(", "))
        } else {
            let fields: Vec<String> = reads
                .iter()
                .map(|(i, x)| format!("{i}: {}", held(i, x)))
                .collect();
            format!("{vi} {{ {} }}", fields.join(", "))
        }
    }

    /// Gives the statement that writes a raw value in a float encoding,
    /// keeping the raw value its bits hold where a raw comparison reads
    /// it.
    ///
    /// # Arguments
    ///
    /// * `e` - The encoding.
    /// * `y` - The expression for the raw value, a double.
    /// * `f` - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// The statement.
    fn float_write(&self, e: &FloatEnc, y: &str, f: &str) -> String {
        let kept = self.kept();
        if e.native() {
            let mut b = format!("pk::float_to_raw({y}, {})", e.bits);
            if let Some((k, _)) = &kept {
                // The raw value as the bits written hold it.
                b = format!(
                    "{{ let b = {b}; {k} = pk::float_from_raw(b, {}); b }}",
                    e.bits
                );
            }
            return raw_write(e, &b, f);
        }
        let fmt = format!("pk::FloatFormat::{}", float_format(&e.fmt));
        let mut raw = format!("pk::float_encode({fmt}, {}, {y}, {f})?", e.bits);
        if let Some((k, _)) = &kept {
            raw = format!(
                "{{ let b = {raw}; {k} = pk::float_decode({fmt}, {}, b, \
                 {f})?; b }}",
                e.bits
            );
        }
        let raw = if e.bits > 64 {
            raw
        } else {
            format!("({raw} as u64)")
        };
        raw_write(e, &raw, f)
    }

    /// Gives the expression that rounds a calibrated integer's
    /// engineering value to the integer its type holds, as
    /// `--resolve-open calibrated-rounding` says (undefined 14).
    ///
    /// # Arguments
    ///
    /// * `vt` - The integer's type.
    /// * `y`  - The expression for the engineering value, a double.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// The expression, of the field's type.
    fn rounded(&self, vt: &VType, y: &str, f: &str) -> String {
        let (lo, lim) = eng_bounds(Lang::Rust, vt);
        format!(
            "pk::round_to_int({y}, {lo}, {lim}, {f}, {})? as {}",
            self.round_mode(vt),
            field_type(vt, self.alloc, false)
        )
    }

    /// Writes the expression reading a value with an integer encoding.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `e`  - Its encoding.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    /// * `r`  - Gives the expression for a Local a calibrator uses.
    ///
    /// # Returns
    ///
    /// The expression.
    fn read_int(&self, vt: &VType, e: &IntEnc, f: &str, r: Ref<'_>) -> String {
        let role = int_role(vt);
        match int_width(vt, e) {
            IntWidth::Wide if role == IntRole::Enum => {
                return format!("{}({})", ident(vt), read_wide(vt, f));
            }
            IntWidth::Wide => return read_wide(vt, f),
            IntWidth::WideFlag => return read_wide_flag(vt, f),
            IntWidth::Narrow | IntWidth::WideRaw => {}
        }
        let raw = self.bits_read(vt, e, f);
        let enc = format!("IntEncoding::{}", int_enc(vt));
        match role {
            IntRole::Rounded => {
                let y = self.apply_cal(
                    vt.calibrator.as_ref(),
                    &self.raw_checked(vt, &self.int_f64(vt, f), f, false),
                    f,
                    r.place,
                );
                self.rounded(vt, &y, f)
            }
            IntRole::Signed => format!(
                "pk::to_signed({raw}, {}, {enc}) as i{}",
                e.bits,
                vt.width()
            ),
            IntRole::Unsigned => format!("{raw} as u{}", vt.width()),
            IntRole::Enum if vt.signed() => {
                format!(
                    "{}(pk::to_signed({raw}, {}, {enc}))",
                    ident(vt),
                    e.bits
                )
            }
            IntRole::Enum => format!("{}({raw} as i64)", ident(vt)),
            IntRole::Flag if e.bits > 1 => flag(&raw, f),
            IntRole::Flag => format!("{raw} != 0"),
            IntRole::Real => self.apply_cal(
                vt.calibrator.as_ref(),
                &self.raw_checked(vt, &self.int_f64(vt, f), f, false),
                f,
                r.place,
            ),
        }
    }

    /// Writes the expression reading the bits of an integer encoding of 64
    /// bits or fewer, BCD decoded, keeping the raw value they hold when
    /// the value being read keeps it.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `e`  - Its encoding.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// The expression, a u64.
    fn bits_read(&self, vt: &VType, e: &IntEnc, f: &str) -> String {
        let mut raw = raw_read(e, f);
        if e.bcd() {
            raw = format!(
                "pk::bcd_decode({raw}, {}, {}, {f})?",
                e.bits,
                tf(e.packed())
            );
        }
        self.keep_int(vt, e, raw)
    }

    /// Writes the expression reading the raw integer encoding of a float or
    /// calibrated integer as an f64, as its calibrator takes it.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, whose encoding is an IntEnc.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// The expression: pk::int_to_f64 of the raw value, or for more than 64
    /// bits pk::wide_int_to_f64 of the `u128` it is read into.
    fn int_f64(&self, vt: &VType, f: &str) -> String {
        let e = int_encoding(vt);
        let enc = format!("IntEncoding::{}", int_enc(vt));
        let packed = tf(e.packed());
        if e.bits <= 64 {
            let raw = self.bits_read(vt, e, f);
            return format!("pk::int_to_f64({raw}, {}, {enc})", e.bits);
        }
        let mut raw = wide_read(e, f);
        if e.bcd() {
            raw = format!(
                "pk::wide_bcd_decode({raw}, {}, {packed}, {f})?",
                e.bits
            );
        }
        let raw = self.keep_wide(raw);
        format!("pk::wide_int_to_f64({raw}, {}, {enc})", e.bits)
    }

    /// Wraps the expression for a calibrated value's raw value, a double,
    /// so that it fails with OutOfRange where the type's ValidRange
    /// applies to the raw value (`validRangeAppliesToCalibrated="false"`)
    /// and the value lies outside it: decoding, unless
    /// `valid-range:accept` takes it; encoding, always, on the value
    /// rounded as an integer encoding rounds it.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The value's type.
    /// * `x`      - The expression for the raw value.
    /// * `f`      - The field's name, as a Rust string literal, for errors.
    /// * `encode` - Whether the value is being encoded, not decoded.
    ///
    /// # Returns
    ///
    /// The expression, the raw value; `x` itself where nothing is checked.
    fn raw_checked(
        &self,
        vt: &VType,
        x: &str,
        f: &str,
        encode: bool,
    ) -> String {
        if vt.valid_raw.is_empty() || !(encode || checks_range(self.m)) {
            return x.into();
        }
        let (v, rounding) =
            match (&vt.enc, encode) {
                (Encoding::Int(e), true) => {
                    (
                        "v",
                        format!(
                    " let v = pk::round_to_int(x, {}, f64::INFINITY, {f}, \
                     {})?;",
                    if e.signed() { "f64::NEG_INFINITY" } else { "0.0" },
                    self.round_mode(vt)
                ),
                    )
                }
                _ => ("x", String::new()),
            };
        let tests: Vec<String> = vt
            .valid_raw
            .iter()
            .map(|b| format!("({})", in_band(b, v)))
            .collect();
        format!(
            "{{ let x = {x};{rounding} if !({}) {{ return \
             Err(PacketError::OutOfRange {{ field: {f} }}); }} x }}",
            tests.join(" || ")
        )
    }

    /// Gives the runtime's value for how a value of a type is rounded to an
    /// integer (see [`rounding`]).
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    ///
    /// # Returns
    ///
    /// The value's expression.
    fn round_mode(&self, vt: &VType) -> &'static str {
        rounding_name(rounding(vt, self.m))
    }

    /// Writes the statement writing an f64, rounded, as the raw integer
    /// encoding of a float or calibrated integer.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, whose encoding is an IntEnc.
    /// * `y`  - The expression for the value, after any inverse calibrator.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// The statement, which fails with OutOfRange when the encoding can't
    /// hold the rounded value.
    fn f64_int_write(&self, vt: &VType, y: &str, f: &str) -> String {
        let e = int_encoding(vt);
        let enc = format!("IntEncoding::{}", int_enc(vt));
        let packed = tf(e.packed());
        let mode = self.round_mode(vt);
        if e.bits <= 64 {
            let mut raw = self.keep_int(
                vt,
                e,
                format!("pk::f64_to_int({y}, {}, {enc}, {f}, {mode})?", e.bits),
            );
            if e.bcd() {
                raw = format!(
                    "pk::bcd_encode({raw}, {}, {packed}, {f})?",
                    e.bits
                );
            }
            return raw_write(e, &raw, f);
        }
        let mut raw = self.keep_wide(format!(
            "pk::f64_to_wide({y}, {}, {enc}, {f}, {mode})?",
            e.bits
        ));
        if e.bcd() {
            raw = format!(
                "pk::wide_bcd_encode({raw}, {}, {packed}, {f})?",
                e.bits
            );
        }
        wide_write(e, &raw, f)
    }

    /// Writes the statement giving the value of a member encoding fills in
    /// from the length of the array it counts when the application leaves
    /// it out, as Yamcs does (`--match-implementation
    /// member-reference:yamcs`), in `s<k>_<member>`.
    ///
    /// # Arguments
    ///
    /// * `m`  - The member.
    /// * `fl` - How it is filled in.
    /// * `g`  - The local the aggregate is reached by.
    /// * `k`  - The aggregate's depth among aggregates.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// The statement.
    fn filled(
        &self,
        m: &Member,
        fl: &MemberFill,
        g: &str,
        k: usize,
        f: &str,
    ) -> String {
        let mut len = format!("{g}.{}.len()", fl.array);
        if fl.size.positive {
            len = format!("pk::positive({len}, {f})?");
        }
        let ty = field_type(&m.vtype, self.alloc, false);
        format!(
            "let s{k}_{id}: {ty} = match {g}.{id} {{ Some(v) => v, None => \
             {ty}::try_from(pk::size_source({len}, {}, {f})?).map_err(|_| \
             PacketError::OutOfRange {{ field: {f} }})? }};",
            size_args(Lang::Rust, &fl.size),
            id = m.ident,
        )
    }

    /// Writes the statement writing a value with BitWriter `w`.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `x`  - The expression for the value: a place or a literal.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    /// * `r`  - Gives the expression for a value that gives a size or count.
    ///
    /// # Returns
    ///
    /// The statement; a value outside its type's valid ranges fails with
    /// OutOfRange.
    fn write_stmt(&self, vt: &VType, x: &str, f: &str, r: Ref<'_>) -> String {
        let stmt = self.write_value_stmt(vt, x, f, r);
        let check = self.value_check(vt, x, f, true);
        if check.is_empty() {
            return stmt;
        }
        format!("{{ {check} {stmt} }}")
    }

    /// Writes the statement that refuses a value its type doesn't allow:
    /// one outside its valid ranges, with OutOfRange, which encoding
    /// always refuses and decoding refuses unless `--resolve-open
    /// valid-range:accept` was given; and an enumerated value no label
    /// lists, with InvalidValue, unless `--resolve-open
    /// unlisted-enum:accept` was given.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The value's type.
    /// * `x`      - The expression for the value.
    /// * `f`      - The field's name, as a Rust string literal, for errors.
    /// * `encode` - Whether the value is being encoded, not decoded.
    ///
    /// # Returns
    ///
    /// The statement, or nothing if the value needs no check.
    fn value_check(
        &self,
        vt: &VType,
        x: &str,
        f: &str,
        encode: bool,
    ) -> String {
        match refusal(vt, self.m, encode) {
            None => return String::new(),
            Some(Refusal::Unlisted) => {
                return format!(
                    "if ({x}).label().is_none() {{ return \
                     Err(PacketError::InvalidValue {{ field: {f} }}); }}"
                );
            }
            Some(Refusal::Text {
                code_points,
                pattern,
            }) => {
                let mut tests = Vec::new();
                if let Some((lo, hi)) = code_points {
                    let range = match (lo > 0, hi != i64::MAX) {
                        (_, true) => Some(format!("{lo}..={hi}")),
                        (true, false) => Some(format!("{lo}..")),
                        (false, false) => None,
                    };
                    if let Some(range) = range {
                        tests.push(format!(
                            "!({x}).chars().all(|c| ({range}).contains(&(c \
                             as i64)))"
                        ));
                    }
                }
                if let Some(i) = pattern {
                    tests.push(format!(
                        "!pk::dfa_match(&{}, ({x}).as_bytes())",
                        pattern_name(PATTERN, i)
                    ));
                }
                if tests.is_empty() {
                    return String::new();
                }
                return format!(
                    "if {} {{ return Err(PacketError::OutOfRange {{ field: \
                     {f} }}); }}",
                    tests.join(" || ")
                );
            }
            Some(Refusal::OutOfRange) => {}
        }
        let tests: Vec<String> = vt
            .valid
            .iter()
            .map(|b| {
                if vt.wide() || vt.kind == "int" {
                    int_band_test(vt, b, x)
                } else {
                    in_band(b, x)
                }
            })
            .map(|t| format!("({t})"))
            .collect();
        format!(
            "if !({}) {{ return Err(PacketError::OutOfRange {{ field: \
             {f} }}); }}",
            tests.join(" || ")
        )
    }

    /// Writes write_stmt's statement, without the check of the valid
    /// ranges.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `x`  - The expression for the value.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    /// * `r`  - Gives the expression for a value that gives a size or count.
    ///
    /// # Returns
    ///
    /// The statement, with the writer least significant bit first around it
    /// for such a string or binary value.
    fn write_value_stmt(
        &self,
        vt: &VType,
        x: &str,
        f: &str,
        r: Ref<'_>,
    ) -> String {
        let s = self.write_bytes_stmt(vt, x, f, r);
        if lsb_bytes(vt) {
            return format!("{{ w.set_lsb(true); {s} w.set_lsb(false); }}");
        }
        s
    }

    /// Writes write_value_stmt's statement, in the writer's usual bit
    /// order.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `x`  - The expression for the value.
    /// * `f`  - The field's name, as a Rust string literal, for errors.
    /// * `r`  - Gives the expression for a value that gives a size or count.
    ///
    /// # Returns
    ///
    /// The statement; it fails with BadSize when an array or binary value
    /// doesn't have the size its DynSize gives, and with NotInvertible when
    /// its calibrator can't be inverted.
    fn write_bytes_stmt(
        &self,
        vt: &VType,
        x: &str,
        f: &str,
        r: Ref<'_>,
    ) -> String {
        let bad = format!("return Err(PacketError::BadSize {{ field: {f} }});");
        let not_inv = || {
            format!("return Err(PacketError::NotInvertible {{ field: {f} }});")
        };
        let data = if vt.kind == "string" {
            format!("{x}.as_bytes()")
        } else {
            format!("&{x}")
        };
        match &vt.enc {
            Encoding::Aggregate(e) => {
                // The aggregate is reached by g<n>, and a member encoding
                // fills in by s<n>_<member>, n its depth among aggregates:
                // those inside it may be in elements also named `e`.
                let k = self.aggs;
                let g = format!("g{k}");
                let fill = |m: &str| {
                    e.members.iter().any(|x| x.ident == m && x.fill.is_some())
                };
                let size = |d: &DynSize| match &d.member {
                    // A member of an aggregate enclosing this one's.
                    Some(_) if d.up > 0 => r.call(&outward(d)),
                    Some(m) if fill(m) => format!("s{k}_{m}"),
                    Some(m) if !m.is_empty() => format!("{g}.{m}"),
                    _ => r.call(d),
                };
                let inner = Ref {
                    size: &size,
                    place: r.place,
                };
                // A copy of a repeated container, the one aggregate with
                // members it is fixed at or criteria of its own, is written
                // by its entries instead.
                debug_assert!(
                    e.checks.is_empty()
                        && e.members.iter().all(|m| m.fixed.is_none())
                );
                let mut parts = Vec::new();
                let named = !member_sources(e).is_empty();
                let at = if named {
                    parts.push(format!("let {g} = &{x};"));
                    g.clone()
                } else {
                    x.to_string()
                };
                for m in &e.members {
                    let mut v = format!("{at}.{}", m.ident);
                    if let Some(fl) = &m.fill {
                        parts.push(self.filled(m, fl, &g, k, f));
                        v = format!("s{k}_{}", m.ident);
                    }
                    parts.push(
                        self.into_member(&m.ident)
                            .write_stmt(&m.vtype, &v, f, inner),
                    );
                }
                format!("{{ {} }}", parts.join(" "))
            }
            Encoding::Array(e) => {
                let gap = if matches!(e.gap, Count::Int(0)) {
                    String::new()
                } else {
                    format!(
                        "if i > 0 {{ w.skip({}, {f})?; }}",
                        self.amount(&Amount::count(&e.gap), r, f, true)
                    )
                };
                // Copies that encoding writes one value into
                // (repeat-encode:same-value) are given that one.
                let (want, each) = if e.same {
                    ("1", ".cycle().take(n)")
                } else {
                    ("n", "")
                };
                format!(
                    "{{ let n = {}; if {x}.len() != {want} {{ {bad} }} for \
                     (i, {}) in \
                     {x}.iter(){each}.enumerate() {{ {gap} {} }} }}",
                    self.count(e, r, f),
                    elem_pattern(&e.elem),
                    {
                        let (each, rest) = self.elements();
                        let mut w = rest.write_stmt(&e.elem, "e", f, r);
                        for (cond, cx) in each.iter().rev() {
                            let x = cx.write_stmt(&e.elem, "e", f, r);
                            w = format!("if {cond} {{ {x} }} else {{ {w} }}");
                        }
                        w
                    }
                )
            }
            Encoding::Xform(e) => {
                let (params, args) = if e.time {
                    ("s: f64, o: &mut [u8]", "s, o")
                } else {
                    ("d: &[u8], o: &mut [u8]", "d, o")
                };
                let (h, by) = self.bound_hook(
                    e.encode.as_ref(),
                    &e.encode_inputs,
                    r.place,
                    params,
                    args,
                );
                let with = if by { "_with" } else { "" };
                let raw = match &e.dyn_ {
                    Some(d) => format!("Some({})", self.size(d, r, f)),
                    // What the algorithm makes, up to the most.
                    None if e.rest => opt_size(None),
                    None => opt_size(Some(e.raw)),
                };
                let cap = e.bits() / 8;
                let s = if e.time {
                    let x = unscaled_time(Lang::Rust, e, x);
                    format!("w.time_to{with}({h}, {x}, {raw}, {cap}, {f})?;")
                } else {
                    format!("w.binary_to{with}({h}, &{x}, {raw}, {cap}, {f})?;")
                };
                match self.kept() {
                    // The bytes on the wire, for a raw comparison.
                    Some((k, _)) => format!(
                        "{{ let p = w.position(); {s} {} }}",
                        keep_bytes(
                            &k,
                            "&w.buf[p / 8..w.position() / 8]",
                            f,
                            self.alloc
                        )
                    ),
                    None => s,
                }
            }
            Encoding::Binary(e) if e.dyn_bits => {
                // A size in bits, held right-aligned in the bytes that
                // hold its bits, occupying only its bits where it isn't
                // whole bytes (incomplete 6).
                let d = e.dyn_.as_ref().expect("a size in bits").in_bits();
                let n = self.size(&d, r, f);
                format!(
                    "{{ let n = {n}; if {x}.len() != n.div_ceil(8) {{ {bad} }} \
                         pk::write_binary_bits(w, {data}, n, {f})?; \
                         w.check_binary_layout(n, {f})?; }}"
                )
            }
            Encoding::Binary(e) if e.dyn_.is_some() => {
                let d = e.dyn_.as_ref().expect("checked");
                let n = self.size(d, r, f);
                format!(
                    "{{ let n = {n}; if {x}.len() != n {{ {bad} }} \
                         w.bytes({data})?; }}"
                )
            }
            Encoding::Int(e) => {
                let role = int_role(vt);
                match int_width(vt, e) {
                    IntWidth::Wide if role == IntRole::Enum => {
                        return write_wide(vt, &format!("{x}.0"), f);
                    }
                    IntWidth::Wide => return write_wide(vt, x, f),
                    IntWidth::WideFlag => return write_wide_flag(vt, x, f),
                    IntWidth::Narrow | IntWidth::WideRaw => {}
                }
                let bits = e.bits;
                let enc = format!("IntEncoding::{}", int_enc(vt));
                let mut raw = match role {
                    IntRole::Rounded => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        let y = self.invert_cal(
                            vt.calibrator.as_ref(),
                            &format!("{x} as f64"),
                            f,
                            r.place,
                            vt.refuse_inverse,
                        );
                        let y = self.raw_checked(vt, &y, f, true);
                        let write = self.f64_int_write(vt, &y, f);
                        return past_checked(vt, x, f, write);
                    }
                    IntRole::Signed => {
                        format!(
                            "pk::from_signed({x} as i64, {bits}, {enc}, {f})?"
                        )
                    }
                    IntRole::Unsigned => {
                        format!("pk::from_unsigned({x} as u64, {bits}, {f})?")
                    }
                    IntRole::Enum => {
                        format!("pk::from_signed({x}.0, {bits}, {enc}, {f})?")
                    }
                    IntRole::Flag => {
                        self.keep_int(vt, e, format!("{x} as u64"))
                    }
                    IntRole::Real => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        let y = self.invert_cal(
                            vt.calibrator.as_ref(),
                            x,
                            f,
                            r.place,
                            vt.refuse_inverse,
                        );
                        let y = self.raw_checked(vt, &y, f, true);
                        return self.f64_int_write(vt, &y, f);
                    }
                };
                if e.bcd() {
                    raw = format!(
                        "pk::bcd_encode({raw}, {bits}, {}, {f})?",
                        tf(e.packed())
                    );
                }
                raw_write(e, &raw, f)
            }
            Encoding::Float(e) => {
                if !invertible(vt) {
                    return not_inv();
                }
                // A calibrated integer type in a float encoding (undefined
                // 65), whose value is taken back as a double.
                let int = vt.kind == "int";
                let v = if int { format!("{x} as f64") } else { x.into() };
                let y = self.invert_cal(
                    vt.calibrator.as_ref(),
                    &v,
                    f,
                    r.place,
                    vt.refuse_inverse,
                );
                let mut y = self.raw_checked(vt, &y, f, true);
                if refuses_overflow(self.m, e) {
                    y = format!("pk::float_fit({y}, {}, {f})?", e.bits);
                }
                let write = self.float_write(e, &y, f);
                if int {
                    return past_checked(vt, x, f, write);
                }
                write
            }
            Encoding::Binary(e) if e.rest => {
                format!("pk::write_rest(w, {data}, {}, {f})?;", e.bits / 8)
            }
            Encoding::Binary(e) if e.partial() && e.pad > 0 => {
                // The rest of its last byte, where it is padded
                // (incomplete 6): zeros.
                format!(
                    "{{ pk::write_binary_bits(w, {data}, {}, {f})?; \
                     w.zeros({})?; }}",
                    e.bits, e.pad
                )
            }
            Encoding::Binary(e) if e.partial() => {
                format!("pk::write_binary_bits(w, {data}, {}, {f})?;", e.bits)
            }
            Encoding::Binary(e) => {
                format!("pk::write_binary(w, {data}, {}, {f})?;", e.bits / 8)
            }
            Encoding::String(_) if vt.kind == "bool" => {
                let s = format!(
                    "if {x} {{ {} }} else {{ {} }}",
                    rstr(&vt.one_string),
                    rstr(&vt.zero_string)
                );
                format!(
                    "pk::write_string(w, {}, {s}, {f})?;",
                    self.spec(vt, r, f)
                )
            }
            Encoding::String(_)
                if matches!(vt.kind.as_str(), "int" | "float") =>
            {
                // A number held as text (number-text:decimal-text), written
                // without allocating.
                let text = if vt.kind == "float" {
                    format!("pk::float_to_text({x}, &mut b)")
                } else {
                    format!(
                        "pk::int_to_text(i128::from({x}), {}, {}, {f}, &mut \
                         b)?",
                        vt.width_bits(),
                        vt.signed()
                    )
                };
                format!(
                    "{{ let mut b = [0u8; pk::NUMBER_TEXT_MAX]; \
                     pk::write_string(w, {}, {text}, {f})?; }}",
                    self.spec(vt, r, f)
                )
            }
            Encoding::String(_) => {
                format!(
                    "pk::write_string(w, {}, &{x}, {f})?;",
                    self.spec(vt, r, f)
                )
            }
        }
    }

    /// Gives the expression making a custom algorithm's inputs, of the
    /// type [`RustEmitter::inputs_struct`] writes.
    ///
    /// # Arguments
    ///
    /// * `h`      - The algorithm's hook.
    /// * `inputs` - This use's inputs, in the hook's order.
    /// * `place`  - Gives the expression for a Local, an `Option` for one
    ///              that may be absent.
    ///
    /// # Returns
    ///
    /// The struct expression. An input absent here that the hook's
    /// function always has, which only an alarm of that value takes, ends
    /// the alarm's method with none if it is.
    fn hook_inputs(
        &self,
        h: &Hook,
        inputs: &[Input],
        place: Place<'_>,
    ) -> String {
        let fields: Vec<String> = h
            .inputs
            .iter()
            .zip(inputs)
            .map(|(hi, i)| {
                format!("{}: {}", hi.ident, self.input_value(hi, i, place))
            })
            .collect();
        format!("hooks::{} {{ {} }}", inputs_type(h), fields.join(", "))
    }

    /// Gives the function a transform's runtime call is given: the
    /// application's own, or, for an algorithm with inputs, a closure
    /// that gives it this use's inputs first.
    ///
    /// # Arguments
    ///
    /// * `h`      - The hook, or `None` for a way the document doesn't
    ///              give.
    /// * `inputs` - This use's inputs, in the hook's order.
    /// * `place`  - Gives the expression for a Local.
    /// * `params` - The closure's parameters, such as `d: &[u8]`.
    /// * `args`   - What it passes on after the inputs, such as `d`.
    ///
    /// # Returns
    ///
    /// The `Option` expression, and whether it is a closure, which the
    /// runtime's generic `_with` and `_by` calls take.
    fn bound_hook(
        &self,
        h: Option<&Shared<Hook>>,
        inputs: &[Input],
        place: Place<'_>,
        params: &str,
        args: &str,
    ) -> (String, bool) {
        let Some(b) = bound_call(h, inputs, self.recs) else {
            return (transform_hook(h, self.recs), false);
        };
        (
            format!(
                "hooks::{}.get().map(|g| {{ let i = {}; move |{params}| \
                 g(&i, {args}) }})",
                b.hook.ident.to_uppercase(),
                self.hook_inputs(b.hook, b.inputs, place)
            ),
            true,
        )
    }

    /// Gives what a custom checksum with inputs is computed with: the
    /// statement taking its function into `g`, and its inputs.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The statement, the inputs' expression and the algorithm's name as
    /// a literal, or `None` for any other check, which the runtime's
    /// Checksum computes.
    fn bound_sum(
        &self,
        c: &Check,
        place: Place<'_>,
    ) -> Option<(String, String, String)> {
        let b = bound_check(c, self.recs)?;
        Some((
            format!(
                "let g = *hooks::{}.get().ok_or(PacketError::NoAlgorithm \
                 {{ name: {} }})?;",
                b.hook.ident.to_uppercase(),
                rstr(&b.hook.ident)
            ),
            self.hook_inputs(b.hook, b.inputs, place),
            rstr(&b.hook.name),
        ))
    }

    /// Gives the expression for one field of a custom algorithm's inputs.
    ///
    /// # Arguments
    ///
    /// * `hi`    - The input, as the hook has it.
    /// * `i`     - The input, as this use binds it.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The expression, of the type [`input_type`] names.
    fn input_value(
        &self,
        hi: &HookInput,
        i: &Input,
        place: Place<'_>,
    ) -> String {
        let Input::Value(lc, path, vt, raw) = i else {
            let Input::Const(text) = i else {
                unreachable!()
            };
            return rstr(text);
        };
        let l = self.local(lc);
        let f = rstr(&l.name);
        let one = |base: &str| match raw {
            Some(RawInput::Kept) => self.raw_at(lc, path, base),
            Some(RawInput::Text) => format!(
                "if {} {{ {} }} else {{ {} }}",
                reach(base, path, &f),
                rstr(&vt.one_string),
                rstr(&vt.zero_string)
            ),
            Some(RawInput::Bytes) => {
                format!("{}.as_bytes()", reach(base, path, &f))
            }
            None => input_borrow(vt, &reach(base, path, &f)),
        };
        if self.held_read(lc) {
            // Withheld by its ValidityCondition: absent, under
            // withheld-input:absent, which makes the input optional.
            return format!(
                "match {} {{ Some(o) => Some({}), None => None }}",
                self.opt_ref(lc, place),
                one("(*o)")
            );
        }
        match (l.optional, hi.optional) {
            (true, true) => format!(
                "match &{} {{ Some(o) => Some({}), None => None }}",
                place(lc),
                one("(*o)")
            ),
            (true, false) => one(&format!(
                "(*match {}.as_ref() {{ Some(o) => o, None => return Ok(None) \
                 }})",
                place(lc)
            )),
            (false, true) => format!("Some({})", one(&place(lc))),
            (false, false) => one(&place(lc)),
        }
    }

    /// Gives the expression for a raw value a value keeps: `raw<id>`,
    /// there when its value is; a member's or element's `raw<id>_<n>`,
    /// there when the element is, which reaching it in the value checks.
    ///
    /// # Arguments
    ///
    /// * `lc`   - The value's Local.
    /// * `path` - The member and element steps into it.
    /// * `base` - The expression for the value, which an element is
    ///            reached in.
    ///
    /// # Returns
    ///
    /// The expression.
    fn raw_at(
        &self,
        lc: &Shared<Local>,
        path: &[PathStep],
        base: &str,
    ) -> String {
        let l = self.local(lc);
        let Some(n) = l.raw_member(path) else {
            return format!("raw{}", l.id);
        };
        let k = format!("raw{}_{n}", l.id);
        if may_be_missing(path) {
            let x = reach(base, path, &rstr(&l.name));
            format!("{{ let _ = &{x}; {k} }}")
        } else {
            k
        }
    }

    /// Writes the comparison of two values of which one or both may be
    /// absent: as `--resolve-open absent-compare` says, false when either
    /// is absent (`false`), or with an absent value below any value and
    /// equal to another absent one (`absent-lowest`), as Rust's `Option` and
    /// C++'s `std::optional` compare.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion.
    /// * `o`     - The other value's Local.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression.
    fn absent_pair(
        &self,
        c: &tcsxtce_parse::model::Criterion,
        o: &Shared<Local>,
        place: Place<'_>,
    ) -> String {
        let opt = |lc: &Shared<Local>| {
            if self.absent_able(lc) {
                self.opt_ref(lc, place)
            } else {
                format!("Some(&{})", place(lc))
            }
        };
        let side = |lc: &Shared<Local>, raw: bool, path: &[PathStep], v| {
            if raw {
                self.raw_at(lc, path, v)
            } else {
                v.to_string()
            }
        };
        let x = side(&c.local, c.raw, &c.path, "(*x)");
        let y = side(o, c.other_raw, &c.other_path, "(*y)");
        let absent = if resolved(self.m, "absent-compare:false") {
            "false".to_string()
        } else {
            // Absent, false, is below present, true.
            format!("x.is_some() {} y.is_some()", c.op)
        };
        format!(
            "match ({}, {}) {{ (Some(x), Some(y)) => {}, (x, y) => {absent} }}",
            opt(&c.local),
            opt(o),
            self.condition(c, &x, Some(&y))
        )
    }

    /// Writes the comparison of one criterion.
    ///
    /// # Arguments
    ///
    /// * `c` - The criterion.
    /// * `x` - The expression for the criterion's Local.
    /// * `y` - The expression for the Local it compares with, or `None` to
    ///         compare with its constant.
    ///
    /// # Returns
    ///
    /// A boolean expression; one that every value of the field gives the
    /// same answer to is `true` or `false`.
    fn condition(
        &self,
        c: &tcsxtce_parse::model::Criterion,
        x: &str,
        y: Option<&str>,
    ) -> String {
        let vt: &VType = c.vtype(self.recs);
        let op = &c.op;
        // A raw value compared is already the member's or element's.
        let x = if c.raw {
            x.to_string()
        } else {
            reach(x, &c.path, &rstr(&self.local(&c.local).name))
        };
        if let Some(y) = y {
            let other = c.other.expect("a comparison of two values");
            let y = if c.other_raw {
                y.to_string()
            } else {
                reach(y, &c.other_path, &rstr(&self.local(&other).name))
            };
            let ovt: &VType =
                c.other_target.as_deref().unwrap_or_else(|| self.vt(&other));
            // An integer and a float, compared exactly (--resolve-open
            // compare-kinds:numeric).
            if (vt.kind.as_str(), ovt.kind.as_str()) == ("int", "float") {
                return format!(
                    "pk::cmp_holds({op:?}, pk::cmp_int_float({x} as i128, \
                     {y} as f64))"
                );
            }
            if (vt.kind.as_str(), ovt.kind.as_str()) == ("float", "int") {
                return format!(
                    "pk::cmp_holds({op:?}, pk::cmp_int_float({y} as i128, \
                     {x} as f64).map(core::cmp::Ordering::reverse))"
                );
            }
            if vt.kind == "int" && (vt.wide() || ovt.wide()) {
                // In a type that holds both, signed or not.
                return format!(
                    "pk::CmpInt::from({x}) {op} pk::CmpInt::from({y})"
                );
            }
            if vt.kind == "int" {
                return format!("({x} as i128) {op} ({y} as i128)");
            }
            if vt.kind == "enum" && (vt.wide() || ovt.wide()) {
                return format!(
                    "pk::CmpInt::from({x}.0) {op} pk::CmpInt::from({y}.0)"
                );
            }
            if vt.kind == "enum" {
                return format!("{x}.0 {op} {y}.0");
            }
            if vt.kind == "binary" || (vt.kind == "string" && ordering(op)) {
                // As text, or bytes, whatever their capacities.
                return format!("{x}[..] {op} {y}[..]");
            }
            return format!("{x} {op} {y}");
        }
        let value = c.value.as_ref().expect("a criterion's value");
        if (vt.kind == "int" && vt.wide()) || vt.kind == "enum" {
            let (lo, hi) = if vt.wide() {
                field_range(vt)
            } else {
                (BigInt::from(i64::MIN), BigInt::from(i64::MAX))
            };
            let v = lit_int(value);
            if v < lo || v > hi {
                // Every value of the field compares the same way.
                let below = v < lo;
                let r = match op.as_str() {
                    "==" => false,
                    "!=" => true,
                    "<" | "<=" => !below,
                    ">" | ">=" => below,
                    o => panic!("unknown comparison {o}"),
                };
                return tf(r).into();
            }
            if vt.kind == "enum" {
                let v = if vt.wide() {
                    wide_literal(vt, &v)
                } else {
                    v.to_string()
                };
                return format!("{x}.0 {op} {v}");
            }
            return format!("{x} {op} {}", literal(vt, value));
        }
        if vt.kind == "int" {
            return format!("({x} as i128) {op} {}", lit_int(value));
        }
        if vt.kind == "binary" || (vt.kind == "string" && ordering(op)) {
            return format!("{x}[..] {op} *{}", literal(vt, value));
        }
        format!("{x} {op} {}", literal(vt, value))
    }

    /// Writes the expression for a value when encoding.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet being encoded.
    /// * `lc`    - The value.
    /// * `names` - The field name of each of the packet's Locals.
    ///
    /// # Returns
    ///
    /// The field, the local of a computed size or count, the raw value
    /// kept of a checksum field, the local holding the table's value of a
    /// value read from the table, or the literal of a value its
    /// inheritance fixes.
    fn place(
        &self,
        n: &Node,
        lc: &Shared<Local>,
        names: &HashMap<Shared<Local>, String>,
    ) -> String {
        if let Some(name) = names.get(lc) {
            return format!("self.{name}");
        }
        // Read from the table into a local variable, as decoding does.
        if from_table(self.local(lc)) {
            return self.v(lc);
        }
        if n.derived.contains_key(lc) {
            return format!("d{}", self.local(lc).id);
        }
        if self.local(lc).computed() {
            // A checksum field holds no field of the packet: what reads it
            // reads the value received, which the record keeps.
            return format!("raw{}", self.local(lc).id);
        }
        let vt = self.vt(lc);
        let x =
            fixed_expr(vt, n.fixed.get(lc).expect("a fixed value"), self.alloc);
        // A conditional copy's, which criteria compare as an Option.
        if self.local(lc).optional {
            format!("Some({x})")
        } else {
            x
        }
    }
}

impl Exprs for Cx<'_> {
    type Acc = String;

    fn recs(&self) -> &Records {
        self.recs
    }

    fn lang(&self) -> Lang {
        Lang::Rust
    }

    fn mission(&self) -> &Mission {
        self.m
    }

    fn holding(&self, on: bool, except: Option<Shared<Local>>) -> Self {
        Cx {
            held: on,
            except,
            ..*self
        }
    }

    fn held_read(&self, lc: &Shared<Local>) -> bool {
        self.held && self.local(lc).withheld && self.except != Some(*lc)
    }

    fn held_acc(
        &self,
        acc: String,
        lc: &Shared<Local>,
        invalid: Option<&str>,
    ) -> String {
        // An Option of a reference to the value.
        let some = if self.local(lc).optional {
            format!("{acc}.as_ref()")
        } else {
            format!("Some(&{acc})")
        };
        match invalid {
            Some(i) => format!("(if {i} {{ None }} else {{ {some} }})"),
            None => some,
        }
    }

    fn invalid_expr(
        &self,
        lc: &Shared<Local>,
        terms: &[Term],
        place: Place<'_>,
    ) -> String {
        let mut parts = Vec::new();
        let reads = std::iter::once(*lc)
            .chain(terms.iter().flat_map(|t| t.locals(self.recs)));
        let mut seen = Vec::new();
        for x in reads {
            if self.absent_able(&x) && !seen.contains(&x) {
                seen.push(x);
                parts.push(format!("{}.is_some()", self.opt_ref(&x, place)));
            }
        }
        let t: Vec<String> =
            terms.iter().map(|c| self.term(c, place)).collect();
        parts.push(format!("!({})", conjunction(&t)));
        format!("({})", parts.join(" && "))
    }

    fn member(
        &self,
        lc: &Shared<Local>,
        acc: &String,
        path: &[PathStep],
    ) -> String {
        reach(acc, path, &self.name(lc))
    }

    fn kept_raw(
        &self,
        lc: &Shared<Local>,
        acc: &String,
        path: &[PathStep],
    ) -> String {
        self.raw_at(lc, path, acc)
    }

    fn math_call(&self, op: &str, a: &str, b: &str) -> String {
        // pk::correctly_rounded is there only with the runtime's
        // coremath-c feature, so that the code fails to build without it
        // rather than calibrate with libm.
        let f = if super::common::op_rounds_correctly(self.m, op) {
            "correctly_rounded"
        } else {
            "math"
        };
        format!("pk::{f}(pk::MathOperator::{}, {a}, {b})", math_op(op))
    }

    fn math_call_defined(&self, op: &str, a: &str, b: &str, f: &str) -> String {
        let g = if super::common::op_rounds_correctly(self.m, op) {
            "correctly_rounded_defined"
        } else {
            "math_defined"
        };
        format!("pk::{g}(pk::MathOperator::{}, {a}, {b}, {f})?", math_op(op))
    }

    fn joiner(&self, any: bool) -> &'static str {
        if any {
            " || "
        } else {
            " && "
        }
    }

    fn truth(&self, b: bool) -> &'static str {
        if b {
            "true"
        } else {
            "false"
        }
    }

    /// Gives the expression for a custom algorithm in a criterion: what
    /// its function says, an error when it can't say, and false when the
    /// function isn't set, which `need_hooks` refuses first.
    ///
    /// # Arguments
    ///
    /// * `c`     - The algorithm's use.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The expression.
    fn custom(&self, c: &Custom, place: Place<'_>) -> String {
        let h = c.hook.get(self.recs);
        format!(
            "{{ let ins = {}; match hooks::{}.get() {{ Some(f) => \
             f(&ins).ok_or(PacketError::CriterionFailed {{ algorithm: {} \
             }})?, None => false }} }}",
            self.hook_inputs(h, &c.inputs, place),
            h.ident.to_uppercase(),
            rstr(&h.name),
        )
    }

    fn held(&self, lc: &Shared<Local>, place: Place<'_>) -> String {
        if self.absent_able(lc) {
            format!("{}.is_some()", self.opt_ref(lc, place))
        } else {
            "true".into()
        }
    }

    fn either(&self, cond: &str, a: &str, b: &str) -> String {
        format!("(if {cond} {{ {a} }} else {{ {b} }})")
    }

    fn no_value_yet(&self, lc: &Shared<Local>) -> String {
        let p = rstr(&self.local(lc).key);
        format!(
            "return Err(PacketError::NoValueYet {{ field: {p}, parameter: \
             {p} }})"
        )
    }

    fn kept_operand(&self, lc: &Shared<Local>, x: String, f: &str) -> String {
        let p = rstr(&self.local(lc).key);
        format!(
            "(*{x}.ok_or(PacketError::NoValueYet {{ field: {f}, parameter: \
             {p} }})?)"
        )
    }

    fn criterion(&self, c: &Criterion, place: Place<'_>) -> String {
        let raw_at = |lc: &Shared<Local>, path: &[PathStep], base: &str| {
            self.raw_at(lc, path, base)
        };
        let at = |lc: &Shared<Local>, raw: bool, path: &[PathStep]| {
            if raw {
                raw_at(lc, path, &place(lc))
            } else {
                place(lc)
            }
        };
        if let Some(o) = c
            .other
            .filter(|o| self.absent_able(&c.local) || self.absent_able(o))
        {
            return self.absent_pair(c, &o, place);
        }
        if self.absent_able(&c.local) {
            // An absent value compares as --resolve-open absent-compare
            // says: false, or as std::optional's does, less than any.
            let (o, x) = if c.raw {
                ("o", raw_at(&c.local, &c.path, "(*o)"))
            } else {
                ("o", "(*o)".to_string())
            };
            return format!(
                "{}.map_or({}, |{o}| {})",
                self.opt_ref(&c.local, place),
                tf(empty(self.m, &c.op)),
                self.condition(c, &x, None)
            );
        }
        let y = c.other.map(|o| at(&o, c.other_raw, &c.other_path));
        self.condition(c, &at(&c.local, c.raw, &c.path), y.as_deref())
    }
}

impl ValueExprs for Cx<'_> {
    fn name(&self, lc: &Shared<Local>) -> String {
        rstr(&self.local(lc).name)
    }

    fn call(&self, f: &str, args: &[&str]) -> String {
        format!("pk::{f}({})", args.join(", "))
    }

    fn fallible(&self, x: String) -> String {
        x + "?"
    }

    fn present(&self, x: &str, name: &str, by_ref: bool) -> String {
        let r = if by_ref { ".as_ref()" } else { "" };
        format!("({x}{r}.ok_or(PacketError::Missing {{ field: {name} }})?)")
    }

    fn boolean(&self, b: bool) -> &'static str {
        tf(b)
    }

    fn list(&self, items: &[String]) -> String {
        format!("&[{}]", items.join(", "))
    }

    fn double(&self, x: f64) -> String {
        rflt(x)
    }

    fn int64(&self, n: i64) -> String {
        format!("{n}i64")
    }

    fn usize(&self, n: i64) -> String {
        format!("{n}usize")
    }

    fn to_i64(&self, x: &str) -> String {
        format!("({x}) as i64")
    }

    fn to_f64(&self, x: &str, wide: bool) -> String {
        if wide {
            format!("({x}) as f64")
        } else {
            format!("{x} as f64")
        }
    }

    fn bind(&self, var: &str, x: &str, body: &str) -> String {
        format!("{{ let {var}: f64 = {x}; {body} }}")
    }

    fn uncalibrated(&self, f: &str) -> String {
        format!("return Err(PacketError::Calibration {{ field: {f} }})")
    }

    fn not_invertible(&self, f: &str) -> String {
        format!("return Err(PacketError::NotInvertible {{ field: {f} }})")
    }

    fn all(&self, conds: &[String]) -> String {
        conjunction(conds)
    }

    fn chain(&self, cases: &[(String, String)], default: &str) -> String {
        let mut out: String = cases
            .iter()
            .map(|(t, b)| format!("if {t} {{ {b} }} else "))
            .collect();
        out += &format!("{{ {default} }}");
        out
    }

    fn operand(&self, x: String) -> String {
        format!("({x})")
    }
}

/// Writes the test that an integer lies in a band, exactly: with literals
/// of the field's own type for one of more than 64 bits, else as i128.
///
/// # Arguments
///
/// * `vt` - The integer's type.
/// * `b`  - The band.
/// * `x`  - The expression for the value.
///
/// # Returns
///
/// The boolean expression; `true` for a band without bounds.
fn int_band_test(vt: &VType, b: &Band, x: &str) -> String {
    let mut parts = Vec::new();
    if vt.wide() {
        if let Some(lo) = &b.lo {
            parts.push(format!("{x} >= {}", literal(vt, &num_lit(lo))));
        }
        if let Some(hi) = &b.hi {
            parts.push(format!("{x} <= {}", literal(vt, &num_lit(hi))));
        }
    } else {
        if let Some(lo) = &b.lo {
            parts.push(format!("{}i128 <= {x} as i128", num_str(lo)));
        }
        if let Some(hi) = &b.hi {
            parts.push(format!("{x} as i128 <= {}i128", num_str(hi)));
        }
    }
    if parts.is_empty() {
        "true".into()
    } else {
        parts.join(" && ")
    }
}

/// Writes the test that a double lies in a band.
///
/// # Arguments
///
/// * `b` - The band.
/// * `x` - The expression for the value.
///
/// # Returns
///
/// The `pk::in_band` call.
fn in_band(b: &Band, x: &str) -> String {
    let opt = |v: &Option<Num>| match v {
        None => "None".to_string(),
        Some(v) => format!("Some({})", rflt(v.as_f64())),
    };
    format!(
        "pk::in_band({x}, {}, {}, {}, {})",
        opt(&b.lo),
        tf(b.lo_incl),
        opt(&b.hi),
        tf(b.hi_incl)
    )
}

/// Writes a Rust module of a mission's packet codecs, line by line.
pub(super) struct RustEmitter<'m> {
    /// What the generator reads.
    cx: Cx<'m>,
    /// The name of the XTCE documents, for the notice at the top.
    source: &'m str,
    /// The automata of string alarms' patterns, each with the name of the
    /// static the module ends with.
    dfas: Vec<(String, &'m Dfa)>,
    /// The lines written.
    out: Vec<String>,
}

impl<'m> RustEmitter<'m> {
    /// Writes a line.
    ///
    /// # Arguments
    ///
    /// * `s`     - The line, or nothing for an empty one.
    /// * `depth` - Its indentation level, four spaces each.
    fn line(&mut self, s: &str, depth: usize) {
        if s.is_empty() {
            self.out.push(String::new());
        } else {
            self.out.push(format!("{}{s}", "    ".repeat(depth)));
        }
    }

    /// Writes an empty line.
    fn blank(&mut self) {
        self.out.push(String::new());
    }

    /// Writes the rustdoc header of a generated function.
    ///
    /// # Arguments
    ///
    /// * `depth` - The function's indentation level.
    /// * `doc`   - What it says.
    fn doc(&mut self, depth: usize, doc: Doc<'_>) {
        for text in doc_header(Lang::Rust, &doc, 4 * depth) {
            self.line(&text, depth);
        }
    }

    /// Writes the whole module.
    ///
    /// # Returns
    ///
    /// The module's source, before rustfmt.
    fn emit(mut self) -> String {
        let m = self.cx.m;
        let recs = self.cx.recs;
        for h in header_lines(m, self.source) {
            self.line(&format!("// {h}"), 0);
        }
        self.line(
            &format!("//! Packet codecs for the `{}` mission.", m.name),
            0,
        );
        if !self.cx.alloc {
            self.line("//!", 0);
            self.line(
                "//! Generated with `--dynamic-allocations false`: arrays, \
                 strings and binary",
                0,
            );
            self.line(
                "//! fields have fixed capacities, and decoding, encoding and \
                 describing a",
                0,
            );
            self.line("//! packet never allocate.", 0);
        }
        self.line(
            "#![allow(dead_code, unused_imports, unused_variables, \
             unused_assignments, unused_mut, unreachable_code, \
             unused_parens, clippy::all)]",
            0,
        );
        self.blank();
        self.line("use std::fmt::{self, Write as _};", 0);
        self.line(
            "use tcsxtce::packet::{self as pk, BitReader, BitWriter, \
             IntEncoding, Packet, PacketError, Result, StringSpec};",
            0,
        );
        for vt in &m.types {
            self.enum_type(vt);
        }
        for vt in &m.aggregates {
            self.aggregate_type(vt);
        }
        for vt in &m.formats {
            self.number_format(vt);
        }
        self.hooks();
        self.alarm_monitor();
        self.cvt();
        for n in &m.nodes {
            self.node(n);
        }
        for k in &m.kinds {
            self.kind(k.get(recs));
        }
        for st in &m.streams {
            self.stream(st);
        }
        self.send_sync();
        let mut dfas = std::mem::take(&mut self.dfas);
        for (i, dfa) in m.patterns.iter().enumerate() {
            dfas.push((pattern_name(PATTERN, i), &**dfa));
        }
        for (name, dfa) in dfas {
            self.blank();
            self.line(
                &format!("/// The automaton matching `{}`.", dfa.pattern),
                0,
            );
            self.line(&format!("static {name}: pk::Dfa = pk::Dfa {{"), 0);
            let starts: Vec<String> =
                dfa.starts.iter().map(u16::to_string).collect();
            self.line(&format!("starts: &[{}],", starts.join(", ")), 1);
            let trans: Vec<String> = dfa
                .trans
                .iter()
                .map(|(a, b, c)| format!("({a}, {b}, {c})"))
                .collect();
            self.line(&format!("trans: &[{}],", trans.join(", ")), 1);
            let accept: Vec<&str> = dfa.accept.iter().map(|a| tf(*a)).collect();
            self.line(&format!("accept: &[{}],", accept.join(", ")), 1);
            self.line("};", 0);
        }
        self.out.join("\n") + "\n"
    }

    /// Writes a constant that refuses to build unless every type the module
    /// defines can be sent to another thread and shared between threads.
    /// Its statics need no check: Rust makes every static Sync.
    fn send_sync(&mut self) {
        let m = self.cx.m;
        let recs = self.cx.recs;
        let idents: Vec<String> = m
            .types
            .iter()
            .chain(&m.aggregates)
            .map(|vt| ident(vt).to_string())
            .chain(["AlarmMonitor".to_string()])
            .chain((!m.kept.is_empty()).then(|| "Cvt".to_string()))
            .chain(m.nodes.iter().map(|n| n.get(recs).ident.clone()))
            .chain(m.kinds.iter().map(|k| k.get(recs).ident.clone()))
            .chain(m.streams.iter().map(|st| st.get(recs).ident.clone()))
            .collect();
        self.blank();
        self.line(
            "// Every type here can be sent to another thread and shared \
             between threads.",
            0,
        );
        self.line("const _: () = {", 0);
        for id in idents {
            self.line(&format!("tcsxtce::assert_send_sync::<{id}>();"), 1);
        }
        self.line("};", 0);
    }

    /// Writes a stream's type: its frame synchronizer, `new` and `push`.
    ///
    /// # Arguments
    ///
    /// * `sm` - The stream.
    fn stream(&mut self, sm: &Mut<Stream>) {
        let recs = self.cx.recs;
        let st = sm.get(recs);
        let sync = if st.fixed { "FrameSync" } else { "FlagSync" };
        let pcm = match st.pcm.as_str() {
            "NRZL" => "Nrzl",
            "NRZM" => "Nrzm",
            "NRZS" => "Nrzs",
            "BiPhaseL" => "BiphaseL",
            "BiPhaseM" => "BiphaseM",
            "BiPhaseS" => "BiphaseS",
            p => panic!("unknown PCM type {p}"),
        };
        let functions =
            stream_functions(sm, recs).expect("the parser refuses loops");
        // Each function's name and type: one given Constants takes them
        // first.
        let fns: Vec<(&str, String, String)> = functions
            .iter()
            .map(|(k, x)| {
                let x = x.get(recs);
                let ty = match (*k, stream_inputs(k, x).0.is_empty()) {
                    ("decode", true) => "pk::StreamDecode".to_string(),
                    ("decode", false) => format!(
                        "fn(&{}, &[u8], &mut dyn FnMut(&[u8])) -> bool",
                        stream_inputs_type(k, x)
                    ),
                    (_, true) => "pk::BitInvert".to_string(),
                    (_, false) => {
                        format!(
                            "fn(&{}, u8) -> Option<u8>",
                            stream_inputs_type(k, x)
                        )
                    }
                };
                (*k, stream_fn(k, x), ty)
            })
            .collect();
        let own_ty = |k: &str| {
            let n = stream_fn(k, st);
            fns.iter()
                .find(|f| f.1 == n)
                .map(|f| f.2.clone())
                .expect("a function of the stream's own")
        };
        // The inverter is the stream's to call when it is given Constants.
        let inv_in = inverter_inputs(st);
        for k in ["decode", "invert"] {
            let (ins, _) = stream_inputs(k, st);
            if ins.is_empty() {
                continue;
            }
            let (alg, what) = stream_algorithm(k, st);
            self.blank();
            self.line(
                &format!(
                    "/// The Constants of the {what} `{alg}` of stream `{}`, \
                     as its function is given them.",
                    st.key
                ),
                0,
            );
            self.line("#[derive(Debug, Clone, Copy, PartialEq, Eq)]", 0);
            self.line(
                &format!("pub struct {} {{", stream_inputs_type(k, st)),
                0,
            );
            for i in ins {
                self.line(&format!("/// The Constant `{}`.", i.name), 1);
                self.line(&format!("pub {}: &'static str,", i.ident), 1);
            }
            self.line("}", 0);
        }
        self.blank();
        let mut doc = stream_doc(st).replace(&st.key, &format!("`{}`", st.key));
        if !st.container.is_empty() {
            doc = doc.replace(&st.container, &format!("`{}`", st.container));
        }
        let feeder = st.feeder.map(|f| f.get(recs));
        if let Some(fd) = feeder {
            doc += &format!(
                " Its input is what stream `{}` gives, from the bytes pushed.",
                fd.key
            );
        }
        if !fns.is_empty() {
            let names: Vec<String> =
                fns.iter().map(|(_, n, _)| format!("`{n}`")).collect();
            doc += &format!(
                " The application gives it its functions: {}.",
                names.join(", ")
            );
        }
        for text in tcs_xtce_format::textwrap::wrap(&doc, 72, "", "") {
            self.line(&format!("/// {text}"), 0);
        }
        self.line("#[derive(Debug, Clone)]", 0);
        self.line(&format!("pub struct {} {{", st.ident), 0);
        if st.custom {
            self.line(&format!("decode: {},", own_ty("decode")), 1);
        } else {
            let (bits, size) = st.sync_capacity();
            // A FrameSync borrows its pattern and mask, constants here.
            let life = if st.fixed { "'static, " } else { "" };
            self.line(&format!("sync: pk::{sync}<{life}{bits}, {size}>,"), 1);
        }
        if inv_in {
            self.line(&format!("invert: {},", own_ty("invert")), 1);
        }
        if let Some(fd) = feeder {
            self.line(&format!("feeder: {},", fd.ident), 1);
        }
        self.line("}", 0);
        self.blank();
        if fns.is_empty() {
            self.line(&format!("impl Default for {} {{", st.ident), 0);
            self.line("fn default() -> Self {", 1);
            self.line("Self::new()", 2);
            self.line("}", 1);
            self.line("}", 0);
            self.blank();
        }
        self.line(&format!("impl {} {{", st.ident), 0);
        if !st.custom {
            self.line("/// The container that each frame is.", 1);
            self.line(
                &format!(
                    "pub const CONTAINER: &'static str = {};",
                    rstr(&st.container)
                ),
                1,
            );
            let fields: Vec<(&str, String)> = if st.fixed {
                self.line(
                    "pub const SPEC: pk::FrameSpec<'static> = pk::FrameSpec {",
                    1,
                );
                vec![
                    ("frame_bits", st.frame_bits.to_string()),
                    ("pattern", byte_slice(&st.pattern, st.pattern_bits)),
                    ("mask", byte_slice(&st.mask, st.pattern_bits)),
                    ("pattern_bits", st.pattern_bits.to_string()),
                    ("location", st.location.to_string()),
                    ("max_errors", st.max_errors.to_string()),
                    ("aperture", st.aperture.to_string()),
                    ("verify", st.verify.to_string()),
                    ("check", st.check.to_string()),
                    ("check_relock", tf(st.check_relock).into()),
                    ("check_within", tf(st.check_within).into()),
                    (
                        "frames_given",
                        format!(
                            "pk::FramesGiven::{}",
                            frames_given(&st.frames_given).0
                        ),
                    ),
                    ("invert_after", st.invert_after.to_string()),
                    ("invert_fails", st.invert_fails.to_string()),
                    ("invert_revert", tf(st.invert_revert).into()),
                    ("pcm", format!("pk::Pcm::{pcm}")),
                    ("inverted", tf(st.inverted).into()),
                    ("invert_bits", tf(st.invert_bits).into()),
                    ("invert_start", tf(st.invert_start).into()),
                    ("start_one", tf(st.start_one).into()),
                ]
            } else {
                self.line("pub const SPEC: pk::FlagSpec = pk::FlagSpec {", 1);
                vec![
                    ("flag_bits", st.flag_bits.to_string()),
                    ("flag_ones", tf(st.flag_ones).into()),
                    ("max_bits", st.max_bits.to_string()),
                    ("pcm", format!("pk::Pcm::{pcm}")),
                    ("inverted", tf(st.inverted).into()),
                    ("invert_bits", tf(st.invert_bits).into()),
                    ("invert_start", tf(st.invert_start).into()),
                    ("start_one", tf(st.start_one).into()),
                    (
                        "too_long",
                        format!(
                            "pk::LongFrames::{}",
                            long_frames(&st.frame_too_long).0
                        ),
                    ),
                ]
            };
            for (name, v) in fields {
                self.line(&format!("{name}: {v},"), 2);
            }
            self.line("};", 1);
            self.blank();
        }
        for k in ["decode", "invert"] {
            let (ins, vals) = stream_inputs(k, st);
            if ins.is_empty() {
                continue;
            }
            let t = stream_inputs_type(k, st);
            self.line(
                &format!(
                    "/// What the stream's `{}` is given.",
                    stream_fn(k, st)
                ),
                1,
            );
            self.line(
                &format!("pub const {}_INPUTS: {t} = {t} {{", k.to_uppercase()),
                1,
            );
            for (i, v) in ins.iter().zip(vals) {
                self.line(&format!("{}: {},", i.ident, rstr(v)), 2);
            }
            self.line("};", 1);
            self.blank();
        }
        let params: Vec<String> =
            fns.iter().map(|(_, n, t)| format!("{n}: {t}")).collect();
        let what: Vec<(String, String)> = functions
            .iter()
            .map(|(k, x)| {
                let x = x.get(recs);
                let text = if *k == "decode" {
                    format!(
                        "The DecodingAlgorithm `{}` of stream `{}`, which \
                         gives the bytes it decodes from those it is given \
                         and returns true, or returns false if it can't \
                         decode them, which stops the stream with an error.",
                        x.decoder, x.key
                    )
                } else {
                    format!(
                        "The InvertAlgorithm `{}` of stream `{}`: {}, 0 or \
                         1, or `None` if it can't say. `None`, or any other \
                         answer, stops the stream with an error.",
                        x.inverter,
                        x.key,
                        invert_gives(x)
                    )
                };
                (stream_fn(k, x), text)
            })
            .collect();
        let what: Vec<(&str, &str)> =
            what.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Makes a stream `{}` with nothing pushed to it yet.",
                    st.key
                ),
                params: &what,
                returns: Some("The stream, ready for `push`."),
                ..Doc::default()
            },
        );
        self.line(&format!("pub fn new({}) -> Self {{", params.join(", ")), 1);
        self.line("Self {", 2);
        if st.custom {
            self.line(&format!("decode: {},", stream_fn("decode", st)), 3);
        } else if !st.inverter.is_empty() && !inv_in {
            self.line(
                &format!(
                    "sync: pk::{sync}::new(Self::SPEC).with_invert({}),",
                    stream_fn("invert", st)
                ),
                3,
            );
        } else {
            self.line(&format!("sync: pk::{sync}::new(Self::SPEC),"), 3);
        }
        if inv_in {
            self.line(&format!("invert: {},", stream_fn("invert", st)), 3);
        }
        if let (Some(fm), Some(fd)) = (st.feeder, feeder) {
            let args: Vec<String> = stream_functions(&fm, recs)
                .expect("the parser refuses loops")
                .iter()
                .map(|(k, x)| stream_fn(k, x.get(recs)))
                .collect();
            self.line(
                &format!("feeder: {}::new({}),", fd.ident, args.join(", ")),
                3,
            );
        }
        self.line("}", 2);
        self.line("}", 1);
        self.blank();
        let what = if st.custom {
            "the bytes it decodes"
        } else {
            "each frame they complete (its bits padded with zeros)"
        };
        let f_doc = if st.custom {
            format!(
                "Called with each piece of the bytes that `{}` decodes.",
                st.decoder
            )
        } else {
            format!(
                "Called with the bytes of each frame, a `{}` packet.",
                st.container
            )
        };
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Takes the next bytes of stream `{}`, and gives `f` \
                     {what}.",
                    st.key
                ),
                params: &[
                    (
                        "data",
                        "The stream's next bytes, in the order they arrive.",
                    ),
                    ("f", &f_doc),
                ],
                errors: Some(
                    "`InvertFailed` or `InvertAnswer`, naming the stream and \
                     its InvertAlgorithm, when the InvertAlgorithm of this \
                     stream, or of one its input comes from, gives no \
                     answer, or one that is neither 0 nor 1; \
                     `FrameOutsideLock`, naming the stream and the state, \
                     when under `--resolve-open frames-given:reject` the \
                     bytes complete a frame of one of them whose pattern \
                     was found outside Lock; `FrameTooLong`, naming the \
                     stream, when under `--resolve-open \
                     frame-too-long:reject` they complete a frame of one of \
                     them longer than the largest container it holds; \
                     `DecodeFailed`, naming the \
                     stream and its DecodingAlgorithm, when the \
                     DecodingAlgorithm of such a CustomStream returns \
                     false. Any of these stops it: the rest of the bytes \
                     are not taken.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn push(&mut self, data: &[u8], mut f: impl FnMut(&[u8])) \
             -> pk::Result<()> {",
            1,
        );
        // A function given Constants is given this stream's.
        let first = |k: &str| {
            if stream_inputs(k, st).0.is_empty() {
                String::new()
            } else {
                format!("&Self::{}_INPUTS, ", k.to_uppercase())
            }
        };
        let dec = first("decode");
        let one = if inv_in {
            self.line("let invert = self.invert;", 2);
            format!(
                "push_inverting(x, Some(&|b| invert({}b)), &mut f)",
                first("invert")
            )
        } else {
            "push(x, &mut f)".to_string()
        };
        // An error of the synchronizer names the stream and its
        // InvertAlgorithm, which the stream may lack: then the
        // synchronizer complements, which can't fail.
        let at = format!(
            ".map_err(|e| e.at({}, {}))",
            rstr(&st.key),
            rstr(&st.inverter)
        );
        // A DecodingAlgorithm that can't decode names the stream and
        // itself.
        let undecoded = format!(
            "pk::PacketError::DecodeFailed {{ stream: {}, algorithm: {} }}",
            rstr(&st.key),
            rstr(&st.decoder)
        );
        if st.custom && feeder.is_none() {
            self.line(
                &format!(
                    "if !(self.decode)({dec}data, &mut f) {{ return \
                     Err({undecoded}); }}"
                ),
                2,
            );
            self.line("Ok(())", 2);
        } else if st.custom {
            // The first failure, after which it takes nothing more of
            // what its feeder gives.
            self.line("let decode = self.decode;", 2);
            self.line("let mut failed = Ok(());", 2);
            self.line(
                &format!(
                    "self.feeder.push(data, |x| {{ if failed.is_ok() && \
                     !decode({dec}x, &mut f) {{ failed = Err({undecoded}); \
                     }} }})?;"
                ),
                2,
            );
            self.line("failed", 2);
        } else if feeder.is_none() && !inv_in {
            self.line(&format!("self.sync.push(data, f){at}"), 2);
        } else if feeder.is_none() {
            self.line(&format!("let x = data; self.sync.{one}{at}"), 2);
        } else {
            // The first error this stream's synchronizer gives, after
            // which it takes nothing more of what its feeder gives.
            self.line("let sync = &mut self.sync;", 2);
            self.line("let mut failed = Ok(());", 2);
            let take =
                format!("if failed.is_ok() {{ failed = sync.{one}{at}; }}");
            self.line(
                &format!("self.feeder.push(data, |x| {{ {take} }})?;"),
                2,
            );
            self.line("failed", 2);
        }
        self.line("}", 1);
        if st.fixed {
            self.blank();
            self.doc(
                1,
                Doc {
                    summary: &format!(
                        "Gives where the synchronizer of stream `{}` \
                         stands: its state, how far Verify or Check has \
                         got, whether AutoInvert has inverted the stream, \
                         and how many times it has entered each state.",
                        st.key
                    ),
                    returns: Some("Its status."),
                    ..Doc::default()
                },
            );
            self.line("pub fn status(&self) -> pk::SyncStatus {", 1);
            self.line("self.sync.status()", 2);
            self.line("}", 1);
        }
        if let Some(fd) = feeder {
            self.blank();
            self.doc(
                1,
                Doc {
                    summary: &format!(
                        "Gives stream `{}`, which this one's input comes \
                         from, as this one holds it.",
                        fd.key
                    ),
                    returns: Some("The stream."),
                    ..Doc::default()
                },
            );
            self.line(&format!("pub fn feeder(&self) -> &{} {{", fd.ident), 1);
            self.line("&self.feeder", 2);
            self.line("}", 1);
        }
        self.line("}", 0);
    }

    /// Declares the buffers of the transformed data that decoding some
    /// containers reads, before the reader, so that it can read them.
    ///
    /// # Arguments
    ///
    /// * `nodes` - The containers.
    /// * `depth` - The indentation of the declarations.
    fn transform_buffers(&mut self, nodes: &[Shared<Node>], depth: usize) {
        let recs = self.cx.recs;
        let items: Vec<Item> = nodes
            .iter()
            .flat_map(|n| n.get(recs).items.iter().cloned())
            .collect();
        for t in all_transforms(&items, recs) {
            self.line(
                &format!("let mut t{} = [0u8; {}];", t.start, t.cap),
                depth,
            );
        }
    }

    /// Replaces the body of a packet's `encode_into` with a failure, for a
    /// packet with a checksum field that an algorithm takes as an input,
    /// which has no value until the packet is written (`--resolve-open
    /// checksum-input:received`): encoding it fails with Missing, naming
    /// the field.
    ///
    /// # Arguments
    ///
    /// * `n`    - The packet.
    /// * `body` - Where the body starts in the output.
    fn encode_missing(&mut self, n: &Node, body: usize) {
        let Some(c) = n.encode_missing else {
            return;
        };
        self.out.truncate(body);
        self.line("let _ = w;", 2);
        self.line(
            &format!(
                "Err(PacketError::Missing {{ field: {} }})",
                rstr(&self.cx.local(&c).name)
            ),
            2,
        );
    }

    /// Writes, at the start of a decoder, a binding of each argument the
    /// program gives a meta-command that no entry places but an
    /// IncludeCondition compares (undefined 171): an error, though not one
    /// the compiler sees always returns, so that the criteria and the
    /// packet below are still made of values. Decoding fails first, as
    /// the run-time codec's does, since the packet never holds the value,
    /// before an assignment's criterion or a derived packet reads it.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node decoded, or the root of the kind decoded.
    /// * `key`   - The node's key, named as the container in the error.
    /// * `depth` - The indentation of the statements.
    fn given_bindings(&mut self, n: &Shared<Node>, key: &str, depth: usize) {
        let cx = self.cx;
        for (lc, text) in super::codec_plan::given_undecodable(n, cx.recs) {
            let l = cx.local(&lc);
            self.line(
                &format!(
                    "let {} = Err::<{}, PacketError>(\
                     PacketError::Undecodable {{ container: {}, \
                     condition: {} }})?;",
                    cx.v(&lc),
                    field_type(l.field_vt(), cx.alloc, l.optional),
                    rstr(key),
                    rstr(&text)
                ),
                depth,
            );
        }
    }

    /// Writes statements failing with NoAlgorithm unless each of some hooks
    /// is set.
    ///
    /// # Arguments
    ///
    /// * `hooks` - The hooks.
    /// * `depth` - The indentation of the statements.
    fn need_hooks(&mut self, hooks: &[Shared<Hook>], depth: usize) {
        for h in hooks {
            let i = &h.get(self.cx.recs).ident;
            self.line(
                &format!("if hooks::{}.get().is_none() {{", i.to_uppercase()),
                depth,
            );
            self.line(
                &format!(
                    "return Err(PacketError::NoAlgorithm {{ name: {} }});",
                    rstr(i)
                ),
                depth + 1,
            );
            self.line("}", depth);
        }
    }

    /// Writes the `hooks` module: a static for each function the
    /// application supplies for the document's custom algorithms.
    fn hooks(&mut self) {
        let m = self.cx.m;
        self.blank();
        self.line(
            "/// The functions the application supplies for the document's \
             custom",
            0,
        );
        self.line(
            "/// algorithms: set them before decoding or encoding a packet \
             that needs",
            0,
        );
        self.line("/// them, or it fails with `NoAlgorithm`.", 0);
        self.line("pub mod hooks {", 0);
        let alloc = self.cx.alloc;
        let types: Vec<String> = m
            .hooks
            .iter()
            .map(|h| h.get(self.cx.recs))
            .filter(|h| has_inputs(h))
            .flat_map(|h| h.inputs.iter().map(|i| input_type(i, alloc)))
            .collect();
        let outer = outer_names(&types);
        if !outer.is_empty() {
            self.line(&format!("use super::{{{}}};", outer.join(", ")), 1);
        }
        if !m.hooks.is_empty() {
            self.line("use std::sync::OnceLock;", 1);
        }
        for h in &m.hooks {
            let h = h.get(self.cx.recs);
            if has_inputs(h) {
                self.inputs_struct(h);
            }
            self.blank();
            let text = format!("`{}`, {}", h.name, hook_doc(&h.kind));
            for t in tcs_xtce_format::textwrap::wrap(&text, 72, "", "") {
                self.line(&format!("/// {t}"), 1);
            }
            self.line(
                &format!(
                    "pub static {}: OnceLock<{}> = OnceLock::new();",
                    h.ident.to_uppercase(),
                    hook_type(h, alloc)
                ),
                1,
            );
        }
        self.line("}", 0);
    }

    /// Writes the type of a custom algorithm's inputs, as its function is
    /// given them: a field for each input, in its InputSet's order.
    ///
    /// # Arguments
    ///
    /// * `h` - The algorithm's hook.
    fn inputs_struct(&mut self, h: &Hook) {
        let alloc = self.cx.alloc;
        let lt = if inputs_borrow(h, alloc) { "<'a>" } else { "" };
        self.blank();
        let text = format!(
            "The inputs of `{}`, in its InputSet's order, as its function \
             is given them.",
            h.name
        );
        for t in tcs_xtce_format::textwrap::wrap(&text, 72, "", "") {
            self.line(&format!("/// {t}"), 1);
        }
        self.line("#[derive(Debug, Clone, Copy, PartialEq)]", 1);
        self.line(&format!("pub struct {}{lt} {{", inputs_type(h)), 1);
        for i in &h.inputs {
            let what = match (&i.vtype, i.raw) {
                (None, _) => "a Constant".to_string(),
                (Some(vt), None) => format!("`{}`", vt.key),
                (Some(vt), Some(_)) => format!("the raw value, `{}`", vt.key),
            };
            let absent = if i.optional {
                "; `None` where it is absent"
            } else {
                ""
            };
            let text = format!("`{}`: {what}{absent}.", i.name);
            for t in tcs_xtce_format::textwrap::wrap(&text, 68, "", "") {
                self.line(&format!("/// {t}"), 2);
            }
            self.line(
                &format!("pub {}: {},", i.ident, input_type(i, alloc)),
                2,
            );
        }
        self.line("}", 1);
    }

    /// Writes `Cvt`, the current value table the generated code keeps
    /// (`docs/cvt-design.rst`, "Values the generated codecs keep, and the
    /// following packet"): one field for each parameter whose last value a
    /// packet reads, starting with its initialValue. Nothing when no packet
    /// reads one.
    fn cvt(&mut self) {
        let m = self.cx.m;
        if m.kept.is_empty() {
            return;
        }
        let alloc = self.cx.alloc;
        self.blank();
        for d in [
            "/// The current value table: the last value of each parameter \
             that a packet",
            "/// reads from one packet to the next, as a condition on a \
             value the packet",
            "/// leaves out (undefined 37) or a calibrator's previous \
             value (ambiguous 23)",
            "/// reads it. A packet's `commit` records its values; decoding \
             and encoding",
            "/// read it through the functions ending in `_with`. It is \
             fixed in size: it",
            "/// never allocates once made. Share it between threads as \
             `&Cvt` to read, and",
            "/// commit through `&mut Cvt`, such as behind a `RwLock`.",
        ] {
            self.line(d, 0);
        }
        self.line("#[derive(Debug, Clone, PartialEq)]", 0);
        self.line("pub struct Cvt {", 0);
        for k in &m.kept {
            let text = format!(
                "The last value of `{}`; `None` while the table has none.",
                k.key
            );
            for t in tcs_xtce_format::textwrap::wrap(&text, 72, "", "") {
                self.line(&format!("/// {t}"), 1);
            }
            self.line(
                &format!(
                    "pub {}: {},",
                    k.ident,
                    field_type(&k.vtype, alloc, true)
                ),
                1,
            );
        }
        self.line("}", 0);
        self.blank();
        self.line("impl Default for Cvt {", 0);
        for d in [
            "/// Gives each parameter's initialValue, and none where it has \
             none.",
            "///",
            "/// # Returns",
            "///",
            "/// The table.",
        ] {
            self.line(d, 1);
        }
        self.line("fn default() -> Self {", 1);
        self.line("Cvt {", 2);
        for k in &m.kept {
            let init = match &k.initial {
                Some(v) => format!(
                    "Some({})",
                    start_expr(&k.vtype, Some(v), alloc, false)
                ),
                None => "None".into(),
            };
            self.line(&format!("{}: {init},", k.ident), 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
    }

    /// Writes the start of a packet's or a kind's codec: the `Packet`
    /// implementation and its `decode_prefix`, or, for one that reads the
    /// current value table, an inherent implementation and its
    /// `decode_prefix_with`, which reads each value it needs from the
    /// table into a local variable first (see [`RustEmitter::cvt`]).
    ///
    /// # Arguments
    ///
    /// * `id`    - The type's name.
    /// * `key`   - The container's qualified name.
    /// * `max`   - The most bytes a packet of it takes.
    /// * `reads` - The values its decoding reads from the table.
    fn codec_open(
        &mut self,
        id: &str,
        key: &str,
        max: i64,
        reads: &[&TableRead],
    ) {
        self.codec_open_doc(id, key, max, reads, "");
    }

    /// Writes the start of a codec as [`RustEmitter::codec_open`] does,
    /// with a comment before the decoding function.
    ///
    /// # Arguments
    ///
    /// * `id`    - The type's name.
    /// * `key`   - The container's qualified name.
    /// * `max`   - The most bytes a packet of it takes.
    /// * `reads` - The values its decoding reads from the table.
    /// * `doc`   - What decoding does, or empty for no comment.
    fn codec_open_doc(
        &mut self,
        id: &str,
        key: &str,
        max: i64,
        reads: &[&TableRead],
        doc: &str,
    ) {
        if reads.is_empty() {
            self.packet_consts(id, key, max);
            for text in tcs_xtce_format::textwrap::wrap(doc, 72, "", "") {
                self.line(&format!("/// {text}"), 1);
            }
            self.line(
                "fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {",
                1,
            );
            return;
        }
        self.line(&format!("impl {id} {{"), 0);
        let summary = format!(
            "Decodes a packet that starts at the first byte of `data`, \
             reading values kept from earlier packets from the current \
             value table. {doc}"
        );
        self.doc(
            1,
            Doc {
                summary: summary.trim_end(),
                params: &[
                    ("data", "The packet, possibly followed by other bytes."),
                    ("cvt", "The current value table."),
                ],
                returns: Some("The packet and the number of bytes it takes."),
                errors: Some(
                    "The `PacketError` that stopped decoding: `NoValueYet` \
                     where a value it needs isn't in the table yet.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn decode_prefix_with(data: &[u8], cvt: &Cvt) -> \
             Result<(Self, usize)> {",
            1,
        );
        self.table_vars(reads, 2);
    }

    /// Writes `impl Packet for` a type and its constants.
    ///
    /// # Arguments
    ///
    /// * `id`  - The type's name.
    /// * `key` - The container's qualified name.
    /// * `max` - The most bytes a packet of it takes.
    fn packet_consts(&mut self, id: &str, key: &str, max: i64) {
        self.line(&format!("impl Packet for {id} {{"), 0);
        self.line(&format!("const NAME: &'static str = {};", rstr(key)), 1);
        self.line(&format!("const MAX_BYTES: usize = {max};"), 1);
        if ignores_trailing(self.cx.m) {
            self.line("const IGNORE_TRAILING: bool = true;", 1);
        }
        self.blank();
    }

    /// Writes the start of a codec's encoding function: `encode_into`, or,
    /// for one that reads the current value table, `encode_into_with`,
    /// which reads each value it needs from the table first.
    ///
    /// # Arguments
    ///
    /// * `reads` - The values its encoding reads from the table.
    fn encode_open(&mut self, reads: &[&TableRead]) {
        if reads.is_empty() {
            self.line(
                "fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {",
                1,
            );
            return;
        }
        self.doc(
            1,
            Doc {
                summary: "Writes the packet with `w`, reading values kept \
                          from earlier packets from the current value table.",
                params: &[
                    ("w", "The writer, positioned at the start of the packet."),
                    ("cvt", "The current value table."),
                ],
                errors: Some(
                    "The `PacketError` that stopped encoding: `NoValueYet` \
                     where a value it needs isn't in the table yet.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn encode_into_with(&self, w: &mut BitWriter<'_>, cvt: \
             &Cvt) -> Result<()> {",
            1,
        );
        self.table_vars(reads, 2);
    }

    /// Writes, for a codec that reads the current value table, its
    /// `Packet` implementation, whose functions take no table and so fail
    /// with `NeedsTable`, and `decode_with` and `encode_with`, which do as
    /// `decode` and `encode` do with the table.
    ///
    /// # Arguments
    ///
    /// * `id`    - The type's name.
    /// * `key`   - The container's qualified name.
    /// * `max`   - The most bytes a packet of it takes.
    /// * `reads` - The values it reads from the table: nothing is written
    ///             when there are none.
    fn codec_close(
        &mut self,
        id: &str,
        key: &str,
        max: i64,
        reads: &[&TableRead],
    ) {
        if reads.is_empty() {
            return;
        }
        let refuse = "Err(PacketError::NeedsTable { container: Self::NAME })";
        self.blank();
        for d in [
            "// It reads the current value table, which these functions \
             don't take: they",
            "// fail with NeedsTable, naming the functions ending in \
             `_with`.",
        ] {
            self.line(d, 0);
        }
        self.packet_consts(id, key, max);
        self.line(
            "fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {",
            1,
        );
        self.line("let _ = data;", 2);
        self.line(refuse, 2);
        self.line("}", 1);
        self.blank();
        self.line(
            "fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {",
            1,
        );
        self.line("let _ = w;", 2);
        self.line(refuse, 2);
        self.line("}", 1);
        self.line("}", 0);
        self.blank();
        self.line(&format!("impl {id} {{"), 0);
        self.doc(
            1,
            Doc {
                summary: "Decodes a packet that starts at the first byte of \
                          `data` and, unless `IGNORE_TRAILING`, ends at its \
                          last, reading the current value table.",
                params: &[
                    ("data", "The packet."),
                    ("cvt", "The current value table."),
                ],
                returns: Some("The packet."),
                errors: Some(
                    "The `PacketError` that stopped decoding, or `Trailing` \
                     if `data` goes on after the packet and its bytes \
                     aren't ignored.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn decode_with(data: &[u8], cvt: &Cvt) -> Result<Self> {",
            1,
        );
        self.line("let (p, used) = Self::decode_prefix_with(data, cvt)?;", 2);
        self.line("if used < data.len() && !Self::IGNORE_TRAILING {", 2);
        self.line(
            "return Err(PacketError::Trailing { container: Self::NAME });",
            3,
        );
        self.line("}", 2);
        self.line("Ok(p)", 2);
        self.line("}", 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: "Replaces the contents of `buf` with the encoded \
                          packet, reading the current value table.",
                params: &[
                    ("buf", "The buffer."),
                    ("cvt", "The current value table."),
                ],
                errors: Some("The `PacketError` that stopped encoding."),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn encode_with(&self, buf: &mut tcsxtce::Buffer, cvt: \
             &Cvt) -> Result<()> {",
            1,
        );
        self.line("let mut w = BitWriter::new(buf);", 2);
        self.line("self.encode_into_with(&mut w, cvt)", 2);
        self.line("}", 1);
        self.line("}", 0);
    }

    /// Writes the local variables holding the values a codec reads from
    /// the current value table, each an `Option` of a reference to the
    /// table's value, as a value read as withheld is.
    ///
    /// # Arguments
    ///
    /// * `reads` - The values read.
    /// * `depth` - The indentation of the statements.
    fn table_vars(&mut self, reads: &[&TableRead], depth: usize) {
        let cx = self.cx;
        for tr in reads {
            let k = kept_of(cx.m, &tr.local);
            self.line(
                &format!("let {} = cvt.{}.as_ref();", cx.v(&tr.local), k.ident),
                depth,
            );
        }
    }

    /// Writes a packet's `commit`, which records in the current value table
    /// the values of the packet that the table keeps, when there is a
    /// table; a value the packet leaves out leaves the table's as it is.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    fn commit(&mut self, n: &Node) {
        let m = self.cx.m;
        if m.kept.is_empty() {
            return;
        }
        let fields = committed(m, n);
        self.blank();
        self.line(&format!("impl {} {{", n.ident), 0);
        self.doc(
            1,
            Doc {
                summary: "Records in the current value table the values of \
                          the packet that it keeps, once the packet is \
                          accepted; a value the packet leaves out leaves the \
                          table's as it is.",
                params: &[("cvt", "The table.")],
                ..Doc::default()
            },
        );
        self.line("pub fn commit(&self, cvt: &mut Cvt) {", 1);
        if fields.is_empty() {
            self.line("let _ = cvt;", 2);
        }
        for (name, lc, k) in fields {
            if self.cx.local(lc).optional {
                self.line(&format!("if let Some(v) = &self.{name} {{"), 2);
                self.line(&format!("cvt.{} = Some(v.clone());", k.ident), 3);
                self.line("}", 2);
            } else {
                self.line(
                    &format!("cvt.{} = Some(self.{name}.clone());", k.ident),
                    2,
                );
            }
        }
        self.line("}", 1);
        self.line("}", 0);
    }

    /// Writes `AlarmMonitor`: the state of each value whose alarms depend
    /// on earlier samples, one for each element of a value in an array.
    fn alarm_monitor(&mut self) {
        self.blank();
        self.line(
            "/// The alarm state of each value whose alarms depend on earlier",
            0,
        );
        self.line(
            "/// samples, which the packets' `monitor()` reads and updates: \
             one",
            0,
        );
        self.line(
            "/// for each element of a value in an array, all made at setup.",
            0,
        );
        self.line("#[derive(Debug, Clone)]", 0);
        self.line("pub struct AlarmMonitor {", 0);
        let ty = |w: &Watched| {
            let one = format!("pk::AlarmState<{}>", w.history);
            if w.elements > 0 {
                format!("[{one}; {}]", w.elements)
            } else {
                one
            }
        };
        for w in &self.cx.m.monitored {
            self.line(&format!("/// `{}`", w.key), 1);
            self.line(&format!("pub {}: {},", w.ident, ty(w)), 1);
        }
        self.line("}", 0);
        self.blank();
        self.line("impl Default for AlarmMonitor {", 0);
        self.line("fn default() -> Self {", 1);
        self.line("Self {", 2);
        for w in &self.cx.m.monitored {
            let v = if w.elements > 0 {
                "core::array::from_fn(|_| pk::AlarmState::new())"
            } else {
                "pk::AlarmState::new()"
            };
            self.line(&format!("{}: {v},", w.ident), 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
    }

    /// Writes an enumeration's type, its constants, `label` and its
    /// Display.
    ///
    /// # Arguments
    ///
    /// * `vt` - The enumerated type.
    fn enum_type(&mut self, vt: &VType) {
        let id = ident(vt);
        let wide = vt.wide();
        let lit = |v: i64| {
            if wide {
                wide_literal(vt, &BigInt::from(v))
            } else {
                v.to_string()
            }
        };
        self.blank();
        self.line(
            &format!(
                "/// Enumeration `{}`; holds the raw value, which only \
                 `--resolve-open unlisted-enum:accept` lets be one no label \
                 lists.",
                vt.key
            ),
            0,
        );
        self.line(
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]",
            0,
        );
        self.line(&format!("pub struct {id}(pub {});", enum_repr(vt)), 0);
        self.blank();
        self.line(&format!("impl {id} {{"), 0);
        for lab in &vt.labels {
            self.line(
                &format!(
                    "pub const {}: Self = Self({});",
                    lab.ident,
                    lit(lab.value)
                ),
                1,
            );
        }
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Names this value of enumeration `{}`.",
                    vt.key
                ),
                returns: Some(
                    "The value's label, or `None` if the enumeration doesn't \
                     list it.",
                ),
                ..Doc::default()
            },
        );
        self.line("pub fn label(self) -> Option<&'static str> {", 1);
        self.line("match self.0 {", 2);
        for lab in &vt.labels {
            let lo = lit(lab.value);
            let pat = if lab.value == lab.max_value {
                lo
            } else {
                format!("{lo}..={}", lit(lab.max_value))
            };
            self.line(&format!("{pat} => Some({}),", rstr(&lab.label)), 3);
        }
        self.line("_ => None,", 3);
        self.line("}", 2);
        self.line("}", 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Lists the labels of enumeration `{}`, in the order it \
                     lists them, for describing and parsing its values.",
                    vt.key
                ),
                returns: Some("Each label with the values it names."),
                ..Doc::default()
            },
        );
        self.line("pub fn labels() -> &'static [pk::Label] {", 1);
        self.line("&[", 2);
        for lab in &vt.labels {
            self.line(
                &format!(
                    "pk::Label {{ name: {}, lo: {}, hi: {} }},",
                    rstr(&lab.label),
                    lab.value,
                    lab.max_value
                ),
                3,
            );
        }
        self.line("]", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.blank();
        self.line(&format!("impl fmt::Display for {id} {{"), 0);
        self.line(
            "fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
            1,
        );
        self.line("pk::describe_enum(Self::labels(), self.0, f)", 2);
        self.line("}", 1);
        self.line("}", 0);
    }

    /// Writes the constant holding an integer or float type's
    /// NumberFormat, which `pk::format_int`, `pk::format_uint` and
    /// `pk::format_float` show its values with.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, which has a format.
    fn number_format(&mut self, vt: &VType) {
        let Some(f) = &vt.format else { return };
        self.blank();
        self.line(
            &format!(
                "/// How values of type `{}` are shown as text: its \
                 ToString's NumberFormat.",
                vt.key
            ),
            0,
        );
        self.line(
            &format!(
                "pub const {}: pk::NumberFormat<'static> = pk::NumberFormat {{",
                ident(vt)
            ),
            0,
        );
        for (field, v) in format_fields(f) {
            let v = match v {
                FormatValue::Named { rust, variant, .. } => {
                    format!("pk::{rust}::{variant}")
                }
                FormatValue::Count(n) => n.to_string(),
                FormatValue::Most(n) => format!("{n:?}"),
                FormatValue::Text(t) => rstr(t),
                FormatValue::Flag(b) => b.to_string(),
                FormatValue::Bits(n) => n.to_string(),
            };
            self.line(&format!("{field}: {v},"), 1);
        }
        self.line("};", 0);
    }

    /// Writes an aggregate's struct.
    ///
    /// # Arguments
    ///
    /// * `vt` - The aggregate type.
    fn aggregate_type(&mut self, vt: &VType) {
        let Encoding::Aggregate(e) = &vt.enc else {
            panic!("an aggregate without an AggregateEnc")
        };
        let alloc = self.cx.alloc;
        self.blank();
        self.line(
            &format!(
                "/// Aggregate `{}`; its members are encoded in this order.",
                vt.key
            ),
            0,
        );
        // A member a copy is fixed at is no field of it. The type's own
        // initialValue gives each member's, the member's own where it
        // leaves one out.
        let own = |i: usize| match &vt.initial {
            Some(Lit::Aggregate(v)) => v.get(i).and_then(Option::as_ref),
            _ => e.members[i].initial.as_ref(),
        };
        let fields: Vec<InitField<'_>> = e
            .members
            .iter()
            .enumerate()
            .filter(|(_, m)| m.fixed.is_none())
            .map(|(i, m)| {
                (m.ident.clone(), &*m.vtype, own(i), m.optional, false)
            })
            .collect();
        let derived = if has_initial(&fields) {
            ""
        } else {
            ", Default"
        };
        self.line(&format!("#[derive(Debug, Clone, PartialEq{derived})]"), 0);
        self.line(&format!("pub struct {} {{", ident(vt)), 0);
        for m in e.members.iter().filter(|m| m.fixed.is_none()) {
            self.line(
                &format!(
                    "/// {}",
                    field_comment(&m.name, "`", &m.vtype, m.optional)
                ),
                1,
            );
            let ty = field_type(&m.vtype, alloc, false);
            // One a copy may lack, which an IncludeCondition holds.
            let ty = if m.optional {
                format!("Option<{ty}>")
            } else {
                ty
            };
            self.line(&format!("pub {}: {ty},", m.ident), 1);
        }
        self.line("}", 0);
        self.default_impl(ident(vt), &fields, &[]);
    }

    /// Writes a struct's Default when a field has an initialValue, which
    /// its Default then gives, and the others theirs.
    ///
    /// # Arguments
    ///
    /// * `id`     - The struct's name.
    /// * `fields` - Each field's name, type, initialValue and whether it is
    ///              optional.
    /// * `extra`  - The initializers of fields not in `fields`.
    fn default_impl(
        &mut self,
        id: &str,
        fields: &[InitField<'_>],
        extra: &[String],
    ) {
        if !has_initial(fields) {
            return;
        }
        self.blank();
        self.line(&format!("impl Default for {id} {{"), 0);
        for d in [
            "/// Gives the initialValues, and zero or empty elsewhere.",
            "///",
            "/// # Returns",
            "///",
            "/// The value.",
        ] {
            self.line(d, 1);
        }
        self.line("fn default() -> Self {", 1);
        self.line(&format!("{id} {{"), 2);
        for (name, vt, v, opt, zero) in fields {
            let init = if *opt {
                "Default::default()".into()
            } else {
                start_expr(vt, *v, self.cx.alloc, *zero)
            };
            self.line(&format!("{name}: {init},"), 3);
        }
        for x in extra {
            self.line(x, 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
    }

    // -- decoding --

    /// Writes the statements decoding a container's entries with BitReader
    /// `r`, into locals `v<id>`.
    ///
    /// # Arguments
    ///
    /// * `items`  - The entries.
    /// * `depth`  - The indentation of the statements.
    /// * `where_` - The container's name, for errors.
    /// * `assign` - Whether the values are inside an include condition, so
    ///              that their `Option` locals are declared already and are
    ///              assigned.
    fn read_items(
        &mut self,
        items: &'m [Item],
        depth: usize,
        where_: &str,
        assign: bool,
    ) {
        let recs = self.cx.recs;
        let at = At {
            depth,
            where_,
            nested: assign,
        };
        walk_read(self, recs, items, &at);
    }

    /// Writes the statements encoding a container's entries with BitWriter
    /// `w`.
    ///
    /// # Arguments
    ///
    /// * `n`      - The packet being encoded.
    /// * `items`  - The entries.
    /// * `depth`  - The indentation of the statements.
    /// * `where_` - The container's name, for errors.
    /// * `names`  - The field name of each of the packet's Locals.
    fn write_items(
        &mut self,
        n: &'m Node,
        items: &'m [Item],
        depth: usize,
        where_: &str,
        names: &HashMap<Shared<Local>, String>,
    ) {
        let recs = self.cx.recs;
        let at = At {
            depth,
            where_,
            nested: false,
        };
        let mut w = RustWrite {
            e: self,
            n,
            names,
            copied: HashMap::new(),
            through: HashSet::new(),
        };
        walk_write(&mut w, n, recs, items, &at);
    }

    /// Writes statements padding to the end of a container with a size;
    /// they fail with BadSize if its entries go past it, unless the size is
    /// only the least it takes (`size-overrun:entries-win`). Those of a
    /// container laid over others only check the size, padding nothing
    /// (incomplete 41).
    ///
    /// # Arguments
    ///
    /// * `it`    - The Fill.
    /// * `rw`    - `r` when decoding, `w` when encoding.
    /// * `r`     - Gives the value that a dynamic size uses.
    /// * `depth` - The indentation of the statements.
    fn fill(&mut self, it: &Fill, rw: &str, r: Ref<'_>, depth: usize) {
        let f = rstr(&it.container);
        let n = self.cx.amount(&Amount::count(&it.size), r, &f, false);
        self.line("{", depth);
        let d = depth + 1;
        self.line(&format!("let e = {} + {n};", mark(it.start)), d);
        let (pad, tail) = if rw == "r" {
            ("pad", format!(", {f})?;"))
        } else {
            ("zeros", ")?;".to_string())
        };
        let step = format!("{rw}.{pad}(e - {rw}.position(){tail}");
        if it.fit == Fit::Floor {
            // The size is only the least the container takes
            // (size-overrun:entries-win): pad only up to it.
            self.line(&format!("if {rw}.position() < e {{"), d);
            self.line(&step, d + 1);
            self.line("}", d);
        } else {
            self.line(&format!("if {rw}.position() > e {{"), d);
            self.line(
                &format!("return Err(PacketError::BadSize {{ field: {f} }});"),
                d + 1,
            );
            self.line("}", d);
            if it.fit.pads() {
                self.line(&step, d);
            }
        }
        self.line("}", depth);
    }

    /// Writes a statement failing with Mismatch unless an included
    /// container's criteria hold.
    ///
    /// # Arguments
    ///
    /// * `it`    - The Require.
    /// * `place` - Gives the expression for a Local.
    /// * `depth` - The indentation of the statement.
    fn require(&mut self, it: &Require, place: Place<'_>, depth: usize) {
        let t: Vec<String> =
            it.criteria.iter().map(|t| self.cx.term(t, place)).collect();
        self.line(&format!("if !({}) {{", conjunction(&t)), depth);
        self.line(
            &format!(
                "return Err(PacketError::Mismatch {{ container: {}, criterion: \
                 {} }});",
                rstr(&it.container),
                rstr(&it.text)
            ),
            depth + 1,
        );
        self.line("}", depth);
    }

    /// Writes the statements checking, once encoding has written the
    /// checks, the criteria that read their fields: each field read back
    /// into `k<id>`, then the criteria (`--resolve-open
    /// check-criteria:computed`).
    ///
    /// # Arguments
    ///
    /// * `ns`      - The packet.
    /// * `checked` - Its containers' criteria on checksum fields, each
    ///               with its container.
    /// * `place`   - Gives the expression for any other Local.
    fn after_checks(
        &mut self,
        ns: &Shared<Node>,
        checked: &[(Vec<Term>, &str)],
        place: Place<'_>,
    ) {
        let recs = self.cx.recs;
        let late = late_requires(ns, recs);
        let terms = checked
            .iter()
            .flat_map(|(t, _)| t)
            .chain(late.iter().flat_map(|r| &r.criteria));
        for f in check_fields(terms, recs) {
            let l = self.cx.local(&f);
            self.line(
                &format!(
                    "let k{0} = w.read_back(l{0}, {1}, {2}) as {3};",
                    l.id,
                    l.vt().enc.bits(),
                    tf(crate::emit::common::le(l.vt())),
                    field_type(l.vt(), self.cx.alloc, false)
                ),
                2,
            );
        }
        let cx = self.cx;
        let read = |lc: &Shared<Local>| {
            if cx.local(lc).computed() {
                format!("k{}", cx.local(lc).id)
            } else {
                place(lc)
            }
        };
        for (terms, key) in checked {
            self.mismatch(terms, key, &read, 2);
        }
        for r in &late {
            self.require(r, &read, 2);
        }
    }

    /// Writes the checks of the checksums when decoding ends.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `depth` - The indentation of the statements.
    fn finish(&mut self, n: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        for c in &n.get(recs).checks {
            self.checked(c.get(recs), depth);
        }
    }

    /// Writes the statements failing with BadChecksum unless a check holds,
    /// checked only if its field is there when it may be absent (see
    /// [`guarded`]): then `p<id>` and `v<id>` are options, which hold the
    /// field's position and value when it is there.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `depth` - The indentation of the statements.
    fn checked(&mut self, c: &Check, depth: usize) {
        let v = self.cx.v(&c.local);
        if !guarded(c, self.cx.recs) {
            self.verify(c, &v, depth);
            return;
        }
        let p = format!("p{}", self.cx.local(&c.local).id);
        self.line(
            &format!("if let (Some({p}), Some({v})) = ({p}, {v}) {{"),
            depth,
        );
        self.verify(c, &v, depth + 1);
        self.line("}", depth);
    }

    /// Writes a statement failing with BadChecksum unless a check holds.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `value` - The expression for its field's value.
    /// * `depth` - The indentation of the statement.
    fn verify(&mut self, c: &Check, value: &str, depth: usize) {
        let lc = self.cx.local(&c.local);
        let f = rstr(&lc.name);
        let (start, end, skip) = self.region_skip(c, "r");
        let place = |lc: &Shared<Local>| self.cx.v(lc);
        let spec = checksum_spec(&c.spec, self.cx.recs);
        let x = match (self.cx.bound_sum(c, &place), skip) {
            (Some((g, i, a)), _) => format!(
                "{{ {g} let i = {i}; r.checksum_by(|d, s, e| g(&i, d, s, e), \
                 {start}, {end}, {f}, {a})? }}"
            ),
            // Leaving the field out (check-span:exclude-field).
            (None, Some(p)) => format!(
                "r.checksum_skip(&{spec}, {start}, {end}, {p}, {}, {f})?",
                lc.vt().enc.bits()
            ),
            (None, None) => {
                format!("r.checksum(&{spec}, {start}, {end}, {f})?")
            }
        };
        let test = if lc.vt().wide() {
            // A wider field holds the value with zeros above it.
            format!("Some({x}) != u64::try_from({value}).ok()")
        } else {
            let mask = checksum_mask(lc.vt());
            format!("{x} & 0x{mask} != {value} as u64")
        };
        self.line(&format!("if {test} {{"), depth);
        self.line(
            &format!("return Err(PacketError::BadChecksum {{ field: {f} }});"),
            depth + 1,
        );
        self.line("}", depth);
    }

    /// Writes the statement putting a check's value into its field, unless
    /// it is computed elsewhere: before a transform when it has a `stop`,
    /// and otherwise once the packet or its container is encoded.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `depth` - The indentation of the statement.
    /// * `early` - Whether this is before the transform of its field.
    /// * `place` - Gives the expression for a Local, for a custom
    ///             checksum's inputs.
    fn patch(
        &mut self,
        c: &Check,
        depth: usize,
        early: bool,
        place: Place<'_>,
    ) {
        let lc = self.cx.local(&c.local);
        if !patched_at(c, early) {
            return;
        }
        let e = lc.vt().enc.bits();
        let (start, end) = self.region(c, "w");
        // A field split into segments: each gets its bits of the value.
        for p in &c.parts {
            self.line(
                &format!(
                    "w.patch_checksum_part(&{}, {start}, {end}, m{}, {}, {}, \
                     {}, {}, {})?;",
                    checksum_spec(&c.spec, self.cx.recs),
                    p.mark,
                    p.bits,
                    p.shift,
                    p.total,
                    tf(crate::emit::common::le(lc.vt())),
                    rstr(&lc.name)
                ),
                depth,
            );
        }
        if !c.parts.is_empty() {
            return;
        }
        // Only if the field is there, when it may be absent: `l<id>` is
        // then an option.
        let guard = guarded(c, self.cx.recs);
        let depth = if guard {
            let l = format!("l{}", lc.id);
            self.line(&format!("if let Some({l}) = {l} {{"), depth);
            depth + 1
        } else {
            depth
        };
        let le = tf(crate::emit::common::le(lc.vt()));
        let spec = checksum_spec(&c.spec, self.cx.recs);
        let name = rstr(&lc.name);
        let skip = self.region_skip(c, "w").2;
        let s = match (self.cx.bound_sum(c, place), skip) {
            (Some((g, i, a)), _) => format!(
                "{{ {g} let i = {i}; w.patch_checksum_by(|d, s, e| g(&i, d, \
                 s, e), {start}, {end}, l{}, {e}, {le}, {name}, {a})?; }}",
                lc.id
            ),
            // Leaving the field out (check-span:exclude-field).
            (None, Some(p)) => format!(
                "w.patch_checksum_skip(&{spec}, {start}, {end}, {p}, {e}, \
                 l{}, {e}, {le}, {name})?;",
                lc.id
            ),
            (None, None) => format!(
                "w.patch_checksum(&{spec}, {start}, {end}, l{}, {e}, {le}, \
                 {name})?;",
                lc.id
            ),
        };
        self.line(&s, depth);
        if guard {
            self.line("}", depth - 1);
        }
    }

    /// Writes the statement writing a late check's value (see model.Check)
    /// into its transformed data, which it transforms again.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `depth` - The indentation of the statement.
    fn late_patch(&mut self, c: &Check, depth: usize) {
        let recs = self.cx.recs;
        let lc = self.cx.local(&c.local);
        let (start, end) = self.region(c, "w");
        let late = c.late.expect("a late check").get(recs);
        let t = late.start;
        // Only if the field is there, when it may be absent: `l<id>` is
        // then an option.
        let guard = guarded(c, recs);
        let depth = if guard {
            let l = format!("l{}", lc.id);
            self.line(&format!("if let Some({l}) = {l} {{"), depth);
            depth + 1
        } else {
            depth
        };
        self.line(
            &format!(
                "w.patch_transformed_checksum(&{}, {start}, {end}, \
                 &p{t}[..n{t}], l{} - t{t}, {}, {}, t{t}, {}, {}, {}, {})?;",
                checksum_spec(&c.spec, recs),
                lc.id,
                lc.vt().enc.bits(),
                tf(crate::emit::common::le(lc.vt())),
                transform_hook(late.encode.as_ref(), recs),
                py_opt(late.raw),
                late.out_cap,
                rstr(&lc.name)
            ),
            depth,
        );
        if guard {
            self.line("}", depth - 1);
        }
    }

    /// Writes the start and end of the bits a check covers.
    ///
    /// # Arguments
    ///
    /// * `c`  - The check.
    /// * `rw` - `r` when decoding, `w` when encoding: on decoding `p<id>` and
    ///          on encoding `l<id>` hold the position of its field.
    ///
    /// # Returns
    ///
    /// The start and end expressions, each in parentheses.
    fn region(&self, c: &Check, rw: &str) -> (String, String) {
        let id = self.cx.local(&c.local).id;
        let (start, end) = region(&RustRegion, c, id, rw);
        (format!("({start})"), format!("({end})"))
    }

    /// Writes the start and end of the bits a check covers, as
    /// [`RustEmitter::region`] does, and the position of its field when
    /// its bits are left out of them (`check-span:exclude-field`).
    ///
    /// # Arguments
    ///
    /// * `c`  - The check.
    /// * `rw` - `r` when decoding, `w` when encoding, as
    ///          [`RustEmitter::region`] takes it.
    ///
    /// # Returns
    ///
    /// The start, end and field position expressions, each in parentheses.
    fn region_skip(
        &self,
        c: &Check,
        rw: &str,
    ) -> (String, String, Option<String>) {
        let id = self.cx.local(&c.local).id;
        let (start, end, skip) = region_skip(&RustRegion, c, id, rw);
        let p = |e: String| format!("({e})");
        (p(start), p(end), skip.map(p))
    }

    /// Writes the expression building a packet's struct from its decoded
    /// values.
    ///
    /// # Arguments
    ///
    /// * `n`    - The packet.
    /// * `raws` - The raw values its record keeps.
    /// * `name` - The name of the record's field holding them.
    ///
    /// # Returns
    ///
    /// The struct expression.
    fn construct(&self, n: &Node, raws: &[RecordRaw], name: &str) -> String {
        let mut fields: Vec<String> = n
            .fields
            .iter()
            .map(|(name, lc)| {
                let v = self.cx.v(lc);
                let l = self.cx.local(lc);
                match &l.whole {
                    Some(w) if l.optional => format!(
                        "{name}: {v}.map(|p| {})",
                        scatter(w, "p", self.cx.alloc)
                    ),
                    Some(w) => {
                        format!("{name}: {}", scatter(w, &v, self.cx.alloc))
                    }
                    None => format!("{name}: {v}"),
                }
            })
            .collect();
        if !raws.is_empty() {
            let kept: Vec<String> = raws
                .iter()
                .map(|r| format!("{}: {}", r.field, r.var))
                .collect();
            fields.push(format!(
                "{name}: Some({}Raws {{ {} }})",
                n.ident,
                kept.join(", ")
            ));
        }
        format!("{} {{ {} }}", n.ident, fields.join(", "))
    }

    /// Writes the struct of the raw values a packet's record keeps,
    /// `<packet>Raws`.
    ///
    /// # Arguments
    ///
    /// * `n`    - The packet.
    /// * `raws` - The raw values.
    fn raws_struct(&mut self, n: &Node, raws: &[RecordRaw]) {
        let cx = self.cx;
        self.line(
            &format!(
                "/// The raw values of a decoded `{}` packet that its alarm",
                n.key
            ),
            0,
        );
        self.line("/// and validity conditions compare.", 0);
        self.line("#[derive(Debug, Clone, PartialEq, Default)]", 0);
        self.line(&format!("pub struct {}Raws {{", n.ident), 0);
        for r in raws {
            let what = raw_what(cx.local(&r.local), &r.path);
            self.line(&format!("/// The raw value of `{what}`."), 1);
            let (ty, _) = raw_zero(&r.vt, cx.alloc);
            self.line(&format!("pub {}: {ty},", r.field), 1);
        }
        self.line("}", 0);
        self.blank();
    }

    /// Binds the raw values that some criteria of a packet's record read
    /// to the locals criteria read them from, returning `Ok(None)` from the
    /// method when the record has none.
    ///
    /// # Arguments
    ///
    /// * `raws`  - Those read.
    /// * `name`  - The name of the record's field holding them.
    /// * `depth` - The indentation level.
    fn bind_raws(&mut self, raws: &[&RecordRaw], name: &str, depth: usize) {
        if raws.is_empty() {
            return;
        }
        self.line(
            &format!(
                "let Some(raws) = self.{name}.as_ref() else {{ return \
                 Ok(None) }};"
            ),
            depth,
        );
        for r in raws {
            // Bytes are compared where they are; numbers are copied.
            let by = if r.vt.kind == "binary" { "&" } else { "" };
            self.line(&format!("let {} = {by}raws.{};", r.var, r.field), depth);
        }
    }

    /// Declares `raw<id>`, the local holding the raw value of a value that
    /// keeps one, for a comparison with `useCalibratedValue` false.
    ///
    /// # Arguments
    ///
    /// * `l`     - The value's Local.
    /// * `depth` - The indentation level.
    fn declare_raw(&mut self, l: &Local, depth: usize) {
        if let Some(rt) = &l.raw {
            let (ty, zero) = raw_zero(rt, self.cx.alloc);
            self.line(&format!("let mut raw{}: {ty} = {zero};", l.id), depth);
        }
        for (n, (_, rt)) in l.raw_members.iter().enumerate() {
            let (ty, zero) = raw_zero(rt, self.cx.alloc);
            self.line(
                &format!("let mut raw{}_{n}: {ty} = {zero};", l.id),
                depth,
            );
        }
    }

    /// Writes the statements failing with Changed unless the value just
    /// read of a parameter whose ParameterProperties give dataSource
    /// constant, or each member of it its initialValue gives, is what its
    /// current value, its initialValue, gives it, by their canonical texts
    /// (`--resolve-open constant-changed:runtime-error`, undefined 176).
    ///
    /// # Arguments
    ///
    /// * `lc`    - The parameter's value, whose `constant` holds the
    ///             checks.
    /// * `store` - Where the value was put: inside an include condition,
    ///             it is `Some`.
    /// * `depth` - The indentation of the statements.
    fn unchanged(&mut self, lc: &Local, store: Store, depth: usize) {
        let id = lc.id;
        let (x, d) = match store {
            Store::Declare => (format!("v{id}"), depth),
            Store::Assign => {
                self.line(&format!("if let Some(x{id}) = &v{id} {{"), depth);
                (format!("(*x{id})"), depth + 1)
            }
        };
        for c in &lc.constant {
            let part = c
                .idents(lc.vt())
                .iter()
                .fold(x.clone(), |at, m| format!("({at}).{m}"));
            self.line(
                &format!(
                    "pk::check_constant({}, {}, |f| {{",
                    rstr(&c.name),
                    rstr(&c.expected)
                ),
                d,
            );
            self.line(&(describe(c.part_type(lc.vt()), &part) + ";"), d + 1);
            self.line("Ok(())", d + 1);
            self.line("})?;", d);
        }
        if store == Store::Assign {
            self.line("}", depth);
        }
    }

    /// Writes the statements failing with Mismatch unless each of some
    /// criteria holds.
    ///
    /// # Arguments
    ///
    /// * `terms`     - The criteria.
    /// * `container` - The container whose they are, for the error.
    /// * `place`     - Gives the expression for a Local.
    /// * `depth`     - The indentation of the statements.
    fn mismatch(
        &mut self,
        terms: &[Term],
        container: &str,
        place: Place<'_>,
        depth: usize,
    ) {
        for c in terms {
            let t = self.cx.term(c, place);
            self.line(&format!("if !({t}) {{"), depth);
            self.line(
                &format!(
                    "return Err(PacketError::Mismatch {{ container: {}, \
                     criterion: {} }});",
                    rstr(container),
                    rstr(&c.text(self.cx.recs))
                ),
                depth + 1,
            );
            self.line("}", depth);
        }
    }

    /// Writes a packet's struct, its alarms and algorithms, and its Packet
    /// and Display implementations.
    ///
    /// # Arguments
    ///
    /// * `ns` - The packet.
    fn node(&mut self, ns: &Shared<Node>) {
        let cx = self.cx;
        let recs = cx.recs;
        let alloc = cx.alloc;
        let n = ns.get(recs);
        let what = if n.kind == "tm" {
            "Sequence container"
        } else {
            "Meta-command"
        };
        self.blank();
        self.line(&format!("/// {what} `{}`.", n.key), 0);
        let fixed = n.fixed.0.iter().map(|(lc, v)| (cx.local(lc), v));
        if let Some(text) = super::common::fixed_by_inheritance(fixed, "`") {
            self.line("///", 0);
            self.line(&format!("/// {text}"), 0);
        }
        for (lc, (c, _)) in &n.derived.0 {
            self.line("///", 0);
            self.line(
                &format!(
                    "/// `{}` gives the size of `{}`: computed from its length \
                     when encoding.",
                    cx.local(lc).name,
                    cx.local(c).name
                ),
                0,
            );
        }
        for note in notes(n, recs) {
            self.line("///", 0);
            for text in tcs_xtce_format::textwrap::wrap(&note, 72, "", "") {
                self.line(&format!("/// {text}"), 0);
            }
        }
        let fields: Vec<InitField<'_>> = n
            .fields
            .iter()
            .map(|(name, lc)| {
                let l = cx.local(lc);
                (
                    name.clone(),
                    &**l.field_vt(),
                    l.field_initial(),
                    l.optional,
                    l.zero_fill,
                )
            })
            .collect();
        let raws = record_raws(n, recs);
        let raws_name = raws_field(n);
        if !raws.is_empty() {
            self.raws_struct(n, &raws);
        }
        let derived = if has_initial(&fields) {
            ""
        } else {
            ", Default"
        };
        self.line(&format!("#[derive(Debug, Clone, PartialEq{derived})]"), 0);
        self.line(&format!("pub struct {} {{", n.ident), 0);
        for (name, lc) in &n.fields {
            let l = cx.local(lc);
            let vt = l.field_vt();
            self.line(
                &format!("/// {}", field_comment(&l.key, "`", vt, l.optional)),
                1,
            );
            self.line(
                &format!("pub {name}: {},", field_type(vt, alloc, l.optional)),
                1,
            );
        }
        let mut extra = Vec::new();
        if !raws.is_empty() {
            self.line(
                "/// The raw values its alarm and validity conditions \
                 compare, kept",
                1,
            );
            self.line(
                "/// when it is decoded: `None` when the application made \
                 it, which",
                1,
            );
            self.line("/// leaves those conditions without a result.", 1);
            self.line(&format!("pub {raws_name}: Option<{}Raws>,", n.ident), 1);
            extra.push(format!("{raws_name}: None,"));
        }
        self.line("}", 0);
        self.default_impl(&n.ident, &fields, &extra);
        self.blank();
        self.alarms(n, &raws, &raws_name);
        self.blank();
        self.size_check(&n.key, n.max_bytes);
        let reads = table_reads(cx.m, ns, false);
        self.codec_open(&n.ident, &n.key, n.max_bytes, &reads);
        self.need_hooks(&n.hooks, 2);
        // A packet without entries, such as a meta-command without a
        // command container, reads and writes nothing.
        let chain = ns.chain(recs);
        let empty = chain.iter().all(|c| c.get(recs).items.is_empty());
        if empty {
            self.line("let _ = data;", 2);
        } else {
            self.transform_buffers(&chain, 2);
            // A reference, which a transform's reader shadows while it
            // reads what the transform gives.
            self.line("let mut r_ = BitReader::new(data);", 2);
            self.line("let mut r = &mut r_;", 2);
            if check_unused(cx.m) {
                self.line("r.set_check_unused(true);", 2);
            }
        }
        self.given_bindings(ns, &n.key, 2);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        // Criteria on checksum fields once the checks are verified.
        let mut checked = Vec::new();
        for node in &chain {
            let node = node.get(recs);
            let (late, now): (Vec<Term>, Vec<Term>) = node
                .criteria
                .iter()
                .cloned()
                .partition(|t| t.reads_check(recs));
            // Criteria on its own entries once they are read.
            if !node.criteria_after {
                self.mismatch(&now, &node.key, &v_place, 2);
            }
            self.read_items(&node.items, 2, &node.key, false);
            if node.criteria_after {
                self.mismatch(&now, &node.key, &v_place, 2);
            }
            checked.push((late, &node.key));
        }
        self.read_items(&n.own_items, 2, &n.key, false);
        self.mismatch(&n.own_criteria, &n.key, &v_place, 2);
        self.finish(ns, 2);
        for (late, key) in checked {
            self.mismatch(&late, key, &v_place, 2);
        }
        for r in late_requires(ns, recs) {
            self.require(&r, &v_place, 2);
        }
        let used = if empty { "0".to_string() } else { self.used(n) };
        self.line(
            &format!("Ok(({}, {used}))", self.construct(n, &raws, &raws_name)),
            2,
        );
        self.line("}", 1);
        self.blank();
        self.encode_open(&reads);
        let body = self.out.len();
        self.need_hooks(&n.hooks, 2);
        let names: HashMap<Shared<Local>, String> = n
            .fields
            .iter()
            .map(|(name, lc)| (*lc, name.clone()))
            .collect();
        for (lc, (c, d)) in &n.derived.0 {
            // Sizes and counts come from the lengths of what they size.
            let cname = rstr(&cx.local(c).name);
            let mut sized = format!("self.{}.len()", names[c]);
            if d.positive {
                sized = format!("pk::positive({sized}, {cname})?");
            }
            let x = format!(
                "pk::size_source({sized}, {}, {cname})?",
                size_args(Lang::Rust, d)
            );
            self.line(
                &format!(
                    "let d{} = {}::try_from({x})",
                    cx.local(lc).id,
                    field_type(cx.vt(lc), alloc, false)
                ),
                2,
            );
            self.line(
                &format!(
                    ".map_err(|_| PacketError::OutOfRange {{ field: {} }})?;",
                    rstr(&cx.local(lc).name)
                ),
                3,
            );
        }
        let mut guards: Vec<((String, i64), String)> = Vec::new();
        for node in &chain {
            for c in &node.get(recs).criteria {
                for (lc, prefix, count) in c.indexes(recs) {
                    if let Some(name) = names.get(&lc) {
                        let l = cx.local(&lc);
                        let key = (
                            reach(
                                &format!("self.{name}"),
                                &prefix,
                                &rstr(&l.name),
                            ),
                            count,
                        );
                        match guards.iter_mut().find(|g| g.0 == key) {
                            Some(g) => g.1 = l.name.clone(),
                            None => guards.push((key, l.name.clone())),
                        }
                    }
                }
            }
        }
        for ((x, count), name) in &guards {
            // Criteria are checked before the arrays they index are
            // written.
            self.line(&format!("if {x}.len() != {count} {{"), 2);
            self.line(
                &format!(
                    "return Err(PacketError::BadSize {{ field: {} }});",
                    rstr(name)
                ),
                3,
            );
            self.line("}", 2);
        }
        // An element of an array sized when it is sent that an assignment
        // gives a value must be there before a criterion reads it
        // (undefined 175).
        for (lc, at) in &n.assigned_elements {
            if let Some(name) = names.get(lc) {
                self.line(
                    &format!(
                        "pk::assigned_element(self.{name}.len(), {at}, {})?;",
                        rstr(&cx.local(lc).name)
                    ),
                    2,
                );
            }
        }
        for l in kept_raws(ns, recs) {
            self.declare_raw(l, 2);
        }
        let place = |lc: &Shared<Local>| cx.place(n, lc, &names);
        // Criteria on raw values once the values are written, and on
        // checksum fields once the checks are. The packet's own criteria,
        // assignments a derived command replaces, read a field only where
        // the assignment leaves part of an argument to the program.
        let mut after = Vec::new();
        let mut checked: Vec<(Vec<Term>, &str)> = Vec::new();
        let own = (&n.own_criteria, &n.key);
        let all = chain
            .iter()
            .map(|node| {
                let node = node.get(recs);
                (&node.criteria, &node.key)
            })
            .chain(std::iter::once(own));
        for (criteria, key) in all {
            let mine: Vec<Term> = criteria
                .iter()
                .filter(|c| {
                    !c.reads_check(recs)
                        && c.locals(recs)
                            .iter()
                            .any(|lc| names.contains_key(lc))
                })
                .cloned()
                .collect();
            let reads: Vec<Term> = criteria
                .iter()
                .filter(|c| c.reads_check(recs))
                .cloned()
                .collect();
            checked.push((reads, key));
            let (late, now): (Vec<Term>, Vec<Term>) =
                mine.into_iter().partition(|c| c.checked_after(recs));
            self.mismatch(&now, key, &place, 2);
            after.push((late, key));
        }
        for node in &chain {
            let node = node.get(recs);
            self.write_items(n, &node.items, 2, &node.key, &names);
        }
        self.write_items(n, &n.own_items, 2, &n.key, &names);
        for (late, key) in after {
            self.mismatch(&late, key, &place, 2);
        }
        // Late checks first: transforming their data again changes what the
        // others cover.
        for c in &n.checks {
            let c = c.get(recs);
            if c.late.is_some() {
                self.late_patch(c, 2);
            }
        }
        for c in &n.checks {
            self.patch(c.get(recs), 2, false, &place);
        }
        self.after_checks(ns, &checked, &place);
        if empty {
            self.line("let _ = w;", 2);
        }
        self.line("Ok(())", 2);
        self.encode_missing(n, body);
        self.line("}", 1);
        self.line("}", 0);
        self.codec_close(&n.ident, &n.key, n.max_bytes, &reads);
        self.commit(n);
        self.blank();
        self.line(&format!("impl fmt::Display for {} {{", n.ident), 0);
        self.line(
            "fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
            1,
        );
        self.line(
            &format!("f.write_str({})?;", rstr(&format!("{}{{", n.ident))),
            2,
        );
        for (i, (name, lc)) in n.fields.iter().enumerate() {
            let sep = if i > 0 { ", " } else { "" };
            self.line(
                &format!("f.write_str({})?;", rstr(&format!("{sep}{name}="))),
                2,
            );
            let l = cx.local(lc);
            if l.optional {
                self.line(&format!("match &self.{name} {{"), 2);
                self.line(
                    &format!("Some(v) => {},", describe(l.field_vt(), "*v")),
                    3,
                );
                self.line("None => f.write_str(pk::DESCRIBE_NONE)?,", 3);
                self.line("}", 2);
            } else {
                self.line(
                    &(describe(l.field_vt(), &format!("self.{name}")) + ";"),
                    2,
                );
            }
        }
        self.line("f.write_char('}')", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.blank();
        self.line(&format!("impl {} {{", n.ident), 0);
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Reads a `{}` packet from the text its `Display` \
                     writes, which `s` is at; the fields describe leaves out \
                     ({}) are their defaults.",
                    n.key, LEFT_OUT
                ),
                params: &[("s", "The scanner, which keeps the first error.")],
                returns: Some("The packet; its defaults after an error."),
                ..Doc::default()
            },
        );
        self.line("pub fn scan(s: &mut pk::Scanner<'_, 'static>) -> Self {", 1);
        self.line("let mut v = Self::default();", 2);
        self.line(
            &format!("s.lit({}, \"\");", rstr(&format!("{}{{", n.ident))),
            2,
        );
        for (i, (name, lc)) in n.fields.iter().enumerate() {
            let sep = if i > 0 { ", " } else { "" };
            let l = cx.local(lc);
            self.line(
                &format!(
                    "s.lit({}, {});",
                    rstr(&format!("{sep}{name}=")),
                    rstr(name)
                ),
                2,
            );
            self.line(
                &format!(
                    "v.{name} = {};",
                    scan(l.field_vt(), self.cx.alloc, name, l.optional)
                ),
                2,
            );
        }
        self.line("s.lit(\"}\", \"\");", 2);
        self.line("v", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.write_from_str(&n.ident);
    }

    /// Writes a packet's or a kind's `FromStr`, which reads the whole text
    /// with its `scan`.
    ///
    /// # Arguments
    ///
    /// * `id` - The type's name.
    fn write_from_str(&mut self, id: &str) {
        self.blank();
        self.line(&format!("impl core::str::FromStr for {id} {{"), 0);
        self.line("type Err = pk::ScanError<'static>;", 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: "Reads the text `Display` writes, all of it and \
                          nothing else.",
                params: &[("text", "The text.")],
                returns: Some("The value."),
                errors: Some(
                    "Where the text is not exactly what `Display` writes: \
                     what was expected, where, and what was found.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            "fn from_str(text: &str) -> core::result::Result<Self, \
             Self::Err> {",
            1,
        );
        self.line(
            "let mut s: pk::Scanner<'_, 'static> = \
             pk::Scanner::new(text.as_bytes());",
            2,
        );
        self.line("let v = Self::scan(&mut s);", 2);
        self.line("s.finish().map(|()| v)", 2);
        self.line("}", 1);
        self.line("}", 0);
    }

    // -- dispatch --

    /// Writes `alarms()` and `monitor()`, which give the level of each
    /// value with an alarm, the methods each of those calls, then
    /// `algorithms()` and `validity()`.
    ///
    /// # Arguments
    ///
    /// * `n`         - The packet.
    /// * `raws`      - The raw values its record keeps.
    /// * `raws_name` - The name of the record's field holding them.
    fn alarms(&mut self, n: &'m Node, raws: &[RecordRaw], raws_name: &str) {
        let cx = self.cx;
        let names: HashMap<Shared<Local>, String> = n
            .fields
            .iter()
            .map(|(name, lc)| (*lc, name.clone()))
            .collect();
        let place = |lc: &Shared<Local>| cx.place(n, lc, &names);
        let count: i64 = n.alarms.iter().map(|a| a.room).sum();
        self.line(&format!("impl {} {{", n.ident), 0);
        self.line(
            "/// The most alarms the packet gives: one for each value with an",
            1,
        );
        self.line(
            "/// alarm in no array, and the largest count of each array's",
            1,
        );
        self.line("/// elements with one.", 1);
        self.line(&format!("pub const ALARMS: usize = {count};"), 1);
        self.blank();
        let out = (
            "out",
            "Emptied, then given the alarms: room for at least `ALARMS`, \
             which compiling checks.",
        );
        let summary = format!(
            "{} {}",
            alarms_summary(Lang::Rust, &n.key),
            alarms_return(self.cx.m)
        );
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: &[out],
                errors: Some(ALARMS_FAIL),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) \
             -> pk::Result<()> {",
            1,
        );
        self.line(&format!("let () = pk::Room::<N, {count}>::CHECK;"), 2);
        self.line("out.clear();", 2);
        // A value whose custom alarm fails doesn't stop the others: the
        // first such error is returned once all are judged.
        if n.alarms.is_empty() {
            self.line("Ok(())", 2);
        } else {
            self.line("let mut failed = Ok(());", 2);
            for a in &n.alarms {
                self.line(
                    &format!(
                        "failed = failed.and(self.alarm_{}(out));",
                        a.name
                    ),
                    2,
                );
            }
            self.line("failed", 2);
        }
        self.line("}", 1);
        self.blank();
        let summary = monitor_summary(Lang::Rust, &n.key);
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: &params,
                errors: Some(MONITOR_FAILS),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn monitor<const N: usize>(&self, m: &mut AlarmMonitor, t: \
             f64, out: &mut pk::Alarms<N>) -> pk::Result<()> {",
            1,
        );
        self.line(&format!("let () = pk::Room::<N, {count}>::CHECK;"), 2);
        self.line("out.clear();", 2);
        // A value that can't be judged doesn't stop the others: the first
        // such error is returned once all are judged.
        if n.alarms.is_empty() {
            self.line("Ok(())", 2);
        } else {
            self.line("let mut failed = Ok(());", 2);
        }
        for a in &n.alarms {
            let call = if site_state(cx.m, a).is_some() {
                format!("self.monitor_{}(m, t, out)", a.name)
            } else {
                format!("self.alarm_{}(out)", a.name)
            };
            self.line(&format!("failed = failed.and({call});"), 2);
        }
        if !n.alarms.is_empty() {
            self.line("failed", 2);
        }
        self.line("}", 1);
        // Under validity-effect:withhold (undefined 119) the algorithms,
        // the alarms and the other fields' ValidityConditions read a field
        // its condition withholds as absent.
        let hx = cx.holding(withholds(n, cx.recs), None);
        let invalid = |f: &str| format!("self.valid_{f}()? == Some(false)");
        let hplace =
            |lc: &Shared<Local>| post_place(&hx, n, &place, lc, &invalid);
        self.cx = hx;
        self.algorithms(n, &place, &hplace, (raws, raws_name));
        self.validity(n, &place, raws, raws_name);
        for a in &n.alarms {
            let mut paths = Vec::new();
            a.raw_paths(cx.recs, &mut paths);
            let read = raws_read(raws, &paths);
            let kept = (&read[..], raws_name);
            // A value's alarm reads the value itself as it is, which its
            // own ValidityCondition mutes rather than withholds.
            let sx = hx.holding(hx.held, Some(a.local));
            let splace =
                |lc: &Shared<Local>| post_place(&sx, n, &place, lc, &invalid);
            self.cx = sx;
            self.site_walk(n, a, &splace, false);
            self.site_level(a, &splace, false, kept);
            if site_state(cx.m, a).is_some() {
                self.site_walk(n, a, &splace, true);
                self.site_level(a, &splace, true, kept);
            }
        }
        self.cx = cx;
        self.line("}", 0);
    }

    /// Writes the method that adds the alarms of one value with an alarm
    /// to a list: `alarm_<site>`, or `monitor_<site>`, which counts earlier
    /// samples.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `a`     - The value.
    /// * `place` - Gives the expression for a Local.
    /// * `live`  - Whether to write `monitor_<site>`.
    fn site_walk(
        &mut self,
        n: &Node,
        a: &AlarmSite,
        place: Place<'_>,
        live: bool,
    ) {
        let cx = self.cx;
        let l = cx.local(&a.local);
        let pat = rstr(&a.pattern);
        let summary = site_alarm_summary(Lang::Rust, &a.pattern, &l.key, live);
        let out = ("out", "The list.");
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[2..] },
                errors: Some(if live { MONITOR_FAILS } else { ALARMS_FAIL }),
                ..Doc::default()
            },
        );
        if live {
            self.line(
                &format!(
                    "fn monitor_{}<const N: usize>(&self, m: &mut \
                     AlarmMonitor, t: f64, out: &mut pk::Alarms<N>) -> \
                     pk::Result<()> {{",
                    a.name
                ),
                1,
            );
        } else {
            self.line(
                &format!(
                    "fn alarm_{}<const N: usize>(&self, out: &mut \
                     pk::Alarms<N>) -> pk::Result<()> {{",
                    a.name
                ),
                1,
            );
        }
        // The first error of an element that can't be judged, given once
        // the others are judged.
        self.line("let mut failed = Ok(());", 2);
        let valid = validity_of(n, a);
        if let Some(v) = valid {
            // A ValidityCondition that can't be evaluated leaves the value
            // with no level, as one that doesn't hold does, and is the
            // error.
            self.line(
                &format!(
                    "let valid = match self.valid_{v}() {{ Ok(v) => v != \
                     Some(false), Err(e) => {{ failed = Err(e); false }} }};"
                ),
                2,
            );
        }
        if l.optional {
            let absent = if a.in_array() {
                String::new()
            } else {
                format!("out.push({pat}, &[], None); ")
            };
            let ret = "return failed;";
            self.line(&format!("let f = &{};", place(&a.local)), 2);
            self.line(
                &format!("let Some(v0) = f.as_ref() else {{ {absent}{ret} }};"),
                2,
            );
        } else {
            self.line(&format!("let v0 = &{};", place(&a.local)), 2);
        }
        if a.in_array() {
            self.line("let mut ix = [0u32; pk::MAX_RANK];", 2);
        }
        if live && a.in_array() {
            self.line("let k0 = 0usize;", 2);
        }
        let plan = site_plan(l.vt(), a);
        let mut depth = 2usize;
        // The place of the value's monitor state so far.
        let mut k = "k0".to_string();
        for step in &plan.steps {
            match *step {
                Walk::Member { d, member } => {
                    self.line(
                        &format!("let v{} = &v{d}.{};", d + 1, member.ident),
                        depth,
                    );
                }
                Walk::Elements {
                    d,
                    array,
                    sizes,
                    starts,
                    dims,
                    rank,
                    most,
                } => {
                    let list = |v: &[u32]| {
                        v.iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    self.line(&format!("let n{d} = v{d}.len();"), depth);
                    self.line(
                        &format!(
                            "for (i{d}, v{}) in v{d}.iter().enumerate() {{",
                            d + 1
                        ),
                        depth,
                    );
                    depth += 1;
                    self.line(
                        &format!(
                            "pk::alarm_index(i{d}, n{d}, &[{}], &[{}], &mut \
                             ix[{rank}..{}]);",
                            list(&sizes[..dims]),
                            list(&starts[..dims]),
                            rank + dims
                        ),
                        depth,
                    );
                    if array.column_major {
                        // The dimensions are listed last first.
                        self.line(
                            &format!("ix[{rank}..{}].reverse();", rank + dims),
                            depth,
                        );
                    }
                    if live {
                        self.line(
                            &format!("let k{} = {k} * {most} + i{d};", d + 1),
                            depth,
                        );
                        k = format!("k{}", d + 1);
                    }
                }
            }
        }
        let (vt, d, rank) = (plan.leaf, plan.last, plan.rank);
        // A string or binary value is lent, as `&str` or `&[u8]`, not
        // moved out of the record.
        let x = match vt.kind.as_str() {
            "string" => format!("v{d}.as_str()"),
            "binary" => format!("&*v{d}"),
            _ => format!("*v{d}"),
        };
        let call = if live {
            let w = site_state(cx.m, a).expect("a monitored value");
            let s = if a.in_array() {
                format!("&mut m.{}[{k}]", w.ident)
            } else {
                format!("&mut m.{}", w.ident)
            };
            format!("self.watch_{}({x}, {s}, t)", a.name)
        } else {
            format!("self.level_{}({x})", a.name)
        };
        // One that can't be judged has no level.
        let call = format!(
            "match {call} {{ Ok(lv) => lv, Err(e) => {{ failed = \
             failed.and(Err(e)); None }} }}"
        );
        let ix = if a.in_array() {
            format!("&ix[..{rank}]")
        } else {
            "&[]".into()
        };
        let lv = if valid.is_some() {
            format!("if valid {{ {call} }} else {{ None }}")
        } else {
            call
        };
        self.line(&format!("let lv = {lv};"), depth);
        self.line(
            &format!(
                "out.push({pat}, {ix}, lv.map(pk::AlarmLevel::from_index));"
            ),
            depth,
        );
        while depth > 2 {
            self.line("}", depth - 1);
            depth -= 1;
        }
        self.line("failed", 2);
        self.line("}", 1);
    }

    /// Writes the method that gives the level one value's alarm gives
    /// it: `level_<site>` on this sample alone, or `watch_<site>`,
    /// counting the earlier samples its state keeps.
    ///
    /// # Arguments
    ///
    /// * `a`     - The value.
    /// * `place` - Gives the expression for a Local, for criteria.
    /// * `live`  - Whether to write `watch_<site>`.
    /// * `raws`  - The record's raw values its criteria read, and the name
    ///             of the record's field holding them.
    fn site_level(
        &mut self,
        a: &'m AlarmSite,
        place: Place<'_>,
        live: bool,
        raws: (&[&RecordRaw], &str),
    ) {
        let cx = self.cx;
        let vt = site_plan(cx.vt(&a.local), a).leaf;
        let ty = match vt.kind.as_str() {
            "string" => "&str".to_string(),
            "binary" => "&[u8]".to_string(),
            _ => field_type(vt, cx.alloc, false),
        };
        let x = ("x", "The value.");
        let s = ("s", "Its state, read and updated.");
        let t = MONITOR_PARAMS[1];
        let params = [x, s, t];
        let summary = site_level_summary(Lang::Rust, &a.pattern, live);
        let unmatched = unmatched_no_level(cx.m, &a.alarm);
        let mut returns = String::from(
            "The level, 0 (normal) to 5 (severe), or `None` when a value it \
             reads is absent",
        );
        if live && a.alarm.waits() {
            returns.push_str(
                ", or when its change ranges have too few samples before \
                 this one to judge it (--resolve-open \
                 change-too-few:no-level) or it falls between the samples \
                 they judge (change-unjudged:no-level)",
            );
        }
        if unmatched {
            returns.push_str(
                ", or when none of its contexts hold (--resolve-open \
                 context-none-active:no-level)",
            );
        }
        returns.push('.');
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[..1] },
                returns: Some(&returns),
                errors: Some(if live { MONITOR_FAILS } else { ALARMS_FAIL }),
                ..Doc::default()
            },
        );
        if live {
            let w = site_state(cx.m, a).expect("a monitored value");
            self.line(
                &format!(
                    "fn watch_{}(&self, x: {ty}, s: &mut pk::AlarmState<{}>, \
                     t: f64) -> pk::Result<Option<u8>> {{",
                    a.name, w.history
                ),
                1,
            );
            self.line("let mut mv = 1u32;", 2);
            self.line("let mut mc = 1u32;", 2);
        } else {
            self.line(
                &format!(
                    "fn level_{}(&self, x: {ty}) -> pk::Result<Option<u8>> {{",
                    a.name
                ),
                1,
            );
        }
        self.bind_raws(raws.0, raws.1, 2);
        self.line("let mut lv = 0u8;", 2);
        let al = &a.alarm;
        if live && al.changes() {
            self.line("let mut zero = false;", 2);
        }
        if (live && al.waits()) || unmatched {
            self.line("let mut wait = false;", 2);
        }
        if live && al.carries() {
            self.line("let mut carry = false;", 2);
        }
        let mut depth = 2;
        for step in context_steps(al, unmatched) {
            let cond = |t: &[Term]| {
                let t: Vec<String> =
                    t.iter().map(|c| cx.term(c, place)).collect();
                conjunction(&t)
            };
            match step {
                Step::If(t) => {
                    self.line(&format!("if {} {{", cond(t)), depth);
                    depth += 1;
                }
                Step::ElseIf(t) => {
                    self.line(&format!("}} else if {} {{", cond(t)), depth - 1)
                }
                Step::Else => self.line("} else {", depth - 1),
                Step::End => {
                    depth -= 1;
                    self.line("}", depth);
                }
                Step::Def(ad) => {
                    self.alarm_def(ad, vt, place, depth, live, &a.pattern)
                }
                Step::Off => {
                    self.line("// Disabled: no alarm is active.", depth);
                    if live {
                        self.line("(mv, mc) = (1, 1);", depth);
                    }
                }
                Step::Unmatched => {
                    self.line("// No context holds: no level.", depth);
                    self.line("wait = true;", depth);
                }
            }
        }
        if live {
            if al.history() != 0 {
                self.line(
                    &format!("s.push({}, t);", math_value(vt, "x", Lang::Rust)),
                    2,
                );
            }
            if al.changes() {
                // A change that can't be judged: recorded, but not
                // counted.
                self.line("if zero {", 2);
                self.line(
                    &format!(
                        "return Err(pk::PacketError::PercentOfZero {{ field: \
                         {} }});",
                        rstr(&a.pattern)
                    ),
                    3,
                );
                self.line("}", 2);
            }
            if al.waits() || unmatched {
                // Recorded, but not counted.
                self.line("if wait {", 2);
                self.line("return Ok(None);", 3);
                self.line("}", 2);
            }
            if al.carries() {
                // Recorded, not counted, keeping the level last reported.
                self.line("if carry {", 2);
                self.line("return Ok(Some(s.level()));", 3);
                self.line("}", 2);
            }
            self.line("Ok(Some(s.update(lv, mv, mc)))", 2);
        } else {
            if unmatched {
                self.line("if wait {", 2);
                self.line("return Ok(None);", 3);
                self.line("}", 2);
            }
            self.line("Ok(Some(lv))", 2);
        }
        self.line("}", 1);
    }

    /// Writes `validity()`: whether the ValidityCondition of each field
    /// that has one holds, and a method evaluating each.
    ///
    /// # Arguments
    ///
    /// * `n`         - The packet.
    /// * `place`     - Gives the expression for a Local.
    /// * `raws`      - The raw values its record keeps.
    /// * `raws_name` - The name of the record's field holding them.
    fn validity(
        &mut self,
        n: &Node,
        place: Place<'_>,
        raws: &[RecordRaw],
        raws_name: &str,
    ) {
        let cx = self.cx;
        let count = n.validity.len();
        self.blank();
        self.line("/// The number of fields with a ValidityCondition.", 1);
        self.line(&format!("pub const VALIDITY: usize = {count};"), 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Evaluates the ValidityCondition of each of this `{}` \
                     packet's fields that has one.",
                    n.key
                ),
                returns: Some(
                    "Whether each holds, `None` when the field or a value \
                     the condition reads is absent.",
                ),
                errors: Some(CRITERIA_FAIL),
                ..Doc::default()
            },
        );
        self.line(
            &format!(
                "pub fn validity(&self) -> pk::Result<pk::Validities<{count}>> \
                 {{"
            ),
            1,
        );
        self.line("let mut v = pk::Validities::new();", 2);
        for (name, _, _) in &n.validity {
            self.line(
                &format!("v.push({}, self.valid_{name}()?);", rstr(name)),
                2,
            );
        }
        self.line("Ok(v)", 2);
        self.line("}", 1);
        for (name, lc, terms) in &n.validity {
            self.blank();
            self.doc(
                1,
                Doc {
                    summary: &format!(
                        "Evaluates the ValidityCondition of field `{name}` \
                         (`{}`).",
                        cx.local(lc).key
                    ),
                    returns: Some(
                        "Whether it holds, `None` when the field or a value \
                         it reads is absent.",
                    ),
                    errors: Some(CRITERIA_FAIL),
                    ..Doc::default()
                },
            );
            self.line(
                &format!(
                    "fn valid_{name}(&self) -> pk::Result<Option<bool>> {{"
                ),
                1,
            );
            // Under validity-effect:withhold it reads the other fields
            // their conditions withhold as absent, and its own as it is.
            let ex = cx.holding(cx.held, Some(*lc));
            let invalid = |f: &str| format!("self.valid_{f}()? == Some(false)");
            let ep = |x: &Shared<Local>| post_place(&ex, n, place, x, &invalid);
            for x in validity_inputs(lc, terms, cx.recs, &|x| ex.absent_able(x))
            {
                self.line(
                    &format!(
                        "if {}.is_none() {{ return Ok(None); }}",
                        ex.opt_ref(&x, &ep)
                    ),
                    2,
                );
            }
            let mut paths = Vec::new();
            for t in terms {
                t.raw_paths(cx.recs, &mut paths);
            }
            self.bind_raws(&raws_read(raws, &paths), raws_name, 2);
            let t: Vec<String> =
                terms.iter().map(|c| ex.term(c, &ep)).collect();
            self.line(&format!("Ok(Some({}))", conjunction(&t)), 2);
            self.line("}", 1);
        }
    }

    /// Writes `algorithms()`: the output of each MathAlgorithm the packet
    /// triggers.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `base`  - Gives the expression for a Local.
    /// * `held`  - Gives it as the algorithms read it under
    ///             `--resolve-open validity-effect:withhold`: as absent
    ///             when its ValidityCondition withholds it.
    /// * `kept`  - The raw values the packet's record keeps (see
    ///             [`record_raws`]) and the name of its field holding them,
    ///             which an algorithm's input or operand with
    ///             `useCalibratedValue` false reads.
    fn algorithms(
        &mut self,
        n: &Node,
        base: Place<'_>,
        held: Place<'_>,
        kept: (&[RecordRaw], &str),
    ) {
        // Under withheld-input:skip an algorithm given a withheld value
        // doesn't run, and so reads the others as they are.
        let (cx, place) = if n.skip_withheld {
            (self.cx.holding(false, None), base)
        } else {
            (self.cx, held)
        };
        // The output's calibrator reads the values as they are, but for
        // the matches of a context calibrator under
        // validity-effect:withhold-calibration, which its own conditions
        // give.
        let plain = self.cx.holding(false, None);
        let recs = cx.recs;
        let count = n.algorithms.len();
        self.blank();
        self.line("/// The number of MathAlgorithms this packet triggers.", 1);
        self.line(&format!("pub const ALGORITHMS: usize = {count};"), 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &algorithms_summary(Lang::Rust, &n.key),
                returns: Some(
                    "The output of each: absent when an input is absent or a \
                     custom algorithm's function isn't set or fails, and \
                     otherwise a float, or under --resolve-open \
                     algorithm-output:typed an integer, an enumeration's \
                     label, a boolean, or the failure of one that isn't a \
                     value of its parameter's type, or, under \
                     algorithm-output-value:raw, that its calibrator gives \
                     no value for.",
                ),
                errors: Some(CRITERIA_FAIL),
                ..Doc::default()
            },
        );
        self.line(
            &format!(
                "pub fn algorithms(&self) -> pk::Result<pk::Outputs<{count}>> \
                 {{"
            ),
            1,
        );
        self.line("let mut o = pk::Outputs::new();", 2);
        for alg in &n.algorithms {
            let name = rstr(&alg.name);
            let skip: Vec<String> = skipped_by(n, alg, recs)
                .iter()
                .map(|f| format!("self.valid_{f}()? == Some(false)"))
                .collect();
            let skip = (!skip.is_empty()).then(|| skip.join(" || "));
            // The raw values it reads, which the record keeps only for a
            // packet decoded: one the program builds has none, and the
            // output is then absent.
            let mut paths = Vec::new();
            alg.raw_paths(recs, &mut paths);
            let read = raws_read(kept.0, &paths);
            for r in &read {
                self.line(
                    &format!(
                        "let {} = self.{}.as_ref().map_or(Default::default(), \
                         |r| r.{});",
                        r.var, kept.1, r.field
                    ),
                    2,
                );
            }
            let unkept = (!read.is_empty())
                .then(|| format!("self.{}.is_none()", kept.1));
            let skip = match (skip, unkept) {
                (Some(g), Some(u)) => Some(format!("{g} || {u}")),
                (g, u) => g.or(u),
            };
            // Each output is worked out in a labelled block, which a value
            // that is absent leaves with none, and from which the failure
            // of a ValidityCondition that it reads returns from the method.
            if let Some(h) = &alg.hook {
                let h = h.get(recs);
                self.line("let x: Option<f64> = 'out: {", 2);
                if let Some(g) = &skip {
                    self.line(&format!("if {g} {{ break 'out None; }}"), 3);
                }
                self.line(
                    &format!(
                        "let Some(f) = hooks::{}.get() else {{ break 'out \
                         None }};",
                        h.ident.to_uppercase()
                    ),
                    3,
                );
                self.line(
                    &format!("let mut out = [0.0f64; {}];", h.outputs),
                    3,
                );
                self.line(
                    &format!(
                        "f(&{}, &mut out).then_some(out[{}])",
                        cx.hook_inputs(h, &alg.inputs, place),
                        alg.index
                    ),
                    3,
                );
                self.line("};", 2);
                let v = output(&plain, alg, "x", base);
                self.line(&format!("o.push({name}, {v});"), 2);
                continue;
            }
            let expr = alg.expr.as_ref().expect("a MathAlgorithm's expression");
            let opt: Vec<Shared<Local>> = inputs(expr, recs)
                .into_iter()
                .filter(|lc| cx.absent_able(lc))
                .collect();
            // A value read as withheld is an Option of a reference to it.
            let at = |lc: &Shared<Local>| {
                if cx.held_read(lc) {
                    format!("(*i{})", cx.local(lc).id)
                } else if cx.local(lc).optional {
                    format!("i{}", cx.local(lc).id)
                } else {
                    place(lc)
                }
            };
            let value = cx.math_expr(expr, "x", &name, &at);
            if cx.undefined_fails() {
                // An operation XTCE leaves undefined fails the output
                // (undefined 47), which the closure gives.
                // The label only where something leaves the block by it.
                let label = if skip.is_some() || !opt.is_empty() {
                    "'out: "
                } else {
                    ""
                };
                self.line(
                    &format!("let x: pk::Result<Option<f64>> = {label}{{"),
                    2,
                );
                if let Some(g) = &skip {
                    self.line(&format!("if {g} {{ break 'out Ok(None); }}"), 3);
                }
                for lc in &opt {
                    self.line(
                        &format!(
                            "let Some(i{}) = {} else {{ break 'out Ok(None) \
                             }};",
                            cx.local(lc).id,
                            place(lc)
                        ),
                        3,
                    );
                }
                self.line(
                    &format!(
                        "(|| -> pk::Result<Option<f64>> {{ \
                         Ok(Some({value})) }})()"
                    ),
                    3,
                );
                self.line("};", 2);
                let v = output(&plain, alg, "x", base);
                self.line(
                    &format!("o.push({name}, pk::derive_defined(x, |x| {v}));"),
                    2,
                );
                continue;
            }
            if opt.is_empty() && skip.is_none() {
                self.line(&format!("let x = Some({value});"), 2);
                let v = output(&plain, alg, "x", base);
                self.line(&format!("o.push({name}, {v});"), 2);
                continue;
            }
            self.line("let x: Option<f64> = 'out: {", 2);
            if let Some(g) = &skip {
                self.line(&format!("if {g} {{ break 'out None; }}"), 3);
            }
            for lc in &opt {
                self.line(
                    &format!(
                        "let Some(i{}) = {} else {{ break 'out None }};",
                        cx.local(lc).id,
                        place(lc)
                    ),
                    3,
                );
            }
            self.line(&format!("Some({value})"), 3);
            self.line("};", 2);
            let v = output(&plain, alg, "x", base);
            self.line(&format!("o.push({name}, {v});"), 2);
        }
        self.line("Ok(o)", 2);
        self.line("}", 1);
    }

    /// Writes statements raising `lv` to the level that an alarm definition
    /// gives the value `x`.
    ///
    /// # Arguments
    ///
    /// * `ad`      - The alarm definition.
    /// * `vt`      - The value's type (an array's element's).
    /// * `place`   - Gives the expression for a Local, for context
    ///               criteria.
    /// * `depth`   - The indentation of the statements.
    /// * `live`    - Whether to check its change ranges, on AlarmState `s`
    ///               at time `t`, and set `mv` and `mc` to its
    ///               minViolations and minConformance.
    /// * `field`   - The value's name, which a custom alarm's errors give.
    fn alarm_def(
        &mut self,
        ad: &'m AlarmDef,
        vt: &VType,
        place: Place<'_>,
        depth: usize,
        live: bool,
        field: &str,
    ) {
        for r in raises(ad, &vt.kind, live) {
            match r {
                Raise::Change(c) => {
                    let rule = c.rule();
                    let span_use = match rule.span_use {
                        SpanUse::PerSample => "PerSample",
                        SpanUse::Decimate => "Decimate",
                        _ => "Total",
                    };
                    let zero = match rule.percent_zero {
                        PercentZero::NoAlarm => "NoAlarm",
                        PercentZero::Infinite => "Infinite",
                        _ => "Error",
                    };
                    self.line(
                        &format!(
                            "match s.change({}, t, pk::ChangeRule {{ span: \
                             {}, per_second: {}, percent: {}, span_use: \
                             pk::SpanUse::{span_use}, percent_zero: \
                             pk::PercentZero::{zero} }}) {{",
                            math_value(vt, "x", Lang::Rust),
                            rule.span,
                            tf(rule.per_second),
                            tf(rule.percent),
                        ),
                        depth,
                    );
                    if c.bands.is_empty() {
                        self.line("pk::Delta::Change(_) => {}", depth + 1);
                    } else {
                        self.line("pk::Delta::Change(d) => {", depth + 1);
                        if c.absolute {
                            // change-sign:absolute compares the change's
                            // size.
                            self.line("let d = d.abs();", depth + 2);
                        }
                        for b in &c.bands {
                            self.band(b, "d", None, depth + 2);
                        }
                        self.line("}", depth + 1);
                    }
                    // Recorded, but not counted: the error comes after
                    // the sample is recorded.
                    self.line(
                        "pk::Delta::PercentOfZero => zero = true,",
                        depth + 1,
                    );
                    if c.no_level {
                        // Too few samples before it: no level, under
                        // change-too-few:no-level.
                        self.line("pk::Delta::Wait => wait = true,", depth + 1);
                    }
                    // Between the samples judged: no level, or the last
                    // one, as change-unjudged says.
                    if c.unjudged_none {
                        self.line("pk::Delta::Skip => wait = true,", depth + 1);
                    } else if c.unjudged_carry {
                        self.line(
                            "pk::Delta::Skip => carry = true,",
                            depth + 1,
                        );
                    }
                    // No time between the samples, or too few of them
                    // under change-too-few:normal: the range raises
                    // nothing.
                    self.line("_ => {}", depth + 1);
                    self.line("}", depth);
                }
                Raise::Persist(mv, mc) => {
                    self.line(&format!("mv = {mv};"), depth);
                    self.line(&format!("mc = {mc};"), depth);
                }
                Raise::Band(b) => self.band(b, "x", Some(vt), depth),
                Raise::Labels(labels, default) => {
                    let lit = |v: i64| {
                        if vt.wide() {
                            wide_literal(vt, &BigInt::from(v))
                        } else {
                            v.to_string()
                        }
                    };
                    let labels: Vec<String> = labels
                        .iter()
                        .map(|(lo, hi, lv)| {
                            format!("({}, {}, {lv})", lit(*lo), lit(*hi))
                        })
                        .collect();
                    self.line(
                        &format!(
                            "lv = lv.max(pk::enum_alarm(x.0, &[{}], \
                             {default}));",
                            labels.join(", ")
                        ),
                        depth,
                    );
                }
                Raise::Patterns(patterns, default) => {
                    let pats: Vec<String> = patterns
                        .iter()
                        .map(|(dfa, lv)| format!("(&{}, {lv})", self.dfa(dfa)))
                        .collect();
                    self.line(
                        &format!(
                            "lv = lv.max(pk::pattern_alarm(x, &[{}], \
                             {default}));",
                            pats.join(", ")
                        ),
                        depth,
                    );
                }
                Raise::Custom(h, ins) => {
                    // The inputs first, as one may end the method with
                    // none.
                    self.line(
                        &format!(
                            "let ins = {};",
                            self.cx.hook_inputs(
                                h.get(self.cx.recs),
                                ins,
                                place
                            )
                        ),
                        depth,
                    );
                    // A function that gives no level, or one above 5, is
                    // an error; one not set gives 0, normal.
                    let h = h.get(self.cx.recs);
                    self.line(
                        &format!(
                            "if let Some(f) = hooks::{}.get() {{ let c = \
                             f(&ins).ok_or(PacketError::AlarmFailed {{ \
                             field: {field}, algorithm: {alg} }})?; lv = \
                             lv.max(pk::alarm_level({field}, {alg}, c)?); }}",
                            h.ident.to_uppercase(),
                            field = rstr(field),
                            alg = rstr(&h.name),
                        ),
                        depth,
                    );
                }
                Raise::Condition(level, terms) => {
                    let t: Vec<String> =
                        terms.iter().map(|c| self.cx.term(c, place)).collect();
                    self.line(&format!("if {} {{", conjunction(&t)), depth);
                    self.line(&format!("lv = lv.max({level});"), depth + 1);
                    self.line("}", depth);
                }
            }
        }
    }

    /// Writes statements raising `lv` to a band's level if a value violates
    /// it.
    ///
    /// # Arguments
    ///
    /// * `b`     - The band.
    /// * `x`     - The expression for the value.
    /// * `vt`    - Its type, or `None` for a double.
    /// * `depth` - The indentation of the statements.
    fn band(&mut self, b: &Band, x: &str, vt: Option<&VType>, depth: usize) {
        let test = match vt {
            Some(vt) if vt.kind == "int" => int_band_test(vt, b, x),
            _ => in_band(b, x),
        };
        let test = if b.inside { test } else { format!("!({test})") };
        self.line(&format!("if {test} {{"), depth);
        self.line(&format!("lv = lv.max({});", b.level), depth + 1);
        self.line("}", depth);
    }

    /// Names the static holding a pattern's automaton, adding it to those
    /// the module ends with.
    ///
    /// # Arguments
    ///
    /// * `dfa` - The automaton.
    ///
    /// # Returns
    ///
    /// The static's name.
    fn dfa(&mut self, dfa: &'m Dfa) -> String {
        if let Some((name, _)) =
            self.dfas.iter().find(|(_, d)| std::ptr::eq(*d, dfa))
        {
            return name.clone();
        }
        let name = format!("DFA{}", self.dfas.len());
        self.dfas.push((name.clone(), dfa));
        name
    }

    /// Writes an assertion that refuses to build where a packet's size in
    /// bits doesn't fit in a usize, if it may not.
    ///
    /// # Arguments
    ///
    /// * `key` - The packet's qualified name.
    /// * `n`   - Its most bytes.
    fn size_check(&mut self, key: &str, n: i64) {
        if n > NARROW_MAX_BYTES {
            self.line(
                &format!(
                    "const _: () = assert!({n}u64 <= usize::MAX as u64 / 8, \
                     {});",
                    rstr(&format!("{key} is too large for this usize"))
                ),
                0,
            );
            self.blank();
        }
    }

    /// Writes a kind's enum of the concrete packets derived from its root,
    /// and its Packet, Display, alarms, algorithms and From
    /// implementations.
    ///
    /// # Arguments
    ///
    /// * `k` - The kind.
    fn kind(&mut self, k: &Kind) {
        let cx = self.cx;
        let recs = cx.recs;
        let root = k.root.get(recs);
        let members: Vec<&Node> =
            k.members.iter().map(|m| m.get(recs)).collect();
        self.blank();
        self.line(
            &format!("/// Every concrete packet derived from `{}`.", root.key),
            0,
        );
        self.line("#[derive(Debug, Clone, PartialEq)]", 0);
        self.line(&format!("pub enum {} {{", k.ident), 0);
        for m in &members {
            self.line(&format!("{0}({0}),", m.ident), 1);
        }
        self.line("}", 0);
        self.blank();
        self.size_check(&root.key, k.max_bytes);
        let reads = table_reads(cx.m, &k.root, true);
        let doc =
            format!("Decodes the root's entries, then {}.", pick_words(cx.m));
        self.codec_open_doc(&k.ident, &root.key, k.max_bytes, &reads, &doc);
        self.need_hooks(&items_hooks(&root.items, recs), 2);
        let mut all = vec![k.root];
        all.extend(k.root.descendants(recs));
        self.transform_buffers(&all, 2);
        self.line("let mut r_ = BitReader::new(data);", 2);
        self.line("let mut r = &mut r_;", 2);
        if check_unused(cx.m) {
            self.line("r.set_check_unused(true);", 2);
        }
        self.given_bindings(&k.root, &root.key, 2);
        self.read_items(&root.items, 2, &root.key, false);
        self.dispatch(&k.root, 2);
        self.line("}", 1);
        self.blank();
        self.encode_open(&reads);
        self.line("match self {", 2);
        for m in &k.members {
            let id = &m.get(recs).ident;
            let call = if table_reads(cx.m, m, false).is_empty() {
                "p.encode_into(w)"
            } else {
                "p.encode_into_with(w, cvt)"
            };
            self.line(&format!("Self::{id}(p) => {call},"), 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.codec_close(&k.ident, &root.key, k.max_bytes, &reads);
        if !cx.m.kept.is_empty() {
            self.line(&format!("impl {} {{", k.ident), 0);
            self.doc(
                1,
                Doc {
                    summary: "Records the values of the packet that the \
                              current value table keeps, as its member's \
                              `commit` does.",
                    params: &[("cvt", "The table.")],
                    ..Doc::default()
                },
            );
            self.line("pub fn commit(&self, cvt: &mut Cvt) {", 1);
            self.line("match self {", 2);
            for m in &members {
                self.line(
                    &format!("Self::{}(p) => p.commit(cvt),", m.ident),
                    3,
                );
            }
            self.line("}", 2);
            self.line("}", 1);
            self.line("}", 0);
        }
        self.blank();
        self.line(&format!("impl fmt::Display for {} {{", k.ident), 0);
        self.line(
            "fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
            1,
        );
        self.line("match self {", 2);
        for m in &members {
            self.line(&format!("Self::{}(p) => p.fmt(f),", m.ident), 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.blank();
        self.line(&format!("impl {} {{", k.ident), 0);
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Reads a packet derived from `{}` from the text its \
                     `Display` writes, which `s` is at: the member its name \
                     before `{{` names.",
                    root.key
                ),
                params: &[("s", "The scanner, which keeps the first error.")],
                returns: Some(
                    "The packet; the first member's default after \
                               an error.",
                ),
                ..Doc::default()
            },
        );
        self.line("pub fn scan(s: &mut pk::Scanner<'_, 'static>) -> Self {", 1);
        let names: Vec<String> = members
            .iter()
            .map(|m| format!("{}.as_bytes()", rstr(&m.ident)))
            .collect();
        self.line(
            &format!(
                "match s.packet({}, [{}]) {{",
                rstr(&k.ident),
                names.join(", ")
            ),
            2,
        );
        for (i, m) in members.iter().enumerate() {
            self.line(
                &format!("Some({i}) => Self::{0}({0}::scan(s)),", m.ident),
                3,
            );
        }
        self.line(
            &format!("_ => Self::{0}({0}::default()),", members[0].ident),
            3,
        );
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.write_from_str(&k.ident);
        let most = members
            .iter()
            .map(|m| m.alarms.iter().map(|a| a.room).sum::<i64>())
            .max()
            .unwrap_or(0);
        let out = (
            "out",
            "Emptied, then given the alarms: room for at least `ALARMS`, \
             which compiling checks.",
        );
        self.blank();
        self.line(&format!("impl {} {{", k.ident), 0);
        self.line("/// The most alarms that a member gives.", 1);
        self.line(&format!("pub const ALARMS: usize = {most};"), 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Evaluates the alarms of the values of this packet \
                     derived from `{}`, as its own `alarms()` does.",
                    root.key
                ),
                params: &[out],
                errors: Some(ALARMS_FAIL),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) \
             -> pk::Result<()> {",
            1,
        );
        self.line(&format!("let () = pk::Room::<N, {most}>::CHECK;"), 2);
        self.line("match self {", 2);
        for m in &members {
            self.line(&format!("Self::{}(p) => p.alarms(out),", m.ident), 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        let algs = members
            .iter()
            .map(|m| m.algorithms.len())
            .max()
            .unwrap_or(0);
        self.blank();
        self.line("/// The most MathAlgorithms that a member triggers.", 1);
        self.line(&format!("pub const ALGORITHMS: usize = {algs};"), 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Evaluates the MathAlgorithms that this packet derived \
                     from \
                     `{}` triggers, as its own `algorithms()` does.",
                    root.key
                ),
                returns: Some(
                    "The output of each, as the member's own \
                     `algorithms()` gives it.",
                ),
                errors: Some(CRITERIA_FAIL),
                ..Doc::default()
            },
        );
        self.line(
            &format!(
                "pub fn algorithms(&self) -> pk::Result<pk::Outputs<{algs}>> \
                 {{"
            ),
            1,
        );
        self.dispatch_each(
            &members,
            "p.algorithms()",
            "for o in",
            "out.push(o.name, o.value);",
        );
        let valid = members.iter().map(|m| m.validity.len()).max().unwrap_or(0);
        self.blank();
        self.line(
            "/// The most fields with a ValidityCondition that a member has.",
            1,
        );
        self.line(&format!("pub const VALIDITY: usize = {valid};"), 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Evaluates the ValidityConditions of the fields of this \
                     packet derived from `{}`, as its own `validity()` does.",
                    root.key
                ),
                returns: Some(
                    "Whether each holds, `None` when the field or a value \
                     the condition reads is absent.",
                ),
                errors: Some(CRITERIA_FAIL),
                ..Doc::default()
            },
        );
        self.line(
            &format!(
                "pub fn validity(&self) -> pk::Result<pk::Validities<{valid}>> \
                 {{"
            ),
            1,
        );
        self.dispatch_each(
            &members,
            "p.validity()",
            "for v in",
            "out.push(v.field, v.valid);",
        );
        self.blank();
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Evaluates the alarms of the values of this packet \
                     derived from `{}`, as its own `monitor()` does.",
                    root.key
                ),
                params: &params,
                errors: Some(MONITOR_FAILS),
                ..Doc::default()
            },
        );
        self.line(
            "pub fn monitor<const N: usize>(&self, m: &mut AlarmMonitor, t: \
             f64, out: &mut pk::Alarms<N>) -> pk::Result<()> {",
            1,
        );
        self.line(&format!("let () = pk::Room::<N, {most}>::CHECK;"), 2);
        self.line("match self {", 2);
        for m in &members {
            self.line(
                &format!("Self::{}(p) => p.monitor(m, t, out),", m.ident),
                3,
            );
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
        for m in &members {
            self.blank();
            self.line(&format!("impl From<{}> for {} {{", m.ident, k.ident), 0);
            self.line(&format!("fn from(p: {}) -> Self {{", m.ident), 1);
            self.line(&format!("Self::{}(p)", m.ident), 2);
            self.line("}", 1);
            self.line("}", 0);
        }
    }

    /// Writes the body of a kind's method that gathers what each member's
    /// own method gives.
    ///
    /// # Arguments
    ///
    /// * `members` - The kind's concrete packets.
    /// * `call`    - The member's method call, on `p`.
    /// * `each`    - The loop head over its results.
    /// * `push`    - The statement adding one to `out`.
    fn dispatch_each(
        &mut self,
        members: &[&Node],
        call: &str,
        each: &str,
        push: &str,
    ) {
        self.line(
            match call {
                "p.algorithms()" => "let mut out = pk::Outputs::new();",
                _ => "let mut out = pk::Validities::new();",
            },
            2,
        );
        self.line("match self {", 2);
        for m in members {
            self.line(&format!("Self::{}(p) => {{", m.ident), 3);
            self.line(&format!("{each} {call}?.as_slice() {{"), 4);
            self.line(push, 5);
            self.line("}", 4);
            self.line("}", 3);
        }
        self.line("}", 2);
        self.line("Ok(out)", 2);
        self.line("}", 1);
    }

    /// Writes the expression for the bytes a decoded packet took.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet's node.
    ///
    /// # Returns
    ///
    /// The expression, which checks the bits after its last entry with
    /// `--resolve-open unused-bits:must-be-zero`.
    fn used(&self, n: &Node) -> String {
        if check_unused(self.cx.m) {
            let f = used_checked_name(n, self.cx.recs());
            return format!("r.{f}({})?", rstr(&n.key));
        }
        "r.used()".into()
    }
}

impl<'m> Dispatch<'m> for RustEmitter<'m> {
    fn mission(&self) -> &'m Mission {
        self.cx.m
    }

    fn criteria_test(&mut self, cs: &Shared<Node>, depth: usize) -> String {
        let cx = self.cx;
        let recs = cx.recs;
        let c = cs.get(recs);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let t: Vec<String> =
            c.criteria.iter().map(|x| cx.term(x, &v_place)).collect();
        self.need_hooks(&terms_hooks(&c.criteria, recs), depth);
        if c.criteria.iter().any(|t| t.reads_check(recs)) {
            // Criteria on a checksum field once the checks hold.
            self.need_hooks(&checks_hooks(&c.checks, recs), depth);
            self.finish(cs, depth);
        }
        conjunction(&t)
    }

    fn read_derived(&mut self, cs: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        let c = cs.get(recs);
        self.need_hooks(&items_hooks(&c.items, recs), depth);
        self.read_items(&c.items, depth, &c.key, false);
    }

    fn own_test(&mut self, cs: &Shared<Node>, _depth: usize) -> Option<String> {
        let cx = self.cx;
        let n = cs.get(cx.recs);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let t: Vec<String> = n
            .own_criteria
            .iter()
            .map(|x| cx.term(x, &v_place))
            .collect();
        (!t.is_empty()).then(|| conjunction(&t))
    }

    fn open_if(&mut self, test: &str, depth: usize) {
        self.line(&format!("if {test} {{"), depth);
    }

    fn open_scope(&mut self, depth: usize) -> usize {
        self.line("{", depth);
        depth + 1
    }

    fn close(&mut self, depth: usize) {
        self.line("}", depth);
    }

    fn save(&mut self, name: &str, depth: usize) {
        self.line(&format!("let {name} = r.clone();"), depth);
    }

    fn restore(&mut self, name: &str, depth: usize) {
        self.line(&format!("*r = {name};"), depth);
    }

    fn declare_flag(&mut self, name: &str, depth: usize) {
        self.line(&format!("let {name}: bool;"), depth);
    }

    fn set_flag(
        &mut self,
        name: &str,
        test: &str,
        declare: bool,
        depth: usize,
    ) {
        let l = if declare { "let " } else { "" };
        self.line(&format!("{l}{name} = {test};"), depth);
    }

    fn ambiguous_if_many(&mut self, n: &Node, flags: &[String], depth: usize) {
        let sum: Vec<String> =
            flags.iter().map(|f| format!("u32::from({f})")).collect();
        self.line(&format!("if {} > 1 {{", sum.join(" + ")), depth);
        self.line(
            &format!(
                "return Err(PacketError::Ambiguous {{ container: {} }});",
                rstr(&n.key)
            ),
            depth + 1,
        );
        self.line("}", depth);
    }

    fn declare_best(&mut self, n: usize, depth: usize) {
        self.line(&format!("let mut best{n} = 0usize;"), depth);
        self.line(&format!("let mut level{n} = 0usize;"), depth);
        self.line(&format!("let mut tie{n} = false;"), depth);
    }

    fn note_best(&mut self, n: usize, level: usize, id: usize, depth: usize) {
        self.line(&format!("if level{n} < {level} {{"), depth);
        self.line(&format!("level{n} = {level};"), depth + 1);
        self.line(&format!("best{n} = {id};"), depth + 1);
        self.line(&format!("tie{n} = false;"), depth + 1);
        self.line(&format!("}} else if level{n} == {level} {{"), depth);
        self.line(&format!("tie{n} = true;"), depth + 1);
        self.line("}", depth);
    }

    fn ambiguous_if_tie(&mut self, n: &Node, index: usize, depth: usize) {
        self.line(&format!("if tie{index} {{"), depth);
        self.line(
            &format!(
                "return Err(PacketError::Ambiguous {{ container: {} }});",
                rstr(&n.key)
            ),
            depth + 1,
        );
        self.line("}", depth);
    }

    fn best_in(&self, n: usize, ids: &[usize]) -> String {
        let ids: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
        format!("matches!(best{n}, {})", ids.join(" | "))
    }

    fn own(&mut self, ns: &Shared<Node>, depth: usize) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let no_match = format!(
            "return Err(PacketError::NoMatch {{ container: {} }});",
            rstr(&n.key)
        );
        if n.abstract_ {
            self.line(&no_match, depth);
            return;
        }
        // What it has only as the packet.
        self.read_items(&n.own_items, depth, &n.key, false);
        if !n.own_criteria.is_empty() {
            // Assignments that a derived command replaces hold only for
            // this one.
            let t: Vec<String> = n
                .own_criteria
                .iter()
                .map(|x| cx.term(x, &v_place))
                .collect();
            self.line(&format!("if !({}) {{", conjunction(&t)), depth);
            self.line(&no_match, depth + 1);
            self.line("}", depth);
        }
        self.need_hooks(&checks_hooks(&n.checks, recs), depth);
        self.finish(ns, depth);
        for r in late_requires(ns, recs) {
            self.require(&r, &v_place, depth);
        }
        self.line(
            &format!(
                "return Ok((Self::{}({}), {}));",
                n.ident,
                self.construct(n, &record_raws(n, recs), &raws_field(n)),
                self.used(n)
            ),
            depth,
        );
    }
}

/// Writes the Rust module of a mission's packet codecs.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `source`  - The name of the XTCE documents, for the notice at the top.
/// * `alloc`   - Whether the code may allocate; without it, it never does.
///
/// # Returns
///
/// The module's source, before rustfmt.
pub fn emit(mission: &Mission, source: &str, alloc: bool) -> String {
    RustEmitter {
        cx: Cx {
            m: mission,
            recs: &mission.recs,
            alloc,
            keep: None,
            keep_at: None,
            aggs: 0,
            held: false,
            except: None,
        },
        source,
        dfas: Vec::new(),
        out: Vec::new(),
    }
    .emit()
}

impl<'m> ReadItems<'m> for RustEmitter<'m> {
    fn read_seek(&mut self, at: &At<'_>, s: &'m Seek) {
        let cx = self.cx;
        let w = rstr(at.where_);
        let off = cx.with_read(|r| cx.amount(&Amount::offset(s), r, &w, true));
        self.line(&seek_stmt("r", s, &off, &w), at.depth);
    }

    fn read_mark(&mut self, at: &At<'_>, id: i64) {
        self.line(&format!("let m{id} = r.position();"), at.depth);
    }

    fn read_pad(&mut self, at: &At<'_>, bits: i64) {
        let w = rstr(at.where_);
        self.line(&format!("r.pad({bits}, {w})?;"), at.depth);
    }

    fn read_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek) {
        let cx = self.cx;
        let w = rstr(at.where_);
        let back = cx.with_read(|r| cx.amount(&Amount::tail(t), r, &w, false));
        // Back over bits already read, unless the TailSeek may only go
        // ahead.
        let op = if t.ahead { "seek_end" } else { "seek_end_back" };
        self.line(&format!("r.{op}({back}, {w})?;"), at.depth);
    }

    fn read_tail_pad(&mut self, at: &At<'_>, bits: &'m Count) {
        // The packet's last bits, which encoding fills with zeros.
        let cx = self.cx;
        let w = rstr(at.where_);
        let n = cx.with_read(|r| cx.amount(&Amount::count(bits), r, &w, true));
        self.line(&format!("r.skip({n}, {w})?;"), at.depth);
    }

    fn read_fixed(&mut self, at: &At<'_>, f: &'m Fixed) {
        let w = rstr(at.where_);
        // Each part read, and, under fixed-value-check:check, checked.
        let check = check_fixed(self.cx.m);
        let read = |b: i64, v: u64| {
            if check {
                format!(
                    "if r.be({b}, {w})? != 0x{v:x} {{ return \
                     Err(PacketError::InvalidValue {{ field: {w} }}); }}"
                )
            } else {
                format!("r.be({b}, {w})?;")
            }
        };
        if !f.varies() {
            self.line(&read(f.bits, f.parts().next().unwrap().1), at.depth);
            return;
        }
        // Each repeat's bits are the entry's, not unused bits; the gaps
        // between them are.
        let cx = self.cx;
        let (n, g) = cx.with_read(|r| {
            (
                cx.amount(&Amount::count(&f.count), r, &w, false),
                cx.amount(&Amount::count(&f.gap), r, &w, false),
            )
        });
        let d = at.depth;
        self.line("{", d);
        self.line(&format!("let gap = {g};"), d + 1);
        self.line(&format!("for i in 0..{n} {{"), d + 1);
        self.line("if i != 0 {", d + 2);
        self.line(&format!("r.pad(gap, {w})?;"), d + 3);
        self.line("}", d + 2);
        for (b, v) in f.parts() {
            self.line(&read(b, v), d + 2);
        }
        self.line("}", d + 1);
        self.line("}", d);
    }

    fn read_require(&mut self, at: &At<'_>, r: &'m Require) {
        if r.late {
            // Checked once the checks are.
            return;
        }
        let cx = self.cx;
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        self.require(r, &v_place, at.depth);
    }

    fn read_verify(&mut self, at: &At<'_>, c: &'m Check) {
        self.checked(c, at.depth);
    }

    fn read_fill(&mut self, at: &At<'_>, f: &'m Fill) {
        let cx = self.cx;
        cx.with_read(|r| self.fill(f, "r", r, at.depth));
    }

    fn read_segment(&mut self, at: &At<'_>, s: &'m Segment) {
        let lc = self.cx.local(&s.local);
        let part =
            format!("(r.be({}, {})? << {})", s.bits, rstr(&lc.name), s.shift);
        let x = if s.first {
            part
        } else {
            format!("s{} | {part}", lc.id)
        };
        self.line(&format!("let s{} = {x};", lc.id), at.depth);
    }

    fn read_value(&mut self, at: &At<'_>, p: &ReadValue<'m>) {
        let cx = self.cx;
        let depth = at.depth;
        let lc = p.local;
        let id = lc.id;
        if p.record_pos {
            let pos = match p.store {
                Store::Declare => format!("let p{id} = r.position();"),
                Store::Assign => format!("p{id} = Some(r.position());"),
            };
            self.line(&pos, depth);
        }
        if p.store == Store::Declare {
            self.declare_raw(lc, depth);
        }
        let kcx = cx.keeping(lc);
        let expr =
            kcx.with_read(|r| kcx.read_expr(lc.vt(), &rstr(&lc.name), r, 0));
        let (open, close) = match p.store {
            Store::Declare => (format!("let v{id} = "), ";"),
            Store::Assign => (format!("v{id} = Some("), ");"),
        };
        if let Some(bits) = p.assembled {
            // Decode the value from its segments' bits.
            self.line(&format!("let mut b{id} = [0u8; 8];"), depth);
            self.line(&format!("{open}{{"), depth);
            self.line(
                &format!(
                    "let mut r = pk::segment_reader(&mut b{id}, s{id}, \
                     {bits});"
                ),
                depth + 1,
            );
            self.line(&expr, depth + 1);
            self.line(&format!("}}{close}"), depth);
        } else {
            self.line(&format!("{open}{expr}{close}"), depth);
        }
        if !lc.constant.is_empty() {
            self.unchanged(lc, p.store, depth);
        }
    }

    fn open_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>) {
        let cx = self.cx;
        for lc in &c.declare {
            self.line(&format!("let mut v{} = None;", lc.id), at.depth);
            self.declare_raw(lc, at.depth);
        }
        for lc in &c.positions {
            self.line(&format!("let mut p{} = None;", lc.id), at.depth);
        }
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let a = c.alternative;
        let o = Alternative::overlaid(a);
        if let Some(o) = o.as_ref().filter(|o| o.first) {
            self.line(&format!("let {} = r.position();", o.start), at.depth);
            self.line(&format!("let mut {} = {};", o.far, o.start), at.depth);
        }
        let t: Vec<String> = match &c.undecodable {
            // A condition on an argument decoding hasn't read yet
            // (contradictory 79): an error, though not one the compiler
            // sees always returns, which would leave the rest unreachable.
            Some(text) => vec![format!(
                "Err::<bool, PacketError>(PacketError::Undecodable {{ \
                 container: {}, condition: {} }})?",
                rstr(at.where_),
                rstr(text)
            )],
            None => c.criteria.iter().map(|t| cx.term(t, &v_place)).collect(),
        };
        self.line(&format!("if {} {{", conjunction(&t)), at.depth);
        if let Some(o) = o {
            let w = rstr(at.where_);
            self.line(&format!("r.seek({}, 0, {w})?;", o.start), at.depth + 1);
        }
    }

    fn close_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>) {
        let o = Alternative::overlaid(c.alternative);
        if let Some(o) = &o {
            let f = &o.far;
            self.line(&format!("{f} = {f}.max(r.position());"), at.depth + 1);
        }
        self.line("}", at.depth);
        if let Some(o) = o.filter(|o| o.last) {
            let w = rstr(at.where_);
            self.line(&format!("r.seek({}, 0, {w})?;", o.far), at.depth);
        }
    }

    fn read_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        // Read its items from what the transform makes of its bytes, into
        // the buffer the decoding function begins with.
        let cx = self.cx;
        let recs = cx.recs;
        let depth = at.depth;
        let (s, f) = (t.start, rstr(&t.name));
        let raw = match &t.dyn_ {
            Some(d) => {
                let a = Amount::Dyn(d);
                format!(
                    "Some({})",
                    cx.with_read(|r| cx.amount(&a, r, &f, false))
                )
            }
            None => opt_size(t.raw),
        };
        let (h, by) = cx.with_read(|r| {
            cx.bound_hook(
                t.decode.as_ref(),
                &t.decode_inputs,
                r.place,
                "d: &[u8], o: &mut [u8]",
                "d, o",
            )
        });
        let by = if by { "_by" } else { "" };
        self.line(
            &format!(
                "let n{s} = r.binary_from{by}({h}, {raw}, &mut t{s}, {f})?;"
            ),
            depth,
        );
        // A reader of their own, which shadows the packet's while it is
        // in use, so that the buffer is borrowed only as long: a copy of
        // a repeated container reuses it.
        self.line(
            &format!("let mut b{s} = BitReader::new(&t{s}[..n{s}]);"),
            depth,
        );
        self.line(&format!("let r{s} = &mut *r;"), depth);
        self.line(&format!("let mut r = &mut b{s};"), depth);
        walk_read(self, recs, &t.items, at);
        self.line(&format!("let mut r = r{s};"), depth);
    }

    fn open_copies(&mut self, at: &At<'_>, c: &Copies<'m>) {
        let cx = self.cx;
        let (l, e) = (c.local, c.array);
        let f = rstr(&l.name);
        let ty = field_type(&e.elem, cx.alloc, false);
        let list = if cx.alloc {
            "Vec::new()".to_string()
        } else {
            format!("pk::FixedVec::<{ty}, {}>::new()", e.max_count())
        };
        let n = cx.with_read(|r| cx.count(e, r, &f));
        self.line(&format!("let mut l{} = {list};", l.id), at.depth);
        self.line(&format!("for i in 0..{n} {{"), at.depth);
        if !matches!(e.gap, Count::Int(0)) {
            let gap = cx
                .with_read(|r| cx.amount(&Amount::count(&e.gap), r, &f, true));
            self.line(
                &format!("if i > 0 {{ r.skip({gap}, {f})?; }}"),
                at.depth + 1,
            );
        }
        self.line("let _ = i;", at.depth + 1);
        // The copy's own values are in a scope of their own.
        self.line("{", at.depth + 1);
    }

    fn close_copies(&mut self, at: &At<'_>, c: &Copies<'m>) {
        let cx = self.cx;
        let (l, e) = (c.local, c.array);
        let x = copy_struct(&e.elem, &c.body.fields, Lang::Rust, &|lc| {
            format!("v{}", cx.local(lc).id)
        });
        let push = if cx.alloc {
            format!("l{}.push({x});", l.id)
        } else {
            format!(
                "if l{}.push({x}).is_err() {{ return Err(PacketError::BadSize \
                 {{ field: {} }}); }}",
                l.id,
                rstr(&l.name)
            )
        };
        self.line(&push, at.depth + 2);
        self.line("}", at.depth + 1);
        self.line("}", at.depth);
        let put = match c.store {
            Store::Declare => format!("let v{0} = l{0};", l.id),
            Store::Assign => format!("v{0} = Some(l{0});", l.id),
        };
        self.line(&put, at.depth);
    }
}

/// Writes a packet's items for encoding: the generator, with the packet
/// and the names of its fields.
pub(super) struct RustWrite<'e, 'm> {
    /// The generator.
    e: &'e mut RustEmitter<'m>,
    /// The packet being encoded.
    n: &'m Node,
    /// The field name of each of the packet's Locals.
    names: &'e HashMap<Shared<Local>, String>,
    /// The expression for each value of the entries of the copy of a
    /// repeated container being written: its member of the copy, or what
    /// the copy is fixed at.
    copied: HashMap<Shared<Local>, String>,
    /// The values among `copied` reached through a member that may be
    /// absent, whose expressions are already an Option of a reference.
    through: HashSet<Shared<Local>>,
}

impl<'m> RustWrite<'_, 'm> {
    /// Runs `f` with how encoding reaches values: the packet's fields, the
    /// sizes and counts it works out, and what it fixes.
    ///
    /// # Arguments
    ///
    /// * `f` - What to run, given the generator and the Ref.
    ///
    /// # Returns
    ///
    /// What `f` gives.
    fn with_write<T>(
        &mut self,
        f: impl FnOnce(&mut RustEmitter<'m>, Ref<'_>) -> T,
    ) -> T {
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        let copied = &self.copied;
        let place =
            |lc: &Shared<Local>| written_place(cx, n, lc, names, copied);
        let size = |d: &DynSize| cx.source(d, &place);
        f(
            self.e,
            Ref {
                size: &size,
                place: &place,
            },
        )
    }

    /// Gives the expression for a value that encoding writes, first
    /// writing the statement that fails with Missing if it must be there
    /// and isn't, and, for a field holding a whole argument of which the
    /// packet holds part, those taking the part from it.
    ///
    /// # Arguments
    ///
    /// * `src`   - Where it comes from.
    /// * `depth` - The indentation of the statements.
    ///
    /// # Returns
    ///
    /// The expression: the field, unwrapped if it is optional, or the part
    /// of it the packet holds; or what a conditional copy's value its
    /// packet fixes is fixed at, as it is no field.
    fn source(&mut self, src: &WriteSource<'m>, depth: usize) -> String {
        let x = self.field_source(src, depth);
        let lc = self.e.cx.local(src.local);
        match (&lc.whole, src.source) {
            (Some(w), Source::Field { .. }) => self.gather(lc, w, &x, depth),
            _ => x,
        }
    }

    /// Writes the statements that take the part of an argument a packet
    /// holds from the field holding the whole argument (see
    /// [`tcsxtce_parse::model::WholeArgument`]), failing with BadSize if
    /// the field doesn't hold every element of the argument.
    ///
    /// # Arguments
    ///
    /// * `lc`    - The value: the part.
    /// * `w`     - The whole argument.
    /// * `x`     - The expression for the field.
    /// * `depth` - The indentation of the statements.
    ///
    /// # Returns
    ///
    /// The expression for the part, of the part's type.
    fn gather(
        &mut self,
        lc: &Local,
        w: &WholeArgument,
        x: &str,
        depth: usize,
    ) -> String {
        let alloc = self.e.cx.alloc;
        let id = lc.id;
        let f = rstr(&lc.name);
        let at = index_list(&w.at);
        let n = w.count();
        let d = depth;
        self.e.line(&format!("let whole{id} = &{x};"), d);
        self.e.line(&format!("if whole{id}.len() != {n} {{"), d);
        self.e.line(
            &format!("return Err(PacketError::BadSize {{ field: {f} }});"),
            d + 1,
        );
        self.e.line("}", d);
        let each = format!("{at}.iter().map(|&i| &whole{id}[i]).cloned()");
        if alloc {
            self.e
                .line(&format!("let part{id}: Vec<_> = {each}.collect();"), d);
        } else {
            let ty = field_type(lc.vt(), alloc, false);
            let new = format!("let mut part{id}: {ty} = pk::FixedVec::new();");
            self.e.line(&new, d);
            self.e.line(&format!("for e in {each} {{"), d);
            self.e.line(
                &format!(
                    "part{id}.push(e).map_err(|_| PacketError::BadSize \
                     {{ field: {f} }})?;"
                ),
                d + 1,
            );
            self.e.line("}", d);
        }
        format!("part{id}")
    }

    /// Gives the expression for a value that encoding writes, as the
    /// field or the value fixed holds it, first writing the statement that
    /// fails with Missing if it must be there and isn't: for a field
    /// holding a whole argument of which the packet holds part, the whole
    /// argument.
    ///
    /// # Arguments
    ///
    /// * `src`   - Where it comes from.
    /// * `depth` - The indentation of the statements.
    ///
    /// # Returns
    ///
    /// The expression: the field, unwrapped if it is optional; or what a
    /// conditional copy's value its packet fixes is fixed at, as it is no
    /// field.
    fn field_source(&mut self, src: &WriteSource<'m>, depth: usize) -> String {
        let cx = self.e.cx;
        let lc = cx.local(src.local);
        let id = lc.id;
        match src.source {
            Source::Field { present: true } => {
                let place = written_place(
                    cx,
                    self.n,
                    src.local,
                    self.names,
                    &self.copied,
                );
                self.e.line(
                    &format!(
                        "let o{id} = {place}{}.ok_or(\
                         PacketError::Missing {{ field: {} }})?;",
                        if self.through.contains(src.local) {
                            ""
                        } else {
                            ".as_ref()"
                        },
                        rstr(&lc.name)
                    ),
                    depth,
                );
                if matches!(
                    lc.vt().kind.as_str(),
                    "string" | "binary" | "array" | "aggregate"
                ) {
                    format!("o{id}")
                } else {
                    format!("(*o{id})")
                }
            }
            Source::Fixed(v) => fixed_expr(lc.vt(), v, cx.alloc),
            Source::Field { .. } | Source::Derived => {
                written_place(cx, self.n, src.local, self.names, &self.copied)
            }
        }
    }
}

impl<'m> WriteItems<'m> for RustWrite<'_, 'm> {
    fn write_seek(&mut self, at: &At<'_>, s: &'m Seek) {
        let cx = self.e.cx;
        let w = rstr(at.where_);
        let off =
            self.with_write(|_, r| cx.amount(&Amount::offset(s), r, &w, true));
        self.e.line(&seek_stmt("w", s, &off, &w), at.depth);
    }

    fn write_mark(&mut self, at: &At<'_>, id: i64) {
        self.e.line(&format!("let m{id} = w.position();"), at.depth);
    }

    fn write_fixed(&mut self, at: &At<'_>, f: &'m Fixed) {
        let parts: Vec<(i64, u64)> = f.parts().collect();
        if !f.varies() {
            for (b, v) in parts {
                self.e.line(&format!("w.be({b}, 0x{v:x})?;"), at.depth);
            }
            return;
        }
        let w = rstr(at.where_);
        let cx = self.e.cx;
        let (n, g) = self.with_write(|_, r| {
            (
                cx.amount(&Amount::count(&f.count), r, &w, false),
                cx.amount(&Amount::count(&f.gap), r, &w, false),
            )
        });
        let d = at.depth;
        self.e.line("{", d);
        self.e.line(&format!("let gap = {g};"), d + 1);
        self.e.line(&format!("for i in 0..{n} {{"), d + 1);
        self.e.line("if i != 0 {", d + 2);
        self.e.line("w.zeros(gap)?;", d + 3);
        self.e.line("}", d + 2);
        for (b, v) in parts {
            self.e.line(&format!("w.be({b}, 0x{v:x})?;"), d + 2);
        }
        self.e.line("}", d + 1);
        self.e.line("}", d);
    }

    fn write_zeros(&mut self, at: &At<'_>, bits: i64) {
        self.e.line(&format!("w.zeros({bits})?;"), at.depth);
    }

    fn write_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek) {
        let cx = self.e.cx;
        let w = rstr(at.where_);
        let back =
            self.with_write(|_, r| cx.amount(&Amount::tail(t), r, &w, false));
        self.e.line(&format!("w.seek_tail({back});"), at.depth);
    }

    fn write_tail_pad(&mut self, at: &At<'_>, bits: &'m Count) {
        let cx = self.e.cx;
        let w = rstr(at.where_);
        let n = self
            .with_write(|_, r| cx.amount(&Amount::count(bits), r, &w, false));
        self.e.line(&format!("w.zeros({n})?;"), at.depth);
    }

    fn write_require(&mut self, at: &At<'_>, r: &'m Require) {
        if r.late {
            // Checked once the checks are written.
            return;
        }
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        let copied = &self.copied;
        let place =
            |lc: &Shared<Local>| written_place(cx, n, lc, names, copied);
        self.e.require(r, &place, at.depth);
    }

    fn write_patch(&mut self, at: &At<'_>, c: &'m Check, early: bool) {
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        let copied = &self.copied;
        let place =
            |lc: &Shared<Local>| written_place(cx, n, lc, names, copied);
        self.e.patch(c, at.depth, early, &place);
    }

    fn write_fill(&mut self, at: &At<'_>, f: &'m Fill) {
        self.with_write(|e, r| e.fill(f, "w", r, at.depth));
    }

    fn write_segment(&mut self, at: &At<'_>, s: &WriteSegment<'m>) {
        let cx = self.e.cx;
        let depth = at.depth;
        let id = s.local.id;
        if let Some((src, total)) = &s.first {
            // Encode the whole value, then write each segment's bits.
            let x = self.source(src, depth);
            self.e
                .line(&format!("let t{id} = w.stash({total});"), depth);
            let f = rstr(&s.local.name);
            let kcx = cx.keeping(s.local);
            let stmt =
                self.with_write(|_, r| kcx.write_stmt(&src.vt, &x, &f, r));
            self.e.line(&stmt, depth);
            self.e
                .line(&format!("let s{id} = w.unstash(t{id})?;"), depth);
        }
        let mask = mask_hex(s.bits);
        self.e.line(
            &format!("w.be({}, (s{id} >> {}) & 0x{mask})?;", s.bits, s.shift),
            depth,
        );
    }

    fn write_value(&mut self, at: &At<'_>, v: &WriteValue<'m>) {
        let cx = self.e.cx;
        let depth = at.depth;
        match v {
            WriteValue::Computed { local: lc, store } => {
                let pos = match store {
                    Store::Declare => format!("let l{} = w.position();", lc.id),
                    Store::Assign => {
                        format!("l{} = Some(w.position());", lc.id)
                    }
                };
                self.e.line(&pos, depth);
                self.e
                    .line(&format!("w.zeros({})?;", lc.vt().enc.bits()), depth);
            }
            WriteValue::Whole(src) => {
                let f = rstr(&cx.local(src.local).name);
                let x = self.source(src, depth);
                let kcx = cx.keeping(cx.local(src.local));
                let stmt =
                    self.with_write(|_, r| kcx.write_stmt(&src.vt, &x, &f, r));
                self.e.line(&stmt, depth);
            }
        }
    }

    fn open_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>) {
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        for lc in &c.positions {
            self.e
                .line(&format!("let mut l{} = None;", lc.id), at.depth);
        }
        let copied = &self.copied;
        let place =
            |lc: &Shared<Local>| written_place(cx, n, lc, names, copied);
        let a = c.alternative;
        let o = Alternative::overlaid(a);
        if let Some(o) = o.as_ref().filter(|o| o.first) {
            let (s, f) = (&o.start, &o.far);
            self.e.line(&format!("let {s} = w.position();"), at.depth);
            self.e.line(&format!("let mut {f} = {s};"), at.depth);
            self.e.line(
                &format!("let mut {} = [0u8; {}];", o.saved, o.bytes),
                at.depth,
            );
        }
        let t: Vec<String> =
            c.criteria.iter().map(|t| cx.term(t, &place)).collect();
        let arm = c.choice.as_ref().filter(|a| a.checked);
        let arm = arm.filter(|_| refuses_excluded(cx.m));
        if let Some(a) = arm.filter(|a| a.index == 0) {
            // The alternatives taken, for the check after the last.
            self.e.line(
                &format!("let mut {} = [false; {}];", a.taken(), a.count),
                at.depth,
            );
        }
        self.e.line(&format!("if {} {{", conjunction(&t)), at.depth);
        if let Some(a) = arm {
            self.e.line(
                &format!("{}[{}] = true;", a.taken(), a.index),
                at.depth + 1,
            );
        }
        if let Some(o) = o {
            self.e.line(
                &format!(
                    "w.overlay_open({}, {}, &mut {})?;",
                    o.start, o.far, o.saved
                ),
                at.depth + 1,
            );
        }
    }

    fn close_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>) {
        let o = Alternative::overlaid(c.alternative);
        let w = rstr(at.where_);
        if let Some(o) = &o {
            self.e.line(
                &format!(
                    "{1} = w.overlay_close({0}, {1}, &{2}, {w})?;",
                    o.start, o.far, o.saved
                ),
                at.depth + 1,
            );
        }
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        if !c.excluded.is_empty() && refuses_excluded(cx.m) {
            // A value given for an entry left out (undefined 97).
            let text = rstr(&c.text);
            for lc in &c.excluded {
                let x = written_place(cx, n, lc, names, &self.copied);
                self.e
                    .line(&format!("}} else if {x}.is_some() {{"), at.depth);
                self.e.line(
                    &format!(
                        "return Err(PacketError::Excluded {{ field: {}, \
                         condition: {text} }});",
                        rstr(&cx.local(lc).name)
                    ),
                    at.depth + 1,
                );
            }
        }
        self.e.line("}", at.depth);
        if let Some(o) = o.filter(|o| o.last) {
            self.e
                .line(&format!("w.seek({}, 0, {w})?;", o.far), at.depth);
        }
        let check =
            c.choice.as_ref().and_then(|a| Some((a, a.check.as_ref()?)));
        if let Some((a, k)) = check.filter(|_| refuses_excluded(cx.m)) {
            // A value given that the group leaves out (undefined 97).
            let (taken, why) = (a.taken(), a.why());
            self.e.line(
                &format!(
                    "let {why} = {taken}.iter().position(|&t| t)\
                     .unwrap_or({});",
                    a.count
                ),
                at.depth,
            );
            self.e.line(&format!("let {why} = ["), at.depth);
            for r in &k.reasons {
                self.e.line(&format!("{},", rstr(r)), at.depth + 1);
            }
            self.e.line(&format!("][{why}];"), at.depth);
            for (lc, holding) in &k.values {
                let x = written_place(cx, n, lc, names, &self.copied);
                let t: Vec<String> =
                    holding.iter().map(|h| format!("{taken}[{h}]")).collect();
                let t = if t.len() == 1 {
                    format!("!{}", t[0])
                } else {
                    format!("!({})", t.join(" || "))
                };
                self.e
                    .line(&format!("if {x}.is_some() && {t} {{"), at.depth);
                self.e.line(
                    &format!(
                        "return Err(PacketError::Excluded {{ field: {}, \
                         condition: {why} }});",
                        rstr(&cx.local(lc).name)
                    ),
                    at.depth + 1,
                );
                self.e.line("}", at.depth);
            }
        }
    }

    fn open_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        let s = t.start;
        self.e.line(&format!("let t{s} = w.position();"), at.depth);
    }

    fn keep_transformed(&mut self, at: &At<'_>, t: &'m Transform) {
        // For checks of what follows it (see late_patch).
        let s = t.start;
        self.e
            .line(&format!("let mut p{s} = [0u8; {}];", t.cap), at.depth);
        self.e.line(
            &format!(
                "let n{s} = w.copy_out(t{s}, &mut p{s}, {})?;",
                rstr(&t.name)
            ),
            at.depth,
        );
    }

    fn close_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        let cx = self.e.cx;
        let f = rstr(&t.name);
        let raw = match &t.dyn_ {
            Some(d) => {
                let a = Amount::Dyn(d);
                let n = self.with_write(|_, r| cx.amount(&a, r, &f, false));
                format!("Some({n})")
            }
            None => opt_size(t.raw),
        };
        let (h, with) = self.with_write(|_, r| {
            cx.bound_hook(
                t.encode.as_ref(),
                &t.encode_inputs,
                r.place,
                "d: &[u8], o: &mut [u8]",
                "d, o",
            )
        });
        let with = if with { "_with" } else { "" };
        self.e.line(
            &format!(
                "w.transform{with}(t{}, {h}, {raw}, {}, {f})?;",
                t.start, t.out_cap,
            ),
            at.depth,
        );
    }

    fn open_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>) {
        let cx = self.e.cx;
        let (l, e, d) = (c.copies.local, c.copies.array, at.depth);
        let (id, f) = (l.id, rstr(&l.name));
        let x = self.source(&c.source, d);
        let (n, gap) = self.with_write(|_, r| {
            let gap = (!matches!(e.gap, Count::Int(0)))
                .then(|| cx.amount(&Amount::count(&e.gap), r, &f, true));
            (cx.count(e, r, &f), gap)
        });
        self.e.line("{", d);
        // Copies that encoding writes one value into
        // (repeat-encode:same-value) are given that one.
        let (want, each) = if e.same {
            ("1", ".cycle().take(n)")
        } else {
            ("n", "")
        };
        self.e.line(&format!("let n = {n};"), d + 1);
        self.e.line(&format!("if {x}.len() != {want} {{"), d + 1);
        self.e.line(
            &format!("return Err(PacketError::BadSize {{ field: {f} }});"),
            d + 2,
        );
        self.e.line("}", d + 1);
        self.e.line(
            &format!("for (i, c{id}) in {x}.iter(){each}.enumerate() {{"),
            d + 1,
        );
        if let Some(g) = gap {
            self.e
                .line(&format!("if i > 0 {{ w.skip({g}, {f})?; }}"), d + 2);
        }
        self.e.line("let _ = i;", d + 2);
        for en in &c.entries {
            let last = en.path.last().expect("a member");
            let x = match &last.fixed {
                Some(fx) => fixed_literal(&last.vtype, &fx.value),
                None => {
                    let (x, through) = member_path(&format!("c{id}"), en);
                    if through {
                        self.through.insert(en.local);
                    }
                    x
                }
            };
            self.copied.insert(en.local, x);
        }
    }

    fn close_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>) {
        for en in &c.entries {
            self.copied.remove(&en.local);
            self.through.remove(&en.local);
        }
        self.e.line("}", at.depth + 1);
        self.e.line("}", at.depth);
    }
}

/// Puts before the statement that writes a calibrated integer the test
/// that refuses a value its type doesn't hold, though its wider field
/// does, which would be written as a raw value that decodes to another,
/// or fails to decode.
///
/// # Arguments
///
/// * `vt`    - The integer's type.
/// * `x`     - The expression for the value, in the field's type.
/// * `f`     - The field's name, as a Rust string literal, for errors.
/// * `write` - The statement.
///
/// # Returns
///
/// The statements.
fn past_checked(vt: &VType, x: &str, f: &str, write: String) -> String {
    match past_type(vt, x) {
        Some(t) => format!(
            "if {t} {{ return Err(PacketError::OutOfRange {{ field: {f} }}); \
             }} {write}"
        ),
        None => write,
    }
}
#[cfg(test)]
mod tests {
    use super::outer_names;

    #[test]
    fn the_hooks_module_imports_the_outer_names_its_inputs_use() {
        let types = [
            "&'a [ProbeType]".to_string(),
            "Option<pk::CmpInt>".to_string(),
            "&'a [pk::FixedVec<Mode, 3>]".to_string(),
            "Option<&'a str>".to_string(),
            "Vec<u8>".to_string(),
        ];
        assert_eq!(outer_names(&types), ["pk", "Mode", "ProbeType"]);
        assert!(outer_names(&["u8".to_string()]).is_empty());
    }
}
