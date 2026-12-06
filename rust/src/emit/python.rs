//! The Python generator: writes a Python module of a mission's packet
//! codecs, which run on `tcsxtce.packet`. Ported from the Python parser's
//! `emit_python.py`, which it replaced, giving the same text.
//!
//! The text is written before it is wrapped: `emit::generate` lays it out.

use std::collections::HashMap;

use num_bigint::BigInt;
use num_traits::ToPrimitive;
use tcsxtce_parse::compile::types::eng_limits;
use tcsxtce_parse::dump::{Mut, Shared};
use tcsxtce_parse::model::{
    stream_functions, walk, AggregateEnc, AlarmContext, AlarmCriteria,
    AlarmDef, AlarmSite, ArrayEnc, Band, CalCase, Calibrator, Check,
    ContextCal, Count, Criterion, CustomAlarm, Dfa, DynSize, Encoding, Expr,
    Fill, Hook, Input, IntEnc, Item, Kind, Lit, Local, Mission, Node, Num,
    Order, PathStep, Records, Require, Seek, SiteStep, Span, Spec, Spline,
    Stream, TailSeek, Term, VType,
};
use tcsxtce_parse::pyfmt;

use super::common::{
    check_unused, checks_hooks, checks_labels, checks_range, doc_header,
    fast_order, field_range, flt, header_lines, hook_doc, ident, inputs,
    invertible, items_hooks, le, lit_f64, lit_repr, lit_truth, lsb_bytes, mark,
    math_value, notes, num_str, py_opt, rounding, site_state, site_type,
    size_args, stream_doc, stream_fn, string_spec, terms_hooks,
    validity_inputs, validity_of, written, Doc, Lang, Place, RawEnc, Ref,
    ALARMS_RETURN, MONITOR_PARAMS,
};
use super::Error;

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
///
/// # Returns
///
/// The expression: the initialValue, or zero, empty or the enumeration's
/// value 0, and a `dataclasses.field` factory for an array or an
/// aggregate.
fn default(vt: &VType, initial: Option<&Lit>) -> String {
    let k = vt.kind.as_str();
    if let Some(v) = initial {
        if !matches!(k, "array" | "aggregate") {
            return literal(vt, v);
        }
    }
    match k {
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
        "float" => flt(lit_f64(v)),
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

/// Writes a spline's points as a Python tuple.
///
/// # Arguments
///
/// * `cal` - The spline.
///
/// # Returns
///
/// The tuple of (raw, calibrated) pairs.
fn points(cal: &Spline) -> String {
    let p: Vec<String> = cal
        .points
        .iter()
        .map(|(a, b)| format!("({}, {})", flt(*a), flt(*b)))
        .collect();
    format!("({},)", p.join(", "))
}

/// Gives the expression for the offset of a Seek.
///
/// # Arguments
///
/// * `s` - The Seek.
/// * `r` - Gives the expression for the value that a size, count or offset
///         uses.
/// * `f` - The name of the field, as a Python string literal, that errors
///         name.
///
/// # Returns
///
/// The expression for the offset in bits, less the bits the Seek steps
/// back.
fn offset(s: &Seek, r: Ref<'_>, f: &str) -> String {
    let x = match &s.offset {
        Count::Int(o) => (o - s.back).to_string(),
        Count::Dyn(d) => {
            let x = size(d, &r.call(d), f);
            if s.back != 0 {
                format!("{x} - {}", s.back)
            } else {
                x
            }
        }
    };
    match &s.span {
        Some(sp) => format!("{x} - {}", span(sp, r, f)),
        None => x,
    }
}

/// Gives the expression for a count or gap: a number, or the size a value
/// gives.
///
/// # Arguments
///
/// * `c` - The count.
/// * `r` - Gives the expression for the value that a DynSize uses.
/// * `f` - The name of the field, as a Python string literal, that errors
///         name.
///
/// # Returns
///
/// The number, or the expression.
fn count_expr(c: &Count, r: Ref<'_>, f: &str) -> String {
    match c {
        Count::Int(n) => n.to_string(),
        Count::Dyn(d) => size(d, &r.call(d), f),
    }
}

/// Gives the expression for the bits of a Span.
///
/// # Arguments
///
/// * `sp` - The Span.
/// * `r`  - Gives the expression for the value that a count or gap uses.
/// * `f`  - The name of the field, as a Python string literal, that errors
///          name.
///
/// # Returns
///
/// The expression, in bits.
fn span(sp: &Span, r: Ref<'_>, f: &str) -> String {
    format!(
        "pk.span_bits({}, {}, {})",
        count_expr(&sp.count, r, f),
        sp.each,
        count_expr(&sp.gap, r, f)
    )
}

/// Gives the expression for the bits a TailSeek goes back from the end.
///
/// # Arguments
///
/// * `t` - The TailSeek.
/// * `r` - Gives the expression for the value that a span uses.
/// * `f` - The name of the field, as a Python string literal, that errors
///         name.
///
/// # Returns
///
/// The expression, in bits.
fn tail_back(t: &TailSeek, r: Ref<'_>, f: &str) -> String {
    match &t.span {
        Some(sp) => format!("{} + {}", t.back, span(sp, r, f)),
        None => t.back.to_string(),
    }
}

/// Gives the expression for a size or count that a value gives.
///
/// # Arguments
///
/// * `d` - The DynSize.
/// * `x` - The expression for the value.
/// * `f` - The field's name, as a Python string literal, for errors.
///
/// # Returns
///
/// The expression, scaled by the DynSize's factor; it raises BadSize when
/// the result isn't a size the DynSize allows.
fn size(d: &DynSize, x: &str, f: &str) -> String {
    let mut n = format!(
        "pk.dynamic_size({x}, {}, {}, {}, {}, {f})",
        flt(d.slope),
        flt(d.intercept),
        d.unit,
        d.max
    );
    if d.positive {
        n = format!("pk.positive({n}, {f})");
    }
    if d.factor != 1 {
        format!("{n} * {}", d.factor)
    } else {
        n
    }
}

/// Gives the expression for the bits between an array's elements.
///
/// # Arguments
///
/// * `e` - The array's encoding.
/// * `r` - Gives the expression for the value that a dynamic gap uses.
/// * `f` - The field's name, as a Python string literal, for errors.
///
/// # Returns
///
/// The number, or the expression.
fn gap_expr(e: &ArrayEnc, r: Ref<'_>, f: &str) -> String {
    count_expr(&e.gap, r, f)
}

/// Gives the expression for an array's count.
///
/// # Arguments
///
/// * `e` - The array's encoding.
/// * `r` - Gives the expression for the value that a dynamic count uses.
/// * `f` - The field's name, as a Python string literal, for errors.
///
/// # Returns
///
/// The number, or the expression.
fn count(e: &ArrayEnc, r: Ref<'_>, f: &str) -> String {
    count_expr(&e.count, r, f)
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
fn spec(vt: &VType, r: Ref<'_>, f: &str) -> String {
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
    match &e.dyn_ {
        Some(d) => format!("pk.sized({t}, {})", size(d, &r.call(d), f)),
        None => t,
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
        Order::LeYamcs => "'le-yamcs'".into(),
        Order::LeSpp => "'le-spp'".into(),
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
    if fast_order(e) {
        let order = if e.little_endian() { "le" } else { "be" };
        return format!("r.{order}({bits}, {f})");
    }
    match e.order() {
        Order::LeYamcs => format!("r.le_yamcs({bits}, {f})"),
        Order::LeSpp => format!("r.le_spp({bits}, {f})"),
        _ => format!("r.ordered({bits}, {}, {}, {f})", pb(e.lsb()), order(e)),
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
    if fast_order(e) {
        let order = if e.little_endian() { "le" } else { "be" };
        return format!("w.{order}({bits}, {raw})");
    }
    match e.order() {
        Order::LeYamcs => format!("w.le_yamcs({bits}, {raw})"),
        Order::LeSpp => format!("w.le_spp({bits}, {raw}, {f})"),
        _ => {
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

/// What `<absent value> op <value>` gives, as with `std::optional` in C++.
///
/// # Arguments
///
/// * `op` - The comparison operator.
///
/// # Returns
///
/// `True` or `False`.
///
/// # Panics
///
/// For an operator criteria don't have.
fn empty(op: &str) -> &'static str {
    match op {
        "==" | ">" | ">=" => "False",
        "!=" | "<" | "<=" => "True",
        o => panic!("unknown comparison {o}"),
    }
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
/// refuses unless `--resolve-open valid-range:accept` was given; and an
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
    if vt.kind == "enum" {
        if !checks_labels(mission) {
            return None;
        }
        let test = format!("{}.label_of({x}) is not None", ident(vt));
        return Some((test, "InvalidValue"));
    }
    if vt.valid.is_empty()
        || !matches!(vt.kind.as_str(), "int" | "float")
        || !(encode || checks_range(mission))
    {
        return None;
    }
    Some((valid_test(vt, x), "OutOfRange"))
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
/// function is the application's, its entry in `HOOKS`.
fn pspec(spec: &Spec, recs: &Records) -> String {
    let s = |t: &str| pyfmt::repr(t);
    match spec {
        Spec::Custom(h) => {
            format!("(\"custom\", HOOKS.get({}))", pstr(&h.get(recs).ident))
        }
        Spec::Crc(w, p, i, x, rd, rr) => tuple(&[
            s("crc"),
            w.to_string(),
            p.to_string(),
            i.to_string(),
            x.to_string(),
            pb(*rd).into(),
            pb(*rr).into(),
        ]),
        Spec::Named(n, Some(b)) => tuple(&[s(n), b.to_string()]),
        Spec::Named(n, None) => tuple(&[s(n)]),
        Spec::Xor(b) => tuple(&[s("xor"), b.to_string()]),
        Spec::Parity(o) => tuple(&[s("parity"), pb(*o).into()]),
    }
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
                    format!(
                        "{} + ({})(v.{})",
                        pstr(&format!("{}=", m.ident)),
                        describer(&m.vtype),
                        m.ident
                    )
                })
                .collect();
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

/// Joins conditions with `and`, each in parentheses.
///
/// # Arguments
///
/// * `conds` - The Python boolean expressions.
///
/// # Returns
///
/// The conjunction; nothing for none.
fn and(conds: &[String]) -> String {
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
}

impl<'m> Cx<'m> {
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

    /// Quotes a Local's name, as errors name it.
    ///
    /// # Arguments
    ///
    /// * `lc` - The Local.
    ///
    /// # Returns
    ///
    /// Its name as a Python string literal.
    fn name(&self, lc: &Shared<Local>) -> String {
        pstr(&self.local(lc).name)
    }

    /// Gives the expression for a MathOperation tree.
    ///
    /// # Arguments
    ///
    /// * `e`     - The tree.
    /// * `x`     - The expression for the value being calibrated, which `Raw`
    ///             stands for.
    /// * `place` - Gives the expression for a Local the tree uses.
    ///
    /// # Returns
    ///
    /// The expression, a float.
    fn math_expr(&self, e: &Expr, x: &str, place: Place<'_>) -> String {
        match e {
            Expr::Const(c) => format!("({})", flt(*c)),
            Expr::Raw => x.into(),
            Expr::Value(r) => {
                let r = r.get(self.recs);
                let lc = r.local.expect("a bound value");
                math_value(
                    r.vtype.as_ref().expect("a bound value's type"),
                    &reach(&place(&lc), &r.member, &self.name(&lc)),
                    Lang::Python,
                )
            }
            Expr::Op(op, a) => {
                let args: Vec<String> =
                    a.iter().map(|a| self.math_expr(a, x, place)).collect();
                if matches!(op.as_str(), "+" | "-" | "*") {
                    return format!("({} {op} {})", args[0], args[1]);
                }
                let b = args.get(1).map_or("0.0", String::as_str);
                format!("pk.math_op({}, {}, {b})", pyfmt::repr(op), args[0])
            }
        }
    }

    /// Gives the expression calibrating a raw value.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The calibrator, or `None` for none.
    /// * `x`     - The expression for the raw value, a float.
    /// * `f`     - The name of the field, as a Python string literal, that
    ///             errors name.
    /// * `place` - Gives the expression for a Local that the calibrator uses.
    ///
    /// # Returns
    ///
    /// The expression for the engineering value; `x` itself without a
    /// calibrator.
    fn apply_cal(
        &self,
        cal: Option<&Calibrator>,
        x: &str,
        f: &str,
        place: Place<'_>,
    ) -> String {
        match cal {
            None => x.into(),
            Some(Calibrator::Poly(p)) => {
                let terms: Vec<String> = p
                    .terms
                    .iter()
                    .map(|(c, e)| format!("({}, {e})", flt(*c)))
                    .collect();
                format!("pk.polynomial({x}, ({},))", terms.join(", "))
            }
            Some(Calibrator::Spline(s)) => {
                let ext = pb(s.extrapolate);
                if !s.orders.is_empty() {
                    let orders: Vec<String> =
                        s.orders.iter().map(i64::to_string).collect();
                    return format!(
                        "pk.spline_orders({x}, {}, {}, {ext}, {f})",
                        points(s),
                        tuple(&orders)
                    );
                }
                format!(
                    "pk.spline({x}, {}, {}, {ext}, {f})",
                    points(s),
                    s.order
                )
            }
            Some(Calibrator::Math(m)) => format!(
                "(lambda x: {})({x})",
                self.math_expr(&m.expr, "x", place)
            ),
            Some(Calibrator::Context(c)) => format!(
                "(lambda x: {})({x})",
                self.choose(c, &|c| self.apply_cal(c, "x", f, place), place)
            ),
        }
    }

    /// Gives the expression inverting a calibrator.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The calibrator, or `None` for none.
    /// * `y`     - The expression for the engineering value.
    /// * `f`     - The name of the field, as a Python string literal, that
    ///             errors name.
    /// * `place` - Gives the expression for a Local that the calibrator uses.
    ///
    /// # Returns
    ///
    /// The expression for the raw value; `y` itself without a calibrator.
    /// For a calibrator that can't be inverted, the expression raises
    /// NotInvertible when it is evaluated.
    fn invert_cal(
        &self,
        cal: Option<&Calibrator>,
        y: &str,
        f: &str,
        place: Place<'_>,
    ) -> String {
        let Some(cal) = cal else {
            return y.into();
        };
        if !cal.invertible() {
            return format!("pk.not_invertible({f})");
        }
        match cal {
            Calibrator::Poly(p) => format!(
                "pk.polynomial_inverse({y}, {}, {})",
                flt(p.intercept()),
                flt(p.slope())
            ),
            Calibrator::Spline(s) => format!(
                "pk.spline_inverse({y}, {}, {}, {f})",
                points(s),
                pb(s.extrapolate)
            ),
            Calibrator::Context(c) => format!(
                "(lambda y: {})({y})",
                self.choose(c, &|c| self.invert_cal(c, "y", f, place), place)
            ),
            Calibrator::Math(_) => unreachable!("a MathOp isn't invertible"),
        }
    }

    /// Gives a conditional expression over a context calibrator's cases.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The context calibrator.
    /// * `body`  - Gives the expression for one of its calibrators.
    /// * `place` - Gives the expression for a Local that the cases' criteria
    ///             use.
    ///
    /// # Returns
    ///
    /// The expression: `body` of the calibrator of the first case whose
    /// criteria hold, else of the default.
    fn choose(
        &self,
        cal: &ContextCal,
        body: &dyn Fn(Option<&Calibrator>) -> String,
        place: Place<'_>,
    ) -> String {
        let mut out = String::new();
        for case in &cal.cases {
            let CalCase::Bound(terms, c) = case else {
                panic!("a context calibrator bound to the packet")
            };
            let t: Vec<String> =
                terms.iter().map(|t| self.term(t, place)).collect();
            let test = if t.is_empty() { "True".into() } else { and(&t) };
            out += &format!("{} if {test} else ", body(Some(c)));
        }
        format!("({out}{})", body(cal.default.as_deref()))
    }

    /// Gives the expression for the value a bound DynSize adjusts.
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The expression: a field (or a member or element of one), or the
    /// first matching value of a DiscreteLookupList, else its default.
    fn source(&self, d: &DynSize, place: Place<'_>) -> String {
        let Some(lookup) = &d.lookup else {
            let lc = d.local.expect("a bound DynSize");
            return reach(&place(&lc), &d.path, &self.name(&lc));
        };
        let mut x = d.default.to_string();
        for (criteria, v) in lookup.iter().rev() {
            let t: Vec<String> =
                criteria.iter().map(|c| self.term(c, place)).collect();
            x = format!("({v} if {} else {x})", and(&t));
        }
        x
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
        let recs = self.recs;
        match &vt.enc {
            Encoding::Aggregate(e) => self.read_aggregate(vt, e, f, r, depth),
            Encoding::Array(e) => format!(
                "pk.read_list(r, {}, {}, {f}, lambda: {})",
                count(e, r, f),
                gap_expr(e, r, f),
                self.read_expr(&e.elem, f, r, depth + 1)
            ),
            Encoding::Int(e) => self.read_int(vt, e, f, r),
            Encoding::Float(e) => {
                let raw = raw_read(e, f);
                let x = if e.fmt == "IEEE754" && (e.bits == 32 || e.bits == 64)
                {
                    format!("pk.float_from_raw({raw}, {})", e.bits)
                } else {
                    format!(
                        "pk.float_decode({}, {}, {raw}, {f})",
                        pyfmt::repr(&e.fmt),
                        e.bits
                    )
                };
                self.apply_cal(vt.calibrator.as_ref(), &x, f, r.place)
            }
            Encoding::Xform(e) => {
                let h = transform_hook(e.decode.as_ref(), recs);
                if e.time {
                    return format!("r.time_from({h}, {}, {f})", py_opt(e.raw));
                }
                format!("r.binary_from({h}, {}, {}, {f})", py_opt(e.raw), e.cap)
            }
            Encoding::Binary(e) => {
                if e.rest {
                    return format!(
                        "r.bytes(r.rest_bytes({}, {}, {f}), {f})",
                        e.bits / 8,
                        e.tail
                    );
                }
                if e.embedded {
                    return format!(
                        "r.bytes(r.embedded_bytes({}, {f}), {f})",
                        e.bits / 8
                    );
                }
                let n = match &e.dyn_ {
                    Some(d) => size(d, &r.call(d), f),
                    None => (e.bits / 8).to_string(),
                };
                let b = format!("r.bytes({n}, {f})");
                if vt.kind == "string" {
                    format!("pk.string_from_bytes({b}, {f})")
                } else {
                    b
                }
            }
            Encoding::String(_) => {
                let s = format!("pk.read_string(r, {}, {f})", spec(vt, r, f));
                if vt.kind == "bool" {
                    return format!(
                        "pk.bool_from_string({s}, {}, {}, {f})",
                        pstr(&vt.one_string),
                        pstr(&vt.zero_string)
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
        let sizes: Vec<&str> = e
            .members
            .iter()
            .filter_map(|m| m.vtype.dyn_size())
            .filter_map(|d| d.member.as_deref())
            .collect();
        let size = |d: &DynSize| match &d.member {
            Some(m) if !m.is_empty() => format!("{a}{m}"),
            _ => r.call(d),
        };
        let inner = Ref {
            size: &size,
            place: r.place,
        };
        // What the members a copy is fixed at read, which are checked and
        // no arguments: evaluated before the next member's, or after the
        // last's.
        let mut pending: Vec<String> = Vec::new();
        let mut parts: Vec<String> = Vec::new();
        for m in &e.members {
            let mut x = self.read_expr(&m.vtype, f, inner, depth + 1);
            if sizes.contains(&m.ident.as_str()) {
                x = format!("({a}{} := {x})", m.ident);
            }
            if m.skip != 0 {
                x = format!("(r.pad({}, {f}), {x})[1]", m.skip);
            }
            if let Some(fx) = &m.fixed {
                let this = |_: &Shared<Local>| "_c".to_string();
                let t: Vec<String> = fx
                    .check
                    .criteria
                    .iter()
                    .map(|t| self.term(t, &this))
                    .collect();
                pending.push(format!(
                    "pk.checked({x}, lambda _c: {}, {}, {})",
                    and(&t),
                    pstr(&fx.check.container),
                    pstr(&fx.check.text)
                ));
                continue;
            }
            if !pending.is_empty() {
                x = format!("({}, {x})[-1]", pending.join(", "));
                pending.clear();
            }
            parts.push(format!("{}={x}", m.ident));
        }
        let mut agg = format!("{}({})", ident(vt), parts.join(", "));
        if !pending.is_empty() {
            agg = format!("({agg}, {})[0]", pending.join(", "));
        }
        if e.pad != 0 {
            agg = format!("({agg}, r.pad({}, {f}))[0]", e.pad);
        }
        let this = |_: &Shared<Local>| "_c".to_string();
        for c in &e.checks {
            // A repeated container's own criteria, on each copy.
            let t: Vec<String> =
                c.criteria.iter().map(|t| self.term(t, &this)).collect();
            agg = format!(
                "pk.checked({agg}, lambda _c: {}, {}, {})",
                and(&t),
                pstr(&c.container),
                pstr(&c.text)
            );
        }
        if let Some(x) = &e.transform {
            // Read the members from what the transform makes of its bytes.
            agg = format!(
                "pk.within(r.binary_from({}, {}, {}, {f}), lambda r: {agg})",
                transform_hook(x.decode.as_ref(), self.recs),
                py_opt(x.raw),
                x.cap
            );
        }
        agg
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
                pb(e.encoding == "packedBCD")
            );
        }
        let enc = int_encoding(e);
        let as_float = format!("pk.int_to_float({raw}, {}, {enc})", e.bits);
        let signed = |raw: String| {
            if vt.signed() {
                format!("pk.to_signed({raw}, {}, {enc})", e.bits)
            } else {
                raw
            }
        };
        match vt.kind.as_str() {
            "int" if vt.calibrator.is_some() => {
                let y = self.apply_cal(
                    vt.calibrator.as_ref(),
                    &as_float,
                    f,
                    r.place,
                );
                let (lo, lim) = eng_limits(vt);
                let flt_big =
                    |b: &BigInt| flt(b.to_f64().unwrap_or(f64::INFINITY));
                format!(
                    "pk.round_to_int({y}, {}, {}, {f}, {})",
                    flt_big(&lo),
                    flt_big(&lim),
                    self.round_mode(vt)
                )
            }
            "int" => signed(raw),
            "enum" => format!("pk.enum_value({}, {})", ident(vt), signed(raw)),
            "bool" => format!("{raw} != 0"),
            _ => self.apply_cal(vt.calibrator.as_ref(), &as_float, f, r.place),
        }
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
        match rounding(vt, self.m) {
            "half-away" => "pk.ROUND_HALF_AWAY",
            "half-up" => "pk.ROUND_HALF_UP",
            _ => "pk.ROUND_TRUNC",
        }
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
                let mut raw = match vt.kind.as_str() {
                    "int" if vt.calibrator.is_some() => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        let y = self.invert_cal(
                            vt.calibrator.as_ref(),
                            &format!("float({x})"),
                            f,
                            r.place,
                        );
                        format!("pk.{to_int}({y}, {bits}, {enc}, {f}, {mode})")
                    }
                    "int" => format!("pk.from_signed({x}, {bits}, {enc}, {f})"),
                    "enum" => {
                        format!("pk.from_signed(int({x}), {bits}, {enc}, {f})")
                    }
                    "bool" => format!("1 if {x} else 0"),
                    _ => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        format!(
                            "pk.{to_int}({}, {bits}, {enc}, {f}, {mode})",
                            self.invert_cal(
                                vt.calibrator.as_ref(),
                                x,
                                f,
                                r.place
                            )
                        )
                    }
                };
                if e.bcd() {
                    raw = format!(
                        "pk.bcd_encode({raw}, {bits}, {}, {f})",
                        pb(e.encoding == "packedBCD")
                    );
                }
                raw_write(e, &raw, f)
            }
            Encoding::Float(e) => {
                if !invertible(vt) {
                    return not_inv();
                }
                let y = self.invert_cal(vt.calibrator.as_ref(), x, f, r.place);
                if e.fmt == "IEEE754" && (e.bits == 32 || e.bits == 64) {
                    return raw_write(
                        e,
                        &format!("pk.float_to_raw({y}, {})", e.bits),
                        f,
                    );
                }
                raw_write(
                    e,
                    &format!(
                        "pk.float_encode({}, {}, {y}, {f})",
                        pyfmt::repr(&e.fmt),
                        e.bits
                    ),
                    f,
                )
            }
            Encoding::Xform(e) => {
                let h = transform_hook(e.encode.as_ref(), self.recs);
                let way = if e.time { "time_to" } else { "binary_to" };
                format!(
                    "w.{way}({h}, {x}, {}, {}, {f})",
                    py_opt(e.raw),
                    e.bits() / 8
                )
            }
            Encoding::Binary(e) if e.rest => {
                format!("pk.write_rest(w, {x}, {}, {f})", e.bits / 8)
            }
            Encoding::Binary(e) if e.embedded => {
                format!("pk.write_embedded(w, {x}, {}, {f})", e.bits / 8)
            }
            Encoding::Binary(e) => {
                let data = if vt.kind == "string" {
                    format!("{x}.encode()")
                } else {
                    x.to_string()
                };
                format!("pk.write_binary(w, {data}, {}, {f})", e.bits / 8)
            }
            _ if vt.kind == "bool" => {
                let s = format!(
                    "({} if {x} else {})",
                    pstr(&vt.one_string),
                    pstr(&vt.zero_string)
                );
                format!("pk.write_string(w, {}, {s}, {f})", spec(vt, r, f))
            }
            _ => format!("pk.write_string(w, {}, {x}, {f})", spec(vt, r, f)),
        }
    }

    /// Gives the expression for a criterion or a tree of them.
    ///
    /// # Arguments
    ///
    /// * `t`     - A criterion, an AllOf or AnyOf, or a Custom criterion.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The expression, a bool. An absent optional value compares as
    /// `std::optional` does in C++: less than any value.
    fn term(&self, t: &Term, place: Place<'_>) -> String {
        let recs = self.recs;
        let join = |terms: &[Term], sep: &str| {
            terms
                .iter()
                .map(|x| format!("({})", self.term(x, place)))
                .collect::<Vec<_>>()
                .join(sep)
        };
        match t {
            Term::AllOf(a) => join(&a.get(recs).terms, " and "),
            Term::AnyOf(a) => join(&a.get(recs).terms, " or "),
            Term::Custom(c) => {
                let c = c.get(recs);
                format!(
                    "pk.criterion_hook(HOOKS, {}, ({}))",
                    pstr(&c.hook.get(recs).ident),
                    self.hook_args(&c.inputs, place)
                )
            }
            Term::Criterion(c) => {
                let c = c.get(recs);
                let x = place(&c.local);
                // A value a copy is fixed at is its literal, never absent.
                if self.local(&c.local).optional && !is_literal(&x) {
                    // An absent value compares as std::optional's does:
                    // less than any.
                    return format!(
                        "({} if {x} is None else {})",
                        empty(&c.op),
                        self.condition(c, &x, None)
                    );
                }
                let y = c.other.map(|o| place(&o));
                self.condition(c, &place(&c.local), y.as_deref())
            }
        }
    }

    /// Gives the inputs of a custom algorithm, as tuple items.
    ///
    /// # Arguments
    ///
    /// * `inputs` - Each input: a constant, or a Local with the path to its
    ///              member or element and its type.
    /// * `place`  - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The inputs' expressions as floats, each followed by a comma, so that
    /// they make a tuple even when there is one.
    fn hook_args(&self, inputs: &[Input], place: Place<'_>) -> String {
        let out: String = inputs
            .iter()
            .map(|i| match i {
                Input::Const(x) => flt(lit_f64(x)),
                Input::Value(lc, path, vt) => math_value(
                    vt,
                    &reach(&place(lc), path, &self.name(lc)),
                    Lang::Python,
                ),
            })
            .map(|a| format!("{a}, "))
            .collect();
        out.trim_end().to_string()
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
        let x = reach(x, &c.path, &self.name(&c.local));
        if let Some(y) = y {
            let other = c.other.expect("a comparison of two values");
            let y = reach(y, &c.other_path, &self.name(&other));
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
    /// The expression: a field, a computed size or count, or a fixed
    /// constant.
    fn place(
        &self,
        n: &Node,
        lc: &Shared<Local>,
        names: &HashMap<Shared<Local>, String>,
    ) -> String {
        if let Some(name) = names.get(lc) {
            return format!("self.{name}");
        }
        if n.derived.contains_key(lc) {
            return format!("d{}", self.local(lc).id);
        }
        literal(self.local(lc).vt(), n.fixed.get(lc).expect("a fixed value"))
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
        let pos = format!("{}{id}", if rw == "r" { 'p' } else { 'l' });
        let base = mark(c.start);
        let start = if c.skip != 0 && !c.from_end {
            format!("{base} + {}", c.skip)
        } else {
            base
        };
        let mut end = match c.end {
            Some(e) => format!("m{e}"),
            None => format!("{rw}.packet_end()"),
        };
        if let Some(stop) = c.stop {
            end = format!("max(m{stop} - {}, 0)", c.stop_back);
        } else if c.late.is_some() {
            // The field is before the bits, which run to the end.
        } else if c.from_end {
            end = format!("max({end} - {}, 0)", c.skip);
        } else if start == "0" {
            // The field always follows the packet's start.
            end = pos;
        } else {
            end = format!("{pos} if {pos} >= {start} else {end}");
        }
        (format!("({start})"), format!("({end})"))
    }
}

/// Writes a Python module of a mission's packet codecs, line by line.
struct PythonEmitter<'m> {
    /// What the generator reads.
    cx: Cx<'m>,
    /// The name of the XTCE documents, for the notice at the top.
    source: &'m str,
    /// The automata of string alarms' patterns, each with the name of the
    /// constant the module ends with.
    dfas: Vec<(String, &'m Dfa)>,
    /// Numbers the start of each transformed copy of an aggregate.
    transforms: usize,
    /// The lines written.
    out: Vec<String>,
}

impl<'m> PythonEmitter<'m> {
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
        self.blank();
        self.blank();
        self.line("def _describe_bool(v: bool) -> str:", 0);
        self.line("return \"true\" if v else \"false\"", 1);
        self.blank();
        let names: Vec<String> = m
            .types
            .iter()
            .chain(&m.aggregates)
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
        self.hooks();
        self.alarm_monitor();
        for n in &m.nodes {
            self.node(n);
        }
        for k in &m.kinds {
            self.kind(k.get(recs));
        }
        for st in &m.streams {
            self.stream(st);
        }
        for (name, dfa) in std::mem::take(&mut self.dfas) {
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
                             is given.",
                            x.decoder, x.key
                        )
                    } else {
                        format!(
                            "The InvertAlgorithm ``{}`` of stream ``{}``: \
                             what a bit is once AutoInvert has inverted the \
                             stream.",
                            x.inverter, x.key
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
        if st.custom {
            self.line(
                &format!("self._decode = {}", stream_fn("decode", st)),
                2,
            );
        } else if st.fixed {
            self.line(
                &format!(
                    "super().__init__({}, 0x{:x}, 0x{:x}, {}, {}, {}, {}, {}, \
                     {}, {}, {}, {})",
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
                    pb(st.inverted)
                ),
                2,
            );
        } else {
            self.line(
                &format!(
                    "super().__init__({}, {}, {}, {}, {})",
                    st.flag_bits,
                    pb(st.flag_ones),
                    st.max_bits,
                    pstr(&st.pcm),
                    pb(st.inverted)
                ),
                2,
            );
        }
        if !st.inverter.is_empty() {
            self.line(&format!("self.invert = {}", stream_fn("invert", st)), 2);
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
                    "return [y for y in (self._decode(x) for x in {ins}) if y]"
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
        // A member a copy is fixed at is no field of it.
        for m in e.members.iter().filter(|m| m.fixed.is_none()) {
            self.line(
                &format!(
                    "{}: {} = {}",
                    m.ident,
                    field_type(&m.vtype),
                    default(&m.vtype, m.initial.as_ref())
                ),
                1,
            );
            self.line(
                &format!("\"\"\"``{}`` ({})\"\"\"", m.name, m.vtype.key),
                1,
            );
        }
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
        items: &[Item],
        depth: usize,
        where_: &str,
        nested: bool,
    ) {
        let cx = self.cx;
        let recs = cx.recs;
        let w = pstr(where_);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let v_size = |d: &DynSize| cx.source(d, &v_place);
        let read_ref = Ref {
            size: &v_size,
            place: &v_place,
        };
        for it in items {
            match it {
                Item::Seek(s) => {
                    let off = offset(s, read_ref, &w);
                    let line = match s.from_start {
                        None if s.ahead => {
                            format!("r.seek_ahead(r.position(), {off}, {w})")
                        }
                        None => format!("r.skip({off}, {w})"),
                        Some(m) => {
                            let seek =
                                if s.ahead { "seek_ahead" } else { "seek" };
                            format!("r.{seek}({}, {off}, {w})", mark(m))
                        }
                    };
                    self.line(&line, depth);
                }
                Item::Mark(m) => {
                    self.line(&format!("m{} = r.pos", m.id), depth)
                }
                Item::Pad(p) => {
                    self.line(&format!("r.pad({}, {w})", p.bits), depth)
                }
                Item::TailSeek(t) => {
                    let back = tail_back(t, read_ref, &w);
                    self.line(&format!("r.seek_end({back}, {w})"), depth);
                }
                Item::LengthEnd(l) => {
                    let lc = cx.local(&l.local);
                    self.line(
                        &format!(
                            "r.check_span(e{}, {})",
                            lc.id,
                            pstr(&lc.name)
                        ),
                        depth,
                    );
                }
                Item::Transform(t) => {
                    // Read its items from what the transform makes of its
                    // bytes.
                    let t = t.get(recs);
                    let s = t.start;
                    self.line(
                        &format!(
                            "_t{s} = r.binary_from({}, {}, {}, {})",
                            transform_hook(t.decode.as_ref(), recs),
                            py_opt(t.raw),
                            t.cap,
                            pstr(&t.name)
                        ),
                        depth,
                    );
                    self.line(
                        &format!("r, _r{s} = pk.BitReader(_t{s}), r"),
                        depth,
                    );
                    self.read_items(&t.items, depth, where_, nested);
                    if let Some(l) = &t.length {
                        self.line(&format!("r.finish({})", cx.name(l)), depth);
                    }
                    self.line(&format!("r = _r{s}"), depth);
                }
                Item::TailPad(p) => {
                    // The packet's last bits, which encoding fills with
                    // zeros.
                    self.line(&format!("r.skip({}, {w})", p.bits), depth);
                }
                Item::Require(r) => self.require(r, &v_place, depth),
                Item::Verify(v) => self.verify(v.check.get(recs), depth),
                Item::Fill(f) => self.fill(f, "r", read_ref, depth),
                Item::Segment(s) => {
                    let s = s.get(recs);
                    let lc = cx.local(&s.local);
                    self.line(
                        &format!(
                            "s{} {} r.be({}, {}) << {}",
                            lc.id,
                            if s.first { "=" } else { "|=" },
                            s.bits,
                            pstr(&lc.name),
                            s.shift
                        ),
                        depth,
                    );
                }
                Item::Value(v) => {
                    let lc = cx.local(&v.local);
                    let id = lc.id;
                    let f = pstr(&lc.name);
                    if v.assembled != 0 {
                        // Decode the value from its segments' bits.
                        self.line(
                            &format!(
                                "r, r{id} = (pk.segment_reader(s{id}, {}), r)",
                                v.assembled
                            ),
                            depth,
                        );
                    }
                    if lc.checksum {
                        self.line(&format!("p{id} = r.pos"), depth);
                    }
                    let expr = cx.read_expr(lc.vt(), &f, read_ref, 0);
                    self.line(&format!("v{id} = {expr}"), depth);
                    let mut n = format!("v{id}");
                    if lc.length.is_some() && lc.vt().wide() {
                        // A 64-bit value, as in the other runtimes.
                        n = format!("pk.length_u64(v{id}, {f})");
                    }
                    match lc.length {
                        Some(len) if lc.measures => self.line(
                            &format!("e{id} = r.span_end({n}, {len}, {f})"),
                            depth,
                        ),
                        Some(len) => self
                            .line(&format!("r.limit({n}, {len}, {f})"), depth),
                        None => {}
                    }
                    if v.assembled != 0 {
                        self.line(&format!("r = r{id}"), depth);
                    }
                }
                Item::Cond(c) => {
                    if !nested {
                        for v in walk(&c.items, true, recs) {
                            if let Item::Value(v) = v {
                                self.line(
                                    &format!("{} = None", cx.v(&v.local)),
                                    depth,
                                );
                            }
                        }
                    }
                    let t: Vec<String> = c
                        .criteria
                        .iter()
                        .map(|t| cx.term(t, &v_place))
                        .collect();
                    self.line(&format!("if {}:", and(&t)), depth);
                    self.read_items(&c.items, depth + 1, where_, true);
                }
                Item::Fixed(f) => {
                    self.line(&format!("r.be({}, {w})", f.bits), depth)
                }
                Item::EndSeek(_) | Item::NextSeek(_) => {
                    panic!("an item that only compiling has")
                }
            }
        }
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
        n: &Node,
        items: &[Item],
        depth: usize,
        where_: &str,
        names: &HashMap<Shared<Local>, String>,
    ) {
        let cx = self.cx;
        let recs = cx.recs;
        let w = pstr(where_);
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
        let size = |d: &DynSize| cx.source(d, &place);
        let write_ref = Ref {
            size: &size,
            place: &place,
        };
        for it in items {
            match it {
                Item::Seek(s) => {
                    let off = offset(s, write_ref, &w);
                    let line = match s.from_start {
                        None if s.ahead => {
                            format!("w.seek_ahead(w.position(), {off}, {w})")
                        }
                        None => format!("w.skip({off}, {w})"),
                        Some(m) => {
                            let seek =
                                if s.ahead { "seek_ahead" } else { "seek" };
                            format!("w.{seek}({}, {off}, {w})", mark(m))
                        }
                    };
                    self.line(&line, depth);
                }
                Item::Mark(m) => {
                    self.line(&format!("m{} = w.pos", m.id), depth)
                }
                Item::Fixed(f) => self
                    .line(&format!("w.be({}, 0x{:x})", f.bits, f.value), depth),
                Item::Pad(p) => {
                    self.line(&format!("w.zeros({})", p.bits), depth)
                }
                Item::TailPad(p) => {
                    self.line(&format!("w.zeros({})", p.bits), depth)
                }
                Item::TailSeek(t) => {
                    let back = tail_back(t, write_ref, &w);
                    self.line(&format!("w.seek_tail({back})"), depth);
                }
                Item::LengthEnd(l) => {
                    let lc = cx.local(&l.local);
                    self.line(
                        &format!(
                            "w.patch_span(l{}, {}, {}, {}, {})",
                            lc.id,
                            lc.vt().enc.bits(),
                            pb(le(lc.vt())),
                            py_opt(lc.length),
                            pstr(&lc.name)
                        ),
                        depth,
                    );
                }
                Item::Transform(t) => {
                    // Write its items, then what the transform makes of
                    // them.
                    let t = t.get(recs);
                    let s = t.start;
                    self.line(&format!("_t{s} = w.pos"), depth);
                    self.write_items(n, &t.items, depth, where_, names);
                    if let Some(l) = &t.length {
                        self.patch_length(l, depth);
                    }
                    for c in &t.patches {
                        self.patch(c.get(recs), depth, true);
                    }
                    if t.keeps {
                        // For checks of what follows it (see late_patch).
                        self.line(&format!("_p{s} = w.copy_out(_t{s})"), depth);
                    }
                    self.line(
                        &format!(
                            "w.transform(_t{s}, {}, {}, {}, {})",
                            transform_hook(t.encode.as_ref(), recs),
                            py_opt(t.raw),
                            t.out_cap,
                            pstr(&t.name)
                        ),
                        depth,
                    );
                }
                Item::Require(r) => self.require(r, &place, depth),
                Item::Verify(v) => self.patch(v.check.get(recs), depth, false),
                Item::Fill(f) => self.fill(f, "w", write_ref, depth),
                Item::Cond(c) => {
                    let t: Vec<String> =
                        c.criteria.iter().map(|t| cx.term(t, &place)).collect();
                    self.line(&format!("if {}:", and(&t)), depth);
                    self.write_items(n, &c.items, depth + 1, where_, names);
                }
                Item::Segment(s) => {
                    let s = s.get(recs);
                    let lc = cx.local(&s.local);
                    let id = lc.id;
                    if s.first {
                        // Encode the whole value, then write each segment's
                        // bits.
                        self.line(
                            &format!("w, w{id} = pk.segment_writer(), w"),
                            depth,
                        );
                        self.write_value(
                            lc.vt(),
                            &place(&s.local),
                            &pstr(&lc.name),
                            write_ref,
                            depth,
                        );
                        self.line(
                            &format!(
                                "s{id}, w = pk.segment_bits(w, {}), w{id}",
                                s.total
                            ),
                            depth,
                        );
                    }
                    let mask: BigInt = (BigInt::from(1) << s.bits as u32) - 1;
                    self.line(
                        &format!(
                            "w.be({}, (s{id} >> {}) & 0x{mask:x})",
                            s.bits, s.shift
                        ),
                        depth,
                    );
                }
                Item::Value(v) if v.assembled != 0 => {}
                Item::Value(v) => {
                    let lc = cx.local(&v.local);
                    let id = lc.id;
                    if lc.computed() {
                        self.line(&format!("l{id} = w.pos"), depth);
                        self.line(
                            &format!("w.be({}, 0)", lc.vt().enc.bits()),
                            depth,
                        );
                        continue;
                    }
                    let x = place(&v.local);
                    let f = pstr(&lc.name);
                    // A value a copy is fixed at is written as its literal.
                    if lc.optional && !n.fixed.contains_key(&v.local) {
                        self.line(&format!("if {x} is None:"), depth);
                        self.line(
                            &format!("raise pk.PacketError(\"Missing\", {f})"),
                            depth + 1,
                        );
                    }
                    let vt = written(n, &v.local, recs);
                    self.write_value(&vt, &x, &f, write_ref, depth);
                }
                Item::EndSeek(_) | Item::NextSeek(_) => {
                    panic!("an item that only compiling has")
                }
            }
        }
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
                let size = |d: &DynSize| match &d.member {
                    Some(m) if !m.is_empty() => format!("{x}.{m}"),
                    _ => r.call(d),
                };
                let inner = Ref {
                    size: &size,
                    place: r.place,
                };
                let this = |_: &Shared<Local>| x.to_string();
                for c in &e.checks {
                    self.require(c, &this, depth);
                }
                let mut start = String::new();
                if e.transform.is_some() {
                    // Write the members, then what the transform makes of
                    // them.
                    self.transforms += 1;
                    start = format!("_x{}", self.transforms);
                    self.line(&format!("{start} = w.pos"), depth);
                }
                for m in &e.members {
                    if m.skip != 0 {
                        self.line(&format!("w.zeros({})", m.skip), depth);
                    }
                    // What a copy is fixed at is written, not a field.
                    let v = match &m.fixed {
                        Some(fx) => literal(&m.vtype, &fx.value),
                        None => format!("{x}.{}", m.ident),
                    };
                    self.write_value(&m.vtype, &v, f, inner, depth);
                }
                if e.pad != 0 {
                    self.line(&format!("w.zeros({})", e.pad), depth);
                }
                if let Some(t) = &e.transform {
                    let raw = py_opt(t.raw);
                    self.line(
                        &format!(
                            "w.transform({start}, {}, {raw}, {raw}, {f})",
                            transform_hook(t.encode.as_ref(), cx.recs)
                        ),
                        depth,
                    );
                }
            }
            Encoding::Array(e) => {
                // Loop variables are numbered by depth: an aggregate
                // element may hold another array.
                let (i, el) = (format!("_i{depth}"), format!("_e{depth}"));
                self.line(
                    &format!("pk.check_size({x}, {}, {f})", count(e, r, f)),
                    depth,
                );
                self.line(&format!("for {i}, {el} in enumerate({x}):"), depth);
                if !matches!(e.gap, Count::Int(0)) {
                    self.line(&format!("if {i}:"), depth + 1);
                    self.line(
                        &format!("w.skip({}, {f})", gap_expr(e, r, f)),
                        depth + 2,
                    );
                }
                self.write_value(&e.elem, &el, f, r, depth + 1);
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
                        size(d, &r.call(d), f)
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
            }
        }
    }

    /// Writes the statements padding to the end of a container with a size;
    /// they raise BadSize if the container's entries go past it.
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
        let n = count_expr(&it.size, r, &f);
        self.line(&format!("e = {} + {n}", mark(it.start)), depth);
        self.line(&format!("if {rw}.pos > e:"), depth);
        self.line(
            &format!("raise pk.PacketError(\"BadSize\", {f})"),
            depth + 1,
        );
        if rw == "r" {
            self.line(&format!("r.pad(e - r.pos, {f})"), depth);
        } else {
            self.line("w.zeros(e - w.pos)", depth);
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

    /// Writes the statement filling in a packet length field from what has
    /// been written.
    ///
    /// # Arguments
    ///
    /// * `l`     - The field.
    /// * `depth` - The statement's indentation level.
    fn patch_length(&mut self, l: &Shared<Local>, depth: usize) {
        let lc = self.cx.local(l);
        self.line(
            &format!(
                "w.patch_length(l{}, {}, {}, {}, {})",
                lc.id,
                lc.vt().enc.bits(),
                pb(le(lc.vt())),
                py_opt(lc.length),
                pstr(&lc.name)
            ),
            depth,
        );
    }

    /// Writes the statements checking the packet length field and the
    /// checksums when decoding ends.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `depth` - The statements' indentation level.
    fn finish(&mut self, n: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        if let Some(l) = n.length_field(recs) {
            self.line(&format!("r.finish({})", self.cx.name(&l)), depth);
        }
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
        let f = pstr(&lc.name);
        let (start, end) = self.cx.region(c, "r");
        let mask: BigInt = (BigInt::from(1) << lc.vt().enc.bits() as u32) - 1;
        self.line(
            &format!(
                "if r.checksum({}, {start}, {end}, {f}) & 0x{mask:x} != v{}:",
                pspec(&c.spec, self.cx.recs),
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
    fn patch(&mut self, c: &Check, depth: usize, early: bool) {
        if c.late.is_some() || c.stop.is_some() != early {
            return;
        }
        let lc = self.cx.local(&c.local);
        let (start, end) = self.cx.region(c, "w");
        self.line(
            &format!(
                "w.patch_checksum({}, {start}, {end}, l{}, {}, {}, {})",
                pspec(&c.spec, self.cx.recs),
                lc.id,
                lc.vt().enc.bits(),
                pb(le(lc.vt())),
                pstr(&lc.name)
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
        let fields: Vec<String> = n
            .fields
            .iter()
            .map(|(name, lc)| format!("{name}={}", self.cx.v(lc)))
            .collect();
        format!("{}({})", n.ident, fields.join(", "))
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
        self.line("@dataclass(slots=True)", 0);
        self.line(&format!("class {}(pk.Packet):", n.ident), 0);
        self.line(&format!("\"\"\"{what} ``{}``.", n.key), 1);
        let fixed = n
            .fixed
            .0
            .iter()
            .map(|(lc, v)| (cx.local(lc).name.clone(), lit_repr(v)));
        if let Some(text) = super::common::fixed_by_inheritance(fixed, "``") {
            self.blank();
            self.line(&text, 1);
        }
        let length = ns.length_field(recs);
        if let Some(l) = &length {
            self.blank();
            self.line(
                &format!(
                    "``{}`` is the packet length: computed when encoding, \
                     checked when decoding.",
                    cx.local(l).name
                ),
                1,
            );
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
        for note in notes(n) {
            self.blank();
            for text in tcs_xtce_format::textwrap::wrap(&note, 72, "", "") {
                self.line(&text, 1);
            }
        }
        self.line("\"\"\"", 1);
        self.blank();
        self.line(&format!("NAME: ClassVar[str] = {}", pstr(&n.key)), 1);
        self.line(&format!("MAX_BYTES: ClassVar[int] = {}", n.max_bytes), 1);
        if !n.fields.is_empty() {
            self.blank();
        }
        for (name, lc) in &n.fields {
            let l = cx.local(lc);
            let vt = l.vt();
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
                        default(vt, l.initial.as_ref())
                    ),
                    1,
                );
            }
            let doc = if vt.doc.is_empty() {
                String::new()
            } else {
                format!("; {}", vt.doc)
            };
            let cond = if l.optional {
                "; present only when its include condition holds"
            } else {
                ""
            };
            self.line(
                &format!("\"\"\"``{}`` ({}{doc}{cond})\"\"\"", l.key, vt.key),
                1,
            );
        }
        self.blank();
        self.line("@classmethod", 1);
        self.line(
            &format!(
                "def decode_prefix(cls, data) -> tuple[{}, int]:",
                n.ident
            ),
            1,
        );
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Decodes a ``{}`` packet that starts at the first byte of \
                     ``data``.",
                    n.key
                ),
                params: &[("data", "The packet's bytes, and any after it.")],
                returns: Some("The packet and the number of bytes it takes."),
                raises: &[(
                    "pk.PacketError",
                    "The bytes aren't such a packet, or it can't be decoded; \
                     its ``kind`` says why.",
                )],
                ..Doc::default()
            },
        );
        self.need_hooks(&n.hooks, 2);
        self.line("r = pk.BitReader(data)", 2);
        if check_unused(cx.m) {
            self.line("r.set_check_unused(True)", 2);
        }
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let chain = ns.chain(recs);
        for node in &chain {
            let node = node.get(recs);
            self.mismatch(&node.criteria, &node.key, &v_place, 2);
            self.read_items(&node.items, 2, &node.key, false);
        }
        self.mismatch(&n.own_criteria, &n.key, &v_place, 2);
        self.finish(ns, 2);
        self.line(
            &format!("return {}, {}", self.construct(n), self.used(n)),
            2,
        );
        self.blank();
        self.line("def encode_into(self, w: pk.BitWriter) -> None:", 1);
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Encodes this ``{}`` packet with a writer, after what it \
                     has written.",
                    n.key
                ),
                params: &[("w", "The writer.")],
                raises: &[(
                    "pk.PacketError",
                    "A field's value can't be encoded; its ``kind`` says why.",
                )],
                ..Doc::default()
            },
        );
        let body = self.out.len();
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
                    size_args(d)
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
        let place = |lc: &Shared<Local>| cx.place(n, lc, &names);
        for node in &chain {
            let node = node.get(recs);
            let mine: Vec<Term> = node
                .criteria
                .iter()
                .filter(|c| {
                    c.locals(recs).iter().any(|lc| names.contains_key(lc))
                })
                .cloned()
                .collect();
            self.mismatch(&mine, &node.key, &place, 2);
        }
        for node in &chain {
            let node = node.get(recs);
            self.write_items(n, &node.items, 2, &node.key, &names);
        }
        if let Some(l) = &length {
            self.patch_length(l, 2);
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
            self.patch(c.get(recs), 2, false);
        }
        if self.out.len() == body {
            // A packet without entries, such as a meta-command without a
            // command container, writes nothing.
            self.line("pass", 2);
        }
        self.blank();
        self.alarms(n, &place);
        self.validity(n, &place);
        self.algorithms(n, &place);
        self.describe(n);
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
            let func = describer(l.vt());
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
    /// * `place` - Gives the expression for a Local.
    fn alarms(&mut self, n: &'m Node, place: Place<'_>) {
        let cx = self.cx;
        let returns = format!(
            "(name, alarm level) for each value with an alarm, the name \
             with its indices, such as ``grid[2][5]``, and the level None \
             when the value is absent.  {ALARMS_RETURN}"
        );
        self.line("def alarms(self) -> list:", 1);
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Evaluates the alarms of this ``{}`` packet's values.  \
                     Alarms that depend on earlier samples count only this \
                     one (see ``monitor``).",
                    n.key
                ),
                returns: Some(&returns),
                ..Doc::default()
            },
        );
        self.line("out: list = []", 2);
        for a in &n.alarms {
            self.line(&format!("self._alarm_{}(out)", a.name), 2);
        }
        self.line("return out", 2);
        self.blank();
        self.line(
            "def monitor(self, m: AlarmMonitor, t: float = 0.0) -> list:",
            1,
        );
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Evaluates the alarms of this ``{}`` packet's values like \
                     ``alarms()``, counting the earlier samples for change \
                     ranges, minViolations and minConformance.",
                    n.key
                ),
                params: &MONITOR_PARAMS,
                returns: Some(&returns),
                ..Doc::default()
            },
        );
        self.line("out: list = []", 2);
        for a in &n.alarms {
            if site_state(cx.m, a).is_some() {
                self.line(&format!("self._monitor_{}(m, t, out)", a.name), 2);
            } else {
                self.line(&format!("self._alarm_{}(out)", a.name), 2);
            }
        }
        self.line("return out", 2);
        self.blank();
        for a in &n.alarms {
            self.site_walk(n, a, place, false);
            self.site_level(a, place, false);
            if site_state(cx.m, a).is_some() {
                self.site_walk(n, a, place, true);
                self.site_level(a, place, true);
            }
        }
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
                     list) -> None:",
                    a.name
                ),
                1,
            );
        } else {
            self.line(
                &format!("def _alarm_{}(self, out: list) -> None:", a.name),
                1,
            );
        }
        let summary = format!(
            "Adds the alarm of ``{}`` (``{}``) to a list{}.",
            a.pattern,
            l.key,
            if live {
                ", counting the earlier samples that ``m`` keeps and \
                 recording this one there"
            } else {
                ""
            }
        );
        let out = ("out", "The list.");
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[2..] },
                ..Doc::default()
            },
        );
        let valid = match validity_of(n, &a.local) {
            Some(v) => format!("self._valid_{v}() is not False"),
            None => "True".into(),
        };
        self.line(&format!("valid = {valid}"), 2);
        let pat = pstr(&a.pattern);
        self.line(&format!("v0 = {}", place(&a.local)), 2);
        if l.optional {
            self.line("if v0 is None:", 2);
            if !a.in_array() {
                self.line(&format!("out.append(({pat}, None))"), 3);
            }
            self.line("return", 3);
        }
        let mut vt: &VType = l.vt();
        let (mut d, mut depth) = (0usize, 2usize);
        let mut ix = "()".to_string();
        let mut k = "0".to_string();
        for step in &a.steps {
            match (step, &vt.enc) {
                (SiteStep::Member(i), Encoding::Aggregate(e)) => {
                    let m = &e.members[*i as usize];
                    self.line(&format!("v{} = v{d}.{}", d + 1, m.ident), depth);
                    vt = &m.vtype;
                }
                (SiteStep::Elements, Encoding::Array(e)) => {
                    let (sizes, starts, dims) = e.index_dims();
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
                    ix = if ix == "()" {
                        format!("ix{d}")
                    } else {
                        format!("{ix} + ix{d}")
                    };
                    k = format!(
                        "({k}) * {} + i{d}",
                        e.count.max_total().max(1)
                    );
                    vt = &e.elem;
                }
                _ => panic!("a site's step that doesn't fit its type"),
            }
            d += 1;
        }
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
        self.line(
            &format!("out.append(({name}, {call} if valid else None))"),
            depth,
        );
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
    fn site_level(&mut self, a: &'m AlarmSite, place: Place<'_>, live: bool) {
        let cx = self.cx;
        let vt = site_type(cx.local(&a.local).vt(), a);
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
        let summary = format!(
            "Gives the level the alarm of ``{}`` gives a value{}.",
            a.pattern,
            if live {
                ", counting the earlier samples its state keeps and \
                 recording this one there"
            } else {
                ", on this sample alone"
            }
        );
        let params = [
            ("x", "The value."),
            ("s", "Its state, read and updated."),
            MONITOR_PARAMS[1],
        ];
        self.doc(
            2,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[..1] },
                returns: Some("The level."),
                ..Doc::default()
            },
        );
        if live {
            self.line("mv = mc = 1", 2);
        }
        self.line("lv = 0", 2);
        let al = &a.alarm;
        for (k, (ctx, ad)) in al.contexts.iter().enumerate() {
            let AlarmContext::Bound(terms) = ctx else {
                panic!("an alarm bound to the packet")
            };
            let t: Vec<String> =
                terms.iter().map(|c| cx.term(c, place)).collect();
            let kw = if k == 0 { "if" } else { "elif" };
            self.line(&format!("{kw} {}:", and(&t)), 2);
            self.alarm_def(ad, kind, place, 3, live);
        }
        if !al.contexts.is_empty() {
            if let Some(def) = &al.default {
                self.line("else:", 2);
                self.alarm_def(def, kind, place, 3, live);
            }
        } else if let Some(def) = &al.default {
            self.alarm_def(def, kind, place, 2, live);
        }
        if live {
            if al.history() != 0 {
                self.line("s.push(pk.int_float(x), t)", 2);
            }
            self.line("return pk.AlarmLevel(s.update(lv, mv, mc))", 2);
        } else {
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
                    ..Doc::default()
                },
            );
            let absent: Vec<String> = validity_inputs(lc, terms, cx.recs)
                .iter()
                .map(|x| format!("{} is None", place(x)))
                .collect();
            if !absent.is_empty() {
                self.line(&format!("if {}:", absent.join(" or ")), 2);
                self.line("return None", 3);
            }
            let t: Vec<String> =
                terms.iter().map(|c| cx.term(c, place)).collect();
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
    /// * `n`     - The packet.
    /// * `place` - Gives the expression for a Local.
    fn algorithms(&mut self, n: &Node, place: Place<'_>) {
        let cx = self.cx;
        let recs = cx.recs;
        self.line("def algorithms(self) -> list:", 1);
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Evaluates the MathAlgorithms that a ``{}`` packet \
                     triggers, from this one's values.",
                    n.key
                ),
                returns: Some(
                    "(output, value) for each; the value is None when an \
                     input is absent or a custom algorithm's function isn't \
                     set or fails.",
                ),
                ..Doc::default()
            },
        );
        self.line("return [", 2);
        for alg in &n.algorithms {
            let name = pstr(&alg.name);
            if let Some(h) = &alg.hook {
                let h = h.get(recs);
                self.line(
                    &format!(
                        "({name}, pk.algorithm_hook(HOOKS, {}, ({}), {}, {})),",
                        pstr(&h.ident),
                        cx.hook_args(&alg.inputs, place),
                        h.outputs,
                        alg.index
                    ),
                    3,
                );
                continue;
            }
            let expr = alg.expr.as_ref().expect("a MathAlgorithm's expression");
            let mut value = cx.math_expr(expr, "x", place);
            let absent: Vec<String> = inputs(expr, recs)
                .iter()
                .filter(|lc| cx.local(lc).optional)
                .map(|lc| format!("{} is None", place(lc)))
                .collect();
            if !absent.is_empty() {
                value = format!("None if {} else {value}", absent.join(" or "));
            }
            self.line(&format!("({name}, {value}),"), 3);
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
    /// * `ad`    - The alarm definition.
    /// * `kind`  - The kind of value `x` is.
    /// * `place` - Gives the expression for a Local.
    /// * `depth` - The statements' indentation level.
    /// * `live`  - Whether to apply its change ranges (on AlarmState `s`, at
    ///             time `t`) and set `mv` and `mc` to its minViolations and
    ///             minConformance.
    fn alarm_def(
        &mut self,
        ad: &'m AlarmDef,
        kind: &str,
        place: Place<'_>,
        depth: usize,
        live: bool,
    ) {
        let start = self.out.len();
        if let (true, Some(c)) = (live, &ad.change) {
            self.line(
                &format!(
                    "d = s.change(pk.int_float(x), t, {}, {}, {})",
                    c.samples,
                    pb(c.per_second),
                    pb(c.percent)
                ),
                depth,
            );
            self.line("if d is not None:", depth);
            for b in &c.bands {
                self.band(b, "d", depth + 1);
            }
            if c.bands.is_empty() {
                self.line("pass", depth + 1);
            }
        }
        if live && (ad.min_violations, ad.min_conformance) != (1, 1) {
            self.line(
                &format!(
                    "mv, mc = {}, {}",
                    ad.min_violations, ad.min_conformance
                ),
                depth,
            );
        }
        for b in &ad.bands {
            self.band(b, "x", depth);
        }
        if kind == "enum" && (!ad.labels.is_empty() || ad.default != 0) {
            let labels: String = ad
                .labels
                .iter()
                .map(|(lo, hi, lv)| format!("({lo}, {hi}, {lv}), "))
                .collect();
            self.line(
                &format!(
                    "lv = max(lv, pk.enum_alarm(x, ({}), {}))",
                    labels.trim_end(),
                    ad.default
                ),
                depth,
            );
        }
        if kind == "string" && (!ad.patterns.is_empty() || ad.default != 0) {
            let mut pats = String::new();
            for (dfa, lv) in &ad.patterns {
                pats += &format!("({}, {lv}), ", self.dfa(dfa));
            }
            self.line(
                &format!(
                    "lv = max(lv, pk.pattern_alarm(x, ({}), {}))",
                    pats.trim_end(),
                    ad.default
                ),
                depth,
            );
        }
        if let Some(custom) = &ad.custom {
            let CustomAlarm::Bound(h, ins) = custom else {
                panic!("a custom alarm bound to the packet")
            };
            self.line(
                &format!(
                    "lv = max(lv, pk.alarm_hook(HOOKS, {}, ({})))",
                    pstr(&h.get(self.cx.recs).ident),
                    self.cx.hook_args(ins, place)
                ),
                depth,
            );
        }
        for (level, terms) in &ad.conditions {
            let AlarmCriteria::Bound(terms) = terms else {
                panic!("alarm conditions bound to the packet")
            };
            let t: Vec<String> =
                terms.iter().map(|c| self.cx.term(c, place)).collect();
            self.line(&format!("if {}:", and(&t)), depth);
            self.line(&format!("lv = max(lv, {level})"), depth + 1);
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
        let members: Vec<&str> = k
            .members
            .iter()
            .map(|m| m.get(recs).ident.as_str())
            .collect();
        let members = members.join(", ");
        self.line(&format!("MEMBERS: ClassVar[tuple] = ({members},)"), 1);
        self.blank();
        self.line("@staticmethod", 1);
        self.line(
            &format!(
                "def decode_prefix(data) -> tuple[Union[{members}], int]:"
            ),
            1,
        );
        self.doc(
            2,
            Doc {
                summary: &format!(
                    "Decodes a packet derived from ``{}`` that starts at the \
                     first byte of ``data``: reads the root's entries, then \
                     picks the first child (in document order) whose criteria \
                     match, recursively.",
                    root.key
                ),
                params: &[("data", "The packet's bytes, and any after it.")],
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
        self.need_hooks(&items_hooks(&root.items, recs), 2);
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
    /// `--resolve-open unused-bits:check`.
    fn used(&self, n: &Node) -> String {
        if check_unused(self.cx.m) {
            return format!("r.used_checked({})", pstr(&n.key));
        }
        "r.used()".into()
    }

    /// Writes the statements that pick the packet a kind decodes: each
    /// child whose criteria hold has its entries read, recursively; a
    /// concrete container's packet is returned, and an abstract one raises
    /// NoMatch.
    ///
    /// # Arguments
    ///
    /// * `ns`    - The container whose children are tried.
    /// * `depth` - The statements' indentation level.
    fn dispatch(&mut self, ns: &Shared<Node>, depth: usize) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        for cs in &n.children {
            let c = cs.get(recs);
            if c.error.as_deref().is_some_and(|e| !e.is_empty()) {
                continue;
            }
            let t: Vec<String> =
                c.criteria.iter().map(|x| cx.term(x, &v_place)).collect();
            let cond = if t.is_empty() { "True".into() } else { and(&t) };
            self.need_hooks(&terms_hooks(&c.criteria, recs), depth);
            self.line(&format!("if {cond}:"), depth);
            self.need_hooks(&items_hooks(&c.items, recs), depth + 1);
            self.read_items(&c.items, depth + 1, &c.key, false);
            self.dispatch(cs, depth + 1);
        }
        let no_match =
            format!("raise pk.PacketError(\"NoMatch\", {})", pstr(&n.key));
        if n.abstract_ {
            self.line(&no_match, depth);
            return;
        }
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
        },
        source,
        dfas: Vec::new(),
        transforms: 0,
        out: Vec::new(),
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
