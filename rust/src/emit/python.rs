//! The Python generator: writes a Python module of a mission's packet
//! codecs, which run on `tcsxtce.packet`. Ported from the Python parser's
//! `emit_python.py`, which it replaced, giving the same text.
//!
//! The text is written before it is wrapped: `emit::generate` lays it out.

use std::collections::HashMap;

use tcsxtce_parse::dump::{Mut, Shared};
use tcsxtce_parse::model::{
    stream_functions, AggregateEnc, AlarmDef, AlarmSite, Algorithm, Band,
    Check, Count, Criterion, Custom, Dfa, DynSize, Encoding, Fill, Fit, Fixed,
    Hook, Input, IntEnc, Item, Kind, Lit, Local, Mission, Node, Num, Order,
    OutForm, PathStep, RawInput, Records, Require, Seek, Segment, Spec, Stream,
    TableRead, TailSeek, Term, Transform, VType, WholeArgument,
};
use tcsxtce_parse::packet::{PercentZero, SpanUse};
use tcsxtce_parse::pyfmt;

use super::alarm_plan::{
    context_steps, raises, site_plan, unmatched_no_level, Raise, Step, Walk,
};
use super::codec_plan::{
    element_is, guarded, may_be_missing, walk_read, walk_write, Alternative,
    At, Copies, Dispatch, KeepAt, ReadCond, ReadItems, ReadValue, Source,
    WriteCond, WriteCopies, WriteItems, WriteSegment, WriteSource, WriteValue,
};
use super::common::{
    self, alarms_return, alarms_summary, algorithms_summary, bound_call,
    bound_check, check_fields, check_fixed, check_unused, checks_hooks,
    checks_range, checksum_mask, committed, copy_struct, doc_header, empty,
    eng_bounds, field_comment, field_range, fixed_array, flt, format_fields,
    frames_given, from_table, header_lines, hook_doc, ident, ignores_trailing,
    inputs, int_role, invert_gives, invertible, items_hooks, kept_of,
    late_requires, le, lit_f64, lit_repr, lit_truth, long_frames, lsb_bytes,
    mark, mask_hex, member_sources, monitor_summary, notes, num_str, outward,
    patched_at, pattern_name, pick_words, post_place, py_opt, raw_call,
    raw_what, raws_field, raws_read, record_raws, refuses_excluded,
    refuses_overflow, region, region_skip, resolved, rounding, scaled_time,
    seek_call, site_alarm_summary, site_level_summary, site_state, size_args,
    skipped_by, starts_full, stream_doc, stream_fn, stream_inputs, string_spec,
    table_reads, terms_hooks, unscaled_time, used_checked_name,
    validity_inputs, validity_of, withholds, Doc, FormatValue, IntRole, Lang,
    Place, RawCall, RawEnc, RecordRaw, Ref, Refusal, RegionSyntax, Rounding,
    ALARMS_FAIL_PY, CRITERIA_FAIL, MONITOR_FAILS_PY, MONITOR_PARAMS,
    MONITOR_SITE_RETURNS,
};
use super::expr::{Amount, Exprs, ValueExprs};
use super::Error;

/// What the module constants holding strings' restrictionPattern automata
/// are named, each followed by its place in the mission's `patterns`.
const PATTERN: &str = "_PATTERN";

/// Names a rounding as generated Python names it.
///
/// # Arguments
///
/// * `r` - The rounding.
///
/// # Returns
///
/// The constant's expression.
fn rounding_name(r: Rounding) -> &'static str {
    match r {
        Rounding::HalfAway => "pk.ROUND_HALF_AWAY",
        Rounding::HalfUp => "pk.ROUND_HALF_UP",
        Rounding::Trunc => "pk.ROUND_TRUNC",
        Rounding::HalfEven => "pk.ROUND_HALF_EVEN",
    }
}

/// Writes the expression that makes the double an algorithm gave what its
/// output becomes, as `--resolve-open algorithm-output` says.
///
/// # Arguments
///
/// * `alg` - The algorithm's output.
/// * `x`   - The expression of the double, None when it has none.
///
/// # Returns
///
/// The expression of the output's value.
fn derive(alg: &Algorithm, x: &str) -> String {
    let name = pstr(&alg.name);
    let mode =
        |r: &tcsxtce_parse::packet::Rounding| rounding_name(Rounding::of(*r));
    match &alg.form {
        OutForm::Double => format!("pk.derive_float({x})"),
        OutForm::Int { lo, hi, rounding } => format!(
            "pk.derive_int({x}, {}, {}, {}, {name})",
            flt(Lang::Python, *lo),
            flt(Lang::Python, *hi),
            mode(rounding)
        ),
        OutForm::Enum { labels, rounding } => {
            let ls: Vec<String> = labels
                .iter()
                .map(|l| {
                    format!(
                        "({}, {}, {})",
                        pstr(&l.label),
                        l.value,
                        l.max_value
                    )
                })
                .collect();
            format!(
                "pk.derive_enum({x}, {}, ({},), {name})",
                mode(rounding),
                ls.join(", ")
            )
        }
        OutForm::Bool => format!("pk.derive_bool({x}, {name})"),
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
/// * `x`     - The expression of the double, None when it has none.
/// * `place` - Gives the expression for a Local the calibrator uses.
///
/// # Returns
///
/// The expression of the output's value.
fn output(cx: &Cx<'_>, alg: &Algorithm, x: &str, place: Place<'_>) -> String {
    let Some(cal) = &alg.cal else {
        return derive(alg, x);
    };
    let name = pstr(&alg.name);
    let y = cx.apply_cal(Some(cal), "x", &name, place);
    format!(
        "pk.derive_calibrated({x}, lambda x: {y}, lambda y: {}, {name})",
        derive(alg, "y")
    )
}

/// Gives the name decoding keeps a raw value of a packet's record in:
/// `raw<id>`, or `raws<id>[<n>]` for a member's or element's.
///
/// # Arguments
///
/// * `r`  - The raw value.
/// * `cx` - The emitter's context.
///
/// # Returns
///
/// The expression.
fn py_raw_var(r: &RecordRaw, cx: &Cx<'_>) -> String {
    let id = cx.local(&r.local).id;
    match r.member {
        Some(k) => format!("raws{id}[{k}]"),
        None => format!("raw{id}"),
    }
}

/// Quotes a string as a Python string literal.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// A double-quoted literal, with quotes, backslashes and control
/// characters escaped.
pub fn pstr(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
            out.push(c);
        } else if (c as u32) < 0x20 || c as u32 == 0x7f {
            out.push_str(&format!("\\x{:02x}", c as u32));
        } else {
            out.push(c);
        }
    }
    out.push('"');
    out
}

/// Writes a boolean as Python does.
///
/// # Arguments
///
/// * `b` - The boolean.
///
/// # Returns
///
/// `True` or `False`.
fn pb(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

/// Writes items as Python's `repr` writes a tuple of them.
///
/// # Arguments
///
/// * `items` - The items' text.
///
/// # Returns
///
/// The items in parentheses, separated by commas, with a comma after a
/// single item.
fn tuple(items: &[String]) -> String {
    if items.len() == 1 {
        return format!("({},)", items[0]);
    }
    format!("({})", items.join(", "))
}

/// Writes a literal as Python's `str` does.
///
/// # Arguments
///
/// * `v` - The literal.
///
/// # Returns
///
/// A string itself, anything else as its `repr`.
fn py_str(v: &Lit) -> String {
    match v {
        Lit::Str(s) => s.clone(),
        _ => lit_repr(v),
    }
}

/// Writes an optional number of the model as Python's `repr` does.
///
/// # Arguments
///
/// * `n` - The number, if any.
///
/// # Returns
///
/// The number, or `None`.
fn num_repr(n: &Option<Num>) -> String {
    n.as_ref().map_or_else(|| "None".into(), num_str)
}

/// Gives the Python type annotation of a value's generated field.
///
/// # Arguments
///
/// * `vt` - The value's type.
///
/// # Returns
///
/// `list[...]` for an array, the class name for an aggregate or an
/// enumeration, else the builtin type.
pub fn field_type(vt: &VType) -> String {
    match vt.kind.as_str() {
        "array" => format!("list[{}]", field_type(vt.elem())),
        "int" => "int".into(),
        "float" => "float".into(),
        "bool" => "bool".into(),
        "string" => "str".into(),
        "binary" => "bytes".into(),
        _ => ident(vt).into(),
    }
}

/// Gives the default value of a value's generated field.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `initial` - The value's initialValue, as the model holds it, if any.
/// * `zero`    - Whether it is an argument that `--resolve-open
///               argument-no-value:zero` sends as zero where the program
///               sets nothing (see `Local::zero_fill`).
///
/// # Returns
///
/// The expression: the initialValue, or zero, empty or the enumeration's
/// value 0, and a `dataclasses.field` factory for an array or an
/// aggregate; a fixed-size array whose elements have starting values
/// starts full, each element its type's starting value, and so does any
/// fixed-size array under `zero`, its elements zero or empty where they
/// have none.
fn default(vt: &VType, initial: Option<&Lit>, zero: bool) -> String {
    let k = vt.kind.as_str();
    if let Some(v) = initial {
        if !matches!(k, "array" | "aggregate") {
            return literal(vt, v);
        }
        return format!(
            "dataclasses.field(default_factory=lambda: {})",
            start_value(vt, Some(v), zero)
        );
    }
    match k {
        // A fixed-size array whose elements have starting values starts full,
        // each element with its type's starting value, a new one for each;
        // any other starts empty, but under zero, any of a fixed size starts
        // full, and an aggregate's member arrays with it.
        "array" if starts_full(vt, zero) => format!(
            "dataclasses.field(default_factory=lambda: {})",
            start_value(vt, None, zero)
        ),
        "aggregate" if zero => format!(
            "dataclasses.field(default_factory=lambda: {})",
            start_value(vt, None, zero)
        ),
        "array" => "dataclasses.field(default_factory=list)".into(),
        "aggregate" => {
            format!("dataclasses.field(default_factory={})", ident(vt))
        }
        "int" => "0".into(),
        "float" => "0.0".into(),
        "bool" => "False".into(),
        "string" => "\"\"".into(),
        "binary" => "b\"\"".into(),
        _ => format!("pk.enum_value({}, 0)", ident(vt)),
    }
}

/// The `cvt` parameter of a decoding or encoding function that reads the
/// current value table, for its docstring.
const CVT_PARAM: (&str, &str) = (
    "cvt",
    "The current value table, whose values kept from earlier packets it \
     reads.",
);

/// Gives a decoding or encoding function's name and the parameter it takes
/// after its others: for one that reads the current value table, the name
/// ending in `_with` and `cvt`.
///
/// # Arguments
///
/// * `reads` - The values it reads from the table.
/// * `name`  - The name of the function that reads none.
///
/// # Returns
///
/// The name and the parameter, with its comma, or empty.
fn with_names(reads: &[&TableRead], name: &str) -> (String, &'static str) {
    if reads.is_empty() {
        (name.to_string(), "")
    } else {
        (format!("{name}_with"), ", cvt: Cvt")
    }
}

/// Gives the sentence a docstring adds for a function that reads the
/// current value table.
///
/// # Arguments
///
/// * `reads` - The values it reads from the table.
///
/// # Returns
///
/// The sentence, with a space before it, or empty.
fn with_words(reads: &[&TableRead]) -> &'static str {
    if reads.is_empty() {
        ""
    } else {
        " Reads values kept from earlier packets from the current value \
         table."
    }
}

/// Gives a docstring's parameters, without the last, `cvt`, for a
/// function that doesn't read the current value table.
///
/// # Arguments
///
/// * `reads` - The values it reads from the table.
/// * `all`   - Every parameter, `cvt` last.
///
/// # Returns
///
/// The parameters.
fn with_params<'a>(
    reads: &[&TableRead],
    all: &'a [(&'a str, &'a str)],
) -> &'a [(&'a str, &'a str)] {
    if reads.is_empty() {
        &all[..all.len() - 1]
    } else {
        all
    }
}

/// Gives the expression of a value's starting value: its initialValue,
/// an array's or an aggregate's built from its elements' or members', or
/// zero, empty or the enumeration's value 0 where it has none.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `v`    - Its initialValue, as the model holds it, if any.
/// * `zero` - Whether it is, or is part of, an argument that
///            `--resolve-open argument-no-value:zero` sends as zero where
///            the program sets nothing, whose fixed-size arrays start full.
///
/// # Returns
///
/// The expression, which makes a new list or object each time it runs.
fn start_value(vt: &VType, v: Option<&Lit>, zero: bool) -> String {
    match (&vt.enc, v) {
        (Encoding::Array(a), Some(Lit::Array(items))) => format!(
            "[{}]",
            items
                .iter()
                .map(|x| start_value(&a.elem, Some(x), zero))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        (Encoding::Aggregate(e), Some(Lit::Aggregate(vals)))
            if vt.kind == "aggregate" =>
        {
            let args: Vec<String> = e
                .members
                .iter()
                .zip(vals)
                .filter(|(m, _)| m.fixed.is_none() && !m.optional)
                .map(|(m, x)| {
                    let x = start_value(&m.vtype, x.as_ref(), zero);
                    format!("{}={x}", m.ident)
                })
                .collect();
            format!("{}({})", ident(vt), args.join(", "))
        }
        (_, Some(v)) => literal(vt, v),
        (_, None) => match vt.kind.as_str() {
            "array" => match &vt.enc {
                Encoding::Array(a) => match a.count {
                    Count::Int(n) if starts_full(vt, zero) => format!(
                        "[{} for _ in range({n})]",
                        start_value(&a.elem, a.elem.initial.as_ref(), zero)
                    ),
                    _ => "[]".into(),
                },
                _ => "[]".into(),
            },
            // Under zero, its members' arrays start full too.
            "aggregate" if zero => match &vt.enc {
                Encoding::Aggregate(e) => {
                    let own = Lit::Aggregate(
                        e.members.iter().map(|m| m.initial.clone()).collect(),
                    );
                    start_value(vt, Some(&own), zero)
                }
                _ => format!("{}()", ident(vt)),
            },
            "aggregate" => format!("{}()", ident(vt)),
            _ => default(vt, None, zero),
        },
    }
}

/// Writes a list of indexes into an array as a Python tuple.
///
/// # Arguments
///
/// * `at` - The indexes.
///
/// # Returns
///
/// The tuple's expression.
fn index_tuple(at: &[usize]) -> String {
    tuple(&at.iter().map(usize::to_string).collect::<Vec<_>>())
}

/// Gives the expression of the value the field holding a whole argument
/// starts with when decoding puts the part a packet holds into it: the
/// argument's starting value, or, where it has none, each element's.
///
/// # Arguments
///
/// * `w` - The whole argument.
///
/// # Returns
///
/// The expression, which makes a new list each time it runs.
fn whole_start(w: &WholeArgument) -> String {
    let Encoding::Array(a) = &w.vtype.enc else {
        panic!("a whole argument that isn't an array")
    };
    if w.initial.is_some() || fixed_array(&w.vtype) {
        start_value(&w.vtype, w.initial.as_ref(), false)
    } else {
        format!(
            "[{} for _ in range({})]",
            start_value(&a.elem, a.elem.initial.as_ref(), false),
            w.count()
        )
    }
}

/// Gives the Python literal of a constant engineering value.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `v`  - The value: a number, a bool, a string or bytes.
///
/// # Returns
///
/// The literal; an enumeration's value is wrapped in `pk.enum_value`.
///
/// # Panics
///
/// For a string or binary type whose value is not a string or bytes,
/// where the Python fails too.
fn literal(vt: &VType, v: &Lit) -> String {
    match vt.kind.as_str() {
        "float" => flt(Lang::Python, lit_f64(v)),
        "enum" => format!("pk.enum_value({}, {})", ident(vt), py_str(v)),
        "bool" => pb(lit_truth(v)).into(),
        "string" => match v {
            Lit::Str(s) => pstr(s),
            _ => panic!("a string literal, not {v:?}"),
        },
        "binary" => match v {
            Lit::Bytes(b) => pyfmt::repr_bytes(b),
            _ => panic!("a bytes literal, not {v:?}"),
        },
        _ => py_str(v),
    }
}

/// Writes an encoding's byte order as Python's `repr` does.
///
/// # Arguments
///
/// * `e` - The integer or float encoding.
///
/// # Returns
///
/// `'be'`, `'le'`, the tuple of the bytes' order, or the name of a
/// little-endian layout.
fn order(e: &impl RawEnc) -> String {
    match e.order() {
        Order::Be => "'be'".into(),
        Order::Le => "'le'".into(),
        Order::List(v) => {
            tuple(&v.iter().map(i64::to_string).collect::<Vec<_>>())
        }
        Order::LeSpp => "'le-spp'".into(),
        Order::LeYamcs => "'le-yamcs'".into(),
    }
}

/// Writes the expression reading the raw value of an integer or float
/// encoding.
///
/// # Arguments
///
/// * `e` - The encoding.
/// * `f` - The field's name, as a Python string literal, for errors.
///
/// # Returns
///
/// The expression.
fn raw_read(e: &impl RawEnc, f: &str) -> String {
    let bits = e.bits();
    match raw_call(e) {
        RawCall::Fast(order) => {
            format!("r.{order}({bits}, {f})")
        }
        RawCall::LeSpp => format!("r.le_spp({bits}, {f})"),
        RawCall::LeYamcs => format!("r.le_yamcs({bits}, {f})"),
        RawCall::Ordered => {
            format!("r.ordered({bits}, {}, {}, {f})", pb(e.lsb()), order(e))
        }
    }
}

/// Writes the statement writing the raw value of an integer or float
/// encoding.
///
/// # Arguments
///
/// * `e`   - The encoding.
/// * `raw` - The expression for the raw value.
/// * `f`   - The field's name, as a Python string literal, for errors.
///
/// # Returns
///
/// The statement.
fn raw_write(e: &impl RawEnc, raw: &str, f: &str) -> String {
    let bits = e.bits();
    match raw_call(e) {
        RawCall::Fast(order) => {
            format!("w.{order}({bits}, {raw})")
        }
        RawCall::LeSpp => format!("w.le_spp({bits}, {raw}, {f})"),
        RawCall::LeYamcs => format!("w.le_yamcs({bits}, {raw})"),
        RawCall::Ordered => {
            format!("w.ordered({bits}, {}, {}, {raw})", pb(e.lsb()), order(e))
        }
    }
}

/// Names the runtime's integer encoding of an integer encoding: BCD is
/// decoded to unsigned.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// The name, as a Python string literal.
fn int_encoding(e: &IntEnc) -> String {
    pyfmt::repr(if e.bcd() { "unsigned" } else { &e.encoding })
}

/// Gives the expression for a member or element of a value.
///
/// # Arguments
///
/// * `x`    - The expression for the value.
/// * `path` - Member names and Indexes, outermost first.
/// * `f`    - The name of the field, as a Python string literal, that a
///            missing element's `BadSize` names.
///
/// # Returns
///
/// The expression. An element of an array whose count varies may be
/// missing, and then the expression raises `BadSize`.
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
                    "pk.element_at({x}, {}, {}, {}, {}, {f})",
                    p.i, p.stride, p.per, p.need
                );
            }
            PathStep::Index(p) if p.count.is_none() => {
                x = format!("pk.element({x}, {}, {f})", p.i);
            }
            PathStep::Index(p) => x.push_str(&format!("[{}]", p.i)),
        }
    }
    x
}

/// Gives the test that a value lies in a band.
///
/// # Arguments
///
/// * `b` - The band.
/// * `x` - The expression for the value.
///
/// # Returns
///
/// The `pk.in_band` call.
fn in_band(b: &Band, x: &str) -> String {
    format!(
        "pk.in_band({x}, {}, {}, {}, {})",
        num_repr(&b.lo),
        pb(b.lo_incl),
        num_repr(&b.hi),
        pb(b.hi_incl)
    )
}

/// Gives the test that a value lies in one of its type's valid ranges.
///
/// # Arguments
///
/// * `vt` - The value's type, an integer or float with valid ranges.
/// * `x`  - The expression for the value.
///
/// # Returns
///
/// The expression, a bool.
fn valid_test(vt: &VType, x: &str) -> String {
    let tests: Vec<String> = vt
        .valid
        .iter()
        .map(|b| {
            if vt.kind != "int" {
                return in_band(b, x);
            }
            let lo = b.lo.as_ref().map(|n| format!("{} <= ", num_str(n)));
            let hi = b.hi.as_ref().map(|n| format!(" <= {}", num_str(n)));
            if lo.is_none() && hi.is_none() {
                return "True".into();
            }
            format!("{}{x}{}", lo.unwrap_or_default(), hi.unwrap_or_default())
        })
        .map(|t| format!("({t})"))
        .collect();
    tests.join(" or ")
}

/// Builds the Python test that a value is one its type allows, and the
/// kind of `PacketError` that refuses it otherwise: one outside its valid
/// ranges, `OutOfRange`, which encoding always refuses and decoding
/// refuses unless `--resolve-open valid-range:accept` was given; a string
/// with a character whose code point its SizeRangeInCharacters doesn't
/// allow, or that doesn't match its restrictionPattern, `OutOfRange` too;
/// and an
/// enumerated value no label lists, `InvalidValue`, unless
/// `--resolve-open unlisted-enum:accept` was given.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `x`       - The expression for the value.
/// * `encode`  - Whether the value is being encoded, not decoded.
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The test, a bool, and the kind, or `None` if the value needs no
/// check.
fn refusal(
    vt: &VType,
    x: &str,
    encode: bool,
    mission: &Mission,
) -> Option<(String, &'static str)> {
    Some(match common::refusal(vt, mission, encode)? {
        Refusal::Text {
            code_points,
            pattern,
        } => {
            let mut tests = Vec::new();
            if let Some((lo, hi)) = code_points {
                let test = match (lo > 0, hi != i64::MAX) {
                    (true, true) => Some(format!("{lo} <= ord(c) <= {hi}")),
                    (false, true) => Some(format!("ord(c) <= {hi}")),
                    (true, false) => Some(format!("ord(c) >= {lo}")),
                    (false, false) => None,
                };
                if let Some(t) = test {
                    tests.push(format!("all({t} for c in {x})"));
                }
            }
            if let Some(i) = pattern {
                tests.push(format!(
                    "pk.dfa_match({}, {x}.encode())",
                    pattern_name(PATTERN, i)
                ));
            }
            if tests.is_empty() {
                return None;
            }
            (tests.join(" and "), "OutOfRange")
        }
        Refusal::Unlisted => (
            format!("{}.label_of({x}) is not None", ident(vt)),
            "InvalidValue",
        ),
        Refusal::OutOfRange => (valid_test(vt, x), "OutOfRange"),
    })
}

/// Gives the runtime's checksum spec of an ErrorDetectCorrect algorithm.
///
/// # Arguments
///
/// * `spec` - The algorithm, as the model gives it.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The tuple, as Python's `repr` writes it; for a custom checksum, whose
/// function is the application's, its entry in `HOOKS` and the
/// algorithm's name.
fn pspec(spec: &Spec, recs: &Records) -> String {
    let s = |t: &str| pyfmt::repr(t);
    match spec {
        Spec::Custom(h) => {
            let h = h.get(recs);
            format!(
                "(\"custom\", HOOKS.get({}), {})",
                pstr(&h.ident),
                pstr(&h.name)
            )
        }
        Spec::Crc(w, p, i, x, rd, rr, sr, le) => {
            let mut parts = vec![
                s("crc"),
                w.to_string(),
                p.to_string(),
                i.to_string(),
                x.to_string(),
                pb(*rd).into(),
                pb(*rr).into(),
                pb(*sr).into(),
            ];
            // Left out for data whose bytes are taken in order.
            if let Some(le) = le {
                parts.extend([s(le.word.name()), s(le.tail.name())]);
            }
            tuple(&parts)
        }
        Spec::Named(n, Some(b)) => tuple(&[s(n), b.to_string()]),
        Spec::Named(n, None) => tuple(&[s(n)]),
        Spec::Xor(b) => tuple(&[s("xor"), b.to_string()]),
        Spec::Parity(o) => tuple(&[s("parity"), pb(*o).into()]),
    }
}

/// How Python writes a check's region.
struct PyRegion;

impl RegionSyntax for PyRegion {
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
        format!("max({e} - {n}, 0)")
    }

    fn pick(&self, pos: &str, start: &str, end: &str) -> String {
        format!("{pos} if {pos} >= {start} else {end}")
    }
}

/// Says what a generated stream's `push` raises.
///
/// # Arguments
///
/// * `st`     - The stream.
/// * `feeder` - Whether its input is what another stream gives.
///
/// # Returns
///
/// The text.
fn stream_push_raises(st: &Stream, feeder: bool) -> String {
    let own = if st.custom {
        format!(
            "``DecodeFailed``, naming the stream and its DecodingAlgorithm, \
             when ``{}`` returns None, saying it can't decode the bytes it \
             is given; ",
            st.decoder
        )
    } else if !st.inverter.is_empty() {
        "``InvertFailed`` or ``InvertAnswer`` when its InvertAlgorithm \
         returns None or answers neither 0 nor 1; "
            .into()
    } else if !st.fixed {
        "``FrameTooLong`` when, under ``--resolve-open \
         frame-too-long:reject``, the bytes complete a frame longer than \
         the largest container it holds; "
            .into()
    } else {
        String::new()
    };
    let from = if feeder {
        " or what the stream its input comes from raises"
    } else {
        ""
    };
    format!(
        "{own}what a function it is given raises{from}. What the call found \
         before the failure is not returned."
    )
}

/// Gives a transform hook, or `None` for a way the document doesn't give.
///
/// # Arguments
///
/// * `h`    - The hook, if any.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Its entry in `HOOKS`, or `None`.
fn transform_hook(h: Option<&Shared<Hook>>, recs: &Records) -> String {
    match h {
        Some(h) => format!("HOOKS[{}]", pstr(&h.get(recs).ident)),
        None => "None".into(),
    }
}

/// Gives a function that makes the canonical text of a value.
///
/// # Arguments
///
/// * `vt` - The value's type.
///
/// # Returns
///
/// The expression for the function: a runtime or module function, or a
/// lambda for an array or an aggregate.
fn describer(vt: &VType) -> String {
    match vt.kind.as_str() {
        "array" => {
            format!("lambda v: pk.describe_list(v, {})", describer(vt.elem()))
        }
        "aggregate" => {
            let Encoding::Aggregate(e) = &vt.enc else {
                panic!("an aggregate without an AggregateEnc")
            };
            let parts: Vec<String> = e
                .members
                .iter()
                .filter(|m| m.fixed.is_none())
                .map(|m| {
                    let f = describer(&m.vtype);
                    let x = if m.optional {
                        format!("pk.describe_optional(v.{}, {f})", m.ident)
                    } else {
                        format!("({f})(v.{})", m.ident)
                    };
                    format!("{} + {x}", pstr(&format!("{}=", m.ident)))
                })
                .collect();
            if parts.is_empty() {
                // A copy of a repeated container with no values.
                return "lambda v: \"{}\"".into();
            }
            format!(
                "lambda v: \"{{\" + \", \".join(({},)) + \"}}\"",
                parts.join(", ")
            )
        }
        "float" => "pk.describe_float".into(),
        "string" => "pk.describe_str".into(),
        "binary" => "pk.describe_bytes".into(),
        "enum" => format!("_DESCRIBE_{}", ident(vt)),
        "bool" => "_describe_bool".into(),
        _ => "str".into(),
    }
}

/// Gives the range of integers a value's field holds, as Rust and C hold
/// it: the width of an integer's type, 64 bits for an enumeration, and
/// 128 for a wide one.
///
/// # Arguments
///
/// * `vt` - The value's type, an integer or an enumeration.
///
/// # Returns
///
/// The least and the greatest, as Python literals.
fn int_range(vt: &VType) -> (String, String) {
    let bits: u32 = match vt.kind.as_str() {
        "int" => vt.width() as u32,
        _ if vt.wide() => 128,
        _ => 64,
    };
    if vt.signed() || (vt.kind != "int" && !vt.wide()) {
        let top = num_bigint::BigInt::from(1) << (bits - 1);
        (format!("{}", -top.clone()), format!("{}", top - 1))
    } else {
        let top = num_bigint::BigInt::from(1) << bits;
        ("0".into(), format!("{}", top - 1))
    }
}

/// Gives an expression reading a value from the canonical text its
/// describe writes, with the scanner `s`.
///
/// # Arguments
///
/// * `vt`       - The value's type.
/// * `field`    - The field, member or element's name, for errors.
/// * `optional` - Whether the value may be absent, `none`.
///
/// # Returns
///
/// The expression.
fn scanner(vt: &VType, field: &str, optional: bool) -> String {
    let f = pstr(field);
    if optional {
        return format!(
            "(None if s.none() else {})",
            scanner(vt, field, false)
        );
    }
    match vt.kind.as_str() {
        "array" => format!(
            "pk.scan_list(s, {f}, lambda: {})",
            scanner(vt.elem(), field, false)
        ),
        "aggregate" => format!("{}._scan(s, {f})", ident(vt)),
        "int" => {
            let (lo, hi) = int_range(vt);
            format!("s.int({f}, {lo}, {hi})")
        }
        "float" => format!("s.float({f})"),
        "bool" => format!("s.boolean({f})"),
        "string" => format!("s.string({f})"),
        "binary" => format!("s.bytes({f})"),
        _ => {
            let (lo, hi) = int_range(vt);
            let t = ident(vt);
            format!(
                "pk.enum_value({t}, s.enumerated({f}, {}, _LABELS_{t}, {lo}, \
                 {hi}))",
                pstr(&vt.key)
            )
        }
    }
}

/// Joins conditions with `and`, each in parentheses.
///
/// # Arguments
///
/// * `conds` - The Python boolean expressions.
///
/// # Returns
///
/// The conjunction; `True` for none.
fn and(conds: &[String]) -> String {
    if conds.is_empty() {
        return "True".into();
    }
    conds
        .iter()
        .map(|c| format!("({c})"))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// What the free-standing parts of the generator read: the mission.
#[derive(Clone, Copy)]
struct Cx<'m> {
    /// The compiled mission.
    m: &'m Mission,
    /// Its records, which its handles are indices into.
    recs: &'m Records,
    /// The value whose raw value the expressions being written also put
    /// in `raw<id>`, for a comparison with `useCalibratedValue` false, or
    /// whose members' and elements' raw values they put in the list
    /// `raws<id>`.
    keep: Option<&'m Local>,
    /// Where the expressions being written stand among the members and
    /// elements whose raw values `keep` keeps.
    keep_at: Option<KeepAt>,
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
        Cx { keep_at, ..self }
    }

    /// Gives the Cxs for the elements of the array being read or written:
    /// one for every element that keeps raw values, with the condition on
    /// the index `i` (and the elements `n`) that the loop is at it, and
    /// one for the rest.
    ///
    /// # Arguments
    ///
    /// * `i` - The expression for the loop's index.
    /// * `n` - The expression for the array's elements.
    ///
    /// # Returns
    ///
    /// The conditions and their Cxs, and the Cx for the other elements.
    fn elements(self, i: &str, n: &str) -> (Vec<(String, Self)>, Self) {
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
                    element_is(ix, i, n, "//"),
                    Cx {
                        keep_at: Some(k),
                        ..self
                    },
                )
            })
            .collect();
        (each, rest)
    }

    /// Gives the expression that puts a raw value where the scalar being
    /// read or written keeps it, and gives it.
    ///
    /// # Arguments
    ///
    /// * `x` - The expression for the raw value.
    ///
    /// # Returns
    ///
    /// The expression, and the Local's number for temporaries, or `None`
    /// when the scalar keeps no raw value.
    fn kept(&self, x: &str) -> Option<(String, i64)> {
        let l = self.keep?;
        if l.raw.is_some() {
            return Some((format!("(raw{} := {x})", l.id), l.id));
        }
        // A list, as an array's elements are read in a lambda, where an
        // assignment would stay.
        let n = self.keep_at?.leaf(l)?;
        Some((format!("pk.keep(raws{}, {n}, {x})", l.id), l.id))
    }

    /// Wraps the expression for the bits an integer encoding of 64 bits or
    /// fewer holds, before any BCD encoding, so that it also puts the raw
    /// value they hold in `raw<id>`, where the value being read or written
    /// keeps it.
    ///
    /// # Arguments
    ///
    /// * `e`    - The encoding.
    /// * `bits` - The expression for the bits.
    ///
    /// # Returns
    ///
    /// The expression, the bits.
    fn keep_int(&self, e: &IntEnc, bits: String) -> String {
        let Some((_, id)) = self.kept("") else {
            return bits;
        };
        if !e.signed() {
            return self.kept(&bits).expect("kept").0;
        }
        let k = self
            .kept(&format!(
                "pk.to_signed(b{id}, {}, {})",
                e.bits,
                int_encoding(e)
            ))
            .expect("kept")
            .0;
        format!("((b{id} := {bits}), {k})[0]")
    }

    /// Wraps the expression for the raw value of a float encoding so that
    /// it also puts it in `raw<id>`, where the value being read keeps it.
    ///
    /// # Arguments
    ///
    /// * `x` - The expression for the raw value, a float.
    ///
    /// # Returns
    ///
    /// The expression, the raw value.
    fn keep_float(&self, x: String) -> String {
        match self.kept(&x) {
            Some((k, _)) => k,
            None => x,
        }
    }

    /// Wraps the expression for the bits written for a float encoding so
    /// that it also puts the raw value they hold in `raw<id>`, where the
    /// value being written keeps it.
    ///
    /// # Arguments
    ///
    /// * `bits`   - The expression for the bits.
    /// * `decode` - Gives the expression decoding bits `b<id>` again.
    ///
    /// # Returns
    ///
    /// The expression, the bits.
    fn keep_float_bits(
        &self,
        bits: String,
        decode: impl Fn(&str) -> String,
    ) -> String {
        let Some((_, id)) = self.kept("") else {
            return bits;
        };
        let k = self.kept(&decode(&format!("b{id}"))).expect("kept").0;
        format!("((b{id} := {bits}), {k})[0]")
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
    /// one with an IncludeCondition, or one they read as withheld by its
    /// ValidityCondition.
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

    /// Gives the expression reading one value with BitReader `r`.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `f`     - The name of the field, as a Python string literal, that
    ///             errors name.
    /// * `r`     - Gives the expression for the value that a size, count or
    ///             offset uses, and through `place` for a Local.
    /// * `depth` - How deeply aggregates nest here, which names the locals
    ///             that keep the members giving a later member's size.
    ///
    /// # Returns
    ///
    /// The expression, which reads the value and gives it; one least
    /// significant bit first switches the reader's bit order around it.
    fn read_expr(
        &self,
        vt: &VType,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) -> String {
        let mut x = self.read_value_expr(vt, f, r, depth);
        if lsb_bytes(vt) {
            // A tuple's items are evaluated in order.
            x = format!("(r.set_lsb(True), {x}, r.set_lsb(False))[1]");
        }
        let v = format!("_v{depth}");
        match refusal(vt, &v, false, self.m) {
            None => x,
            Some((ok, kind)) => format!(
                "({v} := {x}, pk.allowed({v}, {ok}, \"{kind}\", {f}))[1]"
            ),
        }
    }

    /// Gives `read_expr`'s expression, in the reader's usual bit order.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `f`     - The name of the field, as a Python string literal, that
    ///             errors name.
    /// * `r`     - Gives the expression for the value that a size, count or
    ///             offset uses, and through `place` for a Local.
    /// * `depth` - How deeply aggregates nest here.
    ///
    /// # Returns
    ///
    /// The expression, which reads the value and gives it.
    fn read_value_expr(
        &self,
        vt: &VType,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) -> String {
        match &vt.enc {
            Encoding::Aggregate(e) => self.read_aggregate(vt, e, f, r, depth),
            Encoding::Array(e) => {
                let (each, rest) = self.elements("i", "n");
                let elem = rest.read_expr(&e.elem, f, r, depth + 1);
                let count = self.count(e, r, f);
                let gap = self.amount(&Amount::count(&e.gap), r, f, true);
                if each.is_empty() {
                    return format!(
                        "pk.read_list(r, {count}, {gap}, {f}, lambda: {elem})"
                    );
                }
                // The elements that keep raw values, read apart.
                let mut x = elem;
                for (cond, cx) in each.iter().rev() {
                    let y = cx.read_expr(&e.elem, f, r, depth + 1);
                    x = format!("({y} if {cond} else {x})");
                }
                format!(
                    "pk.read_list_at(r, {count}, {gap}, {f}, \
                     lambda i, n: {x})"
                )
            }
            Encoding::Int(e) => self.read_int(vt, e, f, r),
            Encoding::Float(e) => {
                let raw = raw_read(e, f);
                let x = if e.native() {
                    format!("pk.float_from_raw({raw}, {})", e.bits)
                } else {
                    format!(
                        "pk.float_decode({}, {}, {raw}, {f})",
                        pyfmt::repr(&e.fmt),
                        e.bits
                    )
                };
                let x = self.raw_checked(vt, &self.keep_float(x), f, false);
                let y = self.apply_cal(vt.calibrator.as_ref(), &x, f, r.place);
                // A calibrated integer type in a float encoding (undefined
                // 65): rounded as one in an integer encoding is.
                if vt.kind == "int" {
                    return self.rounded(vt, &y, f);
                }
                y
            }
            Encoding::Xform(e) => {
                let h = self.bound_hook(
                    e.decode.as_ref(),
                    &e.decode_inputs,
                    r.place,
                );
                let raw = match &e.dyn_ {
                    Some(d) => self.size(d, r, f),
                    // What the algorithm takes of the rest of the packet.
                    None if e.rest => "None".into(),
                    None => e.raw.to_string(),
                };
                let x = if e.time {
                    scaled_time(
                        Lang::Python,
                        e,
                        &format!("r.time_from({h}, {raw}, {f})"),
                    )
                } else {
                    format!("r.binary_from({h}, {raw}, {}, {f})", e.cap)
                };
                // The bytes on the wire, for a raw comparison.
                match self.kept("") {
                    Some((_, id)) => format!(
                        "((t{id} := pk.read_wire(r, lambda: {x})), {})[0][0]",
                        self.kept(&format!("t{id}[1]")).expect("kept").0
                    ),
                    None => x,
                }
            }
            Encoding::Binary(e) => {
                let b = match &e.dyn_ {
                    // A size in bits, occupying only its bits where it
                    // isn't whole bytes (incomplete 6).
                    Some(d) if e.dyn_bits => format!(
                        "(lambda n: (r.binary(n, {f}), \
                         r.check_binary_layout(n, {f}))[0])({})",
                        self.size(&d.in_bits(), r, f)
                    ),
                    Some(d) => {
                        format!("r.bytes({}, {f})", self.size(d, r, f))
                    }
                    // The rest of the packet (negative-size:rest-of-packet).
                    None if e.rest => format!(
                        "r.bytes(r.rest_bytes({}, {f}), {f})",
                        e.bits / 8
                    ),
                    // A value that isn't whole bytes is read by its bits,
                    // then the rest of its last byte where it
                    // is padded (incomplete 6), unused bits.
                    None if e.partial() && e.pad > 0 => format!(
                        "(r.binary({}, {f}), r.pad({}, {f}))[0]",
                        e.bits, e.pad
                    ),
                    None if e.partial() => format!("r.binary({}, {f})", e.bits),
                    None => format!("r.bytes({}, {f})", e.bits / 8),
                };
                if vt.kind == "string" {
                    format!("pk.string_from_bytes({b}, {f})")
                } else {
                    b
                }
            }
            Encoding::String(_) => {
                let s =
                    format!("pk.read_string(r, {}, {f})", self.spec(vt, r, f));
                if vt.kind == "bool" {
                    return format!(
                        "pk.bool_from_string({s}, {}, {}, {f})",
                        pstr(&vt.one_string),
                        pstr(&vt.zero_string)
                    );
                }
                // A number held as text (number-text:decimal-text).
                if vt.kind == "float" {
                    return format!("pk.float_from_text({s}, {f})");
                }
                if vt.kind == "int" {
                    return format!(
                        "pk.int_from_text({s}, {}, {}, {f})",
                        vt.width_bits(),
                        pb(vt.signed())
                    );
                }
                s
            }
        }
    }

    /// Gives the expression reading an aggregate.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The aggregate's type.
    /// * `e`     - Its encoding.
    /// * `f`     - The field's name, as a Python string literal, for errors.
    /// * `r`     - Gives the expression for the value that gives a size or
    ///             count.
    /// * `depth` - How deeply aggregates nest here.
    ///
    /// # Returns
    ///
    /// The expression; its arguments and tuple items are evaluated in
    /// order, and members that give the size of a later one are kept in
    /// locals.
    fn read_aggregate(
        &self,
        vt: &VType,
        e: &AggregateEnc,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) -> String {
        let a = format!("_a{depth}_");
        let sizes = member_sources(e);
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
        // A copy of a repeated container, the one aggregate with members it
        // is fixed at or criteria of its own, is built from its entries'
        // values instead.
        debug_assert!(
            e.checks.is_empty() && e.members.iter().all(|m| m.fixed.is_none())
        );
        let mut parts: Vec<String> = Vec::new();
        for m in &e.members {
            let mut x = self.into_member(&m.ident).read_expr(
                &m.vtype,
                f,
                inner,
                depth + 1,
            );
            if sizes.contains(&m.ident.as_str()) {
                x = format!("({a}{} := {x})", m.ident);
            }
            parts.push(format!("{}={x}", m.ident));
        }
        format!("{}({})", ident(vt), parts.join(", "))
    }

    /// Gives the expression that rounds a calibrated integer's
    /// engineering value to the integer its type holds, as
    /// `--resolve-open calibrated-rounding` says (undefined 14).
    ///
    /// # Arguments
    ///
    /// * `vt` - The integer's type.
    /// * `y`  - The expression for the engineering value, a float.
    /// * `f`  - The field's name, as a Python string literal, for errors.
    ///
    /// # Returns
    ///
    /// The expression.
    fn rounded(&self, vt: &VType, y: &str, f: &str) -> String {
        let (lo, lim) = eng_bounds(Lang::Python, vt);
        format!(
            "pk.round_to_int({y}, {lo}, {lim}, {f}, {})",
            self.round_mode(vt)
        )
    }

    /// Gives the expression reading a value with an integer encoding.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `e`  - Its encoding.
    /// * `f`  - The field's name, as a Python string literal, for errors.
    /// * `r`  - Gives the expression for a Local a calibrator uses.
    ///
    /// # Returns
    ///
    /// The expression.
    fn read_int(&self, vt: &VType, e: &IntEnc, f: &str, r: Ref<'_>) -> String {
        let mut raw = raw_read(e, f);
        if e.bcd() {
            raw = format!(
                "pk.bcd_decode({raw}, {}, {}, {f})",
                e.bits,
                pb(e.packed())
            );
        }
        let raw = self.keep_int(e, raw);
        let enc = int_encoding(e);
        let as_float = format!("pk.int_to_float({raw}, {}, {enc})", e.bits);
        let signed = |raw: String| {
            if vt.signed() {
                format!("pk.to_signed({raw}, {}, {enc})", e.bits)
            } else {
                raw
            }
        };
        let as_float = match int_role(vt) {
            IntRole::Rounded | IntRole::Real => {
                self.raw_checked(vt, &as_float, f, false)
            }
            _ => as_float,
        };
        match int_role(vt) {
            IntRole::Rounded => {
                let y = self.apply_cal(
                    vt.calibrator.as_ref(),
                    &as_float,
                    f,
                    r.place,
                );
                self.rounded(vt, &y, f)
            }
            IntRole::Signed | IntRole::Unsigned => signed(raw),
            IntRole::Enum => {
                format!("pk.enum_value({}, {})", ident(vt), signed(raw))
            }
            // A raw value other than 0 and 1 is refused (undefined 13).
            IntRole::Flag if e.bits > 1 => format!("pk.flag({raw}, {f})"),
            IntRole::Flag => format!("{raw} != 0"),
            IntRole::Real => {
                self.apply_cal(vt.calibrator.as_ref(), &as_float, f, r.place)
            }
        }
    }

    /// Wraps the expression for a calibrated value's raw value, a float, so
    /// that it raises OutOfRange where the type's ValidRange applies to the raw
    /// value (`validRangeAppliesToCalibrated="false"`) and the value lies
    /// outside it: decoding, unless `valid-range:accept` takes it; encoding,
    /// always, on the value rounded as an integer encoding rounds it.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The value's type.
    /// * `x`      - The expression for the raw value.
    /// * `f`      - The field's name, as a Python string literal, for
    ///              errors.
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
        let v = match (&vt.enc, encode) {
            (Encoding::Int(e), true) => format!(
                "pk.round_to_int(_raw, {}, float(\"inf\"), {f}, {})",
                if e.signed() { "float(\"-inf\")" } else { "0.0" },
                self.round_mode(vt)
            ),
            _ => "_raw".into(),
        };
        let tests: Vec<String> = vt
            .valid_raw
            .iter()
            .map(|b| format!("({})", in_band(b, &v)))
            .collect();
        format!(
            "(_raw := {x}, pk.allowed(_raw, {}, \"OutOfRange\", {f}))[1]",
            tests.join(" or ")
        )
    }

    /// Gives the runtime's constant for how a value of a type is rounded to
    /// an integer (see [`rounding`]).
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    ///
    /// # Returns
    ///
    /// The constant's expression.
    fn round_mode(&self, vt: &VType) -> &'static str {
        rounding_name(rounding(vt, self.m))
    }

    /// Gives the statement writing one value with BitWriter `w`.
    ///
    /// Not for arrays, aggregates or binary values whose size another value
    /// gives, which `write_bytes` writes.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    /// * `x`  - The expression for the value.
    /// * `f`  - The name of the field, as a Python string literal, that errors
    ///          name.
    /// * `r`  - Gives the expression for the value that a size, count or
    ///          offset uses, and through `place` for a Local.
    ///
    /// # Returns
    ///
    /// The statement; for a calibrator that can't be inverted, one that
    /// raises NotInvertible.
    fn write_stmt(&self, vt: &VType, x: &str, f: &str, r: Ref<'_>) -> String {
        let not_inv =
            || format!("raise pk.PacketError(\"NotInvertible\", {f})");
        match &vt.enc {
            Encoding::Int(e) => {
                let bits = e.bits;
                let enc = int_encoding(e);
                // Past 64 bits, the raw field is not bounded by a 64-bit
                // integer.
                let to_int = if bits > 64 {
                    "float_to_wide"
                } else {
                    "float_to_int"
                };
                let mode = self.round_mode(vt);
                let mut raw = match int_role(vt) {
                    IntRole::Rounded => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        let y = self.invert_cal(
                            vt.calibrator.as_ref(),
                            &allowed_eng(vt, x, f),
                            f,
                            r.place,
                            vt.refuse_inverse,
                        );
                        let y = self.raw_checked(vt, &y, f, true);
                        self.keep_int(
                            e,
                            format!(
                                "pk.{to_int}({y}, {bits}, {enc}, {f}, {mode})"
                            ),
                        )
                    }
                    IntRole::Signed | IntRole::Unsigned => {
                        format!("pk.from_signed({x}, {bits}, {enc}, {f})")
                    }
                    IntRole::Enum => {
                        format!("pk.from_signed(int({x}), {bits}, {enc}, {f})")
                    }
                    IntRole::Flag => {
                        self.keep_int(e, format!("(1 if {x} else 0)"))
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
                        self.keep_int(
                            e,
                            format!(
                                "pk.{to_int}({y}, {bits}, {enc}, {f}, {mode})"
                            ),
                        )
                    }
                };
                if e.bcd() {
                    raw = format!(
                        "pk.bcd_encode({raw}, {bits}, {}, {f})",
                        pb(e.packed())
                    );
                }
                raw_write(e, &raw, f)
            }
            Encoding::Float(e) => {
                if !invertible(vt) {
                    return not_inv();
                }
                // A calibrated integer type in a float encoding (undefined
                // 65), checked and taken back as a float.
                let v = if vt.kind == "int" {
                    allowed_eng(vt, x, f)
                } else {
                    x.to_string()
                };
                let y = self.invert_cal(
                    vt.calibrator.as_ref(),
                    &v,
                    f,
                    r.place,
                    vt.refuse_inverse,
                );
                let mut y = self.raw_checked(vt, &y, f, true);
                let fmt = pyfmt::repr(&e.fmt);
                let n = e.bits;
                if refuses_overflow(self.m, e) {
                    y = format!("pk.float_fit({y}, {n}, {f})");
                }
                let b = if e.native() {
                    self.keep_float_bits(
                        format!("pk.float_to_raw({y}, {n})"),
                        |b| format!("pk.float_from_raw({b}, {n})"),
                    )
                } else {
                    self.keep_float_bits(
                        format!("pk.float_encode({fmt}, {n}, {y}, {f})"),
                        |b| format!("pk.float_decode({fmt}, {n}, {b}, {f})"),
                    )
                };
                raw_write(e, &b, f)
            }
            Encoding::Xform(e) => {
                let h = self.bound_hook(
                    e.encode.as_ref(),
                    &e.encode_inputs,
                    r.place,
                );
                let way = if e.time { "time_to" } else { "binary_to" };
                let raw = match &e.dyn_ {
                    Some(d) => self.size(d, r, f),
                    // What the algorithm makes, up to the most.
                    None if e.rest => "None".into(),
                    None => e.raw.to_string(),
                };
                let x = if e.time {
                    unscaled_time(Lang::Python, e, x)
                } else {
                    x.to_string()
                };
                let x =
                    format!("w.{way}({h}, {x}, {raw}, {}, {f})", e.bits() / 8);
                // The bytes on the wire, for a raw comparison.
                match self.kept("") {
                    Some((_, id)) => format!(
                        "((t{id} := pk.write_wire(w, lambda: {x})), {})",
                        self.kept(&format!("t{id}")).expect("kept").0
                    ),
                    None => x,
                }
            }
            Encoding::Binary(e) => {
                let data = if vt.kind == "string" {
                    format!("{x}.encode()")
                } else {
                    x.to_string()
                };
                if e.rest {
                    return format!(
                        "pk.write_rest(w, {data}, {}, {f})",
                        e.bits / 8
                    );
                }
                if e.partial() {
                    return format!(
                        "pk.write_binary_bits(w, {data}, {}, {f})",
                        e.bits
                    );
                }
                format!("pk.write_binary(w, {data}, {}, {f})", e.bits / 8)
            }
            _ if vt.kind == "bool" => {
                let s = format!(
                    "({} if {x} else {})",
                    pstr(&vt.one_string),
                    pstr(&vt.zero_string)
                );
                format!("pk.write_string(w, {}, {s}, {f})", self.spec(vt, r, f))
            }
            // A number held as text (number-text:decimal-text).
            _ if vt.kind == "float" => format!(
                "pk.write_string(w, {}, pk.float_to_text({x}), {f})",
                self.spec(vt, r, f)
            ),
            _ if vt.kind == "int" => format!(
                "pk.write_string(w, {}, pk.int_to_text({x}, {}, {}, {f}), \
                 {f})",
                self.spec(vt, r, f),
                vt.width_bits(),
                pb(vt.signed())
            ),
            _ => {
                format!("pk.write_string(w, {}, {x}, {f})", self.spec(vt, r, f))
            }
        }
    }

    /// Gives the function a transform's runtime call is given: the
    /// application's own, or, for an algorithm with inputs, one that
    /// gives it this use's inputs too.
    ///
    /// # Arguments
    ///
    /// * `h`      - The hook, or `None` for a way the document doesn't
    ///              give.
    /// * `inputs` - This use's inputs, in the hook's order.
    /// * `place`  - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The expression.
    fn bound_hook(
        &self,
        h: Option<&Shared<Hook>>,
        inputs: &[Input],
        place: Place<'_>,
    ) -> String {
        let x = transform_hook(h, self.recs);
        match bound_call(h, inputs, self.recs) {
            Some(b) => format!(
                "pk.bound_hook({x}, {})",
                self.hook_inputs(b.hook, b.inputs, place)
            ),
            None => x,
        }
    }

    /// Gives the runtime's spec of a check, as [`pspec`] does, its
    /// custom checksum given this use's inputs when it has some.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The tuple.
    fn check_spec(&self, c: &Check, place: Place<'_>) -> String {
        match bound_check(c, self.recs) {
            Some(b) => format!(
                "(\"custom\", pk.bound_hook(HOOKS.get({}), {}), {})",
                pstr(&b.hook.ident),
                self.hook_inputs(b.hook, b.inputs, place),
                pstr(&b.hook.name)
            ),
            None => pspec(&c.spec, self.recs),
        }
    }

    /// Gives the dict of a custom algorithm's inputs, by name, which
    /// its function is given as keyword arguments.
    ///
    /// # Arguments
    ///
    /// * `h`      - The algorithm's hook.
    /// * `inputs` - This use's inputs, in the hook's order.
    /// * `place`  - Gives the expression for a Local, None when absent.
    ///
    /// # Returns
    ///
    /// The dict expression: a number, boolean, enumeration value,
    /// string, bytes, list or aggregate as the packet holds it, text for
    /// a Constant, and None for an absent value.
    fn hook_inputs(
        &self,
        h: &Hook,
        inputs: &[Input],
        place: Place<'_>,
    ) -> String {
        let items: Vec<String> = h
            .inputs
            .iter()
            .zip(inputs)
            .map(|(hi, i)| {
                format!("{}: {}", pstr(&hi.ident), self.input_value(i, place))
            })
            .collect();
        format!("{{{}}}", items.join(", "))
    }

    /// Gives the expression for one of a custom algorithm's inputs.
    ///
    /// # Arguments
    ///
    /// * `i`     - The input, as this use binds it.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The expression; None where the value is absent.
    fn input_value(&self, i: &Input, place: Place<'_>) -> String {
        let Input::Value(lc, path, vt, raw) = i else {
            let Input::Const(text) = i else {
                unreachable!()
            };
            return pstr(text);
        };
        let f = self.name(lc);
        let x = place(lc);
        let one = |base: &str| match raw {
            Some(RawInput::Kept) => self.raw_at(lc, path, base),
            Some(RawInput::Text) => format!(
                "({} if {} else {})",
                pstr(&vt.one_string),
                reach(base, path, &f),
                pstr(&vt.zero_string)
            ),
            Some(RawInput::Bytes) => {
                format!("{}.encode()", reach(base, path, &f))
            }
            None => reach(base, path, &f),
        };
        if self.absent_able(lc) && !is_literal(&x) {
            format!("(None if {x} is None else {})", one(&x))
        } else {
            one(&x)
        }
    }

    /// Gives the expression for a raw value a value keeps: `raw<id>`,
    /// there when its value is; a member's or element's in `raws<id>`,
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
        let k = format!("raws{}[{n}]", l.id);
        if may_be_missing(path) {
            let x = reach(base, path, &self.name(lc));
            format!("({x}, {k})[1]")
        } else {
            k
        }
    }

    /// Gives the comparison of a criterion.
    ///
    /// # Arguments
    ///
    /// * `c` - The criterion.
    /// * `x` - The expression for the criterion's Local.
    /// * `y` - The expression for the Local it compares with, or `None` if it
    ///         compares with a constant.
    ///
    /// # Returns
    ///
    /// The expression, a bool.
    fn condition(&self, c: &Criterion, x: &str, y: Option<&str>) -> String {
        let vt: &VType = c.vtype(self.recs);
        // A raw value compared is already the member's or element's.
        let x = if c.raw {
            x.to_string()
        } else {
            reach(x, &c.path, &self.name(&c.local))
        };
        if let Some(y) = y {
            let other = c.other.expect("a comparison of two values");
            let y = if c.other_raw {
                y.to_string()
            } else {
                reach(y, &c.other_path, &self.name(&other))
            };
            return format!("{x} {} {y}", c.op);
        }
        let v = match &c.value {
            // An optional value compared with another, which the Python
            // compares with its value, None.
            None if vt.kind == "bool" => "False".into(),
            None => "None".into(),
            Some(v) if matches!(vt.kind.as_str(), "int" | "enum") => py_str(v),
            Some(v) => literal(vt, v),
        };
        format!("{x} {} {v}", c.op)
    }

    /// Gives the expression for a value when encoding.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet being encoded.
    /// * `lc`    - The value's Local.
    /// * `names` - The name of each Local's field in the packet.
    ///
    /// # Returns
    ///
    /// The expression: a field, a computed size or count, a checksum
    /// field's kept raw value, the local holding the table's value of a
    /// value read from the current value table, or a fixed constant.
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
        let vt = self.local(lc).vt();
        match n.fixed.get(lc).expect("a fixed value") {
            // An array or aggregate that argument assignments to its parts
            // fix: a new list or object, as its field would hold.
            v @ (Lit::Array(_) | Lit::Aggregate(_)) => {
                start_value(vt, Some(v), false)
            }
            v => literal(vt, v),
        }
    }

    /// Gives the start and end of the bits a check covers.
    ///
    /// # Arguments
    ///
    /// * `c`  - The check.
    /// * `rw` - `r` when decoding, where `p<id>` holds the position of the
    ///          check's field, or `w` when encoding, where `l<id>` does.
    ///
    /// # Returns
    ///
    /// The expressions for the start and the end, in bits, each in
    /// parentheses.
    fn region(&self, c: &Check, rw: &str) -> (String, String) {
        let id = self.local(&c.local).id;
        let (start, end) = region(&PyRegion, c, id, rw);
        (format!("({start})"), format!("({end})"))
    }

    /// Gives the keyword argument that leaves a check's field out of the
    /// bits it covers, when it is `exclude` (`--resolve-open
    /// check-span:exclude-field`).
    ///
    /// # Arguments
    ///
    /// * `c`  - The check.
    /// * `rw` - `r` when decoding or `w` when encoding, as
    ///          [`Cx::region`] takes it.
    ///
    /// # Returns
    ///
    /// `, skip=(position, bits)`, or nothing when no bits are left out.
    fn skip_arg(&self, c: &Check, rw: &str) -> String {
        let lc = self.local(&c.local);
        match region_skip(&PyRegion, c, lc.id, rw).2 {
            Some(p) => format!(", skip=({p}, {})", lc.vt().enc.bits()),
            None => String::new(),
        }
    }

    /// Gives the runtime's string spec of a string type.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, whose encoding is a StringEnc.
    /// * `r`  - Gives the expression for the value that gives a dynamic size.
    /// * `f`  - The field's name, as a Python string literal, for errors.
    ///
    /// # Returns
    ///
    /// The tuple of its fixed size, maximum size, terminator, size tag and
    /// character set, sized by its dynamic size when it has one.
    fn spec(&self, vt: &VType, r: Ref<'_>, f: &str) -> String {
        let s = string_spec(vt);
        let Encoding::String(e) = &vt.enc else {
            unreachable!("string_spec checked it")
        };
        let t = tuple(&[
            py_opt(s.fixed),
            s.max.to_string(),
            s.term.map_or_else(|| "None".into(), pyfmt::repr_bytes),
            s.tag.to_string(),
            pyfmt::repr(&e.charset),
        ]);
        // The sixth element, false unless given, only where it, or one
        // of the three after it, is set; the three after it, which say
        // what a size tag counts (0 bytes, 1 bits, 2 characters), make a
        // fixed string fill its field and always write a terminator, only
        // where one of them is.
        let t = if s.has_flags() {
            let py = |b: bool| if b { "True" } else { "False" };
            format!(
                "{}, {}, {}, {}, {})",
                &t[..t.len() - 1],
                py(s.tag_little),
                s.tag_unit as u8,
                py(s.must_fill),
                py(s.always_terminated)
            )
        } else if s.tag_little {
            format!("{}, True)", &t[..t.len() - 1])
        } else {
            t
        };
        match &e.dyn_ {
            Some(d) => {
                format!("pk.sized({t}, {})", self.size(d, r, f))
            }
            None => t,
        }
    }
}

impl Exprs for Cx<'_> {
    type Acc = String;

    fn recs(&self) -> &Records {
        self.recs
    }

    fn lang(&self) -> Lang {
        Lang::Python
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
        _lc: &Shared<Local>,
        invalid: Option<&str>,
    ) -> String {
        match invalid {
            Some(i) => format!("(None if {i} else {acc})"),
            None => acc,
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
            let p = place(&x);
            if self.absent_able(&x) && !is_literal(&p) && !seen.contains(&x) {
                seen.push(x);
                parts.push(format!("{p} is not None"));
            }
        }
        let t: Vec<String> = terms
            .iter()
            .map(|c| format!("({})", self.term(c, place)))
            .collect();
        parts.push(format!("not ({})", t.join(" and ")));
        format!("({})", parts.join(" and "))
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
        let f = if super::common::op_rounds_correctly(self.m, op) {
            "correctly_rounded_op"
        } else {
            "math_op"
        };
        format!("pk.{f}({}, {a}, {b})", pyfmt::repr(op))
    }

    fn math_call_defined(&self, op: &str, a: &str, b: &str, f: &str) -> String {
        let g = if super::common::op_rounds_correctly(self.m, op) {
            "correctly_rounded_defined_op"
        } else {
            "math_defined_op"
        };
        format!("pk.{g}({}, {a}, {b}, {f})", pyfmt::repr(op))
    }

    fn joiner(&self, any: bool) -> &'static str {
        if any {
            " or "
        } else {
            " and "
        }
    }

    fn truth(&self, b: bool) -> &'static str {
        pb(b)
    }

    fn custom(&self, c: &Custom, place: Place<'_>) -> String {
        let h = c.hook.get(self.recs);
        format!(
            "pk.criterion_hook(HOOKS, {}, {}, {})",
            pstr(&h.ident),
            self.hook_inputs(h, &c.inputs, place),
            pstr(&h.name)
        )
    }

    fn held(&self, lc: &Shared<Local>, place: Place<'_>) -> String {
        let p = place(lc);
        if self.absent_able(lc) && !is_literal(&p) {
            format!("({p} is not None)")
        } else {
            "True".into()
        }
    }

    fn either(&self, cond: &str, a: &str, b: &str) -> String {
        format!("(({a}) if {cond} else ({b}))")
    }

    fn no_value_yet(&self, lc: &Shared<Local>) -> String {
        let p = pstr(&self.local(lc).key);
        format!("pk.no_value_yet({p}, {p})")
    }

    fn kept_operand(&self, lc: &Shared<Local>, x: String, f: &str) -> String {
        let p = pstr(&self.local(lc).key);
        format!("pk.kept({x}, {f}, {p})")
    }

    fn criterion(&self, c: &Criterion, place: Place<'_>) -> String {
        // A raw value is in `raw<id>`, there when its value is; a
        // member's or element's in `raws<id>`, there when the element is,
        // which reaching it in the value checks.
        let at = |lc: &Shared<Local>, raw: bool, path: &[PathStep]| {
            if !raw {
                return place(lc);
            }
            self.raw_at(lc, path, &place(lc))
        };
        let x = place(&c.local);
        // Whether a value may be absent: a value a copy is fixed at is its
        // literal, never absent.
        let present = |lc: &Shared<Local>| {
            let p = place(lc);
            (self.absent_able(lc) && !is_literal(&p))
                .then(|| format!("{p} is not None"))
        };
        if let Some(o) = c.other {
            let (pa, pb) = (present(&c.local), present(&o));
            let cond = self.condition(
                c,
                &at(&c.local, c.raw, &c.path),
                Some(&at(&o, c.other_raw, &c.other_path)),
            );
            if pa.is_none() && pb.is_none() {
                return cond;
            }
            // One that may be absent compares as --resolve-open
            // absent-compare says: false, or as std::optional's do.
            let both: Vec<&str> = [&pa, &pb]
                .into_iter()
                .flatten()
                .map(String::as_str)
                .collect();
            let both = both.join(" and ");
            if resolved(self.m, "absent-compare:false") {
                return format!("({both} and {cond})");
            }
            // Absent, False, is below present, True.
            return format!(
                "({cond} if {both} else ({}) {} ({}))",
                pa.as_deref().unwrap_or("True"),
                c.op,
                pb.as_deref().unwrap_or("True")
            );
        }
        if self.absent_able(&c.local) && !is_literal(&x) {
            // An absent value compares as --resolve-open absent-compare
            // says: false, or as std::optional's does, less than any.
            return format!(
                "({} if {x} is None else {})",
                if empty(self.m, &c.op) {
                    "True"
                } else {
                    "False"
                },
                self.condition(c, &at(&c.local, c.raw, &c.path), None)
            );
        }
        let y = c.other.map(|o| at(&o, c.other_raw, &c.other_path));
        self.condition(c, &at(&c.local, c.raw, &c.path), y.as_deref())
    }
}

impl ValueExprs for Cx<'_> {
    fn name(&self, lc: &Shared<Local>) -> String {
        pstr(&self.local(lc).name)
    }

    fn call(&self, f: &str, args: &[&str]) -> String {
        format!("pk.{f}({})", args.join(", "))
    }

    fn fallible(&self, x: String) -> String {
        x
    }

    fn present(&self, x: &str, name: &str, _by_ref: bool) -> String {
        format!("pk.present({x}, {name})")
    }

    fn boolean(&self, b: bool) -> &'static str {
        pb(b)
    }

    fn list(&self, items: &[String]) -> String {
        if items.is_empty() {
            return "()".into();
        }
        format!("({},)", items.join(", "))
    }

    fn double(&self, x: f64) -> String {
        flt(Lang::Python, x)
    }

    fn int64(&self, n: i64) -> String {
        n.to_string()
    }

    fn usize(&self, n: i64) -> String {
        n.to_string()
    }

    fn to_i64(&self, x: &str) -> String {
        x.into()
    }

    fn to_f64(&self, x: &str, _wide: bool) -> String {
        x.into()
    }

    fn bind(&self, var: &str, x: &str, body: &str) -> String {
        format!("(lambda {var}: {body})({x})")
    }

    fn uncalibrated(&self, f: &str) -> String {
        format!("pk.uncalibrated({f})")
    }

    fn not_invertible(&self, f: &str) -> String {
        format!("pk.not_invertible({f})")
    }

    fn all(&self, conds: &[String]) -> String {
        and(conds)
    }

    fn chain(&self, cases: &[(String, String)], default: &str) -> String {
        let out: String = cases
            .iter()
            .map(|(t, b)| format!("{b} if {t} else "))
            .collect();
        format!("({out}{default})")
    }

    fn operand(&self, x: String) -> String {
        x
    }
}

/// Writes a Python module of a mission's packet codecs, line by line.
pub(super) struct PythonEmitter<'m> {
    /// What the generator reads.
    cx: Cx<'m>,
    /// The name of the XTCE documents, for the notice at the top.
    source: &'m str,
    /// The automata of string alarms' patterns, each with the name of the
    /// constant the module ends with.
    dfas: Vec<(String, &'m Dfa)>,
    /// The lines written.
    out: Vec<String>,
    /// How many aggregates have been written, which numbers the locals
    /// holding the members encoding fills in.
    aggs: usize,
}

impl<'m> PythonEmitter<'m> {
    /// Declares `raws<id>`, the list holding the raw values of a value's
    /// members and elements that comparisons with `useCalibratedValue`
    /// false read, when it keeps any.
    ///
    /// # Arguments
    ///
    /// * `l`     - The value's Local.
    /// * `depth` - The indentation level.
    fn declare_raws(&mut self, l: &Local, depth: usize) {
        let n = l.raw_members.len();
        if n > 0 {
            self.line(&format!("raws{} = [0] * {n}", l.id), depth);
        }
    }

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

    /// Writes the docstring of a generated function.
    ///
    /// # Arguments
    ///
    /// * `depth` - The indentation level of the function's body.
    /// * `doc`   - What it says.
    fn doc(&mut self, depth: usize, doc: Doc<'_>) {
        for text in doc_header(Lang::Python, &doc, 4 * depth) {
            self.line(&text, depth);
        }
    }

    /// Writes the module.
    ///
    /// # Returns
    ///
    /// The module's source text.
    fn emit(mut self) -> String {
        let m = self.cx.m;
        let recs = self.cx.recs;
        for h in header_lines(m, self.source) {
            self.line(&format!("# {h}"), 0);
        }
        self.line(
            &format!(
                "\"\"\"Packet codecs for the ``{}`` mission.\"\"\"",
                m.name
            ),
            0,
        );
        self.blank();
        self.line("from __future__ import annotations", 0);
        self.blank();
        for l in [
            "import dataclasses",
            "import enum",
            "from dataclasses import dataclass",
            "from typing import ClassVar, Optional, Union",
        ] {
            self.line(l, 0);
        }
        self.blank();
        self.line("from tcsxtce import packet as pk", 0);
        // Fail when imported, not when first calibrating, if the runtime
        // lacks CORE-MATH.
        if super::common::correctly_rounded(self.cx.m) {
            self.blank();
            self.line("pk.require_correctly_rounded()", 0);
        }
        self.blank();
        self.blank();
        self.line("def _describe_bool(v: bool) -> str:", 0);
        self.line("return \"true\" if v else \"false\"", 1);
        self.blank();
        let names: Vec<String> = m
            .types
            .iter()
            .chain(&m.aggregates)
            .chain(&m.formats)
            .map(|vt| ident(vt).to_string())
            .chain(["AlarmMonitor".to_string()])
            .chain(m.nodes.iter().map(|n| n.get(recs).ident.clone()))
            .chain(m.kinds.iter().map(|k| k.get(recs).ident.clone()))
            .chain(m.streams.iter().map(|s| s.get(recs).ident.clone()))
            .map(|n| pstr(&n))
            .collect();
        self.blank();
        self.line(&format!("__all__ = [{}]", names.join(", ")), 0);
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
        let mut dfas = std::mem::take(&mut self.dfas);
        for (i, dfa) in m.patterns.iter().enumerate() {
            dfas.push((pattern_name(PATTERN, i), &**dfa));
        }
        for (name, dfa) in dfas {
            self.blank();
            self.blank();
            self.line(
                &format!(
                    "# The automaton matching {}.",
                    pyfmt::repr(&dfa.pattern)
                ),
                0,
            );
            self.line(&format!("{name} = ("), 0);
            let starts: Vec<String> =
                dfa.starts.iter().map(u16::to_string).collect();
            self.wrapped(&starts, 1);
            let trans: Vec<String> = dfa
                .trans
                .iter()
                .map(|(a, b, c)| format!("({a}, {b}, {c})"))
                .collect();
            self.wrapped(&trans, 1);
            let accept: Vec<String> =
                dfa.accept.iter().map(|a| pb(*a).to_string()).collect();
            self.wrapped(&accept, 1);
            self.line(")", 0);
        }
        self.out.join("\n") + "\n"
    }

    /// Writes the class of a stream, which finds its frames or decodes it.
    ///
    /// # Arguments
    ///
    /// * `sm` - The stream.
    fn stream(&mut self, sm: &Mut<Stream>) {
        let recs = self.cx.recs;
        let st = sm.get(recs);
        let functions =
            stream_functions(sm, recs).expect("the parser refuses loops");
        let params: Vec<String> = functions
            .iter()
            .map(|(k, x)| stream_fn(k, x.get(recs)))
            .collect();
        self.blank();
        self.blank();
        if st.custom {
            self.line(&format!("class {}:", st.ident), 0);
        } else {
            let base = if st.fixed { "FrameSync" } else { "FlagSync" };
            self.line(&format!("class {}(pk.{base}):", st.ident), 0);
        }
        let mut doc =
            stream_doc(st).replace(&st.key, &format!("``{}``", st.key));
        if !st.container.is_empty() {
            doc = doc.replace(&st.container, &format!("``{}``", st.container));
        }
        let feeder = st.feeder.map(|f| f.get(recs));
        if let Some(fd) = feeder {
            doc += &format!(
                " Its input is what stream ``{}`` gives, from the bytes \
                 pushed.",
                fd.key
            );
        }
        if !params.is_empty() {
            doc += &format!(
                " The application gives it its functions: {}.",
                params.join(", ")
            );
        }
        let lines = tcs_xtce_format::textwrap::wrap(&doc, 70, "", "");
        for (k, text) in lines.iter().enumerate() {
            let q = if k == 0 { "\"\"\"" } else { "" };
            self.line(&format!("{q}{text}"), 1);
        }
        self.line("\"\"\"", 1);
        self.blank();
        if !st.custom {
            self.line(
                &format!("CONTAINER: ClassVar[str] = {}", pstr(&st.container)),
                1,
            );
            self.blank();
        }
        let args: String = params.iter().map(|p| format!(", {p}")).collect();
        self.line(&format!("def __init__(self{args}) -> None:"), 1);
        if !params.is_empty() {
            let what: Vec<(String, String)> = functions
                .iter()
                .map(|(k, x)| {
                    let x = x.get(recs);
                    let text = if *k == "decode" {
                        format!(
                            "The DecodingAlgorithm ``{}`` of stream ``{}``, \
                             which gives the bytes it decodes from those it \
                             is given, or None if it can't decode them, \
                             which stops the stream, raised from ``push``.",
                            x.decoder, x.key
                        )
                    } else {
                        format!(
                            "The InvertAlgorithm ``{}`` of stream ``{}``: \
                             {}, 0 or 1, or None if it can't say. None, \
                             any other answer, or an exception it raises \
                             stops the stream, raised from ``push``.",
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
                2,
                Doc {
                    summary: &format!(
                        "Makes a stream ``{}`` with nothing pushed to it yet.",
                        st.key
                    ),
                    params: &what,
                    ..Doc::default()
                },
            );
        }
        // A function given Constants is given them as keyword arguments.
        let given = |k: &str| {
            let n = stream_fn(k, st);
            let (ins, vals) = stream_inputs(k, st);
            if ins.is_empty() {
                return n;
            }
            let items: Vec<String> = ins
                .iter()
                .zip(vals)
                .map(|(i, v)| format!("{}: {}", pstr(&i.ident), pstr(v)))
                .collect();
            format!("pk.bound_hook({n}, {{{}}})", items.join(", "))
        };
        if st.custom {
            self.line(&format!("self._decode = {}", given("decode")), 2);
        } else if st.fixed {
            self.line(
                &format!(
                    "super().__init__({}, 0x{:x}, 0x{:x}, {}, {}, {}, {}, {}, \
                     {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, \
                     {})",
                    st.frame_bits,
                    st.pattern,
                    st.mask,
                    st.pattern_bits,
                    st.location,
                    st.max_errors,
                    st.aperture,
                    st.verify,
                    st.check,
                    st.invert_after,
                    pstr(&st.pcm),
                    pb(st.inverted),
                    st.invert_fails,
                    pb(st.invert_revert),
                    pb(st.invert_bits),
                    pb(st.invert_start),
                    pb(st.start_one),
                    pb(st.check_relock),
                    pb(st.check_within),
                    pstr(frames_given(&st.frames_given).2),
                    pstr(&st.key),
                    pstr(&st.inverter)
                ),
                2,
            );
        } else {
            self.line(
                &format!(
                    "super().__init__({}, {}, {}, {}, {}, {}, {}, {}, {}, \
                     {})",
                    st.flag_bits,
                    pb(st.flag_ones),
                    st.max_bits,
                    pstr(&st.pcm),
                    pb(st.inverted),
                    pb(st.invert_bits),
                    pb(st.invert_start),
                    pb(st.start_one),
                    pstr(long_frames(&st.frame_too_long).2),
                    pstr(&st.key)
                ),
                2,
            );
        }
        if !st.inverter.is_empty() {
            self.line(&format!("self.invert = {}", given("invert")), 2);
        }
        if let (Some(fm), Some(fd)) = (st.feeder, feeder) {
            let args: Vec<String> = stream_functions(&fm, recs)
                .expect("the parser refuses loops")
                .iter()
                .map(|(k, x)| {
                    let p = stream_fn(k, x.get(recs));
                    format!("{p}={p}")
                })
                .collect();
            self.line(
                &format!("self._feeder = {}({})", fd.ident, args.join(", ")),
                2,
            );
        }
        if !(st.custom || feeder.is_some()) {
            return;
        }
        self.blank();
        self.line("def push(self, data) -> list:", 1);
        let raises = stream_push_raises(st, feeder.is_some());
        let returns = if st.custom {
            format!(
                "The pieces of the bytes that ``{}`` decodes from them.",
                st.decoder
            )
        } else {
            format!(
                "The bytes of each frame they complete, each a ``{}`` packet.",
                st.container
            )
        };
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Takes the next bytes of stream ``{}``.",
                    st.key
                ),
                params: &[(
                    "data",
                    "The stream's next bytes, in the order they arrive.",
                )],
                returns: Some(&returns),
                raises: &[("pk.PacketError", &raises)],
                ..Doc::default()
            },
        );
        let ins = if feeder.is_some() {
            "self._feeder.push(data)"
        } else {
            "[data]"
        };
        if st.custom {
            self.line(
                &format!(
                    "return [y for y in (pk.decoded(self._decode(x), {}, {}) \
                     for x in {ins}) if y]",
                    pstr(&st.key),
                    pstr(&st.decoder)
                ),
                2,
            );
        } else {
            // super() with no arguments finds the wrong object inside a
            // comprehension before Python 3.12, so take the method first.
            self.line("push = super().push", 2);
            self.line(
                &format!("return [f for x in {ins} for f in push(x)]"),
                2,
            );
        }
        if let Some(fd) = feeder {
            self.blank();
            self.line("@property", 1);
            self.line(&format!("def feeder(self) -> \"{}\":", fd.ident), 1);
            self.doc(
                2,
                Doc {
                    summary: &format!(
                        "Gives stream ``{}``, which this one's input comes \
                         from, as this one holds it.",
                        fd.key
                    ),
                    returns: Some("The stream."),
                    ..Doc::default()
                },
            );
            self.line("return self._feeder", 2);
        }
    }

    /// Writes a tuple of items, wrapped to fit 80 columns.
    ///
    /// # Arguments
    ///
    /// * `items` - The items, as Python's `repr` writes them.
    /// * `depth` - The indentation level of the tuple's brackets.
    fn wrapped(&mut self, items: &[String], depth: usize) {
        self.line("(", depth);
        let mut line = String::new();
        for x in items {
            let text = format!("{x}, ").replace(" ,", ",");
            if line.len() + text.len() + 4 * (depth + 1) > 80 {
                self.line(line.trim_end(), depth + 1);
                line.clear();
            }
            line += &text;
        }
        if !line.is_empty() {
            self.line(line.trim_end(), depth + 1);
        }
        self.line("),", depth);
    }

    /// Writes, at the start of a decoder, the failure that decoding a
    /// meta-command meets where it has an argument the program gives that
    /// no entry places but an IncludeCondition compares (undefined 171):
    /// the packet never holds its value. Decoding fails first, as the
    /// run-time codec's does, before an assignment's criterion or a
    /// derived packet would read it.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node decoded, or the root of the kind decoded.
    /// * `key`   - The node's key, named as the container in the error.
    /// * `depth` - The indentation of the statements.
    fn given_bindings(&mut self, n: &Shared<Node>, key: &str, depth: usize) {
        let cx = self.cx;
        if let Some((_, text)) =
            super::codec_plan::given_undecodable(n, cx.recs).first()
        {
            self.line(
                &format!(
                    "raise pk.PacketError(\"Undecodable\", {}, {})",
                    pstr(key),
                    pstr(text)
                ),
                depth,
            );
        }
    }

    /// Writes the statement raising NoAlgorithm unless each of some hooks is
    /// set.
    ///
    /// # Arguments
    ///
    /// * `hooks` - The hooks.
    /// * `depth` - The indentation level of the statement.
    fn need_hooks(&mut self, hooks: &[Shared<Hook>], depth: usize) {
        if hooks.is_empty() {
            return;
        }
        let names: String = hooks
            .iter()
            .map(|h| format!("{}, ", pstr(&h.get(self.cx.recs).ident)))
            .collect();
        self.line(
            &format!("pk.need_hooks(HOOKS, ({}))", names.trim_end()),
            depth,
        );
    }

    /// Writes `HOOKS`, the dictionary of the application's functions for the
    /// document's custom algorithms, with a comment naming each.
    fn hooks(&mut self) {
        self.blank();
        self.blank();
        self.line(
            "# The functions the application supplies for the document's \
             custom",
            0,
        );
        self.line(
            "# algorithms, by name: set them before decoding or encoding a \
             packet",
            0,
        );
        self.line("# that needs them, or it raises NoAlgorithm.", 0);
        for h in &self.cx.m.hooks {
            let h = h.get(self.cx.recs);
            let text =
                format!("{}: {}, {}", h.ident, h.name, hook_doc(&h.kind));
            for t in tcs_xtce_format::textwrap::wrap(&text, 76, "", "") {
                self.line(&format!("# {t}"), 0);
            }
        }
        self.line("HOOKS: dict = {}", 0);
    }

    /// Writes the Cvt class, the current value table the generated code
    /// keeps (`docs/cvt-design.rst`, "Values the generated codecs keep, and
    /// the following packet"): one attribute for each parameter whose last
    /// value a packet reads, starting with its initialValue. Nothing when
    /// no packet reads one.
    fn cvt(&mut self) {
        let m = self.cx.m;
        if m.kept.is_empty() {
            return;
        }
        self.blank();
        self.blank();
        self.line("class Cvt:", 0);
        for (i, d) in [
            "The current value table: the last value of each parameter that \
             a",
            "packet reads from one packet to the next, as a condition on a \
             value",
            "the packet leaves out (undefined 37) or a calibrator's previous",
            "value (ambiguous 23) reads it. A packet's ``commit`` records \
             its",
            "values, holding the packet's value objects themselves; decoding \
             and",
            "encoding read it through the functions ending in ``_with``.",
        ]
        .iter()
        .enumerate()
        {
            let q = if i == 0 { "\"\"\"" } else { "" };
            self.line(&format!("{q}{d}"), 1);
        }
        self.blank();
        self.line("Attributes:", 1);
        for k in &m.kept {
            let text = format!(
                "{}: The last value of ``{}``; None while the table has \
                 none.",
                k.ident, k.key
            );
            let lines = tcs_xtce_format::textwrap::wrap(&text, 68, "", "    ");
            for t in lines {
                self.line(&t, 2);
            }
        }
        self.line("\"\"\"", 1);
        self.blank();
        let slots: Vec<String> = m
            .kept
            .iter()
            .map(|k| format!("{},", pstr(&k.ident)))
            .collect();
        self.line(&format!("__slots__ = ({})", slots.join(" ")), 1);
        self.blank();
        self.line("def __init__(self) -> None:", 1);
        self.line(
            "\"\"\"Gives each parameter's initialValue, and None where it \
             has none.\"\"\"",
            2,
        );
        for k in &m.kept {
            let init = match &k.initial {
                Some(v) => start_value(&k.vtype, Some(v), false),
                None => "None".into(),
            };
            self.line(&format!("self.{} = {init}", k.ident), 2);
        }
    }

    /// Writes a packet's ``commit``, which records in the current value
    /// table the values of the packet that the table keeps, when there is
    /// a table; a value the packet leaves out leaves the table's as it is.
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
        self.line("def commit(self, cvt: Cvt) -> None:", 1);
        self.doc(
            2,
            Doc {
                summary: "Records in the current value table the values of \
                          the packet that it keeps, once the packet is \
                          accepted; a value the packet leaves out leaves the \
                          table's as it is.",
                params: &[("cvt", "The table.")],
                ..Doc::default()
            },
        );
        if fields.is_empty() {
            self.line("del cvt", 2);
        }
        for (name, lc, k) in fields {
            if self.cx.local(lc).optional {
                self.line(&format!("if self.{name} is not None:"), 2);
                self.line(&format!("cvt.{} = self.{name}", k.ident), 3);
            } else {
                self.line(&format!("cvt.{} = self.{name}", k.ident), 2);
            }
        }
    }

    /// Writes, for a packet or kind class that reads the current value
    /// table, its ``decode_prefix`` and, for a packet, its
    /// ``encode_into``, which take no table and so raise ``NeedsTable``,
    /// naming the functions ending in ``_with``.
    ///
    /// # Arguments
    ///
    /// * `reads`  - The values it reads from the table: nothing is written
    ///              when there are none.
    /// * `packet` - Whether it is a packet, not a kind.
    fn needs_table(&mut self, reads: &[&TableRead], packet: bool) {
        if reads.is_empty() {
            return;
        }
        let raises: &[(&str, &str)] = &[(
            "pk.PacketError",
            "``NeedsTable``, always: decode with ``decode_with`` or \
             ``decode_prefix_with``.",
        )];
        self.blank();
        if packet {
            self.line("@classmethod", 1);
            self.line("def decode_prefix(cls, data) -> tuple:", 1);
        } else {
            self.line("@staticmethod", 1);
            self.line("def decode_prefix(data) -> tuple:", 1);
        }
        self.doc(
            2,
            Doc {
                summary: "Refuses to decode without the current value \
                          table, which the packet reads.",
                params: &[("data", "The packet's bytes, and any after it.")],
                raises,
                ..Doc::default()
            },
        );
        let name = if packet { "cls.NAME" } else { "NAME" };
        self.line("del data", 2);
        self.line(&format!("pk.needs_table({name})"), 2);
        if !packet {
            return;
        }
        self.blank();
        self.line("def encode_into(self, w: pk.BitWriter) -> None:", 1);
        self.doc(
            2,
            Doc {
                summary: "Refuses to encode without the current value \
                          table, which the packet reads.",
                params: &[("w", "The writer.")],
                raises: &[(
                    "pk.PacketError",
                    "``NeedsTable``, always: encode with ``encode_with`` or \
                     ``encode_into_with``.",
                )],
                ..Doc::default()
            },
        );
        self.line("del w", 2);
        self.line("pk.needs_table(self.NAME)", 2);
    }

    /// Writes the local variables holding the values a codec reads from
    /// the current value table, each None while the table has none.
    ///
    /// # Arguments
    ///
    /// * `reads` - The values read.
    /// * `depth` - The indentation of the statements.
    fn table_vars(&mut self, reads: &[&TableRead], depth: usize) {
        let cx = self.cx;
        for tr in reads {
            let k = kept_of(cx.m, &tr.local);
            self.line(&format!("{} = cvt.{}", cx.v(&tr.local), k.ident), depth);
        }
    }

    /// Writes the AlarmMonitor class, the state of each parameter whose
    /// alarms depend on earlier samples.
    fn alarm_monitor(&mut self) {
        self.blank();
        self.blank();
        self.line("class AlarmMonitor:", 0);
        self.line(
            "\"\"\"The alarm state of each value whose alarms depend on \
             earlier",
            1,
        );
        self.line(
            "samples, one for each element of one in an array, which the \
             packets' ``monitor()`` reads and updates.\"\"\"",
            1,
        );
        self.blank();
        self.line("def __init__(self) -> None:", 1);
        let m = self.cx.m;
        for w in &m.monitored {
            let one = format!("pk.AlarmState({})", w.history);
            // One for each element of a value in an array.
            let v = if w.elements > 0 {
                format!("[{one} for _ in range({})]", w.elements)
            } else {
                one
            };
            self.line(&format!("self.{} = {v}  # {}", w.ident, w.key), 2);
        }
        if m.monitored.is_empty() {
            self.line("pass", 2);
        }
    }

    /// Writes the constant holding an integer or float type's
    /// NumberFormat, whose `format` shows the type's values.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, which has a format.
    fn number_format(&mut self, vt: &VType) {
        let Some(f) = &vt.format else { return };
        self.blank();
        self.blank();
        self.line(
            &format!(
                "# How values of type ``{}`` are shown as text: its \
                 ToString's",
                vt.key
            ),
            0,
        );
        self.line("# NumberFormat.", 0);
        self.line(&format!("{} = pk.NumberFormat(", ident(vt)), 0);
        for (field, v) in format_fields(f) {
            let v = match v {
                FormatValue::Named { name, .. } => pstr(name),
                FormatValue::Count(n) => n.to_string(),
                FormatValue::Most(Some(n)) => n.to_string(),
                FormatValue::Most(None) => "None".to_string(),
                FormatValue::Text(t) => pstr(t),
                FormatValue::Flag(true) => "True".to_string(),
                FormatValue::Flag(false) => "False".to_string(),
                FormatValue::Bits(n) => n.to_string(),
            };
            self.line(&format!("{field}={v},"), 1);
        }
        self.line(")", 0);
    }

    /// Writes the class of an enumeration, its labels and its describer.
    ///
    /// # Arguments
    ///
    /// * `vt` - The enumeration's type.
    fn enum_type(&mut self, vt: &VType) {
        let id = ident(vt);
        self.blank();
        self.blank();
        self.line(&format!("class {id}(enum.IntEnum):"), 0);
        self.line(&format!("\"\"\"Enumeration ``{}``.", vt.key), 1);
        self.blank();
        self.line(
            "Decoding keeps a value the enumeration does not list only with",
            1,
        );
        self.line("``--resolve-open unlisted-enum:accept`` (see", 1);
        self.line(":func:`tcsxtce.packet.enum_value`).\"\"\"", 1);
        self.blank();
        for lab in &vt.labels {
            self.line(&format!("{} = {}", lab.ident, lab.value), 1);
        }
        self.blank();
        self.line("@property", 1);
        self.line("def label(self) -> Optional[str]:", 1);
        self.line(
            "\"\"\"The label of this value, if the enumeration lists it.\"\"\"",
            2,
        );
        self.line(&format!("return pk.find_label(int(self), _LABELS_{id})"), 2);
        self.blank();
        self.line("@staticmethod", 1);
        self.line("def label_of(value: int) -> Optional[str]:", 1);
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Names a value of enumeration ``{}``.",
                    vt.key
                ),
                params: &[(
                    "value",
                    "The value, which needn't be a member: a value in a \
                     label's range, or one the enumeration doesn't list.",
                )],
                returns: Some(
                    "The value's label, or None if the enumeration doesn't \
                     list it.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            &format!("return pk.find_label(int(value), _LABELS_{id})"),
            2,
        );
        self.blank();
        self.blank();
        let labels: Vec<String> = vt
            .labels
            .iter()
            .map(|l| {
                format!("({}, {}, {})", pstr(&l.label), l.value, l.max_value)
            })
            .collect();
        self.line(&format!("_LABELS_{id} = ({},)", labels.join(", ")), 0);
        self.blank();
        self.blank();
        self.line(&format!("def _DESCRIBE_{id}(v) -> str:"), 0);
        self.line(&format!("return pk.describe_enum(v, _LABELS_{id})"), 1);
    }

    /// Writes the dataclass of an aggregate type.
    ///
    /// # Arguments
    ///
    /// * `vt` - The aggregate's type.
    fn aggregate_type(&mut self, vt: &VType) {
        let Encoding::Aggregate(e) = &vt.enc else {
            panic!("an aggregate without an AggregateEnc")
        };
        self.blank();
        self.blank();
        self.line("@dataclass(slots=True)", 0);
        self.line(&format!("class {}:", ident(vt)), 0);
        self.line(
            &format!(
                "\"\"\"Aggregate ``{}``; its members are encoded in this \
                 order.\"\"\"",
                vt.key
            ),
            1,
        );
        self.blank();
        // A member a copy is fixed at is no field of it. The type's own
        // initialValue gives each member's, the member's own where it
        // leaves one out.
        for (i, m) in e.members.iter().enumerate() {
            if m.fixed.is_some() {
                continue;
            }
            let own = match &vt.initial {
                Some(Lit::Aggregate(v)) => v.get(i).and_then(Option::as_ref),
                _ => m.initial.as_ref(),
            };
            // One a copy may lack, which an IncludeCondition holds.
            let (ty, init) = if m.optional {
                (format!("Optional[{}]", field_type(&m.vtype)), "None".into())
            } else {
                (field_type(&m.vtype), default(&m.vtype, own, false))
            };
            self.line(&format!("{}: {ty} = {init}", m.ident), 1);
            self.line(
                &format!(
                    "\"\"\"{}\"\"\"",
                    field_comment(&m.name, "``", &m.vtype, m.optional)
                ),
                1,
            );
        }
        let fields: Vec<(String, VType, bool)> = e
            .members
            .iter()
            .filter(|m| m.fixed.is_none())
            .map(|m| (m.ident.clone(), (*m.vtype).clone(), m.optional))
            .collect();
        self.scan(ident(vt), &vt.key, Some("field"), &fields);
    }

    /// Writes the statements decoding entries with BitReader `r`; each value
    /// is read into `v<id>`.
    ///
    /// # Arguments
    ///
    /// * `items`  - The entries.
    /// * `depth`  - The statements' indentation level.
    /// * `where_` - The qualified name of the container, which errors name.
    /// * `nested` - Whether the entries are inside a conditional include,
    ///              whose values were already set to None.
    fn read_items(
        &mut self,
        items: &'m [Item],
        depth: usize,
        where_: &str,
        nested: bool,
    ) {
        let recs = self.cx.recs;
        let at = At {
            depth,
            where_,
            nested,
        };
        walk_read(self, recs, items, &at);
    }

    /// Writes the statements encoding entries with BitWriter `w`.
    ///
    /// # Arguments
    ///
    /// * `n`      - The packet being encoded.
    /// * `items`  - The entries.
    /// * `depth`  - The statements' indentation level.
    /// * `where_` - The qualified name of the container, which errors name.
    /// * `names`  - The name of each Local's field in the packet.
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
        let mut w = PythonWrite {
            e: self,
            n,
            names,
            copied: HashMap::new(),
        };
        walk_write(&mut w, n, recs, items, &at);
    }

    /// Writes the statements encoding one value.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value.
    /// * `f`     - The name of the field, as a Python string literal, that
    ///             errors name.
    /// * `r`     - Gives the expression for the value that a size, count or
    ///             offset uses, and through `place` for a Local.
    /// * `depth` - The statements' indentation level.
    fn write_value(
        &mut self,
        vt: &VType,
        x: &str,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) {
        if lsb_bytes(vt) {
            self.line("w.set_lsb(True)", depth);
            self.write_bytes(vt, x, f, r, depth);
            self.line("w.set_lsb(False)", depth);
        } else {
            self.write_bytes(vt, x, f, r, depth);
        }
    }

    /// Writes `write_value`'s statements, in the writer's usual bit order.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value.
    /// * `f`     - The name of the field, as a Python string literal, that
    ///             errors name.
    /// * `r`     - Gives the expression for the value that a size, count or
    ///             offset uses, and through `place` for a Local.
    /// * `depth` - The statements' indentation level.
    fn write_bytes(
        &mut self,
        vt: &VType,
        x: &str,
        f: &str,
        r: Ref<'_>,
        depth: usize,
    ) {
        let cx = self.cx;
        match &vt.enc {
            Encoding::Aggregate(e) => {
                // A member encoding fills in is in _s<n>_<member>, n the
                // aggregate's place among those written.
                self.aggs += 1;
                let k = self.aggs;
                let fill = |m: &str| {
                    e.members.iter().any(|x| x.ident == m && x.fill.is_some())
                };
                let size = |d: &DynSize| match &d.member {
                    // A member of an aggregate enclosing this one's.
                    Some(_) if d.up > 0 => r.call(&outward(d)),
                    Some(m) if fill(m) => format!("_s{k}_{m}"),
                    Some(m) if !m.is_empty() => format!("{x}.{m}"),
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
                for m in &e.members {
                    let mut v = format!("{x}.{}", m.ident);
                    if let Some(fl) = &m.fill {
                        // Left out, it is filled in from its array's
                        // length, as Yamcs does.
                        let s = format!("_s{k}_{}", m.ident);
                        let mut len = format!("len({x}.{})", fl.array);
                        if fl.size.positive {
                            len = format!("pk.positive({len}, {f})");
                        }
                        self.line(&format!("{s} = {v}"), depth);
                        self.line(&format!("if {s} is None:"), depth);
                        self.line(
                            &format!(
                                "{s} = pk.size_source({len}, {}, {f})",
                                size_args(Lang::Python, &fl.size)
                            ),
                            depth + 1,
                        );
                        v = s;
                    }
                    let cx = self.cx;
                    self.cx = cx.into_member(&m.ident);
                    self.write_value(&m.vtype, &v, f, inner, depth);
                    self.cx = cx;
                }
            }
            Encoding::Array(e) => {
                // Loop variables are numbered by depth: an aggregate
                // element may hold another array.
                let (i, el) = (format!("_i{depth}"), format!("_e{depth}"));
                let n = self.cx.count(e, r, f);
                // Copies that encoding writes one value into
                // (repeat-encode:same-value) are given that one.
                let each = if e.same {
                    self.line(&format!("pk.check_size({x}, 1, {f})"), depth);
                    format!("{x} * ({n})")
                } else {
                    self.line(&format!("pk.check_size({x}, {n}, {f})"), depth);
                    x.to_string()
                };
                self.line(
                    &format!("for {i}, {el} in enumerate({each}):"),
                    depth,
                );
                if !matches!(e.gap, Count::Int(0)) {
                    self.line(&format!("if {i}:"), depth + 1);
                    self.line(
                        &format!(
                            "w.skip({}, {f})",
                            self.cx.amount(&Amount::count(&e.gap), r, f, true)
                        ),
                        depth + 2,
                    );
                }
                let cx = self.cx;
                let (each, rest) = cx.elements(&i, &format!("len({x})"));
                for (j, (cond, ecx)) in each.iter().enumerate() {
                    let open = if j == 0 { "if" } else { "elif" };
                    self.line(&format!("{open} {cond}:"), depth + 1);
                    self.cx = *ecx;
                    self.write_value(&e.elem, &el, f, r, depth + 2);
                }
                self.cx = rest;
                if each.is_empty() {
                    self.write_value(&e.elem, &el, f, r, depth + 1);
                } else {
                    self.line("else:", depth + 1);
                    self.write_value(&e.elem, &el, f, r, depth + 2);
                }
                self.cx = cx;
            }
            Encoding::Binary(e) if e.dyn_bits => {
                // A size in bits, held right-aligned in the bytes that
                // hold its bits, occupying only its bits where it isn't
                // whole bytes (incomplete 6).
                let d = e.dyn_.as_ref().expect("a size in bits").in_bits();
                self.line(
                    &format!("_bits = {}", self.cx.size(&d, r, f)),
                    depth,
                );
                self.line(
                    &format!("pk.check_size({x}, (_bits + 7) // 8, {f})"),
                    depth,
                );
                self.line(
                    &format!("pk.write_binary_bits(w, {x}, _bits, {f})"),
                    depth,
                );
                self.line(&format!("w.check_binary_layout(_bits, {f})"), depth);
            }
            Encoding::Binary(e) if e.dyn_.is_some() => {
                let d = e.dyn_.as_ref().expect("checked");
                let data = if vt.kind == "string" {
                    format!("{x}.encode()")
                } else {
                    x.to_string()
                };
                self.line(
                    &format!(
                        "pk.check_size({data}, {}, {f})",
                        self.cx.size(d, r, f)
                    ),
                    depth,
                );
                self.line(&format!("w.bytes({data})"), depth);
            }
            _ => {
                if let Some((ok, kind)) = refusal(vt, x, true, cx.m) {
                    self.line(&format!("if not ({ok}):"), depth);
                    self.line(
                        &format!("raise pk.PacketError(\"{kind}\", {f})"),
                        depth + 1,
                    );
                }
                let stmt = cx.write_stmt(vt, x, f, r);
                self.line(&stmt, depth);
                // The rest of the last byte of binary data that isn't
                // whole bytes, where it is padded (incomplete 6):
                // zeros.
                if let Encoding::Binary(e) = &vt.enc {
                    if e.partial() && e.pad > 0 {
                        self.line(&format!("w.zeros({})", e.pad), depth);
                    }
                }
            }
        }
    }

    /// Writes the statements padding to the end of a container with a size;
    /// they raise BadSize if the container's entries go past it, unless the
    /// size is only the least it takes (`size-overrun:entries-win`). Those
    /// of a container laid over others only check the size, padding
    /// nothing (incomplete 41).
    ///
    /// # Arguments
    ///
    /// * `it`    - The Fill.
    /// * `rw`    - `r` when decoding, `w` when encoding.
    /// * `r`     - Gives the expression for the value that a size, count or
    ///             offset uses, and through `place` for a Local.
    /// * `depth` - The statements' indentation level.
    fn fill(&mut self, it: &Fill, rw: &str, r: Ref<'_>, depth: usize) {
        let f = pstr(&it.container);
        let n = self.cx.amount(&Amount::count(&it.size), r, &f, false);
        self.line(&format!("e = {} + {n}", mark(it.start)), depth);
        let step = if rw == "r" {
            format!("r.pad(e - r.pos, {f})")
        } else {
            "w.zeros(e - w.pos)".to_string()
        };
        if it.fit == Fit::Floor {
            // The size is only the least the container takes
            // (size-overrun:entries-win): pad only up to it.
            self.line(&format!("if {rw}.pos < e:"), depth);
            self.line(&step, depth + 1);
        } else {
            self.line(&format!("if {rw}.pos > e:"), depth);
            self.line(
                &format!("raise pk.PacketError(\"BadSize\", {f})"),
                depth + 1,
            );
            if it.fit.pads() {
                self.line(&step, depth);
            }
        }
    }

    /// Writes the statement raising Mismatch unless an included container's
    /// criteria hold.
    ///
    /// # Arguments
    ///
    /// * `it`    - The Require.
    /// * `place` - Gives the expression for a Local.
    /// * `depth` - The statement's indentation level.
    fn require(&mut self, it: &Require, place: Place<'_>, depth: usize) {
        let t: Vec<String> =
            it.criteria.iter().map(|t| self.cx.term(t, place)).collect();
        self.line(&format!("if not ({}):", and(&t)), depth);
        self.line(
            &format!(
                "raise pk.PacketError(\"Mismatch\", {}, {})",
                pstr(&it.container),
                pstr(&it.text)
            ),
            depth + 1,
        );
    }

    /// Writes the statements raising Mismatch unless each of some criteria
    /// holds.
    ///
    /// # Arguments
    ///
    /// * `terms`     - The criteria.
    /// * `container` - The container whose they are, for the error.
    /// * `place`     - Gives the expression for a Local.
    /// * `depth`     - The statements' indentation level.
    fn mismatch(
        &mut self,
        terms: &[Term],
        container: &str,
        place: Place<'_>,
        depth: usize,
    ) {
        for c in terms {
            let t = self.cx.term(c, place);
            self.line(&format!("if not ({t}):"), depth);
            self.line(
                &format!(
                    "raise pk.PacketError(\"Mismatch\", {}, {})",
                    pstr(container),
                    pstr(&c.text(self.cx.recs))
                ),
                depth + 1,
            );
        }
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
                    "k{0} = w.read_back(l{0}, {1}, {2})",
                    l.id,
                    l.vt().enc.bits(),
                    pb(le(l.vt()))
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

    /// Writes the statements checking the checksums when decoding ends.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `depth` - The statements' indentation level.
    fn finish(&mut self, n: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        for c in &n.get(recs).checks {
            self.verify(c.get(recs), depth);
        }
    }

    /// Writes the statement raising BadChecksum unless a check holds.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `depth` - The statement's indentation level.
    fn verify(&mut self, c: &Check, depth: usize) {
        let lc = self.cx.local(&c.local);
        // Only if the field is there, when it may be absent: `p<id>` is
        // then None until it is read.
        let depth = if guarded(c, self.cx.recs) {
            self.line(&format!("if p{} is not None:", lc.id), depth);
            depth + 1
        } else {
            depth
        };
        let f = pstr(&lc.name);
        let (start, end) = self.cx.region(c, "r");
        let mask = checksum_mask(lc.vt());
        let cx = self.cx;
        let place = |l: &Shared<Local>| cx.v(l);
        let skip = cx.skip_arg(c, "r");
        self.line(
            &format!(
                "if r.checksum({}, {start}, {end}, {f}{skip}) & 0x{mask} \
                 != v{}:",
                cx.check_spec(c, &place),
                lc.id
            ),
            depth,
        );
        self.line(
            &format!("raise pk.PacketError(\"BadChecksum\", {f})"),
            depth + 1,
        );
    }

    /// Writes the statement writing a check's value into its field, unless
    /// it is computed elsewhere: before a transform when it has a `stop`,
    /// and otherwise where the packet or container ends.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `depth` - The statement's indentation level.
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
        let (start, end) = self.cx.region(c, "w");
        // A field split into segments: each gets its bits of the value.
        for p in &c.parts {
            self.line(
                &format!(
                    "w.patch_checksum_part({}, {start}, {end}, m{}, {}, {}, \
                     {}, {}, {})",
                    pspec(&c.spec, self.cx.recs),
                    p.mark,
                    p.bits,
                    p.shift,
                    p.total,
                    pb(le(lc.vt())),
                    pstr(&lc.name)
                ),
                depth,
            );
        }
        if !c.parts.is_empty() {
            return;
        }
        // Only if the field is there, when it may be absent: `l<id>` is
        // then None until it is written.
        let depth = if guarded(c, self.cx.recs) {
            self.line(&format!("if l{} is not None:", lc.id), depth);
            depth + 1
        } else {
            depth
        };
        self.line(
            &format!(
                "w.patch_checksum({}, {start}, {end}, l{}, {}, {}, {}{})",
                self.cx.check_spec(c, place),
                lc.id,
                lc.vt().enc.bits(),
                pb(le(lc.vt())),
                pstr(&lc.name),
                self.cx.skip_arg(c, "w")
            ),
            depth,
        );
    }

    /// Writes the statement writing a late check's value (see model.Check)
    /// into its transformed data, which it transforms again.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `depth` - The statement's indentation level.
    fn late_patch(&mut self, c: &Check, depth: usize) {
        let recs = self.cx.recs;
        let lc = self.cx.local(&c.local);
        let (start, end) = self.cx.region(c, "w");
        let t = c.late.expect("a late check").get(recs);
        let s = t.start;
        // Only if the field is there, when it may be absent: `l<id>` is
        // then None until it is written.
        let depth = if guarded(c, recs) {
            self.line(&format!("if l{} is not None:", lc.id), depth);
            depth + 1
        } else {
            depth
        };
        self.line(
            &format!(
                "w.patch_transformed_checksum({}, {start}, {end}, _p{s}, l{} \
                 - _t{s}, {}, {}, _t{s}, {}, {}, {}, {})",
                pspec(&c.spec, recs),
                lc.id,
                lc.vt().enc.bits(),
                pb(le(lc.vt())),
                transform_hook(t.encode.as_ref(), recs),
                py_opt(t.raw),
                t.out_cap,
                pstr(&lc.name)
            ),
            depth,
        );
    }

    /// Writes the statements that put the part of each argument a packet
    /// holds, decoded into `v<id>`, into the whole argument its field
    /// holds (see [`tcsxtce_parse::model::WholeArgument`]), leaving the
    /// whole in `v<id>`: the elements the packet doesn't hold are those
    /// the field starts with, or each element type's starting value where
    /// the argument has none. An absent optional one stays `None`.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `depth` - The indentation level.
    fn scatter(&mut self, n: &Node, depth: usize) {
        for (_, lc) in &n.fields {
            let l = self.cx.local(lc);
            let Some(w) = &l.whole else {
                continue;
            };
            let v = self.cx.v(lc);
            let mut d = depth;
            if l.optional {
                self.line(&format!("if {v} is not None:"), d);
                d += 1;
            }
            self.line(&format!("whole = {}", whole_start(w)), d);
            self.line(
                &format!("for i, e in zip({}, {v}):", index_tuple(&w.at)),
                d,
            );
            self.line("whole[i] = e", d + 1);
            self.line(&format!("{v} = whole"), d);
        }
    }

    /// Gives the expression building a packet from its decoded values.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Returns
    ///
    /// The constructor call.
    fn construct(&self, n: &Node) -> String {
        let mut fields: Vec<String> = n
            .fields
            .iter()
            .map(|(name, lc)| format!("{name}={}", self.cx.v(lc)))
            .collect();
        let raws = record_raws(n, self.cx.recs);
        if !raws.is_empty() {
            let kept: Vec<String> = raws
                .iter()
                .map(|r| {
                    let x = py_raw_var(r, &self.cx);
                    // An absent value's raw value was never read.
                    let x = if self.cx.local(&r.local).optional {
                        format!(
                            "({x} if {} is not None else {})",
                            self.cx.v(&r.local),
                            default(&r.vt, None, false)
                        )
                    } else {
                        x
                    };
                    format!("{}={x}", r.field)
                })
                .collect();
            fields.push(format!(
                "{}={}Raws({})",
                raws_field(n),
                n.ident,
                kept.join(", ")
            ));
        }
        format!("{}({})", n.ident, fields.join(", "))
    }

    /// Writes the dataclass of the raw values a packet's record keeps,
    /// `<packet>Raws`.
    ///
    /// # Arguments
    ///
    /// * `n`    - The packet.
    /// * `raws` - The raw values.
    fn raws_class(&mut self, n: &Node, raws: &[RecordRaw]) {
        let cx = self.cx;
        self.blank();
        self.blank();
        self.line("@dataclass(slots=True)", 0);
        self.line(&format!("class {}Raws:", n.ident), 0);
        self.line(
            &format!(
                "\"\"\"The raw values of a decoded ``{}`` packet that its",
                n.key
            ),
            1,
        );
        self.line("alarm and validity conditions compare.\"\"\"", 1);
        self.blank();
        for r in raws {
            self.line(
                &format!(
                    "{}: {} = {}",
                    r.field,
                    field_type(&r.vt),
                    default(&r.vt, None, false)
                ),
                1,
            );
            self.line(
                &format!(
                    "\"\"\"The raw value of ``{}``.\"\"\"",
                    raw_what(cx.local(&r.local), &r.path)
                ),
                1,
            );
        }
    }

    /// Binds the raw values that some criteria or algorithms of a
    /// packet's record read to the names they read them from.
    ///
    /// # Arguments
    ///
    /// * `raws`  - Those read.
    /// * `name`  - The name of the record's field holding them.
    /// * `depth` - The indentation level.
    /// * `ret`   - Whether to return None from the method when the record
    ///             has none; otherwise each name is bound to None then.
    fn bind_raws(
        &mut self,
        raws: &[&RecordRaw],
        name: &str,
        depth: usize,
        ret: bool,
    ) {
        if raws.is_empty() {
            return;
        }
        self.line(&format!("kept = self.{name}"), depth);
        if ret {
            self.line("if kept is None:", depth);
            self.line("return None", depth + 1);
        }
        let at = |f: &str| {
            if ret {
                format!("kept.{f}")
            } else {
                format!("None if kept is None else kept.{f}")
            }
        };
        // A member's or element's are in `raws<id>`, by their numbers.
        let mut members: Vec<(i64, Vec<String>)> = Vec::new();
        for r in raws {
            let id = self.cx.local(&r.local).id;
            match r.member {
                None => {
                    self.line(&format!("raw{id} = {}", at(&r.field)), depth)
                }
                Some(k) => {
                    let x = format!("{k}: {}", at(&r.field));
                    match members.iter_mut().find(|m| m.0 == id) {
                        Some(m) => m.1.push(x),
                        None => members.push((id, vec![x])),
                    }
                }
            }
        }
        for (id, xs) in members {
            self.line(&format!("raws{id} = {{{}}}", xs.join(", ")), depth);
        }
    }

    /// Writes the dataclass of a packet, with its codec and its alarm,
    /// algorithm and describe methods.
    ///
    /// # Arguments
    ///
    /// * `ns` - The packet's container or meta-command.
    fn node(&mut self, ns: &Shared<Node>) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let what = if n.kind == "tm" {
            "Sequence container"
        } else {
            "Meta-command"
        };
        self.blank();
        self.blank();
        let raws = record_raws(n, recs);
        let raws_name = raws_field(n);
        if !raws.is_empty() {
            self.raws_class(n, &raws);
            self.blank();
            self.blank();
        }
        self.line("@dataclass(slots=True)", 0);
        self.line(&format!("class {}(pk.Packet):", n.ident), 0);
        self.line(&format!("\"\"\"{what} ``{}``.", n.key), 1);
        let fixed = n.fixed.0.iter().map(|(lc, v)| (cx.local(lc), v));
        if let Some(text) = super::common::fixed_by_inheritance(fixed, "``") {
            self.blank();
            self.line(&text, 1);
        }
        for (lc, (c, _)) in &n.derived.0 {
            self.blank();
            self.line(
                &format!(
                    "``{}`` gives the size of ``{}``: computed from its \
                     length when encoding.",
                    cx.local(lc).name,
                    cx.local(c).name
                ),
                1,
            );
        }
        for note in notes(n, recs) {
            self.blank();
            for text in tcs_xtce_format::textwrap::wrap(&note, 72, "", "") {
                self.line(&text, 1);
            }
        }
        self.line("\"\"\"", 1);
        self.blank();
        self.line(&format!("NAME: ClassVar[str] = {}", pstr(&n.key)), 1);
        self.line(&format!("MAX_BYTES: ClassVar[int] = {}", n.max_bytes), 1);
        if ignores_trailing(cx.m) {
            self.line("IGNORE_TRAILING: ClassVar[bool] = True", 1);
        }
        if !n.fields.is_empty() {
            self.blank();
        }
        for (name, lc) in &n.fields {
            let l = cx.local(lc);
            let vt = l.field_vt();
            if l.optional {
                self.line(
                    &format!("{name}: Optional[{}] = None", field_type(vt)),
                    1,
                );
            } else {
                self.line(
                    &format!(
                        "{name}: {} = {}",
                        field_type(vt),
                        default(vt, l.field_initial(), l.zero_fill)
                    ),
                    1,
                );
            }
            self.line(
                &format!(
                    "\"\"\"{}\"\"\"",
                    field_comment(&l.key, "``", vt, l.optional)
                ),
                1,
            );
        }
        if !raws.is_empty() {
            self.line(
                &format!("{raws_name}: Optional[{}Raws] = None", n.ident),
                1,
            );
            self.line(
                "\"\"\"The raw values its alarm and validity conditions \
                 compare, kept",
                1,
            );
            self.line(
                "when it is decoded: None when the application made it, \
                 which leaves",
                1,
            );
            self.line("those conditions without a result.\"\"\"", 1);
        }
        let reads = table_reads(cx.m, ns, false);
        self.commit(n);
        self.needs_table(&reads, true);
        self.blank();
        self.line("@classmethod", 1);
        let (name, param) = with_names(&reads, "decode_prefix");
        self.line(
            &format!(
                "def {name}(cls, data{param}) -> tuple[{}, int]:",
                n.ident
            ),
            1,
        );
        let summary = format!(
            "Decodes a ``{}`` packet that starts at the first byte of \
             ``data``.{}",
            n.key,
            with_words(&reads)
        );
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: with_params(
                    &reads,
                    &[
                        ("data", "The packet's bytes, and any after it."),
                        CVT_PARAM,
                    ],
                ),
                returns: Some("The packet and the number of bytes it takes."),
                raises: &[(
                    "pk.PacketError",
                    "The bytes aren't such a packet, or it can't be decoded; \
                     its ``kind`` says why.",
                )],
                ..Doc::default()
            },
        );
        self.table_vars(&reads, 2);
        self.need_hooks(&n.hooks, 2);
        self.given_bindings(ns, &n.key, 2);
        self.line("r = pk.BitReader(data)", 2);
        if check_unused(cx.m) {
            self.line("r.set_check_unused(True)", 2);
        }
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let chain = ns.chain(recs);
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
        self.scatter(n, 2);
        self.line(
            &format!("return {}, {}", self.construct(n), self.used(n)),
            2,
        );
        self.blank();
        let (name, param) = with_names(&reads, "encode_into");
        self.line(
            &format!("def {name}(self, w: pk.BitWriter{param}) -> None:"),
            1,
        );
        let summary = format!(
            "Encodes this ``{}`` packet with a writer, after what it has \
             written.{}",
            n.key,
            with_words(&reads)
        );
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: with_params(&reads, &[("w", "The writer."), CVT_PARAM]),
                raises: &[(
                    "pk.PacketError",
                    "A field's value can't be encoded; its ``kind`` says why.",
                )],
                ..Doc::default()
            },
        );
        let body = self.out.len();
        self.table_vars(&reads, 2);
        self.need_hooks(&n.hooks, 2);
        let names: HashMap<Shared<Local>, String> = n
            .fields
            .iter()
            .map(|(name, lc)| (*lc, name.clone()))
            .collect();
        for (lc, (c, d)) in &n.derived.0 {
            // Sizes and counts come from the lengths of what they size.
            let cname = cx.name(c);
            let mut sized = format!("len(self.{})", names[c]);
            if d.positive {
                sized = format!("pk.positive({sized}, {cname})");
            }
            let id = cx.local(lc).id;
            self.line(
                &format!(
                    "d{id} = pk.size_source({sized}, {}, {cname})",
                    size_args(Lang::Python, d)
                ),
                2,
            );
            let (lo, hi) = field_range(cx.local(lc).vt());
            self.line(&format!("if not {lo} <= d{id} <= {hi}:"), 2);
            self.line(
                &format!(
                    "raise pk.PacketError(\"OutOfRange\", {})",
                    cx.name(lc)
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
                                &cx.name(&lc),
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
            self.line(&format!("if len({x}) != {count}:"), 2);
            self.line(
                &format!("raise pk.PacketError(\"BadSize\", {})", pstr(name)),
                3,
            );
        }
        // An element of an array sized when it is sent that an assignment
        // gives a value must be there before a criterion reads it
        // (undefined 175).
        for (lc, at) in &n.assigned_elements {
            if let Some(name) = names.get(lc) {
                self.line(
                    &format!(
                        "pk.assigned_element(self.{name}, {at}, {})",
                        cx.name(lc)
                    ),
                    2,
                );
            }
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
        if let Some(c) = n.encode_missing {
            // A checksum field an algorithm takes as an input has no value
            // until the packet is written (--resolve-open
            // checksum-input:received): encoding raises Missing, naming
            // it, in place of the body.
            self.out.truncate(body);
            self.line(
                &format!(
                    "raise pk.PacketError(\"Missing\", {})",
                    pstr(&cx.local(&c).name)
                ),
                2,
            );
        }
        if self.out.len() == body {
            // A packet without entries, such as a meta-command without a
            // command container, writes nothing.
            self.line("pass", 2);
        }
        self.blank();
        // Under validity-effect:withhold (undefined 119) the algorithms,
        // the alarms and the other fields' ValidityConditions read a field
        // its condition withholds as absent.
        let hx = cx.holding(withholds(n, cx.recs), None);
        let invalid = |f: &str| format!("self._valid_{f}() is False");
        let hplace =
            |lc: &Shared<Local>| post_place(&hx, n, &place, lc, &invalid);
        self.cx = hx;
        self.alarms(n, &place);
        self.validity(n, &place);
        self.algorithms(n, &place, &hplace);
        self.cx = cx;
        self.describe(n);
        self.scan(&n.ident, &n.key, None, &self.scan_fields(n));
    }

    /// Gives a packet's fields as `scan` reads them: each one's name,
    /// type and whether it is optional.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Returns
    ///
    /// The fields, in the order describe writes them.
    fn scan_fields(&self, n: &Node) -> Vec<(String, VType, bool)> {
        n.fields
            .iter()
            .map(|(name, lc)| {
                let l = self.cx.local(lc);
                (name.clone(), (**l.field_vt()).clone(), l.optional)
            })
            .collect()
    }

    /// Writes a packet's or an aggregate's `_scan`, which reads it from
    /// the text its describe writes.
    ///
    /// # Arguments
    ///
    /// * `id`     - The class's name.
    /// * `key`    - The qualified name of its container, meta-command or
    ///              aggregate type.
    /// * `field`  - For an aggregate, the parameter naming the field it is
    ///              read for; `None` for a packet, which starts with its
    ///              name.
    /// * `fields` - Its fields, as `scan_fields` gives them.
    fn scan(
        &mut self,
        id: &str,
        key: &str,
        field: Option<&str>,
        fields: &[(String, VType, bool)],
    ) {
        self.blank();
        self.line("@classmethod", 1);
        let (sig, open, close) = match field {
            Some(f) => (
                format!("def _scan(cls, s: pk.Scanner, {f}: str) -> {id}:"),
                format!("s.lit(\"{{\", {f})"),
                format!("s.lit(\"}}\", {f})"),
            ),
            None => (
                format!("def _scan(cls, s: pk.Scanner) -> {id}:"),
                format!("s.lit({}, \"\")", pstr(&format!("{id}{{"))),
                "s.lit(\"}\", \"\")".to_string(),
            ),
        };
        self.line(&sig, 1);
        let mut params = vec![("s", "The scanner, at its text.")];
        if let Some(f) = field {
            params.push((f, "The field it is read for, for the error."));
        }
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Reads a ``{key}`` from the text describe writes; the \
                     raw values decoding keeps, which describe leaves out, \
                     are None."
                ),
                params: &params,
                returns: Some("The value."),
                raises: &[(
                    "pk.ScanError",
                    "Where the text is not exactly what describe writes.",
                )],
                ..Doc::default()
            },
        );
        self.line("v = cls()", 2);
        self.line(&open, 2);
        for (i, (name, vt, optional)) in fields.iter().enumerate() {
            let sep = if i > 0 { ", " } else { "" };
            self.line(
                &format!(
                    "s.lit({}, {})",
                    pstr(&format!("{sep}{name}=")),
                    pstr(name)
                ),
                2,
            );
            self.line(
                &format!("v.{name} = {}", scanner(vt, name, *optional)),
                2,
            );
        }
        self.line(&close, 2);
        self.line("return v", 2);
    }

    /// Writes a packet's `describe()`.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    fn describe(&mut self, n: &Node) {
        self.line("def describe(self) -> str:", 1);
        self.doc(
            2,
            Doc {
                summary: &format!("Describes this ``{}`` packet.", n.key),
                returns: Some(
                    "Its canonical text form, identical in every generated \
                     language.",
                ),
                ..Doc::default()
            },
        );
        if n.fields.is_empty() {
            self.line(
                &format!("return {}", pstr(&format!("{}{{}}", n.ident))),
                2,
            );
            return;
        }
        self.line(
            &format!(
                "return {} + \", \".join((",
                pstr(&format!("{}{{", n.ident))
            ),
            2,
        );
        for (name, lc) in &n.fields {
            let l = self.cx.local(lc);
            let func = describer(l.field_vt());
            let v = format!("self.{name}");
            let p = if l.optional {
                format!("pk.describe_optional({v}, {func})")
            } else if func.starts_with("lambda") {
                format!("({func})({v})")
            } else {
                format!("{func}({v})")
            };
            self.line(&format!("{} + {p},", pstr(&format!("{name}="))), 3);
        }
        self.line(")) + \"}\"", 2);
    }

    /// Writes `alarms()` and `monitor()`, which give the level of each
    /// value with an alarm, and the methods each of those calls.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `place` - Gives the expression for a Local as decoded; the
    ///             alarms read it as the context in `self.cx` withholds
    ///             it, but for the value whose alarm it is.
    fn alarms(&mut self, n: &'m Node, place: Place<'_>) {
        let cx = self.cx;
        let returns = format!(
            "(name, alarm level) for each value with an alarm, the name \
             with its indices, such as ``grid[2][5]``, and the level None \
             when the value is absent.  {}",
            alarms_return(cx.m)
        );
        self.line("def alarms(self) -> list:", 1);
        self.doc(
            2,
            Doc {
                summary: &alarms_summary(Lang::Python, &n.key),
                returns: Some(&returns),
                raises: &[("PacketError", ALARMS_FAIL_PY)],
                ..Doc::default()
            },
        );
        let calls: Vec<String> = n
            .alarms
            .iter()
            .map(|a| format!("self._alarm_{}(out)", a.name))
            .collect();
        self.judge_all(&calls);
        self.blank();
        self.line(
            "def monitor(self, m: AlarmMonitor, t: float = 0.0) -> list:",
            1,
        );
        self.doc(
            2,
            Doc {
                summary: &monitor_summary(Lang::Python, &n.key),
                params: &MONITOR_PARAMS,
                returns: Some(&returns),
                raises: &[("PacketError", MONITOR_FAILS_PY)],
                ..Doc::default()
            },
        );
        let calls: Vec<String> = n
            .alarms
            .iter()
            .map(|a| {
                if site_state(cx.m, a).is_some() {
                    format!("self._monitor_{}(m, t, out)", a.name)
                } else {
                    format!("self._alarm_{}(out)", a.name)
                }
            })
            .collect();
        self.judge_all(&calls);
        self.blank();
        let raws = record_raws(n, cx.recs);
        let rn = raws_field(n);
        let invalid = |f: &str| format!("self._valid_{f}() is False");
        for a in &n.alarms {
            let mut paths = Vec::new();
            a.raw_paths(cx.recs, &mut paths);
            let read = raws_read(&raws, &paths);
            let kept = (&read[..], rn.as_str());
            // A value's alarm reads the value itself as it is, which its
            // own ValidityCondition mutes rather than withholds.
            let sx = cx.holding(cx.held, Some(a.local));
            let splace =
                |lc: &Shared<Local>| post_place(&sx, n, place, lc, &invalid);
            self.cx = sx;
            self.site_walk(n, a, &splace, false);
            self.site_level(a, &splace, false, kept);
            if site_state(cx.m, a).is_some() {
                self.site_walk(n, a, &splace, true);
                self.site_level(a, &splace, true, kept);
            }
            self.cx = cx;
        }
    }

    /// Writes the body of `alarms()` or `monitor()`: each site's method
    /// called in turn, a value that can't be judged stopping none of the
    /// others, then the first such error raised, carrying the levels.
    ///
    /// # Arguments
    ///
    /// * `calls` - Each site's call, which adds its levels to `out` and
    ///             returns its error or None.
    fn judge_all(&mut self, calls: &[String]) {
        self.line("out: list = []", 2);
        if calls.is_empty() {
            self.line("return out", 2);
            return;
        }
        self.line("failed = None", 2);
        for call in calls {
            self.line(&format!("e = {call}"), 2);
            self.line("if failed is None:", 2);
            self.line("failed = e", 3);
        }
        self.line("if failed is not None:", 2);
        self.line("failed.levels = out", 3);
        self.line("raise failed", 3);
        self.line("return out", 2);
    }

    /// Writes the method that adds the alarms of one value with an alarm
    /// to a list: `_alarm_<site>`, or `_monitor_<site>`, which counts
    /// earlier samples.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `a`     - The value.
    /// * `place` - Gives the expression for a Local.
    /// * `live`  - Whether to write `_monitor_<site>`.
    fn site_walk(
        &mut self,
        n: &Node,
        a: &AlarmSite,
        place: Place<'_>,
        live: bool,
    ) {
        let cx = self.cx;
        let l = cx.local(&a.local);
        if live {
            self.line(
                &format!(
                    "def _monitor_{}(self, m: AlarmMonitor, t: float, out: \
                     list) -> pk.PacketError | None:",
                    a.name
                ),
                1,
            );
        } else {
            self.line(
                &format!(
                    "def _alarm_{}(self, out: list) -> pk.PacketError | None:",
                    a.name
                ),
                1,
            );
        }
        let summary =
            site_alarm_summary(Lang::Python, &a.pattern, &l.key, live);
        let out = ("out", "The list.");
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[2..] },
                returns: Some(MONITOR_SITE_RETURNS),
                ..Doc::default()
            },
        );
        self.line("failed = None", 2);
        match validity_of(n, a) {
            // A ValidityCondition that can't be evaluated leaves the value
            // with no level, as one that doesn't hold does, and is the
            // error.
            Some(v) => {
                self.line("try:", 2);
                self.line(
                    &format!("valid = self._valid_{v}() is not False"),
                    3,
                );
                self.line("except pk.PacketError as e:", 2);
                self.line("if e.kind != \"CriterionFailed\":", 3);
                self.line("raise", 4);
                self.line("valid = False", 3);
                self.line("failed = e", 3);
            }
            None => self.line("valid = True", 2),
        }
        let pat = pstr(&a.pattern);
        self.line(&format!("v0 = {}", place(&a.local)), 2);
        if l.optional {
            self.line("if v0 is None:", 2);
            if !a.in_array() {
                self.line(&format!("out.append(({pat}, None))"), 3);
            }
            self.line("return failed", 3);
        }
        let plan = site_plan(l.vt(), a);
        let mut depth = 2usize;
        let mut ix = "()".to_string();
        let mut k = "0".to_string();
        for step in &plan.steps {
            match *step {
                Walk::Member { d, member } => {
                    self.line(
                        &format!("v{} = v{d}.{}", d + 1, member.ident),
                        depth,
                    );
                }
                Walk::Elements {
                    d,
                    array,
                    sizes,
                    starts,
                    dims,
                    most,
                    ..
                } => {
                    let tuple = |v: &[u32]| {
                        let items: Vec<String> =
                            v.iter().map(u32::to_string).collect();
                        format!("({},)", items.join(", "))
                    };
                    self.line(
                        &format!("for i{d}, v{} in enumerate(v{d}):", d + 1),
                        depth,
                    );
                    depth += 1;
                    self.line(
                        &format!(
                            "ix{d} = pk.alarm_index(i{d}, len(v{d}), {}, {})",
                            tuple(&sizes[..dims]),
                            tuple(&starts[..dims])
                        ),
                        depth,
                    );
                    if array.column_major {
                        // The dimensions are listed last first.
                        self.line(&format!("ix{d} = ix{d}[::-1]"), depth);
                    }
                    ix = if ix == "()" {
                        format!("ix{d}")
                    } else {
                        format!("{ix} + ix{d}")
                    };
                    k = format!("({k}) * {most} + i{d}");
                }
            }
        }
        let d = plan.last;
        let x = format!("v{d}");
        let call = if live {
            let w = site_state(cx.m, a).expect("a monitored value");
            let s = if a.in_array() {
                format!("m.{}[{k}]", w.ident)
            } else {
                format!("m.{}", w.ident)
            };
            format!("self._watch_{}({x}, {s}, t)", a.name)
        } else {
            format!("self._level_{}({x})", a.name)
        };
        let name = if a.in_array() {
            format!("pk.alarm_name({pat}, {ix})")
        } else {
            pat
        };
        // One that can't be judged has no level.
        self.line("try:", depth);
        self.line(&format!("lv = {call} if valid else None"), depth + 1);
        self.line("except pk.PacketError as e:", depth);
        self.line("if e.kind not in pk.UNJUDGED:", depth + 1);
        self.line("raise", depth + 2);
        self.line("lv = None", depth + 1);
        self.line("if failed is None:", depth + 1);
        self.line("failed = e", depth + 2);
        self.line(&format!("out.append(({name}, lv))"), depth);
        self.line("return failed", 2);
        self.blank();
    }

    /// Writes the method that gives the level one value's alarm gives
    /// it: `_level_<site>` on this sample alone, or `_watch_<site>`,
    /// counting the earlier samples its state keeps.
    ///
    /// # Arguments
    ///
    /// * `a`     - The value.
    /// * `place` - Gives the expression for a Local, for criteria.
    /// * `live`  - Whether to write `_watch_<site>`.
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
        let vt = site_plan(cx.local(&a.local).vt(), a).leaf;
        let kind = vt.kind.as_str();
        if live {
            self.line(
                &format!(
                    "def _watch_{}(self, x: Any, s: pk.AlarmState, t: float) \
                     -> Optional[pk.AlarmLevel]:",
                    a.name
                ),
                1,
            );
        } else {
            self.line(
                &format!(
                    "def _level_{}(self, x: Any) -> Optional[pk.AlarmLevel]:",
                    a.name
                ),
                1,
            );
        }
        let summary = site_level_summary(Lang::Python, &a.pattern, live);
        let params = [
            ("x", "The value."),
            ("s", "Its state, read and updated."),
            MONITOR_PARAMS[1],
        ];
        let unmatched = unmatched_no_level(cx.m, &a.alarm);
        // Why the level may be None.
        let mut none = Vec::new();
        if live && a.alarm.waits() {
            none.push(
                "its change ranges have too few samples before this one to \
                 judge it (--resolve-open change-too-few:no-level) or it \
                 falls between the samples they judge \
                 (change-unjudged:no-level)",
            );
        }
        if unmatched {
            none.push(
                "none of its contexts hold (--resolve-open \
                 context-none-active:no-level)",
            );
        }
        if !raws.0.is_empty() {
            none.push("the packet's raw values weren't kept");
        }
        let returns = if none.is_empty() {
            "The level.".to_string()
        } else {
            format!("The level, or None when {}.", none.join(", or when "))
        };
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[..1] },
                returns: Some(&returns),
                ..Doc::default()
            },
        );
        self.bind_raws(raws.0, raws.1, 2, true);
        if live {
            self.line("mv = mc = 1", 2);
        }
        self.line("lv = 0", 2);
        let al = &a.alarm;
        if live && al.changes() {
            self.line("zero = False", 2);
        }
        if (live && al.waits()) || unmatched {
            self.line("wait = False", 2);
        }
        if live && al.carries() {
            self.line("carry = False", 2);
        }
        let mut depth = 2;
        for step in context_steps(al, unmatched) {
            let cond = |t: &[Term]| {
                let t: Vec<String> =
                    t.iter().map(|c| cx.term(c, place)).collect();
                and(&t)
            };
            match step {
                Step::If(t) => {
                    self.line(&format!("if {}:", cond(t)), depth);
                    depth += 1;
                }
                Step::ElseIf(t) => {
                    self.line(&format!("elif {}:", cond(t)), depth - 1)
                }
                Step::Else => self.line("else:", depth - 1),
                Step::End => depth -= 1,
                Step::Def(ad) => {
                    self.alarm_def(ad, kind, place, depth, live, &a.pattern)
                }
                Step::Off => {
                    if live {
                        self.line(
                            "mv, mc = 1, 1  # Disabled: no alarm is active.",
                            depth,
                        );
                    } else {
                        self.line(
                            "pass  # Disabled: no alarm is active.",
                            depth,
                        );
                    }
                }
                Step::Unmatched => {
                    self.line("# No context holds: no level.", depth);
                    self.line("wait = True", depth);
                }
            }
        }
        if live {
            if al.history() != 0 {
                self.line("s.push(pk.int_float(x), t)", 2);
            }
            if al.changes() {
                // A change that can't be judged: recorded, but not
                // counted.
                self.line("if zero:", 2);
                self.line(
                    &format!(
                        "raise pk.PacketError(\"PercentOfZero\", {})",
                        pstr(&a.pattern)
                    ),
                    3,
                );
            }
            if al.waits() || unmatched {
                // Recorded, but not counted.
                self.line("if wait:", 2);
                self.line("return None", 3);
            }
            if al.carries() {
                // Recorded, not counted, keeping the level last reported.
                self.line("if carry:", 2);
                self.line("return pk.AlarmLevel(s.level)", 3);
            }
            self.line("return pk.AlarmLevel(s.update(lv, mv, mc))", 2);
        } else {
            if unmatched {
                self.line("if wait:", 2);
                self.line("return None", 3);
            }
            self.line("return pk.AlarmLevel(lv)", 2);
        }
        self.blank();
    }

    /// Writes `validity()`: whether the ValidityCondition of each field
    /// that has one holds, and a method evaluating each.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `place` - Gives the expression for a Local.
    fn validity(&mut self, n: &Node, place: Place<'_>) {
        let cx = self.cx;
        let raws = record_raws(n, cx.recs);
        let rn = raws_field(n);
        self.line("def validity(self) -> list:", 1);
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Evaluates the ValidityCondition of each of this ``{}`` \
                     packet's fields that has one.",
                    n.key
                ),
                returns: Some(
                    "(field, validity) for each such field: whether its \
                     condition holds, None when the field or a value the \
                     condition reads is absent.",
                ),
                raises: &[("PacketError", CRITERIA_FAIL)],
                ..Doc::default()
            },
        );
        if n.validity.is_empty() {
            self.line("return []", 2);
        } else {
            self.line("return [", 2);
            for (name, _, _) in &n.validity {
                self.line(
                    &format!("({}, self._valid_{name}()),", pstr(name)),
                    3,
                );
            }
            self.line("]", 2);
        }
        self.blank();
        for (name, lc, terms) in &n.validity {
            self.line(
                &format!("def _valid_{name}(self) -> Optional[bool]:"),
                1,
            );
            self.doc(
                2,
                Doc {
                    summary: &format!(
                        "Evaluates the ValidityCondition of field ``{name}`` \
                         (``{}``).",
                        cx.local(lc).key
                    ),
                    returns: Some(
                        "Whether it holds, None when the field or a value it \
                         reads is absent.",
                    ),
                    raises: &[("PacketError", CRITERIA_FAIL)],
                    ..Doc::default()
                },
            );
            // Under validity-effect:withhold it reads the other fields
            // their conditions withhold as absent, and its own as it is.
            let ex = cx.holding(cx.held, Some(*lc));
            let invalid = |f: &str| format!("self._valid_{f}() is False");
            let ep = |x: &Shared<Local>| post_place(&ex, n, place, x, &invalid);
            let absent: Vec<String> =
                validity_inputs(lc, terms, cx.recs, &|x| ex.absent_able(x))
                    .iter()
                    .map(|x| format!("{} is None", ep(x)))
                    .collect();
            if !absent.is_empty() {
                self.line(&format!("if {}:", absent.join(" or ")), 2);
                self.line("return None", 3);
            }
            let mut paths = Vec::new();
            for t in terms {
                t.raw_paths(cx.recs, &mut paths);
            }
            self.bind_raws(&raws_read(&raws, &paths), &rn, 2, true);
            let t: Vec<String> =
                terms.iter().map(|c| ex.term(c, &ep)).collect();
            let cond = if t.is_empty() { "True".into() } else { and(&t) };
            self.line(&format!("return bool({cond})"), 2);
            self.blank();
        }
    }

    /// Writes `algorithms()`, the output of each MathAlgorithm the packet
    /// triggers.
    ///
    /// # Arguments
    ///
    /// * `n`    - The packet.
    /// * `base` - Gives the expression for a Local as decoded.
    /// * `held` - Gives it as an algorithm sees it: absent while a
    ///            withhold reading withholds it.
    fn algorithms(&mut self, n: &Node, base: Place<'_>, held: Place<'_>) {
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
        self.line("def algorithms(self) -> list:", 1);
        self.doc(
            2,
            Doc {
                summary: &algorithms_summary(Lang::Python, &n.key),
                returns: Some(
                    "(output, value) for each; the value is None when an \
                     input is absent or a custom algorithm's function isn't \
                     set or fails, and otherwise a float, or under \
                     --resolve-open algorithm-output:typed an int, an \
                     enumeration's label, a bool, or the PacketError, \
                     returned, not raised, of one that isn't a value of its \
                     parameter's type, or, under \
                     algorithm-output-value:raw, that its calibrator gives \
                     no value for.",
                ),
                raises: &[("PacketError", CRITERIA_FAIL)],
                ..Doc::default()
            },
        );
        // The raw values the algorithms read, which the record keeps only
        // for a packet decoded: one the program builds has none, and an
        // algorithm reading one is then absent.
        let raws = record_raws(n, recs);
        let mut paths = Vec::new();
        for alg in &n.algorithms {
            alg.raw_paths(recs, &mut paths);
        }
        let rn = raws_field(n);
        self.bind_raws(&raws_read(&raws, &paths), &rn, 2, false);
        self.line("return [", 2);
        for alg in &n.algorithms {
            let name = pstr(&alg.name);
            let mut skip: Vec<String> = skipped_by(n, alg, recs)
                .iter()
                .map(|f| format!("self._valid_{f}() is False"))
                .collect();
            let mut paths = Vec::new();
            alg.raw_paths(recs, &mut paths);
            if !paths.is_empty() {
                skip.push(format!("self.{rn} is None"));
            }
            if let Some(h) = &alg.hook {
                let h = h.get(recs);
                let mut x = format!(
                    "pk.algorithm_hook(HOOKS, {}, {}, {}, {})",
                    pstr(&h.ident),
                    cx.hook_inputs(h, &alg.inputs, place),
                    h.outputs,
                    alg.index
                );
                if !skip.is_empty() {
                    x = format!("(None if {} else {x})", skip.join(" or "));
                }
                let v = output(&plain, alg, &x, base);
                self.line(&format!("({name}, {v}),"), 3);
                continue;
            }
            let expr = alg.expr.as_ref().expect("a MathAlgorithm's expression");
            let mut value = cx.math_expr(expr, "x", &name, place);
            let mut absent: Vec<String> = inputs(expr, recs)
                .iter()
                .filter(|lc| cx.absent_able(lc))
                .map(|lc| format!("{} is None", place(lc)))
                .collect();
            absent.extend(skip);
            if !absent.is_empty() {
                value = format!("None if {} else {value}", absent.join(" or "));
            }
            let mut v = output(&plain, alg, &value, base);
            if cx.undefined_fails() {
                // An operation XTCE leaves undefined fails the output
                // (undefined 47).
                v = format!("pk.undefined_output(lambda: {v})");
            }
            self.line(&format!("({name}, {v}),"), 3);
        }
        self.line("]", 2);
        self.blank();
    }

    /// Writes the statement raising `lv` to a band's level if value `x`
    /// violates it.
    ///
    /// # Arguments
    ///
    /// * `b`     - The band.
    /// * `x`     - The expression for the value.
    /// * `depth` - The statement's indentation level.
    fn band(&mut self, b: &Band, x: &str, depth: usize) {
        let test = in_band(b, x);
        let test = if b.inside {
            test
        } else {
            format!("not {test}")
        };
        self.line(&format!("if {test}:"), depth);
        self.line(&format!("lv = max(lv, {})", b.level), depth + 1);
    }

    /// Writes the statements raising `lv` to the level that an alarm
    /// definition gives value `x`.
    ///
    /// # Arguments
    ///
    /// * `ad`      - The alarm definition.
    /// * `kind`    - The kind of value `x` is.
    /// * `place`   - Gives the expression for a Local.
    /// * `depth`   - The statements' indentation level.
    /// * `live`    - Whether to apply its change ranges (on AlarmState `s`,
    ///               at time `t`) and set `mv` and `mc` to its
    ///               minViolations and minConformance.
    /// * `field`   - The name of the value whose alarm it is, as its
    ///               levels are given, for errors.
    fn alarm_def(
        &mut self,
        ad: &'m AlarmDef,
        kind: &str,
        place: Place<'_>,
        depth: usize,
        live: bool,
        field: &str,
    ) {
        let start = self.out.len();
        for r in raises(ad, kind, live) {
            match r {
                Raise::Change(c) => {
                    let rule = c.rule();
                    let mut flags = Vec::new();
                    if rule.per_second {
                        flags.push("pk.CHANGE_PER_SECOND");
                    }
                    if rule.percent {
                        flags.push("pk.CHANGE_PERCENT");
                    }
                    match rule.percent_zero {
                        PercentZero::NoAlarm => {
                            flags.push("pk.CHANGE_ZERO_NO_ALARM")
                        }
                        PercentZero::Infinite => {
                            flags.push("pk.CHANGE_ZERO_INFINITE")
                        }
                        _ => {}
                    }
                    match rule.span_use {
                        SpanUse::PerSample => {
                            flags.push("pk.CHANGE_PER_SAMPLE")
                        }
                        SpanUse::Decimate => flags.push("pk.CHANGE_DECIMATE"),
                        _ => {}
                    }
                    let flags = if flags.is_empty() {
                        "0".to_string()
                    } else {
                        flags.join(" | ")
                    };
                    self.line(
                        &format!(
                            "got, d = s.change(pk.int_float(x), t, {}, \
                             {flags})",
                            rule.span
                        ),
                        depth,
                    );
                    // Recorded, but not counted: the error comes after
                    // the sample is recorded.
                    self.line("if got == pk.DELTA_PERCENT_OF_ZERO:", depth);
                    self.line("zero = True", depth + 1);
                    if c.no_level {
                        // Too few samples before it: no level, under
                        // change-too-few:no-level.
                        self.line("if got == pk.DELTA_WAIT:", depth);
                        self.line("wait = True", depth + 1);
                    }
                    // Between the samples judged: no level, or the last
                    // one, as change-unjudged says.
                    if c.unjudged_none || c.unjudged_carry {
                        self.line("if got == pk.DELTA_SKIP:", depth);
                        self.line(
                            if c.unjudged_none {
                                "wait = True"
                            } else {
                                "carry = True"
                            },
                            depth + 1,
                        );
                    }
                    self.line("if got == pk.DELTA_CHANGE:", depth);
                    if c.absolute {
                        // change-sign:absolute compares the change's size.
                        self.line("d = abs(d)", depth + 1);
                    }
                    for b in &c.bands {
                        self.band(b, "d", depth + 1);
                    }
                    if c.bands.is_empty() {
                        self.line("pass", depth + 1);
                    }
                }
                Raise::Persist(mv, mc) => {
                    self.line(&format!("mv, mc = {mv}, {mc}"), depth);
                }
                Raise::Band(b) => self.band(b, "x", depth),
                Raise::Labels(labels, default) => {
                    let labels: String = labels
                        .iter()
                        .map(|(lo, hi, lv)| format!("({lo}, {hi}, {lv}), "))
                        .collect();
                    self.line(
                        &format!(
                            "lv = max(lv, pk.enum_alarm(x, ({}), {default}))",
                            labels.trim_end()
                        ),
                        depth,
                    );
                }
                Raise::Patterns(patterns, default) => {
                    let mut pats = String::new();
                    for (dfa, lv) in patterns {
                        pats += &format!("({}, {lv}), ", self.dfa(dfa));
                    }
                    self.line(
                        &format!(
                            "lv = max(lv, pk.pattern_alarm(x, ({}), \
                             {default}))",
                            pats.trim_end()
                        ),
                        depth,
                    );
                }
                Raise::Custom(h, ins) => {
                    let h = h.get(self.cx.recs);
                    self.line(
                        &format!(
                            "lv = max(lv, pk.alarm_hook(HOOKS, {}, {}, {}, \
                             {}))",
                            pstr(&h.ident),
                            self.cx.hook_inputs(h, ins, place),
                            pstr(field),
                            pstr(&h.name)
                        ),
                        depth,
                    );
                }
                Raise::Condition(level, terms) => {
                    let t: Vec<String> =
                        terms.iter().map(|c| self.cx.term(c, place)).collect();
                    self.line(&format!("if {}:", and(&t)), depth);
                    self.line(&format!("lv = max(lv, {level})"), depth + 1);
                }
            }
        }
        if self.out.len() == start {
            self.line("pass", depth);
        }
    }

    /// Names the module constant holding a pattern's automaton, which
    /// `emit` writes at the end.
    ///
    /// # Arguments
    ///
    /// * `dfa` - The automaton.
    ///
    /// # Returns
    ///
    /// The constant's name.
    fn dfa(&mut self, dfa: &'m Dfa) -> String {
        if let Some((name, _)) =
            self.dfas.iter().find(|(_, d)| std::ptr::eq(*d, dfa))
        {
            return name.clone();
        }
        let name = format!("_DFA{}", self.dfas.len());
        self.dfas.push((name.clone(), dfa));
        name
    }

    /// Writes the class that decodes any concrete packet derived from a root
    /// container.
    ///
    /// # Arguments
    ///
    /// * `k` - The kind.
    fn kind(&mut self, k: &Kind) {
        let cx = self.cx;
        let recs = cx.recs;
        let root = k.root.get(recs);
        self.blank();
        self.blank();
        self.line(&format!("class {}(pk.PacketKind):", k.ident), 0);
        self.line(
            &format!(
                "\"\"\"Every concrete packet derived from ``{}``.\"\"\"",
                root.key
            ),
            1,
        );
        self.blank();
        self.line(&format!("NAME: ClassVar[str] = {}", pstr(&root.key)), 1);
        self.line(&format!("MAX_BYTES: ClassVar[int] = {}", k.max_bytes), 1);
        if ignores_trailing(cx.m) {
            self.line("IGNORE_TRAILING: ClassVar[bool] = True", 1);
        }
        let members: Vec<&str> = k
            .members
            .iter()
            .map(|m| m.get(recs).ident.as_str())
            .collect();
        let members = members.join(", ");
        self.line(&format!("MEMBERS: ClassVar[tuple] = ({members},)"), 1);
        let reads = table_reads(cx.m, &k.root, true);
        self.needs_table(&reads, false);
        self.blank();
        self.line("@staticmethod", 1);
        let (name, param) = with_names(&reads, "decode_prefix");
        self.line(
            &format!(
                "def {name}(data{param}) -> tuple[Union[{members}], int]:"
            ),
            1,
        );
        let summary = format!(
            "Decodes a packet derived from ``{}`` that starts at the first \
             byte of ``data``: reads the root's entries, then {}.{}",
            root.key,
            pick_words(cx.m),
            with_words(&reads)
        );
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: with_params(
                    &reads,
                    &[
                        ("data", "The packet's bytes, and any after it."),
                        CVT_PARAM,
                    ],
                ),
                returns: Some(
                    "The packet, an instance of the member that matched, and \
                     the number of bytes it takes.",
                ),
                raises: &[(
                    "pk.PacketError",
                    "``NoMatch`` if no member matches, or another ``kind`` \
                     if the packet can't be decoded.",
                )],
                ..Doc::default()
            },
        );
        self.table_vars(&reads, 2);
        self.need_hooks(&items_hooks(&root.items, recs), 2);
        self.given_bindings(&k.root, &root.key, 2);
        self.line("r = pk.BitReader(data)", 2);
        if check_unused(cx.m) {
            self.line("r.set_check_unused(True)", 2);
        }
        self.read_items(&root.items, 2, &root.key, false);
        self.dispatch(&k.root, 2);
    }

    /// Gives the expression for the bytes a decoded packet took.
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
            return format!("r.{f}({})", pstr(&n.key));
        }
        "r.used()".into()
    }
}

impl<'m> Dispatch<'m> for PythonEmitter<'m> {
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
        and(&t)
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
        (!t.is_empty()).then(|| and(&t))
    }

    fn open_if(&mut self, test: &str, depth: usize) {
        self.line(&format!("if {test}:"), depth);
    }

    fn open_scope(&mut self, depth: usize) -> usize {
        // Python's blocks don't end declarations.
        depth
    }

    fn close(&mut self, _depth: usize) {}

    fn save(&mut self, name: &str, depth: usize) {
        self.line(&format!("{name} = r.save()"), depth);
    }

    fn restore(&mut self, name: &str, depth: usize) {
        self.line(&format!("r.restore({name})"), depth);
    }

    fn declare_flag(&mut self, _name: &str, _depth: usize) {}

    fn set_flag(&mut self, name: &str, test: &str, _: bool, depth: usize) {
        self.line(&format!("{name} = bool({test})"), depth);
    }

    fn ambiguous_if_many(&mut self, n: &Node, flags: &[String], depth: usize) {
        self.line(&format!("if {} > 1:", flags.join(" + ")), depth);
        self.line(
            &format!("raise pk.PacketError(\"Ambiguous\", {})", pstr(&n.key)),
            depth + 1,
        );
    }

    fn declare_best(&mut self, n: usize, depth: usize) {
        self.line(&format!("best{n} = level{n} = 0"), depth);
        self.line(&format!("tie{n} = False"), depth);
    }

    fn note_best(&mut self, n: usize, level: usize, id: usize, depth: usize) {
        self.line(&format!("if level{n} < {level}:"), depth);
        self.line(
            &format!("best{n}, level{n}, tie{n} = {id}, {level}, False"),
            depth + 1,
        );
        self.line(&format!("elif level{n} == {level}:"), depth);
        self.line(&format!("tie{n} = True"), depth + 1);
    }

    fn ambiguous_if_tie(&mut self, n: &Node, index: usize, depth: usize) {
        self.line(&format!("if tie{index}:"), depth);
        self.line(
            &format!("raise pk.PacketError(\"Ambiguous\", {})", pstr(&n.key)),
            depth + 1,
        );
    }

    fn best_in(&self, n: usize, ids: &[usize]) -> String {
        let ids: Vec<String> = ids.iter().map(|i| format!("{i},")).collect();
        format!("best{n} in ({})", ids.join(" "))
    }

    fn own(&mut self, ns: &Shared<Node>, depth: usize) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let no_match =
            format!("raise pk.PacketError(\"NoMatch\", {})", pstr(&n.key));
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
            self.line(&format!("if not ({}):", and(&t)), depth);
            self.line(&no_match, depth + 1);
        }
        self.need_hooks(&checks_hooks(&n.checks, recs), depth);
        self.finish(ns, depth);
        for r in late_requires(ns, recs) {
            self.require(&r, &v_place, depth);
        }
        self.scatter(n, depth);
        self.line(
            &format!("return {}, {}", self.construct(n), self.used(n)),
            depth,
        );
    }
}

/// Writes the Python module of a mission's packet codecs.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `source`  - The name of the XTCE documents, for the notice at the top.
///
/// # Returns
///
/// The module's source, before it is wrapped.
///
/// # Errors
///
/// None: the Python generator writes every mission the parser compiles.
/// The `Result` matches the other generators'.
pub fn emit(mission: &Mission, source: &str) -> Result<String, Error> {
    Ok(PythonEmitter {
        cx: Cx {
            m: mission,
            recs: &mission.recs,
            keep: None,
            keep_at: None,
            held: false,
            except: None,
        },
        source,
        dfas: Vec::new(),
        out: Vec::new(),
        aggs: 0,
    }
    .emit())
}

/// Says whether a Python expression the generator wrote is a literal --
/// a number, string, bytes, boolean or enumeration value, as
/// [`literal`] writes them -- as a value a copy is fixed at is written,
/// rather than a name or attribute, which may be `None`.
///
/// # Arguments
///
/// * `x` - The expression.
///
/// # Returns
///
/// Whether it is.
fn is_literal(x: &str) -> bool {
    x.starts_with(|c: char| c.is_ascii_digit() || "-\"'".contains(c))
        || x.starts_with("b\"")
        || x.starts_with("b'")
        || x.starts_with("pk.enum_value(")
        || x.starts_with("float(")
        || x == "True"
        || x == "False"
}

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
    format!("{rw}.{op}({from}{off}, {w})")
}

impl<'m> ReadItems<'m> for PythonEmitter<'m> {
    fn read_seek(&mut self, at: &At<'_>, s: &'m Seek) {
        let cx = self.cx;
        let w = pstr(at.where_);
        let off = cx.with_read(|r| cx.amount(&Amount::offset(s), r, &w, true));
        self.line(&seek_stmt("r", s, &off, &w), at.depth);
    }

    fn read_mark(&mut self, at: &At<'_>, id: i64) {
        self.line(&format!("m{id} = r.pos"), at.depth);
    }

    fn read_pad(&mut self, at: &At<'_>, bits: i64) {
        let w = pstr(at.where_);
        self.line(&format!("r.pad({bits}, {w})"), at.depth);
    }

    fn read_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek) {
        let cx = self.cx;
        let w = pstr(at.where_);
        let back = cx.with_read(|r| cx.amount(&Amount::tail(t), r, &w, false));
        // Back over bits already read, unless the TailSeek may only go
        // ahead.
        let op = if t.ahead { "seek_end" } else { "seek_end_back" };
        self.line(&format!("r.{op}({back}, {w})"), at.depth);
    }

    fn read_tail_pad(&mut self, at: &At<'_>, bits: &'m Count) {
        // The packet's last bits, which encoding fills with zeros.
        let cx = self.cx;
        let w = pstr(at.where_);
        let n = cx.with_read(|r| cx.amount(&Amount::count(bits), r, &w, true));
        self.line(&format!("r.skip({n}, {w})"), at.depth);
    }

    fn read_fixed(&mut self, at: &At<'_>, f: &'m Fixed) {
        let w = pstr(at.where_);
        // Each part read, and, under fixed-value-check:check, checked.
        let check = check_fixed(self.cx.m);
        let read = |me: &mut Self, b: i64, v: u64, d: usize| {
            if check {
                me.line(&format!("if r.be({b}, {w}) != 0x{v:x}:"), d);
                me.line(
                    &format!("raise pk.PacketError(\"InvalidValue\", {w})"),
                    d + 1,
                );
            } else {
                me.line(&format!("r.be({b}, {w})"), d);
            }
        };
        if !f.varies() {
            read(self, f.bits, f.parts().next().unwrap().1, at.depth);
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
        self.line(&format!("fixed_gap = {g}"), d);
        self.line(&format!("for fixed_i in range({n}):"), d);
        self.line("if fixed_i:", d + 1);
        self.line(&format!("r.pad(fixed_gap, {w})"), d + 2);
        for (b, v) in f.parts() {
            read(self, b, v, d + 1);
        }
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
        self.verify(c, at.depth);
    }

    fn read_fill(&mut self, at: &At<'_>, f: &'m Fill) {
        let cx = self.cx;
        cx.with_read(|r| self.fill(f, "r", r, at.depth));
    }

    fn read_segment(&mut self, at: &At<'_>, s: &'m Segment) {
        let lc = self.cx.local(&s.local);
        self.line(
            &format!(
                "s{} {} r.be({}, {}) << {}",
                lc.id,
                if s.first { "=" } else { "|=" },
                s.bits,
                pstr(&lc.name),
                s.shift
            ),
            at.depth,
        );
    }

    fn read_value(&mut self, at: &At<'_>, p: &ReadValue<'m>) {
        let cx = self.cx;
        let depth = at.depth;
        let lc = p.local;
        let id = lc.id;
        let f = pstr(&lc.name);
        if p.record_pos {
            self.line(&format!("p{id} = r.pos"), depth);
        }
        if let Some(bits) = p.assembled {
            // Decode the value from its segments' bits.
            self.line(
                &format!("r, r{id} = (pk.segment_reader(s{id}, {bits}), r)"),
                depth,
            );
        }
        self.declare_raws(lc, depth);
        let kcx = cx.keeping(lc);
        let expr = kcx.with_read(|r| kcx.read_expr(lc.vt(), &f, r, 0));
        self.line(&format!("v{id} = {expr}"), depth);
        if p.assembled.is_some() {
            self.line(&format!("r = r{id}"), depth);
        }
        for c in &lc.constant {
            // A constant's value, or each member of it its initialValue
            // gives, must be what its current value, its initialValue,
            // gives it (constant-changed:runtime-error, undefined 176).
            let want = pstr(&c.expected);
            let part = c
                .idents(lc.vt())
                .iter()
                .fold(format!("v{id}"), |at, m| format!("{at}.{m}"));
            self.line(
                &format!(
                    "c{id} = pk.changed_text({want}, ({})({part}))",
                    describer(c.part_type(lc.vt()))
                ),
                depth,
            );
            self.line(&format!("if c{id} is not None:"), depth);
            self.line(
                &format!(
                    "raise pk.PacketError(\"Changed\", {}, {want}, c{id})",
                    pstr(&c.name)
                ),
                depth + 1,
            );
        }
    }

    fn open_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>) {
        let cx = self.cx;
        for lc in &c.declare {
            self.line(&format!("v{} = None", lc.id), at.depth);
        }
        for lc in &c.positions {
            self.line(&format!("p{} = None", lc.id), at.depth);
        }
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let a = c.alternative;
        let o = Alternative::overlaid(a);
        if let Some(o) = o.as_ref().filter(|o| o.first) {
            self.line(&format!("{} = r.pos", o.start), at.depth);
            self.line(&format!("{} = {}", o.far, o.start), at.depth);
        }
        if let Some(text) = &c.undecodable {
            // A condition on an argument decoding hasn't read yet
            // (contradictory 79): an error, and the entry, never reached,
            // still written.
            self.line(
                &format!(
                    "raise pk.PacketError(\"Undecodable\", {}, {})",
                    pstr(at.where_),
                    pstr(text)
                ),
                at.depth,
            );
            self.line("if False:", at.depth);
            return;
        }
        let t: Vec<String> =
            c.criteria.iter().map(|t| cx.term(t, &v_place)).collect();
        self.line(&format!("if {}:", and(&t)), at.depth);
        if let Some(o) = o {
            let w = pstr(at.where_);
            self.line(&format!("r.seek({}, 0, {w})", o.start), at.depth + 1);
        }
    }

    fn close_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>) {
        let Some(o) = Alternative::overlaid(c.alternative) else {
            return;
        };
        let f = &o.far;
        self.line(&format!("{f} = max({f}, r.pos)"), at.depth + 1);
        if o.last {
            let w = pstr(at.where_);
            self.line(&format!("r.seek({f}, 0, {w})"), at.depth);
        }
    }

    fn open_copies(&mut self, at: &At<'_>, c: &Copies<'m>) {
        let cx = self.cx;
        let (l, e, depth) = (c.local, c.array, at.depth);
        let f = pstr(&l.name);
        let n = cx.with_read(|r| cx.count(e, r, &f));
        self.line(&format!("l{} = []", l.id), depth);
        self.line(&format!("for i in range({n}):"), depth);
        if !matches!(e.gap, Count::Int(0)) {
            let gap = cx
                .with_read(|r| cx.amount(&Amount::count(&e.gap), r, &f, true));
            self.line("if i > 0:", depth + 1);
            self.line(&format!("r.skip({gap}, {f})"), depth + 2);
        }
    }

    fn copy_levels(&self) -> usize {
        // The loop's body holds the copy's entries.
        1
    }

    fn close_copies(&mut self, at: &At<'_>, c: &Copies<'m>) {
        let cx = self.cx;
        let (l, depth) = (c.local, at.depth);
        let x =
            copy_struct(&c.array.elem, &c.body.fields, Lang::Python, &|lc| {
                format!("v{}", cx.local(lc).id)
            });
        self.line(&format!("l{}.append({x})", l.id), depth + 1);
        self.line(&format!("v{0} = l{0}", l.id), depth);
    }

    fn read_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        // Read its items from what the transform makes of its bytes.
        let cx = self.cx;
        let recs = cx.recs;
        let depth = at.depth;
        let (s, f) = (t.start, pstr(&t.name));
        let raw = match &t.dyn_ {
            Some(d) => {
                let a = Amount::Dyn(d);
                cx.with_read(|r| cx.amount(&a, r, &f, false))
            }
            None => py_opt(t.raw),
        };
        let h = cx.with_read(|r| {
            cx.bound_hook(t.decode.as_ref(), &t.decode_inputs, r.place)
        });
        self.line(
            &format!("_t{s} = r.binary_from({h}, {raw}, {}, {f})", t.cap),
            depth,
        );
        self.line(&format!("r, _r{s} = pk.BitReader(_t{s}), r"), depth);
        walk_read(self, recs, &t.items, at);
        self.line(&format!("r = _r{s}"), depth);
    }
}

/// Writes a packet's items for encoding: the generator, with the packet
/// and the names of its fields.
pub(super) struct PythonWrite<'e, 'm> {
    /// The generator.
    e: &'e mut PythonEmitter<'m>,
    /// The packet being encoded.
    n: &'m Node,
    /// The name of each Local's field in the packet.
    names: &'e HashMap<Shared<Local>, String>,
    /// The expression for each value of the entries of the copy of a
    /// repeated container being written: its member of the copy, or what
    /// the copy is fixed at.
    copied: HashMap<Shared<Local>, String>,
}

impl<'m> PythonWrite<'_, 'm> {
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
        f: impl FnOnce(&mut PythonEmitter<'m>, Ref<'_>) -> T,
    ) -> T {
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        let copied = &self.copied;
        let place = |lc: &Shared<Local>| match copied.get(lc) {
            Some(x) => x.clone(),
            None => cx.place(n, lc, names),
        };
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
    /// packet holds part, those taking the part from it, which fail with
    /// BadSize unless the field holds every element of the argument.
    ///
    /// # Arguments
    ///
    /// * `src`   - Where it comes from.
    /// * `depth` - The statements' indentation level.
    ///
    /// # Returns
    ///
    /// The expression: the field, or the part of it the packet holds; the
    /// size or count worked out; or the literal a copy is fixed at.
    fn source(&mut self, src: &WriteSource<'m>, depth: usize) -> String {
        let cx = self.e.cx;
        let x = match self.copied.get(src.local) {
            Some(x) => x.clone(),
            None => cx.place(self.n, src.local, self.names),
        };
        if let Source::Field { present: true } = src.source {
            self.e.line(&format!("if {x} is None:"), depth);
            self.e.line(
                &format!(
                    "raise pk.PacketError(\"Missing\", {})",
                    pstr(&cx.local(src.local).name)
                ),
                depth + 1,
            );
        }
        let l = cx.local(src.local);
        match (&l.whole, src.source) {
            (Some(w), Source::Field { .. }) => {
                // Take the part the packet holds from the whole argument.
                let id = l.id;
                self.e
                    .line(&format!("if len({x}) != {}:", w.count()), depth);
                self.e.line(
                    &format!(
                        "raise pk.PacketError(\"BadSize\", {})",
                        pstr(&l.name)
                    ),
                    depth + 1,
                );
                self.e.line(
                    &format!(
                        "part{id} = [{x}[i] for i in {}]",
                        index_tuple(&w.at)
                    ),
                    depth,
                );
                format!("part{id}")
            }
            _ => x,
        }
    }
}

impl<'m> WriteItems<'m> for PythonWrite<'_, 'm> {
    fn write_seek(&mut self, at: &At<'_>, s: &'m Seek) {
        let w = pstr(at.where_);
        let cx = self.e.cx;
        let off =
            self.with_write(|_, r| cx.amount(&Amount::offset(s), r, &w, true));
        self.e.line(&seek_stmt("w", s, &off, &w), at.depth);
    }

    fn write_mark(&mut self, at: &At<'_>, id: i64) {
        self.e.line(&format!("m{id} = w.pos"), at.depth);
    }

    fn write_fixed(&mut self, at: &At<'_>, f: &'m Fixed) {
        let parts: Vec<(i64, u64)> = f.parts().collect();
        if !f.varies() {
            for (b, v) in parts {
                self.e.line(&format!("w.be({b}, 0x{v:x})"), at.depth);
            }
            return;
        }
        let w = pstr(at.where_);
        let cx = self.e.cx;
        let (n, g) = self.with_write(|_, r| {
            (
                cx.amount(&Amount::count(&f.count), r, &w, false),
                cx.amount(&Amount::count(&f.gap), r, &w, false),
            )
        });
        let d = at.depth;
        self.e.line(&format!("fixed_gap = {g}"), d);
        self.e.line(&format!("for fixed_i in range({n}):"), d);
        self.e.line("if fixed_i:", d + 1);
        self.e.line("w.zeros(fixed_gap)", d + 2);
        for (b, v) in parts {
            self.e.line(&format!("w.be({b}, 0x{v:x})"), d + 1);
        }
    }

    fn write_zeros(&mut self, at: &At<'_>, bits: i64) {
        self.e.line(&format!("w.zeros({bits})"), at.depth);
    }

    fn write_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek) {
        let w = pstr(at.where_);
        let cx = self.e.cx;
        let back =
            self.with_write(|_, r| cx.amount(&Amount::tail(t), r, &w, false));
        self.e.line(&format!("w.seek_tail({back})"), at.depth);
    }

    fn write_tail_pad(&mut self, at: &At<'_>, bits: &'m Count) {
        let w = pstr(at.where_);
        let cx = self.e.cx;
        let n = self
            .with_write(|_, r| cx.amount(&Amount::count(bits), r, &w, false));
        self.e.line(&format!("w.zeros({n})"), at.depth);
    }

    fn write_require(&mut self, at: &At<'_>, r: &'m Require) {
        if r.late {
            // Checked once the checks are written.
            return;
        }
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        let copied = &self.copied;
        let place = |lc: &Shared<Local>| match copied.get(lc) {
            Some(x) => x.clone(),
            None => cx.place(n, lc, names),
        };
        self.e.require(r, &place, at.depth);
    }

    fn write_patch(&mut self, at: &At<'_>, c: &'m Check, early: bool) {
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        let copied = &self.copied;
        let place = |lc: &Shared<Local>| match copied.get(lc) {
            Some(x) => x.clone(),
            None => cx.place(n, lc, names),
        };
        self.e.patch(c, at.depth, early, &place);
    }

    fn write_fill(&mut self, at: &At<'_>, f: &'m Fill) {
        self.with_write(|e, r| e.fill(f, "w", r, at.depth));
    }

    fn write_segment(&mut self, at: &At<'_>, s: &WriteSegment<'m>) {
        let depth = at.depth;
        let id = s.local.id;
        if let Some((src, total)) = &s.first {
            // Encode the whole value, then write each segment's bits.
            let x = self.source(src, depth);
            self.e
                .line(&format!("w, w{id} = pk.segment_writer(), w"), depth);
            let f = pstr(&s.local.name);
            let cx = self.e.cx;
            self.e.declare_raws(s.local, depth);
            self.e.cx = cx.keeping(s.local);
            self.with_write(|e, r| e.write_value(&src.vt, &x, &f, r, depth));
            self.e.cx = cx;
            self.e.line(
                &format!("s{id}, w = pk.segment_bits(w, {total}), w{id}"),
                depth,
            );
        }
        let mask = mask_hex(s.bits);
        self.e.line(
            &format!("w.be({}, (s{id} >> {}) & 0x{mask})", s.bits, s.shift),
            depth,
        );
    }

    fn write_value(&mut self, at: &At<'_>, v: &WriteValue<'m>) {
        let depth = at.depth;
        match v {
            WriteValue::Computed { local: lc, .. } => {
                self.e.line(&format!("l{} = w.pos", lc.id), depth);
                self.e
                    .line(&format!("w.be({}, 0)", lc.vt().enc.bits()), depth);
            }
            WriteValue::Whole(src) => {
                let x = self.source(src, depth);
                let cx = self.e.cx;
                let f = pstr(&cx.local(src.local).name);
                self.e.declare_raws(cx.local(src.local), depth);
                self.e.cx = cx.keeping(cx.local(src.local));
                self.with_write(|e, r| {
                    e.write_value(&src.vt, &x, &f, r, depth)
                });
                self.e.cx = cx;
            }
        }
    }

    fn open_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>) {
        let (cx, n, names) = (self.e.cx, self.n, self.names);
        for lc in &c.positions {
            self.e.line(&format!("l{} = None", lc.id), at.depth);
        }
        let copied = &self.copied;
        let place = |lc: &Shared<Local>| match copied.get(lc) {
            Some(x) => x.clone(),
            None => cx.place(n, lc, names),
        };
        let a = c.alternative;
        let o = Alternative::overlaid(a);
        if let Some(o) = o.as_ref().filter(|o| o.first) {
            self.e.line(&format!("{} = w.pos", o.start), at.depth);
            self.e.line(&format!("{} = {}", o.far, o.start), at.depth);
        }
        let t: Vec<String> =
            c.criteria.iter().map(|t| cx.term(t, &place)).collect();
        let arm = c.choice.as_ref().filter(|a| a.checked);
        let arm = arm.filter(|_| refuses_excluded(cx.m));
        if let Some(a) = arm.filter(|a| a.index == 0) {
            // The alternatives taken, for the check after the last.
            self.e.line(
                &format!("{} = [False] * {}", a.taken(), a.count),
                at.depth,
            );
        }
        self.e.line(&format!("if {}:", and(&t)), at.depth);
        if let Some(a) = arm {
            self.e.line(
                &format!("{}[{}] = True", a.taken(), a.index),
                at.depth + 1,
            );
        }
        if let Some(o) = o {
            let w = pstr(at.where_);
            self.e.line(
                &format!(
                    "{} = w.overlay_open({}, {}, {w})",
                    o.saved, o.start, o.far
                ),
                at.depth + 1,
            );
        }
    }

    fn close_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>) {
        let cx = self.e.cx;
        if !c.excluded.is_empty() && refuses_excluded(cx.m) {
            // A value given for an entry left out (undefined 97).
            let text = pstr(&c.text);
            for lc in &c.excluded {
                let x = match self.copied.get(lc) {
                    Some(x) => x.clone(),
                    None => cx.place(self.n, lc, self.names),
                };
                self.e.line(&format!("elif {x} is not None:"), at.depth);
                self.e.line(
                    &format!(
                        "raise pk.PacketError(\"Excluded\", {}, {text})",
                        pstr(&cx.local(lc).name)
                    ),
                    at.depth + 1,
                );
            }
        }
        if let Some(o) = Alternative::overlaid(c.alternative) {
            let w = pstr(at.where_);
            self.e.line(
                &format!(
                    "{1} = w.overlay_close({0}, {1}, {2}, {w})",
                    o.start, o.far, o.saved
                ),
                at.depth + 1,
            );
            if o.last {
                self.e.line(&format!("w.seek({}, 0, {w})", o.far), at.depth);
            }
        }
        let check =
            c.choice.as_ref().and_then(|a| Some((a, a.check.as_ref()?)));
        if let Some((a, k)) = check.filter(|_| refuses_excluded(cx.m)) {
            // A value given that the group leaves out (undefined 97): why,
            // by the first alternative taken, the last for none.
            let (taken, why, d) = (a.taken(), a.why(), at.depth);
            self.e.line(
                &format!(
                    "{why} = next((k for k, t in enumerate({taken}) if t), {})",
                    a.count
                ),
                d,
            );
            self.e.line(&format!("{why} = ("), d);
            for r in &k.reasons {
                self.e.line(&format!("{},", pstr(r)), d + 1);
            }
            self.e.line(&format!(")[{why}]"), d);
            for (lc, holding) in &k.values {
                let x = match self.copied.get(lc) {
                    Some(x) => x.clone(),
                    None => cx.place(self.n, lc, self.names),
                };
                let t: Vec<String> = holding
                    .iter()
                    .map(|h| format!("not {taken}[{h}]"))
                    .collect();
                self.e.line(
                    &format!("if {x} is not None and {}:", t.join(" and ")),
                    d,
                );
                self.e.line(
                    &format!(
                        "raise pk.PacketError(\"Excluded\", {}, {why})",
                        pstr(&cx.local(lc).name)
                    ),
                    d + 1,
                );
            }
        }
    }

    fn open_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        self.e.line(&format!("_t{} = w.pos", t.start), at.depth);
    }

    fn keep_transformed(&mut self, at: &At<'_>, t: &'m Transform) {
        // For checks of what follows it (see late_patch).
        let s = t.start;
        self.e.line(&format!("_p{s} = w.copy_out(_t{s})"), at.depth);
    }

    fn close_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        let cx = self.e.cx;
        let f = pstr(&t.name);
        let raw = match &t.dyn_ {
            Some(d) => {
                let a = Amount::Dyn(d);
                self.with_write(|_, r| cx.amount(&a, r, &f, false))
            }
            None => py_opt(t.raw),
        };
        let h = self.with_write(|_, r| {
            cx.bound_hook(t.encode.as_ref(), &t.encode_inputs, r.place)
        });
        self.e.line(
            &format!(
                "w.transform(_t{}, {h}, {raw}, {}, {f})",
                t.start, t.out_cap,
            ),
            at.depth,
        );
    }

    fn copy_levels(&self) -> usize {
        // The loop's body holds the copy's entries.
        1
    }

    fn open_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>) {
        let cx = self.e.cx;
        let (l, e, d) = (c.copies.local, c.copies.array, at.depth);
        let (id, f) = (l.id, pstr(&l.name));
        let x = self.source(&c.source, d);
        let (n, gap) = self.with_write(|_, r| {
            let gap = (!matches!(e.gap, Count::Int(0)))
                .then(|| cx.amount(&Amount::count(&e.gap), r, &f, true));
            (cx.count(e, r, &f), gap)
        });
        // Copies that encoding writes one value into
        // (repeat-encode:same-value) are given that one.
        let each = if e.same {
            self.e.line(&format!("pk.check_size({x}, 1, {f})"), d);
            format!("{x} * ({n})")
        } else {
            self.e.line(&format!("pk.check_size({x}, {n}, {f})"), d);
            x.clone()
        };
        self.e
            .line(&format!("for _i{id}, _c{id} in enumerate({each}):"), d);
        if let Some(g) = gap {
            self.e.line(&format!("if _i{id}:"), d + 1);
            self.e.line(&format!("w.skip({g}, {f})"), d + 2);
        }
        for en in &c.entries {
            let last = en.path.last().expect("a member");
            let x = match &last.fixed {
                Some(fx) => literal(&last.vtype, &fx.value),
                None => {
                    // A member that may be absent before the value's: the
                    // value is None when it is.
                    let (mut x, mut absent) = (format!("_c{id}"), Vec::new());
                    let last = en.path.len() - 1;
                    for (i, m) in en.path.iter().enumerate() {
                        x = format!("{x}.{}", m.ident);
                        if m.optional && i < last {
                            absent.push(format!("{x} is None"));
                        }
                    }
                    if absent.is_empty() {
                        x
                    } else {
                        format!("(None if {} else {x})", absent.join(" or "))
                    }
                }
            };
            self.copied.insert(en.local, x);
        }
    }

    fn close_write_copies(&mut self, _: &At<'_>, c: &WriteCopies<'m>) {
        for en in &c.entries {
            self.copied.remove(&en.local);
        }
    }
}

/// Gives the expression for a calibrated integer's value as a float, to
/// be taken back through its calibrator, refusing a value its type
/// doesn't hold: Python's int holds any value, and one the type doesn't
/// hold, such as a negative value of an unsigned type, would be written
/// as a raw value that decodes to another.
///
/// # Arguments
///
/// * `vt` - The integer's type.
/// * `x`  - The expression for the value.
/// * `f`  - The field's name, as a Python string literal, for errors.
///
/// # Returns
///
/// The expression.
fn allowed_eng(vt: &VType, x: &str, f: &str) -> String {
    let (lo, lim) = tcsxtce_parse::compile::types::eng_limits(vt);
    format!(
        "float((_eng := {x}, pk.allowed(_eng, {lo} <= _eng < {lim}, \
         \"OutOfRange\", {f}))[1])"
    )
}
