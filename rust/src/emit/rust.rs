//! The Rust generator: writes a Rust module of a mission's packet codecs,
//! which run on `tcsxtce::packet`. Ported from the Python parser's
//! `emit_rust.py`, which it replaced, giving the same text.
//!
//! The text is written before rustfmt: the command line formats it.

use std::collections::HashMap;

use num_bigint::BigInt;
use num_traits::ToPrimitive;
use tcsxtce_parse::compile::types::eng_limits;
use tcsxtce_parse::dump::{Mut, Shared};
use tcsxtce_parse::model::{
    stream_functions, walk, AggregateEnc, AlarmDef, AlarmSite, ArrayEnc, Band,
    CalCase, Calibrator, Check, ContextCal, Count, Dfa, DynSize, Encoding,
    Expr, Fill, Hook, Input, IntEnc, Item, Kind, Lit, Local, Mission, Node,
    Num, Order, PathStep, Records, Require, Seek, SiteStep, Span, Spec, Spline,
    Stream, TailSeek, Term, VType, Watched, NARROW_MAX_BYTES,
};

use super::alarm_plan::{branches, raises, Branch, Raise};
use super::common::{
    binary_cap, check_unused, checks_hooks, checks_labels, checks_range,
    doc_header, empty, fast_order, field_range, flt, header_lines, hex_items,
    hook_doc, ident, inputs, int_bytes, int_enc, int_encoding, invertible,
    items_hooks, lit_f64, lit_int, lit_repr, lit_truth, lsb_bytes, mark,
    math_op, math_value, notes, num_lit, num_str, py_opt, rounding, site_state,
    site_type, size_args, str_cap, stream_doc, stream_fn, string_spec,
    terms_hooks, tf, validity_inputs, validity_of, wire_region, written, Doc,
    Lang, Place, RawEnc, Ref, ALARMS_RETURN, MONITOR_PARAMS,
};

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
        "int" if vt.width() > 128 => wide_type(vt),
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

/// Writes an f64 literal, infinities included.
///
/// # Arguments
///
/// * `x` - The value.
///
/// # Returns
///
/// The literal.
fn rflt(x: f64) -> String {
    if x.is_infinite() {
        return if x > 0.0 {
            "f64::INFINITY"
        } else {
            "f64::NEG_INFINITY"
        }
        .into();
    }
    flt(x) + "_f64"
}

/// Names the Rust type of a kind of hook.
///
/// # Arguments
///
/// * `kind` - The kind, such as `checksum`.
///
/// # Returns
///
/// The function type.
///
/// # Panics
///
/// For a kind of hook the parser doesn't make.
fn hook_type(kind: &str) -> &'static str {
    match kind {
        "criterion" => "fn(&[f64]) -> bool",
        "algorithm" => "fn(&[f64], &mut [f64]) -> bool",
        "alarm" => "fn(&[f64]) -> u8",
        "checksum" => "fn(&[u8], usize, usize) -> u64",
        "binary_from" => "fn(&[u8], &mut [u8]) -> Option<(usize, usize)>",
        "binary_to" => "fn(&[u8], &mut [u8]) -> Option<usize>",
        "time_from" => "fn(&[u8]) -> Option<(usize, f64)>",
        "time_to" => "fn(f64, &mut [u8]) -> Option<usize>",
        k => panic!("unknown kind of hook {k}"),
    }
}

/// Names the bnum type an integer of more than 64 bits is computed in:
/// its own type, for more than 128 bits.
///
/// # Arguments
///
/// * `vt` - The integer's type.
///
/// # Returns
///
/// `pk::Int<N>` or `pk::Uint<N>`, `N` its bytes.
fn wide_type(vt: &VType) -> String {
    let s = if vt.signed() { "Int" } else { "Uint" };
    format!("pk::{s}<{}>", vt.width() / 8)
}

/// Names the Rust type an enumeration holds its value in.
///
/// # Arguments
///
/// * `vt` - The enumeration's type.
///
/// # Returns
///
/// `i64`, or for an integer encoding of more than 64 bits, the type a wide
/// integer of that encoding has.
fn enum_repr(vt: &VType) -> String {
    if !vt.wide() {
        return "i64".into();
    }
    if vt.width() == 128 {
        return format!("{}128", if vt.signed() { 'i' } else { 'u' });
    }
    wide_type(vt)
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
/// A `u128` or `i128` literal for 128 bits, else a bnum value built from
/// its little-endian bytes.
fn wide_literal(vt: &VType, v: &BigInt) -> String {
    if vt.width() == 128 {
        return format!("{v}{}128", if vt.signed() { 'i' } else { 'u' });
    }
    let b = int_bytes(v, (vt.width() / 8) as usize, true, vt.signed());
    format!(
        "{}::from_le_bytes([{}])",
        wide_type(vt).replace('<', "::<"),
        hex_items(&b)
    )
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
        "float" => flt(lit_f64(v)) + "_f64",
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

/// A field of a generated struct, for its Default: its type, its
/// initialValue and whether it is optional.
type InitField<'a> = (&'a VType, Option<&'a Lit>, bool);

/// Says whether any of a struct's fields starts with an initialValue.
///
/// # Arguments
///
/// * `fields` - Each field's type, initialValue and whether it is optional.
///
/// # Returns
///
/// Whether one does, which its Default must then give.
fn has_initial(fields: &[InitField<'_>]) -> bool {
    fields.iter().any(|(vt, v, opt)| {
        v.is_some()
            && !opt
            && !matches!(vt.kind.as_str(), "array" | "aggregate")
    })
}

/// Writes a spline's points as a Rust slice.
///
/// # Arguments
///
/// * `cal` - The spline.
///
/// # Returns
///
/// The slice of (raw, calibrated) pairs.
fn points(cal: &Spline) -> String {
    let p: Vec<String> = cal
        .points
        .iter()
        .map(|(a, b)| format!("({}, {})", flt(*a), flt(*b)))
        .collect();
    format!("&[{}]", p.join(", "))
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
        Order::LeYamcs => list("le-yamcs".chars().map(String::from).collect()),
        Order::LeSpp => list("le-spp".chars().map(String::from).collect()),
    }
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
    if fast_order(e) {
        let order = if e.little_endian() { "le" } else { "be" };
        return format!("r.{order}({bits}, {f})?");
    }
    match e.order() {
        Order::LeYamcs => return format!("r.le_yamcs({bits}, {f})?"),
        Order::LeSpp => return format!("r.le_spp({bits}, {f})?"),
        _ => {}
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
    if fast_order(e) {
        let order = if e.little_endian() { "le" } else { "be" };
        return format!("w.{order}({bits}, {raw})?;");
    }
    match e.order() {
        Order::LeYamcs => return format!("w.le_yamcs({bits}, {raw})?;"),
        Order::LeSpp => return format!("w.le_spp({bits}, {raw}, {f})?;"),
        _ => {}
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

/// Gives the bytes of the bnum integer that holds a raw field.
///
/// # Arguments
///
/// * `bits` - The bits of the field, more than 64.
///
/// # Returns
///
/// 16 up to 128 bits, as a u128 has, and otherwise the whole bytes the bits
/// fill.
fn wide_bytes(bits: i64) -> i64 {
    if bits <= 128 {
        16
    } else {
        (bits + 7) / 8
    }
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
    // A bit more than the field, so that an unsigned value stays positive.
    let n = (e.bits + 8) / 8;
    let mut raw = format!(
        "r.wide::<{n}>({}, {}, {}, {f})?",
        e.bits,
        tf(e.lsb),
        byte_order(e)
    );
    if e.bcd() {
        raw = format!(
            "pk::wide_bcd_decode({raw}, {}, {}, {f})?",
            e.bits,
            tf(e.encoding == "packedBCD")
        );
    }
    format!("!{raw}.is_zero()")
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
    let n = (e.bits + 8) / 8;
    let raw = format!(
        "pk::wide_from_unsigned(pk::widen::<{n}, _>({x} as \
         u8).cast_unsigned(), {}, {f})?",
        e.bits
    );
    format!(
        "w.wide({}, {}, {}, &{raw}.to_le_bytes())?;",
        e.bits,
        tf(e.lsb),
        byte_order(e)
    )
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
/// The expression: a `u128` or `i128` for 128 bits, else the bnum integer.
fn read_wide(vt: &VType, f: &str) -> String {
    let e = int_encoding(vt);
    let n = vt.width() / 8;
    let mut x = format!(
        "r.wide::<{n}>({}, {}, {}, {f})?",
        e.bits,
        tf(e.lsb),
        byte_order(e)
    );
    if e.bcd() {
        x = format!(
            "pk::wide_bcd_decode({x}, {}, {}, {f})?",
            e.bits,
            tf(e.encoding == "packedBCD")
        );
    }
    if vt.signed() {
        x = format!(
            "pk::wide_to_signed({x}, {}, IntEncoding::{})",
            e.bits,
            int_enc(vt)
        );
    }
    if n == 16 {
        let s = if vt.signed() { 'i' } else { 'u' };
        x = format!("{s}128::from_le_bytes({x}.to_le_bytes())");
    }
    x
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
    let t = wide_type(vt).replace('<', "::<");
    let v = format!("{t}::from_le_bytes(({x}).to_le_bytes())");
    let raw = if e.bcd() {
        format!(
            "pk::wide_bcd_encode({v}, {}, {}, {f})?",
            e.bits,
            tf(e.encoding == "packedBCD")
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
    format!(
        "w.wide({}, {}, {}, &{raw}.to_le_bytes())?;",
        e.bits,
        tf(e.lsb),
        byte_order(e)
    )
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
                parts.push(
                    describe(&m.vtype, &format!("({x}).{}", m.ident)) + ";",
                );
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
        "int" if vt.width() > 128 => {
            let s = if vt.signed() { "int" } else { "uint" };
            format!("pk::write_{s}({x}, f)?")
        }
        _ => format!("write!(f, \"{{}}\", {x})?"),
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
        k => panic!("unknown checksum {k}"),
    };
    match spec {
        Spec::Crc(width, poly, init, fin, ref_in, ref_out) => format!(
            "pk::Checksum::Crc {{ width: {width}, poly: 0x{poly:x}, init: \
             0x{init:x}, final_xor: 0x{fin:x}, reflect_data: {}, \
             reflect_remainder: {} }}",
            tf(*ref_in),
            tf(*ref_out)
        ),
        Spec::Custom(h) => {
            let i = &h.get(recs).ident;
            format!(
                "pk::Checksum::Custom(*hooks::{}.get().ok_or(\
                 PacketError::NoAlgorithm {{ name: {} }})?)",
                i.to_uppercase(),
                rstr(i)
            )
        }
        Spec::Named(n, None) => format!("pk::Checksum::{}", name(n)),
        Spec::Named(n, Some(b)) => format!("pk::Checksum::{}({b})", name(n)),
        Spec::Xor(b) => format!("pk::Checksum::Xor({b})"),
        Spec::Parity(odd) => format!("pk::Checksum::Parity({})", tf(*odd)),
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

    /// Writes the expression of a MathOperationCalibrator or MathAlgorithm
    /// tree.
    ///
    /// # Arguments
    ///
    /// * `e`     - The tree.
    /// * `x`     - The expression for the value being calibrated, which
    ///             `Raw` stands for.
    /// * `place` - Gives the expression for a Local whose value the tree uses.
    ///
    /// # Returns
    ///
    /// An f64 expression; it can't fail, so it needs no field name for
    /// errors, which the Python's takes.
    fn math_expr(&self, e: &Expr, x: &str, place: Place<'_>) -> String {
        match e {
            Expr::Const(c) => format!("({})", flt(*c)),
            Expr::Raw => x.into(),
            Expr::Value(r) => {
                let r = r.get(self.recs);
                let lc = r.local.expect("a bound value");
                math_value(
                    r.vtype.as_ref().expect("a bound value's type"),
                    &reach(
                        &place(&lc),
                        &r.member,
                        &rstr(&self.local(&lc).name),
                    ),
                    Lang::Rust,
                )
            }
            Expr::Op(op, a) => {
                let args: Vec<String> =
                    a.iter().map(|a| self.math_expr(a, x, place)).collect();
                if matches!(op.as_str(), "+" | "-" | "*") {
                    return format!("({} {op} {})", args[0], args[1]);
                }
                let b = args.get(1).map_or("0.0", String::as_str);
                format!(
                    "pk::math(pk::MathOperator::{}, {}, {b})",
                    math_op(op),
                    args[0]
                )
            }
        }
    }

    /// Writes the expression calibrating a raw value.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The calibrator, or `None` for none.
    /// * `x`     - The f64 expression for the raw value.
    /// * `f`     - The field's name, as a Rust string literal, for errors.
    /// * `place` - Gives the expression for a Local that the calibrator uses.
    ///
    /// # Returns
    ///
    /// The f64 expression for the engineering value; a spline's fails with
    /// Calibration when the value is outside it.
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
                format!("pk::polynomial({x}, &[{}])", terms.join(", "))
            }
            Some(Calibrator::Spline(s)) => {
                let ext = tf(s.extrapolate);
                if !s.orders.is_empty() {
                    let orders: Vec<String> =
                        s.orders.iter().map(i64::to_string).collect();
                    return format!(
                        "pk::spline_orders({x}, {}, &[{}], {ext}, {f})?",
                        points(s),
                        orders.join(", ")
                    );
                }
                format!(
                    "pk::spline({x}, {}, {}, {ext}, {f})?",
                    points(s),
                    s.order
                )
            }
            Some(Calibrator::Math(m)) => format!(
                "{{ let x: f64 = {x}; {} }}",
                self.math_expr(&m.expr, "x", place)
            ),
            Some(Calibrator::Context(c)) => format!(
                "{{ let x: f64 = {x}; {} }}",
                self.choose(c, &|c| self.apply_cal(c, "x", f, place), place)
            ),
        }
    }

    /// Writes the expression inverting a calibrator.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The calibrator, or `None` for none.
    /// * `y`     - The f64 expression for the engineering value.
    /// * `f`     - The field's name, as a Rust string literal, for errors.
    /// * `place` - Gives the expression for a Local that the calibrator uses.
    ///
    /// # Returns
    ///
    /// The f64 expression for the raw value, or for a calibrator that can't
    /// be inverted a statement returning NotInvertible.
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
            return format!(
                "return Err(PacketError::NotInvertible {{ field: {f} }})"
            );
        }
        match cal {
            Calibrator::Poly(p) => format!(
                "pk::polynomial_inverse({y}, {}, {})",
                flt(p.intercept()),
                flt(p.slope())
            ),
            Calibrator::Spline(s) => format!(
                "pk::spline_inverse({y}, {}, {}, {f})?",
                points(s),
                tf(s.extrapolate)
            ),
            Calibrator::Context(c) => format!(
                "{{ let y: f64 = {y}; {} }}",
                self.choose(c, &|c| self.invert_cal(c, "y", f, place), place)
            ),
            Calibrator::Math(_) => unreachable!("a MathOp isn't invertible"),
        }
    }

    /// Writes an if-else chain over a context calibrator's cases.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The context calibrator.
    /// * `body`  - Gives the expression for one of its calibrators.
    /// * `place` - Gives the expression for a Local that the criteria use.
    ///
    /// # Returns
    ///
    /// The chain: `body(c)` for the calibrator of the first case whose
    /// criteria hold, else for the default.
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
            out += &format!(
                "if {} {{ {} }} else ",
                conjunction(&t),
                body(Some(c))
            );
        }
        out + &format!("{{ {} }}", body(cal.default.as_deref()))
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
             {term}, size_tag_bits: {}, charset: pk::Charset::{} }}",
            s.max,
            s.tag,
            charset(&e.charset)
        );
        match &e.dyn_ {
            Some(d) => {
                format!("&({text}).sized({})", self.size(d, &r.call(d), f))
            }
            None => format!("&{text}"),
        }
    }

    /// Writes the expression for the value a bound DynSize adjusts.
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// A field (or its member or element), or for a DiscreteLookupList an
    /// i64 expression giving the first matching value, or the default.
    fn source(&self, d: &DynSize, place: Place<'_>) -> String {
        let Some(lookup) = &d.lookup else {
            let lc = d.local.expect("a bound DynSize");
            return reach(&place(&lc), &d.path, &rstr(&self.local(&lc).name));
        };
        let mut x = format!("{}i64", d.default);
        for (criteria, v) in lookup.iter().rev() {
            let t: Vec<String> =
                criteria.iter().map(|c| self.term(c, place)).collect();
            x = format!("if {} {{ {v}i64 }} else {{ {x} }}", conjunction(&t));
        }
        format!("({x})")
    }

    /// Writes the expression for the offset of a Seek.
    ///
    /// # Arguments
    ///
    /// * `s` - The Seek.
    /// * `r` - Gives the value that a dynamic offset uses.
    /// * `f` - The name to give errors, as a Rust string literal.
    ///
    /// # Returns
    ///
    /// An i64 expression: the offset in bits, less the bits the Seek backs
    /// up.
    fn offset(&self, s: &Seek, r: Ref<'_>, f: &str) -> String {
        let x = match &s.offset {
            Count::Int(o) => (o - s.back).to_string(),
            Count::Dyn(d) => {
                let n = self.size(d, &r.call(d), f);
                let x = if d.factor != 1 {
                    format!("({n}) as i64")
                } else {
                    format!("{n} as i64")
                };
                if s.back != 0 {
                    format!("{x} - {}", s.back)
                } else {
                    x
                }
            }
        };
        match &s.span {
            Some(sp) => format!("{x} - {} as i64", self.span(sp, r, f)),
            None => x,
        }
    }

    /// Writes a count or gap: a number, or the size a value gives.
    ///
    /// # Arguments
    ///
    /// * `c` - The count.
    /// * `r` - Gives the value that a DynSize uses.
    /// * `f` - The name to give errors, as a Rust string literal.
    ///
    /// # Returns
    ///
    /// The number, or a usize expression.
    fn count_expr(&self, c: &Count, r: Ref<'_>, f: &str) -> String {
        match c {
            Count::Int(n) => n.to_string(),
            Count::Dyn(d) => self.size(d, &r.call(d), f),
        }
    }

    /// Writes the expression for the bits of a Span.
    ///
    /// # Arguments
    ///
    /// * `sp` - The Span.
    /// * `r`  - Gives the value that a count or gap uses.
    /// * `f`  - The name to give errors, as a Rust string literal.
    ///
    /// # Returns
    ///
    /// A usize expression.
    fn span(&self, sp: &Span, r: Ref<'_>, f: &str) -> String {
        format!(
            "pk::span_bits({}, {}, {})",
            self.count_expr(&sp.count, r, f),
            sp.each,
            self.count_expr(&sp.gap, r, f)
        )
    }

    /// Writes the expression for the bits a TailSeek goes back from the
    /// end.
    ///
    /// # Arguments
    ///
    /// * `t` - The TailSeek.
    /// * `r` - Gives the value that a span uses.
    /// * `f` - The name to give errors, as a Rust string literal.
    ///
    /// # Returns
    ///
    /// A usize expression.
    fn tail_back(&self, t: &TailSeek, r: Ref<'_>, f: &str) -> String {
        match &t.span {
            Some(sp) => format!("{} + {}", t.back, self.span(sp, r, f)),
            None => t.back.to_string(),
        }
    }

    /// Writes the expression for a size or count that a value gives.
    ///
    /// # Arguments
    ///
    /// * `d` - The DynSize.
    /// * `x` - The expression for the value.
    /// * `f` - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// A usize expression, scaled by the DynSize's factor; it fails with
    /// BadSize when the result isn't a size the DynSize allows.
    fn size(&self, d: &DynSize, x: &str, f: &str) -> String {
        let v = if d.wide_type.is_some() {
            format!("pk::wide_f64({x})")
        } else {
            format!("{x} as f64")
        };
        let mut n = format!(
            "pk::dynamic_size({v}, {}, {}, {}, {}, {f})?",
            flt(d.slope),
            flt(d.intercept),
            d.unit,
            d.max
        );
        if d.positive {
            n = format!("pk::positive({n}, {f})?");
        }
        if d.factor != 1 {
            format!("{n} * {}", d.factor)
        } else {
            n
        }
    }

    /// Writes the bits between an array's elements.
    ///
    /// # Arguments
    ///
    /// * `e` - The array's encoding.
    /// * `r` - Gives the value that a dynamic gap uses.
    /// * `f` - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// An i64 expression.
    fn gap_expr(&self, e: &ArrayEnc, r: Ref<'_>, f: &str) -> String {
        match &e.gap {
            Count::Int(g) => g.to_string(),
            Count::Dyn(d) => {
                format!("({}) as i64", self.size(d, &r.call(d), f))
            }
        }
    }

    /// Writes the expression for an array's count.
    ///
    /// # Arguments
    ///
    /// * `e` - The array's encoding.
    /// * `r` - Gives the value that a dynamic count uses.
    /// * `f` - The field's name, as a Rust string literal, for errors.
    ///
    /// # Returns
    ///
    /// A usize expression.
    fn count(&self, e: &ArrayEnc, r: Ref<'_>, f: &str) -> String {
        match &e.count {
            Count::Dyn(d) => self.size(d, &r.call(d), f),
            Count::Int(c) => format!("{c}usize"),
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
                        self.gap_expr(e, r, f)
                    )
                };
                let elem = self.read_expr(&e.elem, f, r, depth + 1);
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
                let h = transform_hook(e.decode.as_ref(), self.recs);
                let raw = opt_size(e.raw);
                if e.time {
                    return format!("r.time_from({h}, {raw}, {f})?");
                }
                if alloc {
                    return format!(
                        "pk::read_binary_from(&mut r, {h}, {raw}, {}, {f})?",
                        e.cap
                    );
                }
                format!(
                    "pk::read_fixed_binary_from::<{}>(&mut r, {h}, {raw}, \
                     {f})?",
                    e.cap
                )
            }
            Encoding::Int(e) => self.read_int(vt, e, f, r),
            Encoding::Float(e) => {
                let raw = raw_read(e, f);
                if e.fmt == "IEEE754" && (e.bits == 32 || e.bits == 64) {
                    return self.apply_cal(
                        vt.calibrator.as_ref(),
                        &format!("pk::float_from_raw({raw}, {})", e.bits),
                        f,
                        r.place,
                    );
                }
                let wide = if e.bits > 64 {
                    raw
                } else {
                    format!("{raw} as u128")
                };
                self.apply_cal(
                    vt.calibrator.as_ref(),
                    &format!(
                        "pk::float_decode(pk::FloatFormat::{}, {}, {wide}, \
                         {f})?",
                        float_format(&e.fmt),
                        e.bits
                    ),
                    f,
                    r.place,
                )
            }
            Encoding::Binary(e) => {
                let read = if alloc {
                    "bytes".to_string()
                } else {
                    format!("fixed_bytes::<{}>", e.bits / 8)
                };
                if e.rest {
                    return format!(
                        "{{ let n = r.rest_bytes({}, {}, {f})?; r.{read}(n, \
                         {f})? }}",
                        e.bits / 8,
                        e.tail
                    );
                }
                if e.embedded {
                    return format!(
                        "{{ let n = r.embedded_bytes({}, {f})?; r.{read}(n, \
                         {f})? }}",
                        e.bits / 8
                    );
                }
                let n = match &e.dyn_ {
                    Some(d) => self.size(d, &r.call(d), f),
                    None => (e.bits / 8).to_string(),
                };
                let b = format!("r.{read}({n}, {f})?");
                if vt.kind != "string" {
                    return b;
                }
                let fixed = if alloc { "" } else { "fixed_" };
                format!("pk::{fixed}string_from_bytes({b}, {f})?")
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
                let x = self.read_expr(&m.vtype, f, inner, depth + 1);
                let x = if m.skip != 0 {
                    format!("{{ r.pad({}, {f})?; {x} }}", m.skip)
                } else {
                    x
                };
                (m.ident.clone(), x)
            })
            .collect();
        let vi = ident(vt);
        let mut agg = if e
            .members
            .iter()
            .any(|m| m.vtype.dyn_size().is_some() || m.fixed.is_some())
        {
            // Read members into locals, in order, so later ones can use
            // them; one a copy is fixed at is checked, and no field.
            let lets: Vec<String> = reads
                .iter()
                .zip(&e.members)
                .map(|((i, x), m)| match &m.fixed {
                    Some(fx) => format!(
                        "let {a}{i} = {x}; {}",
                        self.require(&fx.check, &format!("{a}{i}"))
                    ),
                    None => format!("let {a}{i} = {x};"),
                })
                .collect();
            let pad = if e.pad != 0 {
                format!(" r.pad({}, {f})?;", e.pad)
            } else {
                String::new()
            };
            let fields: Vec<String> = reads
                .iter()
                .zip(&e.members)
                .filter(|(_, m)| m.fixed.is_none())
                .map(|((i, _), _)| format!("{i}: {a}{i}"))
                .collect();
            format!(
                "{{ {}{pad} {vi} {{ {} }} }}",
                lets.join(" "),
                fields.join(", ")
            )
        } else {
            let fields: Vec<String> =
                reads.iter().map(|(i, x)| format!("{i}: {x}")).collect();
            let agg = format!("{vi} {{ {} }}", fields.join(", "));
            if e.pad != 0 {
                format!("{{ let a = {agg}; r.pad({}, {f})?; a }}", e.pad)
            } else {
                agg
            }
        };
        if !e.checks.is_empty() {
            // A repeated container's own criteria, on each copy.
            let c = format!("c{depth}");
            agg = format!("{{ let {c} = {agg}; {} {c} }}", self.checks(e, &c));
        }
        if let Some(x) = &e.transform {
            // Read the members from what the transform makes of its bytes.
            let h = transform_hook(x.decode.as_ref(), self.recs);
            let raw = opt_size(x.raw);
            let t = if self.alloc {
                format!(
                    "pk::read_binary_from(&mut r, {h}, {raw}, {}, {f})?",
                    x.cap
                )
            } else {
                format!(
                    "pk::read_fixed_binary_from::<{}>(&mut r, {h}, {raw}, \
                     {f})?",
                    x.cap
                )
            };
            agg = format!(
                "{{ let t{depth} = {t}; let mut r = \
                 BitReader::new(&t{depth}[..]); {agg} }}"
            );
        }
        agg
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
        if vt.kind == "enum" && vt.wide() {
            return format!("{}({})", ident(vt), read_wide(vt, f));
        }
        if vt.wide() {
            return read_wide(vt, f);
        }
        if e.bits > 64 && vt.kind == "bool" {
            return read_wide_flag(vt, f);
        }
        let mut raw = raw_read(e, f);
        if e.bcd() {
            raw = format!(
                "pk::bcd_decode({raw}, {}, {}, {f})?",
                e.bits,
                tf(e.encoding == "packedBCD")
            );
        }
        let enc = format!("IntEncoding::{}", int_enc(vt));
        match vt.kind.as_str() {
            "int" if vt.calibrator.is_some() => {
                let y = self.apply_cal(
                    vt.calibrator.as_ref(),
                    &self.int_f64(vt, f),
                    f,
                    r.place,
                );
                let (lo, lim) = eng_limits(vt);
                let flt_big =
                    |b: &BigInt| flt(b.to_f64().unwrap_or(f64::INFINITY));
                format!(
                    "pk::round_to_int({y}, {}, {}, {f}, {})? as {}",
                    flt_big(&lo),
                    flt_big(&lim),
                    self.round_mode(vt),
                    field_type(vt, self.alloc, false)
                )
            }
            "int" if vt.signed() => format!(
                "pk::to_signed({raw}, {}, {enc}) as i{}",
                e.bits,
                vt.width()
            ),
            "int" => format!("{raw} as u{}", vt.width()),
            "enum" if vt.signed() => {
                format!(
                    "{}(pk::to_signed({raw}, {}, {enc}))",
                    ident(vt),
                    e.bits
                )
            }
            "enum" => format!("{}({raw} as i64)", ident(vt)),
            "bool" => format!("{raw} != 0"),
            _ => self.apply_cal(
                vt.calibrator.as_ref(),
                &self.int_f64(vt, f),
                f,
                r.place,
            ),
        }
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
    /// bits pk::wide_int_to_f64 of the bnum integer it is read into.
    fn int_f64(&self, vt: &VType, f: &str) -> String {
        let e = int_encoding(vt);
        let enc = format!("IntEncoding::{}", int_enc(vt));
        let packed = tf(e.encoding == "packedBCD");
        if e.bits <= 64 {
            let mut raw = raw_read(e, f);
            if e.bcd() {
                raw = format!(
                    "pk::bcd_decode({raw}, {}, {packed}, {f})?",
                    e.bits
                );
            }
            return format!("pk::int_to_f64({raw}, {}, {enc})", e.bits);
        }
        let mut raw = format!(
            "r.wide::<{}>({}, {}, {}, {f})?",
            wide_bytes(e.bits),
            e.bits,
            tf(e.lsb),
            byte_order(e)
        );
        if e.bcd() {
            raw = format!(
                "pk::wide_bcd_decode({raw}, {}, {packed}, {f})?",
                e.bits
            );
        }
        format!("pk::wide_int_to_f64({raw}, {}, {enc})", e.bits)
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
        match rounding(vt, self.m) {
            "half-away" => "pk::Rounding::HalfAway",
            "half-up" => "pk::Rounding::HalfUp",
            _ => "pk::Rounding::Trunc",
        }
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
        let packed = tf(e.encoding == "packedBCD");
        let mode = self.round_mode(vt);
        if e.bits <= 64 {
            let mut raw =
                format!("pk::f64_to_int({y}, {}, {enc}, {f}, {mode})?", e.bits);
            if e.bcd() {
                raw = format!(
                    "pk::bcd_encode({raw}, {}, {packed}, {f})?",
                    e.bits
                );
            }
            return raw_write(e, &raw, f);
        }
        let mut raw = format!(
            "pk::f64_to_wide::<{}>({y}, {}, {enc}, {f}, {mode})?",
            wide_bytes(e.bits),
            e.bits
        );
        if e.bcd() {
            raw = format!(
                "pk::wide_bcd_encode({raw}, {}, {packed}, {f})?",
                e.bits
            );
        }
        format!(
            "w.wide({}, {}, {}, &{raw}.to_le_bytes())?;",
            e.bits,
            tf(e.lsb),
            byte_order(e)
        )
    }

    /// Writes the expression for a packet length field's value as a u64.
    ///
    /// # Arguments
    ///
    /// * `lc` - The field.
    /// * `x`  - The expression for its value.
    ///
    /// # Returns
    ///
    /// The expression; for a field of more than 64 bits, one that fails with
    /// BadLength when a u64 can't hold the value.
    fn length_u64(&self, lc: &Shared<Local>, x: &str) -> String {
        if !self.vt(lc).wide() {
            return format!("{x} as u64");
        }
        format!(
            "pk::fits_u64({x}).ok_or(PacketError::BadLength {{ field: {} }})?",
            rstr(&self.local(lc).name)
        )
    }

    /// Writes the checks of a repeated container's criteria on one copy of
    /// it.
    ///
    /// # Arguments
    ///
    /// * `e` - The aggregate encoding of the copy, which holds the criteria.
    /// * `x` - The expression for the copy.
    ///
    /// # Returns
    ///
    /// Statements failing with Mismatch unless the copy meets each
    /// criterion.
    fn checks(&self, e: &AggregateEnc, x: &str) -> String {
        let out: Vec<String> =
            e.checks.iter().map(|r| self.require(r, x)).collect();
        out.join(" ")
    }

    /// Writes the check of a Require on one value.
    ///
    /// # Arguments
    ///
    /// * `r` - The Require, whose criteria are on the value.
    /// * `x` - The expression for the value.
    ///
    /// # Returns
    ///
    /// A statement failing with Mismatch unless the value meets each
    /// criterion.
    fn require(&self, r: &Require, x: &str) -> String {
        let place = |_: &Shared<Local>| x.to_string();
        let t: Vec<String> =
            r.criteria.iter().map(|t| self.term(t, &place)).collect();
        format!(
            "if !({}) {{ return Err(PacketError::Mismatch {{ container: \
             {}, criterion: {} }}); }}",
            conjunction(&t),
            rstr(&r.container),
            rstr(&r.text)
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
        let m = self.m;
        if vt.kind == "enum" {
            if !checks_labels(m) {
                return String::new();
            }
            return format!(
                "if ({x}).label().is_none() {{ return \
                 Err(PacketError::InvalidValue {{ field: {f} }}); }}"
            );
        }
        if vt.valid.is_empty()
            || !matches!(vt.kind.as_str(), "int" | "float")
            || !(encode || checks_range(m))
        {
            return String::new();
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
                let size = |d: &DynSize| match &d.member {
                    Some(m) if !m.is_empty() => format!("{x}.{m}"),
                    _ => r.call(d),
                };
                let inner = Ref {
                    size: &size,
                    place: r.place,
                };
                let mut parts = Vec::new();
                if !e.checks.is_empty() {
                    parts.push(self.checks(e, x));
                }
                if e.transform.is_some() {
                    // Write the members, then what the transform makes of
                    // them.
                    parts.push("let t = w.position();".into());
                }
                for m in &e.members {
                    if m.skip != 0 {
                        parts.push(format!("w.zeros({})?;", m.skip));
                    }
                    // What a copy is fixed at is written, not a field.
                    let v = match &m.fixed {
                        Some(fx) => fixed_literal(&m.vtype, &fx.value),
                        None => format!("{x}.{}", m.ident),
                    };
                    parts.push(self.write_stmt(&m.vtype, &v, f, inner));
                }
                if e.pad != 0 {
                    parts.push(format!("w.zeros({})?;", e.pad));
                }
                if let Some(t) = &e.transform {
                    parts.push(format!(
                        "w.transform(t, {}, {}, {}, {f})?;",
                        transform_hook(t.encode.as_ref(), self.recs),
                        opt_size(t.raw),
                        py_opt(t.raw)
                    ));
                }
                format!("{{ {} }}", parts.join(" "))
            }
            Encoding::Array(e) => {
                let gap = if matches!(e.gap, Count::Int(0)) {
                    String::new()
                } else {
                    format!(
                        "if i > 0 {{ w.skip({}, {f})?; }}",
                        self.gap_expr(e, r, f)
                    )
                };
                format!(
                    "{{ let n = {}; if {x}.len() != n {{ {bad} }} for (i, {}) \
                     in \
                     {x}.iter().enumerate() {{ {gap} {} }} }}",
                    self.count(e, r, f),
                    elem_pattern(&e.elem),
                    self.write_stmt(&e.elem, "e", f, r)
                )
            }
            Encoding::Xform(e) => {
                let h = transform_hook(e.encode.as_ref(), self.recs);
                let raw = opt_size(e.raw);
                let cap = e.bits() / 8;
                if e.time {
                    return format!("w.time_to({h}, {x}, {raw}, {cap}, {f})?;");
                }
                format!("w.binary_to({h}, &{x}, {raw}, {cap}, {f})?;")
            }
            Encoding::Binary(e) if e.dyn_.is_some() => {
                let d = e.dyn_.as_ref().expect("checked");
                let n = self.size(d, &r.call(d), f);
                format!(
                    "{{ let n = {n}; if {x}.len() != n {{ {bad} }} \
                         w.bytes({data})?; }}"
                )
            }
            Encoding::Int(_) if vt.kind == "enum" && vt.wide() => {
                write_wide(vt, &format!("{x}.0"), f)
            }
            Encoding::Int(_) if vt.wide() => write_wide(vt, x, f),
            Encoding::Int(e) if e.bits > 64 && vt.kind == "bool" => {
                write_wide_flag(vt, x, f)
            }
            Encoding::Int(e) => {
                let bits = e.bits;
                let enc = format!("IntEncoding::{}", int_enc(vt));
                let mut raw = match vt.kind.as_str() {
                    "int" if vt.calibrator.is_some() => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        let y = self.invert_cal(
                            vt.calibrator.as_ref(),
                            &format!("{x} as f64"),
                            f,
                            r.place,
                        );
                        return self.f64_int_write(vt, &y, f);
                    }
                    "int" if vt.signed() => {
                        format!(
                            "pk::from_signed({x} as i64, {bits}, {enc}, {f})?"
                        )
                    }
                    "int" => {
                        format!("pk::from_unsigned({x} as u64, {bits}, {f})?")
                    }
                    "enum" => {
                        format!("pk::from_signed({x}.0, {bits}, {enc}, {f})?")
                    }
                    "bool" => format!("{x} as u64"),
                    _ => {
                        if !invertible(vt) {
                            return not_inv();
                        }
                        let y = self.invert_cal(
                            vt.calibrator.as_ref(),
                            x,
                            f,
                            r.place,
                        );
                        return self.f64_int_write(vt, &y, f);
                    }
                };
                if e.bcd() {
                    raw = format!(
                        "pk::bcd_encode({raw}, {bits}, {}, {f})?",
                        tf(e.encoding == "packedBCD")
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
                        &format!("pk::float_to_raw({y}, {})", e.bits),
                        f,
                    );
                }
                let raw = format!(
                    "pk::float_encode(pk::FloatFormat::{}, {}, {y}, {f})?",
                    float_format(&e.fmt),
                    e.bits
                );
                let raw = if e.bits > 64 {
                    raw
                } else {
                    format!("({raw} as u64)")
                };
                raw_write(e, &raw, f)
            }
            Encoding::Binary(e) if e.rest => {
                format!("pk::write_rest(w, &{x}, {}, {f})?;", e.bits / 8)
            }
            Encoding::Binary(e) if e.embedded => {
                format!("pk::write_embedded(w, &{x}, {}, {f})?;", e.bits / 8)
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
            Encoding::String(_) => {
                format!(
                    "pk::write_string(w, {}, &{x}, {f})?;",
                    self.spec(vt, r, f)
                )
            }
        }
    }

    /// Writes the expression for a criterion or a tree of them.
    ///
    /// # Arguments
    ///
    /// * `t`     - The term.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// A boolean expression. An absent value compares as C++'s
    /// `std::optional` does: less than any value.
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
            Term::AllOf(a) => join(&a.get(recs).terms, " && "),
            Term::AnyOf(a) => join(&a.get(recs).terms, " || "),
            Term::Custom(c) => {
                let c = c.get(recs);
                format!(
                    "hooks::{}.get().is_some_and(|f| f(&[{}]))",
                    c.hook.get(recs).ident.to_uppercase(),
                    self.hook_args(&c.inputs, place)
                )
            }
            Term::Criterion(c) => {
                let c = c.get(recs);
                if self.local(&c.local).optional {
                    // An absent value compares as std::optional's does:
                    // less than any.
                    return format!(
                        "{}.as_ref().map_or({}, |o| {})",
                        place(&c.local),
                        tf(empty(&c.op)),
                        self.condition(c, "(*o)", None)
                    );
                }
                let y = c.other.map(|o| place(&o));
                self.condition(c, &place(&c.local), y.as_deref())
            }
        }
    }

    /// Writes the items of a slice of a custom algorithm's inputs.
    ///
    /// # Arguments
    ///
    /// * `inputs` - Each input: a constant, or a Local, its member path and
    ///              its type.
    /// * `place`  - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// The f64 expressions, separated by commas. An input that may be
    /// absent, which only an alarm of that value takes, ends the alarm's
    /// method with none if it is.
    fn hook_args(&self, inputs: &[Input], place: Place<'_>) -> String {
        inputs
            .iter()
            .map(|i| match i {
                Input::Const(x) => rflt(lit_f64(x)),
                Input::Value(lc, path, vt) => {
                    let mut x = place(lc);
                    if self.local(lc).optional {
                        x = format!("{x}?");
                    }
                    let name = rstr(&self.local(lc).name);
                    math_value(vt, &reach(&x, path, &name), Lang::Rust)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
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
        let x = reach(x, &c.path, &rstr(&self.local(&c.local).name));
        if let Some(y) = y {
            let other = c.other.expect("a comparison of two values");
            let y = reach(y, &c.other_path, &rstr(&self.local(&other).name));
            let ovt: &VType =
                c.other_target.as_deref().unwrap_or_else(|| self.vt(&other));
            if vt.kind == "int" && (vt.wide() || ovt.wide()) {
                // In a type that holds both, signed or not.
                let m = vt.width().max(ovt.width()) / 8 + 1;
                return format!(
                    "pk::widen::<{m}, _>({x}) {op} pk::widen::<{m}, _>({y})"
                );
            }
            if vt.kind == "int" {
                return format!("({x} as i128) {op} ({y} as i128)");
            }
            if vt.kind == "enum" && (vt.wide() || ovt.wide()) {
                let w = |t: &VType| if t.wide() { t.width() } else { 64 };
                let m = w(vt).max(w(ovt)) / 8 + 1;
                return format!(
                    "pk::widen::<{m}, _>({x}.0) {op} pk::widen::<{m}, _>({y}.0)"
                );
            }
            if vt.kind == "enum" {
                return format!("{x}.0 {op} {y}.0");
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
        if vt.kind == "binary" {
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
    /// The field, the local of a computed size or count, or the literal of a
    /// value its inheritance fixes.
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
        let vt = self.vt(lc);
        let x = fixed_literal(vt, n.fixed.get(lc).expect("a fixed value"));
        // A conditional copy's, which criteria compare as an Option.
        if self.local(lc).optional {
            format!("Some({x})")
        } else {
            x
        }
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
struct RustEmitter<'m> {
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
        self.send_sync();
        for (name, dfa) in std::mem::take(&mut self.dfas) {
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
        let fns: Vec<(&str, String)> = functions
            .iter()
            .map(|(k, x)| (*k, stream_fn(k, x.get(recs))))
            .collect();
        let types = |k: &str| {
            if k == "decode" {
                "pk::StreamDecode"
            } else {
                "pk::BitInvert"
            }
        };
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
                fns.iter().map(|(_, n)| format!("`{n}`")).collect();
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
            self.line("decode: pk::StreamDecode,", 1);
        } else {
            let (bits, size) = st.sync_capacity();
            // A FrameSync borrows its pattern and mask, constants here.
            let life = if st.fixed { "'static, " } else { "" };
            self.line(&format!("sync: pk::{sync}<{life}{bits}, {size}>,"), 1);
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
                    ("invert_after", st.invert_after.to_string()),
                    ("pcm", format!("pk::Pcm::{pcm}")),
                    ("inverted", tf(st.inverted).into()),
                ]
            } else {
                self.line("pub const SPEC: pk::FlagSpec = pk::FlagSpec {", 1);
                vec![
                    ("flag_bits", st.flag_bits.to_string()),
                    ("flag_ones", tf(st.flag_ones).into()),
                    ("max_bits", st.max_bits.to_string()),
                    ("pcm", format!("pk::Pcm::{pcm}")),
                    ("inverted", tf(st.inverted).into()),
                ]
            };
            for (name, v) in fields {
                self.line(&format!("{name}: {v},"), 2);
            }
            self.line("};", 1);
            self.blank();
        }
        let params: Vec<String> = fns
            .iter()
            .map(|(k, n)| format!("{n}: {}", types(k)))
            .collect();
        let what: Vec<(String, String)> = functions
            .iter()
            .map(|(k, x)| {
                let x = x.get(recs);
                let text = if *k == "decode" {
                    format!(
                        "The DecodingAlgorithm `{}` of stream `{}`, which \
                         gives \
                         the bytes it decodes from those it is given.",
                        x.decoder, x.key
                    )
                } else {
                    format!(
                        "The InvertAlgorithm `{}` of stream `{}`: what a bit \
                         is \
                         once AutoInvert has inverted the stream.",
                        x.inverter, x.key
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
        } else if !st.inverter.is_empty() {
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
                ..Doc::default()
            },
        );
        self.line(
            "pub fn push(&mut self, data: &[u8], mut f: impl FnMut(&[u8])) {",
            1,
        );
        if st.custom && feeder.is_none() {
            self.line("(self.decode)(data, &mut f);", 2);
        } else if st.custom {
            self.line("let decode = self.decode;", 2);
            self.line("self.feeder.push(data, |x| decode(x, &mut f));", 2);
        } else if feeder.is_none() {
            self.line("self.sync.push(data, f);", 2);
        } else {
            self.line("let sync = &mut self.sync;", 2);
            self.line("self.feeder.push(data, |x| sync.push(x, &mut f));", 2);
        }
        self.line("}", 1);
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
        for node in nodes {
            for it in walk(&node.get(recs).items, true, recs) {
                if let Item::Transform(t) = it {
                    let t = t.get(recs);
                    self.line(
                        &format!("let mut t{} = [0u8; {}];", t.start, t.cap),
                        depth,
                    );
                }
            }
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
        if !m.hooks.is_empty() {
            self.line("use std::sync::OnceLock;", 1);
        }
        for h in &m.hooks {
            let h = h.get(self.cx.recs);
            self.blank();
            let text = format!("`{}`, {}", h.name, hook_doc(&h.kind));
            for t in tcs_xtce_format::textwrap::wrap(&text, 72, "", "") {
                self.line(&format!("/// {t}"), 1);
            }
            self.line(
                &format!(
                    "pub static {}: OnceLock<{}> = OnceLock::new();",
                    h.ident.to_uppercase(),
                    hook_type(&h.kind)
                ),
                1,
            );
        }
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
        if wide && vt.width() > 128 {
            // bnum's integers can't be matched against.
            for lab in &vt.labels {
                let lo = lit(lab.value);
                let test = if lab.value == lab.max_value {
                    format!("self.0 == {lo}")
                } else {
                    format!(
                        "self.0 >= {lo} && self.0 <= {}",
                        lit(lab.max_value)
                    )
                };
                self.line(&format!("if {test} {{"), 2);
                self.line(&format!("return Some({});", rstr(&lab.label)), 3);
                self.line("}", 2);
            }
            self.line("None", 2);
        } else {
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
        }
        self.line("}", 1);
        self.line("}", 0);
        self.blank();
        self.line(&format!("impl fmt::Display for {id} {{"), 0);
        self.line(
            "fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
            1,
        );
        self.line("match self.label() {", 2);
        self.line("Some(l) => f.write_str(l),", 3);
        if wide && vt.width() > 128 {
            let s = if vt.signed() { "int" } else { "uint" };
            self.line(&format!("None => pk::write_{s}(self.0, f),"), 3);
        } else {
            self.line("None => write!(f, \"{}\", self.0),", 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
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
        // A member a copy is fixed at is no field of it.
        let fields: Vec<(String, &VType, Option<&Lit>, bool)> = e
            .members
            .iter()
            .filter(|m| m.fixed.is_none())
            .map(|m| (m.ident.clone(), &*m.vtype, m.initial.as_ref(), false))
            .collect();
        let init: Vec<InitField<'_>> =
            fields.iter().map(|f| (f.1, f.2, f.3)).collect();
        let derived = if has_initial(&init) { "" } else { ", Default" };
        self.line(&format!("#[derive(Debug, Clone, PartialEq{derived})]"), 0);
        self.line(&format!("pub struct {} {{", ident(vt)), 0);
        for m in e.members.iter().filter(|m| m.fixed.is_none()) {
            self.line(&format!("/// `{}` ({})", m.name, m.vtype.key), 1);
            self.line(
                &format!(
                    "pub {}: {},",
                    m.ident,
                    field_type(&m.vtype, alloc, false)
                ),
                1,
            );
        }
        self.line("}", 0);
        self.default_impl(ident(vt), &fields);
    }

    /// Writes a struct's Default when a field has an initialValue, which
    /// its Default then gives, and the others theirs.
    ///
    /// # Arguments
    ///
    /// * `id`     - The struct's name.
    /// * `fields` - Each field's name, type, initialValue and whether it is
    ///              optional.
    fn default_impl(
        &mut self,
        id: &str,
        fields: &[(String, &VType, Option<&Lit>, bool)],
    ) {
        let init: Vec<InitField<'_>> =
            fields.iter().map(|f| (f.1, f.2, f.3)).collect();
        if !has_initial(&init) {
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
        for (name, vt, v, opt) in fields {
            let init = match v {
                Some(v)
                    if !opt
                        && !matches!(
                            vt.kind.as_str(),
                            "array" | "aggregate"
                        ) =>
                {
                    initial_expr(vt, v, self.cx.alloc)
                }
                _ => "Default::default()".into(),
            };
            self.line(&format!("{name}: {init},"), 3);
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
        items: &[Item],
        depth: usize,
        where_: &str,
        assign: bool,
    ) {
        let cx = self.cx;
        let recs = cx.recs;
        let w = rstr(where_);
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        let v_size = |d: &DynSize| cx.source(d, &v_place);
        let read_ref = Ref {
            size: &v_size,
            place: &v_place,
        };
        for it in items {
            match it {
                Item::Seek(s) => {
                    let off = cx.offset(s, read_ref, &w);
                    match s.from_start {
                        None if s.ahead => self.line(
                            &format!(
                                "r.seek_ahead(r.position(), {off}, {w})?;"
                            ),
                            depth,
                        ),
                        None => {
                            self.line(&format!("r.skip({off}, {w})?;"), depth)
                        }
                        Some(m) => {
                            let seek =
                                if s.ahead { "seek_ahead" } else { "seek" };
                            self.line(
                                &format!("r.{seek}({}, {off}, {w})?;", mark(m)),
                                depth,
                            );
                        }
                    }
                }
                Item::Mark(m) => {
                    self.line(&format!("let m{} = r.position();", m.id), depth)
                }
                Item::Pad(p) => {
                    self.line(&format!("r.pad({}, {w})?;", p.bits), depth)
                }
                Item::TailSeek(t) => {
                    let back = cx.tail_back(t, read_ref, &w);
                    self.line(&format!("r.seek_end({back}, {w})?;"), depth);
                }
                Item::LengthEnd(l) => {
                    let lc = cx.local(&l.local);
                    self.line(
                        &format!(
                            "r.check_span(e{}, {})?;",
                            lc.id,
                            rstr(&lc.name)
                        ),
                        depth,
                    );
                }
                Item::Transform(t) => {
                    // Read its items from what the transform makes of its
                    // bytes, into the buffer the decoding function begins
                    // with.
                    let t = t.get(recs);
                    let (s, f) = (t.start, rstr(&t.name));
                    self.line(
                        &format!(
                            "let n{s} = r.binary_from({}, {}, &mut t{s}, \
                             {f})?;",
                            transform_hook(t.decode.as_ref(), recs),
                            opt_size(t.raw)
                        ),
                        depth,
                    );
                    self.line(
                        &format!(
                            "let r{s} = std::mem::replace(&mut r, \
                             BitReader::new(&t{s}[..n{s}]));"
                        ),
                        depth,
                    );
                    self.read_items(&t.items, depth, where_, assign);
                    if let Some(l) = &t.length {
                        self.line(
                            &format!("r.finish({})?;", rstr(&cx.local(l).name)),
                            depth,
                        );
                    }
                    self.line(&format!("r = r{s};"), depth);
                }
                Item::TailPad(p) => {
                    // The packet's last bits, which encoding fills with
                    // zeros.
                    self.line(&format!("r.skip({}, {w})?;", p.bits), depth);
                }
                Item::Require(r) => self.require(r, &v_place, depth),
                Item::Verify(v) => {
                    let c = v.check.get(recs);
                    let id = cx.local(&c.local).id;
                    let value = if assign {
                        format!("v{id}.unwrap_or_default()")
                    } else {
                        format!("v{id}")
                    };
                    self.verify(c, &value, depth);
                }
                Item::Fill(f) => self.fill(f, "r", read_ref, depth),
                Item::Segment(s) => {
                    let s = s.get(recs);
                    let lc = cx.local(&s.local);
                    let part = format!(
                        "(r.be({}, {})? << {})",
                        s.bits,
                        rstr(&lc.name),
                        s.shift
                    );
                    let x = if s.first {
                        part
                    } else {
                        format!("s{} | {part}", lc.id)
                    };
                    self.line(&format!("let s{} = {x};", lc.id), depth);
                }
                Item::Value(v) => {
                    let lc = cx.local(&v.local);
                    let id = lc.id;
                    if lc.checksum {
                        self.line(&format!("let p{id} = r.position();"), depth);
                    }
                    let expr =
                        cx.read_expr(lc.vt(), &rstr(&lc.name), read_ref, 0);
                    if v.assembled != 0 {
                        // Decode the value from its segments' bits.
                        self.line(&format!("let mut b{id} = [0u8; 8];"), depth);
                        self.line(&format!("let v{id} = {{"), depth);
                        self.line(
                            &format!(
                                "let mut r = pk::segment_reader(&mut b{id}, \
                                 s{id}, {});",
                                v.assembled
                            ),
                            depth + 1,
                        );
                        self.line(&expr, depth + 1);
                        self.line("};", depth);
                    } else if assign {
                        self.line(&format!("v{id} = Some({expr});"), depth);
                    } else {
                        self.line(&format!("let v{id} = {expr};"), depth);
                    }
                    let n = cx.length_u64(&v.local, &format!("v{id}"));
                    match lc.length {
                        Some(len) if lc.measures => self.line(
                            &format!(
                                "let e{id} = r.span_end({n}, {len}, {})?;",
                                rstr(&lc.name)
                            ),
                            depth,
                        ),
                        Some(len) => self.line(
                            &format!(
                                "r.limit({n}, {len}, {})?;",
                                rstr(&lc.name)
                            ),
                            depth,
                        ),
                        None => {}
                    }
                }
                Item::Cond(c) => {
                    if !assign {
                        for v in walk(&c.items, true, recs) {
                            if let Item::Value(v) = v {
                                self.line(
                                    &format!(
                                        "let mut {} = None;",
                                        cx.v(&v.local)
                                    ),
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
                    self.line(&format!("if {} {{", conjunction(&t)), depth);
                    self.read_items(&c.items, depth + 1, where_, true);
                    self.line("}", depth);
                }
                Item::Fixed(f) => {
                    self.line(&format!("r.be({}, {w})?;", f.bits), depth)
                }
                Item::EndSeek(_) | Item::NextSeek(_) => {
                    panic!("an item that only compiling has")
                }
            }
        }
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
        n: &Node,
        items: &[Item],
        depth: usize,
        where_: &str,
        names: &HashMap<Shared<Local>, String>,
    ) {
        let cx = self.cx;
        let recs = cx.recs;
        let w = rstr(where_);
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
        let size = |d: &DynSize| cx.source(d, &place);
        let write_ref = Ref {
            size: &size,
            place: &place,
        };
        for it in items {
            match it {
                Item::Seek(s) => {
                    let off = cx.offset(s, write_ref, &w);
                    match s.from_start {
                        None if s.ahead => self.line(
                            &format!(
                                "w.seek_ahead(w.position(), {off}, {w})?;"
                            ),
                            depth,
                        ),
                        None => {
                            self.line(&format!("w.skip({off}, {w})?;"), depth)
                        }
                        Some(m) => {
                            let seek =
                                if s.ahead { "seek_ahead" } else { "seek" };
                            self.line(
                                &format!("w.{seek}({}, {off}, {w})?;", mark(m)),
                                depth,
                            );
                        }
                    }
                }
                Item::Mark(m) => {
                    self.line(&format!("let m{} = w.position();", m.id), depth)
                }
                Item::Fixed(f) => self.line(
                    &format!("w.be({}, 0x{:x})?;", f.bits, f.value),
                    depth,
                ),
                Item::Pad(p) => {
                    self.line(&format!("w.zeros({})?;", p.bits), depth)
                }
                Item::TailPad(p) => {
                    self.line(&format!("w.zeros({})?;", p.bits), depth)
                }
                Item::TailSeek(t) => {
                    let back = cx.tail_back(t, write_ref, &w);
                    self.line(&format!("w.seek_tail({back});"), depth);
                }
                Item::LengthEnd(l) => {
                    let lc = cx.local(&l.local);
                    let e = int_encoding(lc.vt());
                    self.line(
                        &format!(
                            "w.patch_span(l{}, {}, {}, {}, {})?;",
                            lc.id,
                            e.bits,
                            tf(e.little_endian()),
                            py_opt(lc.length),
                            rstr(&lc.name)
                        ),
                        depth,
                    );
                }
                Item::Transform(t) => {
                    // Write its items, then what the transform makes of
                    // them.
                    let t = t.get(recs);
                    let s = t.start;
                    self.line(&format!("let t{s} = w.position();"), depth);
                    self.write_items(n, &t.items, depth, where_, names);
                    if let Some(l) = &t.length {
                        self.patch_length(l, depth);
                    }
                    for c in &t.patches {
                        self.patch(c.get(recs), depth, true);
                    }
                    if t.keeps {
                        // For checks of what follows it (see late_patch).
                        self.line(
                            &format!("let mut p{s} = [0u8; {}];", t.cap),
                            depth,
                        );
                        self.line(
                            &format!(
                                "let n{s} = w.copy_out(t{s}, &mut p{s}, {})?;",
                                rstr(&t.name)
                            ),
                            depth,
                        );
                    }
                    self.line(
                        &format!(
                            "w.transform(t{s}, {}, {}, {}, {})?;",
                            transform_hook(t.encode.as_ref(), recs),
                            opt_size(t.raw),
                            t.out_cap,
                            rstr(&t.name)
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
                    self.line(&format!("if {} {{", conjunction(&t)), depth);
                    self.write_items(n, &c.items, depth + 1, where_, names);
                    self.line("}", depth);
                }
                Item::Segment(s) => {
                    let s = s.get(recs);
                    let lc = cx.local(&s.local);
                    let id = lc.id;
                    if s.first {
                        // Encode the whole value, then write each segment's
                        // bits.
                        self.line(
                            &format!("let t{id} = w.stash({});", s.total),
                            depth,
                        );
                        let stmt = cx.write_stmt(
                            lc.vt(),
                            &place(&s.local),
                            &rstr(&lc.name),
                            write_ref,
                        );
                        self.line(&stmt, depth);
                        self.line(
                            &format!("let s{id} = w.unstash(t{id})?;"),
                            depth,
                        );
                    }
                    let mask: BigInt = (BigInt::from(1) << s.bits as u32) - 1;
                    self.line(
                        &format!(
                            "w.be({}, (s{id} >> {}) & 0x{mask:x})?;",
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
                        self.line(&format!("let l{id} = w.position();"), depth);
                        self.line(
                            &format!("w.zeros({})?;", lc.vt().enc.bits()),
                            depth,
                        );
                        continue;
                    }
                    let f = rstr(&lc.name);
                    // A conditional copy's value its packet fixes is no
                    // field: written as what it is fixed at.
                    let field = !n.fixed.contains_key(&v.local);
                    let x = if lc.optional && field {
                        self.line(
                            &format!(
                                "let o{id} = self.{}.as_ref().ok_or(\
                                 PacketError::Missing {{ field: {f} }})?;",
                                names[&v.local]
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
                    } else if field {
                        place(&v.local)
                    } else {
                        fixed_literal(
                            lc.vt(),
                            n.fixed.get(&v.local).expect("a fixed value"),
                        )
                    };
                    let vt = written(n, &v.local, recs);
                    let stmt = cx.write_stmt(&vt, &x, &f, write_ref);
                    self.line(&stmt, depth);
                }
                Item::EndSeek(_) | Item::NextSeek(_) => {
                    panic!("an item that only compiling has")
                }
            }
        }
    }

    /// Writes statements padding to the end of a container with a size;
    /// they fail with BadSize if its entries go past it.
    ///
    /// # Arguments
    ///
    /// * `it`    - The Fill.
    /// * `rw`    - `r` when decoding, `w` when encoding.
    /// * `r`     - Gives the value that a dynamic size uses.
    /// * `depth` - The indentation of the statements.
    fn fill(&mut self, it: &Fill, rw: &str, r: Ref<'_>, depth: usize) {
        let f = rstr(&it.container);
        let n = self.cx.count_expr(&it.size, r, &f);
        self.line("{", depth);
        let d = depth + 1;
        self.line(&format!("let e = {} + {n};", mark(it.start)), d);
        self.line(&format!("if {rw}.position() > e {{"), d);
        self.line(
            &format!("return Err(PacketError::BadSize {{ field: {f} }});"),
            d + 1,
        );
        self.line("}", d);
        let (pad, tail) = if rw == "r" {
            ("pad", format!(", {f})?;"))
        } else {
            ("zeros", ")?;".to_string())
        };
        self.line(&format!("{rw}.{pad}(e - {rw}.position(){tail}"), d);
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

    /// Writes the statement filling in a packet length field from what has
    /// been written.
    ///
    /// # Arguments
    ///
    /// * `l`     - The field.
    /// * `depth` - The statement's indentation level.
    fn patch_length(&mut self, l: &Shared<Local>, depth: usize) {
        let lc = self.cx.local(l);
        let e = int_encoding(lc.vt());
        self.line(
            &format!(
                "w.patch_length(l{}, {}, {}, {}, {})?;",
                lc.id,
                e.bits,
                tf(e.little_endian()),
                py_opt(lc.length),
                rstr(&lc.name)
            ),
            depth,
        );
    }

    /// Writes the checks of the packet length field and the checksums when
    /// decoding ends.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `depth` - The indentation of the statements.
    fn finish(&mut self, n: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        if let Some(l) = n.length_field(recs) {
            self.line(
                &format!("r.finish({})?;", rstr(&self.cx.local(&l).name)),
                depth,
            );
        }
        for c in &n.get(recs).checks {
            let c = c.get(recs);
            let v = self.cx.v(&c.local);
            self.verify(c, &v, depth);
        }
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
        let (start, end) = self.region(c, "r");
        let bits = lc.vt().enc.bits();
        let x = format!(
            "r.checksum(&{}, {start}, {end}, {f})?",
            checksum_spec(&c.spec, self.cx.recs)
        );
        let test = if lc.vt().wide() {
            // A wider field holds the value with zeros above it.
            format!("Some({x}) != pk::fits_u64({value})")
        } else {
            let mask: BigInt = (BigInt::from(1) << bits as u32) - 1;
            format!("{x} & 0x{mask:x} != {value} as u64")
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
    fn patch(&mut self, c: &Check, depth: usize, early: bool) {
        if c.late.is_some() || c.stop.is_some() != early {
            return;
        }
        let lc = self.cx.local(&c.local);
        let e = lc.vt().enc.bits();
        let (start, end) = self.region(c, "w");
        self.line(
            &format!(
                "w.patch_checksum(&{}, {start}, {end}, l{}, {e}, {}, {})?;",
                checksum_spec(&c.spec, self.cx.recs),
                lc.id,
                tf(crate::emit::common::le(lc.vt())),
                rstr(&lc.name)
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
    /// * `depth` - The indentation of the statement.
    fn late_patch(&mut self, c: &Check, depth: usize) {
        let recs = self.cx.recs;
        let lc = self.cx.local(&c.local);
        let (start, end) = self.region(c, "w");
        let late = c.late.expect("a late check").get(recs);
        let t = late.start;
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
            end = format!("m{stop}.saturating_sub({})", c.stop_back);
        } else if c.late.is_some() {
            // The field is before the bits, which run to the end.
        } else if c.from_end {
            end = format!("{end}.saturating_sub({})", c.skip);
        } else if start == "0" {
            // The field always follows the packet's start.
            end = pos;
        } else {
            end = format!("if {pos} >= {start} {{ {pos} }} else {{ {end} }}");
        }
        (format!("({start})"), format!("({end})"))
    }

    /// Writes the expression building a packet's struct from its decoded
    /// values.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Returns
    ///
    /// The struct expression.
    fn construct(&self, n: &Node) -> String {
        let fields: Vec<String> = n
            .fields
            .iter()
            .map(|(name, lc)| format!("{name}: {}", self.cx.v(lc)))
            .collect();
        format!("{} {{ {} }}", n.ident, fields.join(", "))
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
        let fixed = n
            .fixed
            .0
            .iter()
            .map(|(lc, v)| (cx.local(lc).name.clone(), lit_repr(v)));
        if let Some(text) = super::common::fixed_by_inheritance(fixed, "`") {
            self.line("///", 0);
            self.line(&format!("/// {text}"), 0);
        }
        let length = ns.length_field(recs);
        if let Some(l) = &length {
            self.line("///", 0);
            self.line(
                &format!(
                    "/// `{}` is the packet length: computed when encoding, \
                     checked when decoding.",
                    cx.local(l).name
                ),
                0,
            );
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
        for note in notes(n) {
            self.line("///", 0);
            for text in tcs_xtce_format::textwrap::wrap(&note, 72, "", "") {
                self.line(&format!("/// {text}"), 0);
            }
        }
        let fields: Vec<(String, &VType, Option<&Lit>, bool)> = n
            .fields
            .iter()
            .map(|(name, lc)| {
                let l = cx.local(lc);
                (name.clone(), &**l.vt(), l.initial.as_ref(), l.optional)
            })
            .collect();
        let init: Vec<InitField<'_>> =
            fields.iter().map(|f| (f.1, f.2, f.3)).collect();
        let derived = if has_initial(&init) { "" } else { ", Default" };
        self.line(&format!("#[derive(Debug, Clone, PartialEq{derived})]"), 0);
        self.line(&format!("pub struct {} {{", n.ident), 0);
        for (name, lc) in &n.fields {
            let l = cx.local(lc);
            let vt = l.vt();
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
            self.line(&format!("/// `{}` ({}{doc}{cond})", l.key, vt.key), 1);
            self.line(
                &format!("pub {name}: {},", field_type(vt, alloc, l.optional)),
                1,
            );
        }
        self.line("}", 0);
        self.default_impl(&n.ident, &fields);
        self.blank();
        self.alarms(n);
        self.blank();
        self.size_check(&n.key, n.max_bytes);
        self.line(&format!("impl Packet for {} {{", n.ident), 0);
        self.line(&format!("const NAME: &'static str = {};", rstr(&n.key)), 1);
        self.line(&format!("const MAX_BYTES: usize = {};", n.max_bytes), 1);
        self.blank();
        self.line(
            "fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {",
            1,
        );
        self.need_hooks(&n.hooks, 2);
        // A packet without entries, such as a meta-command without a
        // command container, reads and writes nothing.
        let chain = ns.chain(recs);
        let empty = chain.iter().all(|c| c.get(recs).items.is_empty());
        if empty {
            self.line("let _ = data;", 2);
        } else {
            self.transform_buffers(&chain, 2);
            self.line("let mut r = BitReader::new(data);", 2);
            if check_unused(cx.m) {
                self.line("r.set_check_unused(true);", 2);
            }
        }
        let v_place = |lc: &Shared<Local>| cx.v(lc);
        for node in &chain {
            let node = node.get(recs);
            self.mismatch(&node.criteria, &node.key, &v_place, 2);
            self.read_items(&node.items, 2, &node.key, false);
        }
        self.mismatch(&n.own_criteria, &n.key, &v_place, 2);
        self.finish(ns, 2);
        let used = if empty { "0".to_string() } else { self.used(n) };
        self.line(&format!("Ok(({}, {used}))", self.construct(n)), 2);
        self.line("}", 1);
        self.blank();
        self.line(
            "fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {",
            1,
        );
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
            let x =
                format!("pk::size_source({sized}, {}, {cname})?", size_args(d));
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
        if empty {
            self.line("let _ = w;", 2);
        }
        self.line("Ok(())", 2);
        self.line("}", 1);
        self.line("}", 0);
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
                    &format!("Some(v) => {},", describe(l.vt(), "*v")),
                    3,
                );
                self.line("None => f.write_str(pk::DESCRIBE_NONE)?,", 3);
                self.line("}", 2);
            } else {
                self.line(
                    &(describe(l.vt(), &format!("self.{name}")) + ";"),
                    2,
                );
            }
        }
        self.line("f.write_char('}')", 2);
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
    /// * `n` - The packet.
    fn alarms(&mut self, n: &'m Node) {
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
            "Evaluates the alarms of this `{}` packet's values. Alarms that \
             depend on earlier samples count only this one (see `monitor`). \
             {ALARMS_RETURN}",
            n.key
        );
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: &[out],
                ..Doc::default()
            },
        );
        self.line(
            "pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {",
            1,
        );
        self.line(&format!("let () = pk::Room::<N, {count}>::CHECK;"), 2);
        self.line("out.clear();", 2);
        for a in &n.alarms {
            self.line(&format!("self.alarm_{}(out);", a.name), 2);
        }
        self.line("}", 1);
        self.blank();
        let summary = format!(
            "Evaluates the alarms of this `{}` packet's values like \
             `alarms()`, counting the earlier samples for change ranges, \
             minViolations and minConformance.",
            n.key
        );
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: &params,
                ..Doc::default()
            },
        );
        self.line(
            "pub fn monitor<const N: usize>(&self, m: &mut AlarmMonitor, t: \
             f64, out: &mut pk::Alarms<N>) {",
            1,
        );
        self.line(&format!("let () = pk::Room::<N, {count}>::CHECK;"), 2);
        self.line("out.clear();", 2);
        for a in &n.alarms {
            if site_state(cx.m, a).is_some() {
                self.line(&format!("self.monitor_{}(m, t, out);", a.name), 2);
            } else {
                self.line(&format!("self.alarm_{}(out);", a.name), 2);
            }
        }
        self.line("}", 1);
        self.algorithms(n, &place);
        self.validity(n, &place);
        for a in &n.alarms {
            self.site_walk(n, a, &place, false);
            self.site_level(a, &place, false);
            if site_state(cx.m, a).is_some() {
                self.site_walk(n, a, &place, true);
                self.site_level(a, &place, true);
            }
        }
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
        let summary = format!(
            "Adds the alarm of `{}` (`{}`) to a list{}.",
            a.pattern,
            l.key,
            if live {
                ", counting the earlier samples that `m` keeps and \
                 recording this one there"
            } else {
                ""
            }
        );
        let out = ("out", "The list.");
        let params = [MONITOR_PARAMS[0], MONITOR_PARAMS[1], out];
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[2..] },
                ..Doc::default()
            },
        );
        if live {
            self.line(
                &format!(
                    "fn monitor_{}<const N: usize>(&self, m: &mut \
                     AlarmMonitor, t: f64, out: &mut pk::Alarms<N>) {{",
                    a.name
                ),
                1,
            );
        } else {
            self.line(
                &format!(
                    "fn alarm_{}<const N: usize>(&self, out: &mut \
                     pk::Alarms<N>) {{",
                    a.name
                ),
                1,
            );
        }
        let valid = validity_of(n, &a.local);
        if let Some(v) = valid {
            self.line(
                &format!("let valid = self.valid_{v}() != Some(false);"),
                2,
            );
        }
        if l.optional {
            let absent = if a.in_array() {
                String::new()
            } else {
                format!("out.push({pat}, &[], None); ")
            };
            self.line(&format!("let f = &{};", place(&a.local)), 2);
            self.line(
                &format!(
                    "let Some(v0) = f.as_ref() else {{ {absent}return; }};"
                ),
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
        let mut vt: &VType = l.vt();
        let (mut d, mut depth, mut rank) = (0usize, 2usize, 0usize);
        // The place of the value's monitor state so far.
        let mut k = "k0".to_string();
        for step in &a.steps {
            match (step, &vt.enc) {
                (SiteStep::Member(i), Encoding::Aggregate(e)) => {
                    let m = &e.members[*i as usize];
                    self.line(
                        &format!("let v{} = &v{d}.{};", d + 1, m.ident),
                        depth,
                    );
                    vt = &m.vtype;
                }
                (SiteStep::Elements, Encoding::Array(e)) => {
                    let (sizes, starts, dims) = e.index_dims();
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
                    if live {
                        self.line(
                            &format!(
                                "let k{} = {k} * {} + i{d};",
                                d + 1,
                                e.count.max_total().max(1)
                            ),
                            depth,
                        );
                        k = format!("k{}", d + 1);
                    }
                    rank += dims;
                    vt = &e.elem;
                }
                _ => panic!("a site's step that doesn't fit its type"),
            }
            d += 1;
        }
        let x = if vt.kind == "string" {
            format!("v{d}.as_str()")
        } else {
            format!("*v{d}")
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
        while depth > 1 {
            self.line("}", depth - 1);
            depth -= 1;
        }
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
    fn site_level(&mut self, a: &'m AlarmSite, place: Place<'_>, live: bool) {
        let cx = self.cx;
        let vt = site_type(cx.vt(&a.local), a);
        let ty = if vt.kind == "string" {
            "&str".to_string()
        } else {
            field_type(vt, cx.alloc, false)
        };
        let x = ("x", "The value.");
        let s = ("s", "Its state, read and updated.");
        let t = MONITOR_PARAMS[1];
        let params = [x, s, t];
        let summary = format!(
            "Gives the level the alarm of `{}` gives a value{}.",
            a.pattern,
            if live {
                ", counting the earlier samples its state keeps and \
                 recording this one there"
            } else {
                ", on this sample alone"
            }
        );
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &summary,
                params: if live { &params } else { &params[..1] },
                returns: Some(
                    "The level, 0 (normal) to 5 (severe), or `None` when a \
                     value it reads is absent.",
                ),
                ..Doc::default()
            },
        );
        if live {
            let w = site_state(cx.m, a).expect("a monitored value");
            self.line(
                &format!(
                    "fn watch_{}(&self, x: {ty}, s: &mut pk::AlarmState<{}>, \
                     t: f64) -> Option<u8> {{",
                    a.name, w.history
                ),
                1,
            );
            self.line("let mut mv = 1u32;", 2);
            self.line("let mut mc = 1u32;", 2);
        } else {
            self.line(
                &format!(
                    "fn level_{}(&self, x: {ty}) -> Option<u8> {{",
                    a.name
                ),
                1,
            );
        }
        self.line("let mut lv = 0u8;", 2);
        let al = &a.alarm;
        let br = branches(al);
        let inner = if br.closed { 3 } else { 2 };
        for (b, ad) in &br.arms {
            match b {
                Branch::First(t) | Branch::Next(t) => {
                    let t: Vec<String> =
                        t.iter().map(|c| cx.term(c, place)).collect();
                    let kw = match b {
                        Branch::First(_) => "if",
                        _ => "} else if",
                    };
                    self.line(&format!("{kw} {} {{", conjunction(&t)), 2);
                }
                Branch::Else => self.line("} else {", 2),
                Branch::Only => {}
            }
            self.alarm_def(ad, vt, place, inner, live);
        }
        if br.closed {
            self.line("}", 2);
        }
        if live {
            if al.history() != 0 {
                self.line(
                    &format!("s.push({}, t);", math_value(vt, "x", Lang::Rust)),
                    2,
                );
            }
            self.line("Some(s.update(lv, mv, mc))", 2);
        } else {
            self.line("Some(lv)", 2);
        }
        self.line("}", 1);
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
                ..Doc::default()
            },
        );
        self.line(
            &format!("pub fn validity(&self) -> pk::Validities<{count}> {{"),
            1,
        );
        self.line("let mut v = pk::Validities::new();", 2);
        for (name, _, _) in &n.validity {
            self.line(
                &format!("v.push({}, self.valid_{name}());", rstr(name)),
                2,
            );
        }
        self.line("v", 2);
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
                    ..Doc::default()
                },
            );
            self.line(&format!("fn valid_{name}(&self) -> Option<bool> {{"), 1);
            for x in validity_inputs(lc, terms, cx.recs) {
                self.line(&format!("{}.as_ref()?;", place(&x)), 2);
            }
            let t: Vec<String> =
                terms.iter().map(|c| cx.term(c, place)).collect();
            self.line(&format!("Some({})", conjunction(&t)), 2);
            self.line("}", 1);
        }
    }

    /// Writes `algorithms()`: the output of each MathAlgorithm the packet
    /// triggers.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `place` - Gives the expression for a Local.
    fn algorithms(&mut self, n: &Node, place: Place<'_>) {
        let cx = self.cx;
        let recs = cx.recs;
        let count = n.algorithms.len();
        self.blank();
        self.line("/// The number of MathAlgorithms this packet triggers.", 1);
        self.line(&format!("pub const ALGORITHMS: usize = {count};"), 1);
        self.blank();
        self.doc(
            1,
            Doc {
                summary: &format!(
                    "Evaluates the MathAlgorithms that a `{}` packet triggers, \
                     from this one's values.",
                    n.key
                ),
                returns: Some(
                    "The output of each, `None` when an input is absent or a \
                     custom algorithm's function isn't set or fails.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            &format!("pub fn algorithms(&self) -> pk::Outputs<{count}> {{"),
            1,
        );
        self.line("let mut o = pk::Outputs::new();", 2);
        for alg in &n.algorithms {
            let name = rstr(&alg.name);
            if let Some(h) = &alg.hook {
                let h = h.get(recs);
                self.line(&format!("o.push({name}, (|| -> Option<f64> {{"), 2);
                self.line(
                    &format!(
                        "let f = hooks::{}.get()?;",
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
                        "f(&[{}], &mut out).then_some(out[{}])",
                        cx.hook_args(&alg.inputs, place),
                        alg.index
                    ),
                    3,
                );
                self.line("})());", 2);
                continue;
            }
            let expr = alg.expr.as_ref().expect("a MathAlgorithm's expression");
            let opt: Vec<Shared<Local>> = inputs(expr, recs)
                .into_iter()
                .filter(|lc| cx.local(lc).optional)
                .collect();
            let at = |lc: &Shared<Local>| {
                if cx.local(lc).optional {
                    format!("i{}", cx.local(lc).id)
                } else {
                    place(lc)
                }
            };
            let value = cx.math_expr(expr, "x", &at);
            if opt.is_empty() {
                self.line(&format!("o.push({name}, Some({value}));"), 2);
                continue;
            }
            self.line(&format!("o.push({name}, (|| -> Option<f64> {{"), 2);
            for lc in &opt {
                self.line(
                    &format!("let i{} = {}?;", cx.local(lc).id, place(lc)),
                    3,
                );
            }
            self.line(&format!("Some({value})"), 3);
            self.line("})());", 2);
        }
        self.line("o", 2);
        self.line("}", 1);
    }

    /// Writes statements raising `lv` to the level that an alarm definition
    /// gives the value `x`.
    ///
    /// # Arguments
    ///
    /// * `ad`    - The alarm definition.
    /// * `vt`    - The value's type (an array's element's).
    /// * `place` - Gives the expression for a Local, for context criteria.
    /// * `depth` - The indentation of the statements.
    /// * `live`  - Whether to check its change ranges, on AlarmState `s` at
    ///             time `t`, and set `mv` and `mc` to its minViolations and
    ///             minConformance.
    fn alarm_def(
        &mut self,
        ad: &'m AlarmDef,
        vt: &VType,
        place: Place<'_>,
        depth: usize,
        live: bool,
    ) {
        for r in raises(ad, &vt.kind, live) {
            match r {
                Raise::Change(c) => {
                    self.line(
                        &format!(
                            "if let Some(d) = s.change({}, t, {}, {}, {}) {{",
                            math_value(vt, "x", Lang::Rust),
                            c.samples,
                            tf(c.per_second),
                            tf(c.percent)
                        ),
                        depth,
                    );
                    for b in &c.bands {
                        self.band(b, "d", None, depth + 1);
                    }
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
                            "let ins = [{}];",
                            self.cx.hook_args(ins, place)
                        ),
                        depth,
                    );
                    self.line(
                        &format!(
                            "lv = lv.max(hooks::{}.get().map_or(0, |f| \
                             f(&ins).min(5)));",
                            h.get(self.cx.recs).ident.to_uppercase(),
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
        self.line(&format!("impl Packet for {} {{", k.ident), 0);
        self.line(
            &format!("const NAME: &'static str = {};", rstr(&root.key)),
            1,
        );
        self.line(&format!("const MAX_BYTES: usize = {};", k.max_bytes), 1);
        self.blank();
        self.line(
            "/// Decodes the root's entries, then picks the first child (in",
            1,
        );
        self.line("/// document order) whose criteria match, recursively.", 1);
        self.line(
            "fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {",
            1,
        );
        self.need_hooks(&items_hooks(&root.items, recs), 2);
        let mut all = vec![k.root];
        all.extend(k.root.descendants(recs));
        self.transform_buffers(&all, 2);
        self.line("let mut r = BitReader::new(data);", 2);
        if check_unused(cx.m) {
            self.line("r.set_check_unused(true);", 2);
        }
        self.read_items(&root.items, 2, &root.key, false);
        self.dispatch(&k.root, 2);
        self.line("}", 1);
        self.blank();
        self.line(
            "fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {",
            1,
        );
        self.line("match self {", 2);
        for m in &members {
            self.line(&format!("Self::{}(p) => p.encode_into(w),", m.ident), 3);
        }
        self.line("}", 2);
        self.line("}", 1);
        self.line("}", 0);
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
                ..Doc::default()
            },
        );
        self.line(
            "pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {",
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
                    "The output of each, `None` when it can't be \
                               computed.",
                ),
                ..Doc::default()
            },
        );
        self.line(
            &format!("pub fn algorithms(&self) -> pk::Outputs<{algs}> {{"),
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
                ..Doc::default()
            },
        );
        self.line(
            &format!("pub fn validity(&self) -> pk::Validities<{valid}> {{"),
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
                ..Doc::default()
            },
        );
        self.line(
            "pub fn monitor<const N: usize>(&self, m: &mut AlarmMonitor, t: \
             f64, out: &mut pk::Alarms<N>) {",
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
            self.line(&format!("{each} {call}.as_slice() {{"), 4);
            self.line(push, 5);
            self.line("}", 4);
            self.line("}", 3);
        }
        self.line("}", 2);
        self.line("out", 2);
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
    /// `--resolve-open unused-bits:check`.
    fn used(&self, n: &Node) -> String {
        if check_unused(self.cx.m) {
            return format!("r.used_checked({})?", rstr(&n.key));
        }
        "r.used()".into()
    }

    /// Writes the statements that decode a container's children, picking
    /// the first whose criteria match, recursively.
    ///
    /// # Arguments
    ///
    /// * `ns`    - The container whose children to try.
    /// * `depth` - The indentation of the statements.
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
            self.need_hooks(&terms_hooks(&c.criteria, recs), depth);
            self.line(&format!("if {} {{", conjunction(&t)), depth);
            self.need_hooks(&items_hooks(&c.items, recs), depth + 1);
            self.read_items(&c.items, depth + 1, &c.key, false);
            self.dispatch(cs, depth + 1);
            self.line("}", depth);
        }
        let no_match = format!(
            "return Err(PacketError::NoMatch {{ container: {} }});",
            rstr(&n.key)
        );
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
            self.line(&format!("if !({}) {{", conjunction(&t)), depth);
            self.line(&no_match, depth + 1);
            self.line("}", depth);
        }
        self.need_hooks(&checks_hooks(&n.checks, recs), depth);
        self.finish(ns, depth);
        self.line(
            &format!(
                "return Ok((Self::{}({}), {}));",
                n.ident,
                self.construct(n),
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
        },
        source,
        dfas: Vec::new(),
        out: Vec::new(),
    }
    .emit()
}
