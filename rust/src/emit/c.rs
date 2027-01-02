//! The C and C++ generator: writes a header of a mission's packet codecs
//! that compiles both as C11 and as C++. Ported from the Python parser's
//! `emit_c.py`, which it replaced, giving the same text.
//!
//! The header uses only `tcsxtce.h`, which is itself plain C. C has
//! no namespaces, so every name the header defines starts with a prefix
//! (by default the root SpaceSystem's name in snake case followed by `_`).
//! Fallible functions return 0 or an `XTCE_PK_*` error code instead of
//! throwing, and nothing is allocated: callers supply the buffers.
//!
//! The text is written before layout: the command line wraps it.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use num_bigint::BigInt;
use tcsxtce_parse::compile::layout::tree;
use tcsxtce_parse::dump::{self, Mut, Shared};
use tcsxtce_parse::model::{cal_raw_paths, expr_raw_paths, input_raw_paths};
use tcsxtce_parse::model::{
    stream_functions, walk_copies, AggregateEnc, AlarmDef, AlarmSite,
    Algorithm, ArrayEnc, Band, CalCase, Calibrator, Check, ConstantCheck,
    ContextCal, CopyField, Count, Criterion, Custom, Dfa, DynSize, Encoding,
    Expr, Fill, Fit, Fixed, Hook, HookInput, Index, Input, Item, Kind, Lit,
    Local, Member, MemberFill, Mission, Node, Num, Order, OutForm, PathStep,
    RawInput, Records, Require, Seek, Segment, Spec, Stream, TailSeek, Term,
    Transform, VType, WholeArgument, NARROW_MAX_BYTES,
};
use tcsxtce_parse::names::snake;
use tcsxtce_parse::packet::{PercentZero, SpanUse};

use super::alarm_plan::{
    context_steps, raises, site_plan, unmatched_no_level, Raise, Step, Walk,
};
use super::codec_plan::{
    element_is, guarded, kept_raws, walk_read, walk_write, Alternative, At,
    Copies, Dispatch, KeepAt, ReadCond, ReadItems, ReadValue, Source, Store,
    WriteCond, WriteCopies, WriteItems, WriteSegment, WriteSource, WriteValue,
};
use super::common::{
    alarms_return, binary_cap, bound_call, bound_check, bytes_inputs,
    check_fields, check_fixed, check_unused, checks_hooks, checks_range,
    checksum_mask, committed, doc_header, empty, eng_bounds, field_comment,
    field_range, flt, format_c_name, format_fields, frames_given, from_table,
    has_inputs, header_lines, hex_items, hook_doc, ident, ignores_trailing,
    inputs, int_bytes, int_enc, int_encoding, int_role, int_width,
    invert_gives, inverter_inputs, invertible, items_hooks, kept_of,
    late_requires, leaf_calibrators, lit_f64, lit_int, lit_truth, long_frames,
    lsb_bytes, mark, mask_hex, math_value, notes, num_lit, outward, past_type,
    past_type_bounds, patched_at, pattern_name, pick_words, post_place, py_opt,
    raw_call, raw_what, raws_field, raws_read, record_raws, refusal,
    refuses_excluded, refuses_overflow, region, region_skip, resolved,
    rounding, scaled_time, seek_call, site_level_summary, site_state,
    size_args, size_span, skipped_by, starts_full, str_cap, stream_algorithm,
    stream_doc, stream_fn, stream_inputs, string_spec, table_reads,
    terms_hooks, tf, unscaled_time, used_checked_name, validity_inputs,
    validity_of, withholds, BoundCall, Doc, FormatValue, IntRole, IntWidth,
    Lang, RawCall, RawEnc, RecordRaw, Ref, Refusal, RegionSyntax, Rounding,
    MONITOR_C_RETURNS,
};
use super::expr::{held_place, Amount, Exprs};
use super::Error;

/// What a packet's `_alarms` returns.
const ALARMS_C_RETURNS: &str =
    "XTCE_PK_OK; XTCE_PK_ALARM_FAILED or XTCE_PK_ALARM_LEVEL, `err` naming \
     the value and the algorithm, when the function of a value's custom \
     alarm algorithm can't give a level, or gives one above \
     XTCE_PK_SEVERE; or XTCE_PK_CRITERION_FAILED, `err` naming the \
     algorithm, when the function of a custom algorithm in an alarm's \
     context or condition, or in a ValidityCondition the alarm reads, \
     can't say whether it holds; the first, when more than one fails. \
     That value's level is XTCE_PK_ABSENT, while the other values are \
     still judged and their levels stored. A custom alarm whose function \
     isn't set gives XTCE_PK_NORMAL.";

/// What a packet's `_algorithms` and `_validity` return.
const CRITERIA_C_RETURNS: &str =
    "XTCE_PK_OK, or XTCE_PK_CRITERION_FAILED, `err` naming the algorithm, \
     when the function of a custom algorithm in a ValidityCondition it \
     evaluates can't say whether the condition holds; `*n` is then 0.";

/// One level of indentation in the generated C, as it is written and
/// wrapped: eight spaces, which the wrapper measures column for column.
/// [`super::generate`] turns the leading spaces into tabs last, so the
/// header is indented with tabs, as the Linux kernel indents.
const INDENT: &str = "        ";

/// Gives how generated code reaches a Local.
type Place<'a> = &'a (dyn Fn(&Shared<Local>) -> Acc + Sync + 'a);

/// Gives the value a size or location uses, and how generated code
/// reaches a Local.
type CRef<'a> = Ref<'a, Acc>;

/// How generated code reaches a value: an expression, and the expression
/// telling whether it is present when it is optional.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Acc {
    /// The expression for the value.
    expr: String,
    /// The expression telling whether it is present, or `None` when it
    /// always is.
    present: Option<String>,
}

impl Acc {
    /// Makes the Acc of a value that is always present.
    ///
    /// # Arguments
    ///
    /// * `expr` - The expression for the value.
    ///
    /// # Returns
    ///
    /// The Acc.
    fn new(expr: impl Into<String>) -> Self {
        Acc {
            expr: expr.into(),
            present: None,
        }
    }
}

/// Names what an algorithm's output is, as `xtce_pk_output`'s `form`.
///
/// # Arguments
///
/// * `alg` - The algorithm's output.
///
/// # Returns
///
/// The `XTCE_PK_OUTPUT_*` constant.
fn output_form(alg: &Algorithm) -> &'static str {
    match alg.form {
        OutForm::Double => "XTCE_PK_OUTPUT_FLOAT",
        OutForm::Int { .. } => "XTCE_PK_OUTPUT_INT",
        OutForm::Enum { .. } => "XTCE_PK_OUTPUT_ENUM",
        OutForm::Bool => "XTCE_PK_OUTPUT_BOOL",
    }
}

/// Names the C runtime's integer encoding of a runtimes' one.
///
/// # Arguments
///
/// * `name` - The runtimes' name ([`int_enc`]), such as `TwosComplement`.
///
/// # Returns
///
/// The C constant, such as `XTCE_PK_TWOS_COMPLEMENT`.
///
/// # Panics
///
/// For a name [`int_enc`] never gives.
fn enc_const(name: &str) -> &'static str {
    match name {
        "Unsigned" => "XTCE_PK_UNSIGNED",
        "TwosComplement" => "XTCE_PK_TWOS_COMPLEMENT",
        "SignMagnitude" => "XTCE_PK_SIGN_MAGNITUDE",
        "OnesComplement" => "XTCE_PK_ONES_COMPLEMENT",
        e => panic!("unknown integer encoding {e}"),
    }
}

/// Names the C runtime's integer encoding of a type.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is an IntEnc.
///
/// # Returns
///
/// The C constant.
fn enc_of(vt: &VType) -> &'static str {
    enc_const(int_enc(vt))
}

/// Names the C runtime's character set of an XTCE string encoding.
///
/// # Arguments
///
/// * `cs` - The XTCE encoding.
///
/// # Returns
///
/// The `XTCE_PK_` constant.
///
/// # Panics
///
/// For an encoding XTCE doesn't have.
fn charset(cs: &str) -> &'static str {
    match cs {
        "UTF-8" => "XTCE_PK_UTF8",
        "US-ASCII" => "XTCE_PK_ASCII",
        "ISO-8859-1" => "XTCE_PK_LATIN1",
        "Windows-1252" => "XTCE_PK_WINDOWS1252",
        "UTF-16" => "XTCE_PK_UTF16",
        "UTF-16/LE" => "XTCE_PK_UTF16_BOM_LE",
        "UTF-16BE" => "XTCE_PK_UTF16BE",
        "UTF-16LE" => "XTCE_PK_UTF16LE",
        "UTF-32" => "XTCE_PK_UTF32",
        "UTF-32/LE" => "XTCE_PK_UTF32_BOM_LE",
        "UTF-32BE" => "XTCE_PK_UTF32BE",
        "UTF-32LE" => "XTCE_PK_UTF32LE",
        "UTF-16/J" => "XTCE_PK_UTF16_JAVA",
        "UTF-32/J" => "XTCE_PK_UTF32_JAVA",
        c => panic!("unknown character set {c}"),
    }
}

/// Names the C runtime's float format of an XTCE one.
///
/// # Arguments
///
/// * `fmt` - The XTCE format.
///
/// # Returns
///
/// The `XTCE_PK_` constant.
///
/// # Panics
///
/// For a format XTCE doesn't have.
fn float_format(fmt: &str) -> &'static str {
    match fmt {
        "IEEE754" => "XTCE_PK_IEEE",
        "MILSTD_1750A" => "XTCE_PK_MIL1750A",
        "DEC" => "XTCE_PK_DEC",
        "IBM" => "XTCE_PK_IBM",
        "TI" => "XTCE_PK_TI",
        f => panic!("unknown float format {f}"),
    }
}

/// Names the C type of a hook's function.
///
/// # Arguments
///
/// * `p` - The generated code's prefix.
/// * `h` - The hook.
///
/// # Returns
///
/// The function pointer type: one the header declares for a hook given
/// a custom algorithm's inputs, the runtime's otherwise.
///
/// # Panics
///
/// For a kind of hook the parser doesn't make.
fn hook_type(p: &str, h: &Hook) -> String {
    if has_inputs(h) {
        return format!("{p}{}_fn", h.ident);
    }
    match h.kind.as_str() {
        "checksum" => "xtce_pk_checksum_fn",
        "binary_from" => "xtce_pk_binary_from_fn",
        "binary_to" => "xtce_pk_binary_to_fn",
        "time_from" => "xtce_pk_time_from_fn",
        "time_to" => "xtce_pk_time_to_fn",
        k => panic!("unknown kind of hook {k}"),
    }
    .into()
}

/// The parameters of a function given a custom algorithm's inputs field
/// by field, one entry in each list for each, in order.
#[derive(Debug, Clone, Default)]
struct InputParams {
    /// Each parameter's C declaration, such as `int32_t count`.
    params: Vec<String>,
    /// Each statement setting the parameter's field of `in`.
    sets: Vec<String>,
    /// Each parameter's name and what it means, for the function's
    /// header.
    docs: Vec<(String, String)>,
}

/// What a call of the runtime is given for one use of a checksum's or a
/// transform's algorithm that has inputs.
#[derive(Debug, Clone)]
struct Bound {
    /// The statement declaring this use's inputs, as `in<id>`.
    decl: String,
    /// The header's function that calls the application's with the
    /// inputs, or NULL when that isn't set.
    func: String,
    /// The inputs' address, which the runtime's `_ctx` functions pass
    /// the function.
    addr: String,
}

/// Gives what a stream's function is given before the runtime's
/// arguments: its Constants, when it has some.
///
/// # Arguments
///
/// * `p`    - The prefix of the generated names.
/// * `kind` - `decode` or `invert`.
/// * `st`   - The stream.
///
/// # Returns
///
/// The argument and its comma, or nothing.
fn stream_given(p: &str, kind: &str, st: &Stream) -> String {
    if stream_inputs(kind, st).0.is_empty() {
        String::new()
    } else {
        format!("&{p}{}_inputs_, ", stream_fn(kind, st))
    }
}

/// Gives the C return type and parameters of the runtime's function type
/// for a hook given bytes, such as `xtce_pk_checksum_fn`.
///
/// # Arguments
///
/// * `kind` - The kind of hook, such as `checksum`.
///
/// # Returns
///
/// The return type and the parameters, with their names.
///
/// # Panics
///
/// For another kind of hook.
fn bytes_sig(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "checksum" => (
            "bool",
            "const uint8_t* data, size_t start, size_t end, uint64_t* out",
        ),
        "binary_from" => (
            "size_t",
            "const uint8_t* in_, size_t n, size_t* consumed, uint8_t* out, \
             size_t cap",
        ),
        "binary_to" => (
            "size_t",
            "const uint8_t* in_, size_t n, uint8_t* out, size_t cap",
        ),
        "time_from" => (
            "bool",
            "const uint8_t* in_, size_t n, size_t* consumed, double* s",
        ),
        "time_to" => ("size_t", "double s, uint8_t* out, size_t cap"),
        k => panic!("not a hook given bytes: {k}"),
    }
}

/// Says whether the C value of an integer or an enumeration is signed: an
/// enumeration's int64_t is, and a wide one's type is as its encoding.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is.
fn int_signed(vt: &VType) -> bool {
    if vt.kind == "int" || vt.wide() {
        vt.signed()
    } else {
        true
    }
}

/// Writes the initializer of an xtce_pk_checksum_spec.
///
/// # Arguments
///
/// * `spec`   - The check's algorithm.
/// * `prefix` - The prefix of the generated names, which a custom
///              checksum's hook variable starts with.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The braced initializer: kind, bits, polynomial, init, final XOR,
/// reflect data, reflect remainder, odd, custom function, swap
/// remainder, the words and tail of a CRC's data, in order for every
/// other algorithm, and the custom algorithm's name.
fn checksum_spec(spec: &Spec, prefix: &str, recs: &Records) -> String {
    let (kind, bits, odd) = match spec {
        Spec::Crc(width, poly, init, fin, ref_in, ref_out, swap, le) => {
            // The C constants are named for the readings.
            let c = |name: &str| name.to_uppercase().replace('-', "_");
            let (word, tail) = match le {
                None => ("IN_ORDER".to_string(), "REJECT".to_string()),
                Some(le) => (c(le.word.name()), c(le.tail.name())),
            };
            return format!(
                "{{XTCE_PK_CRC, {width}, UINT64_C(0x{poly:x}), \
                 UINT64_C(0x{init:x}), UINT64_C(0x{fin:x}), {}, {}, false, \
                 NULL, {}, XTCE_PK_DATA_{word}, XTCE_PK_TAIL_{tail}, NULL}}",
                tf(*ref_in),
                tf(*ref_out),
                tf(*swap)
            );
        }
        Spec::Custom(h) => {
            let h = h.get(recs);
            return format!(
                "{{XTCE_PK_CUSTOM, 0, 0, 0, 0, false, false, false, \
                 {prefix}hook_{}, false, XTCE_PK_DATA_IN_ORDER, \
                 XTCE_PK_TAIL_REJECT, {}}}",
                h.ident,
                cs(&h.name)
            );
        }
        Spec::Named(n, b) => (n.as_str(), b.unwrap_or(0), false),
        Spec::Xor(b) => ("xor", *b, false),
        Spec::Parity(odd) => ("parity", 0, *odd),
    };
    format!(
        "{{XTCE_PK_{}, {bits}, 0, 0, 0, false, false, {}, NULL, false, \
         XTCE_PK_DATA_IN_ORDER, XTCE_PK_TAIL_REJECT, NULL}}",
        kind.to_uppercase(),
        tf(odd)
    )
}

/// How C writes a check's region.
struct CRegion;

impl RegionSyntax for CRegion {
    fn start(&self, base: &str, skip: Option<i64>) -> String {
        match skip {
            Some(n) => format!("(size_t){base} + {n}"),
            None => format!("(size_t){base}"),
        }
    }

    fn packet_end(&self, rw: &str) -> String {
        let side = if rw == "r" { "read" } else { "write" };
        format!("xtce_pk_{side}_packet_end({rw})")
    }

    fn minus(&self, e: &str, n: i64) -> String {
        format!("({e} > {n} ? {e} - {n} : 0)")
    }

    fn pick(&self, pos: &str, start: &str, end: &str) -> String {
        format!("({pos} >= {start} ? {pos} : {end})")
    }
}

/// Gives the declaration of xtce_pk_checksum_spec `k`.
///
/// # Arguments
///
/// * `spec` - The check's algorithm.
///
/// # Returns
///
/// A constant, but for a custom checksum, whose function is the
/// application's.
fn spec_decl(spec: &Spec) -> &'static str {
    if matches!(spec, Spec::Custom(_)) {
        "const"
    } else {
        "static const"
    }
}

/// Quotes bytes as a C string literal.
///
/// # Arguments
///
/// * `s` - The bytes; text is given as its UTF-8.
///
/// # Returns
///
/// The literal, with quotes and backslashes escaped and other bytes
/// outside printable ASCII as hex escapes, each ending its piece of the
/// literal so that no following character extends it.
fn cstr(s: &[u8]) -> String {
    let mut out = String::from("\"");
    for &b in s {
        match b {
            b'"' | b'\\' => {
                out.push('\\');
                out.push(b as char);
            }
            0..=0x1f | 0x7f..=0xff => out.push_str(&format!("\\x{b:02x}\"\"")),
            _ => out.push(b as char),
        }
    }
    out.push('"');
    out
}

/// Quotes text as a C string literal.
///
/// # Arguments
///
/// * `s` - The text, written as its UTF-8 bytes.
///
/// # Returns
///
/// The literal, as [`cstr`] writes it.
fn cs(s: &str) -> String {
    cstr(s.as_bytes())
}

/// Gives the bytes of a text or bytes literal, as the Python's `bytes`
/// and `encode` give them.
///
/// # Arguments
///
/// * `v` - The literal.
///
/// # Returns
///
/// Its bytes: a string's UTF-8.
///
/// # Panics
///
/// For a literal that is neither.
fn lit_bytes(v: &Lit) -> &[u8] {
    match v {
        Lit::Str(s) => s.as_bytes(),
        Lit::Bytes(b) => b,
        _ => panic!("a text or bytes literal, not {v:?}"),
    }
}

/// Gives the length of a text or bytes literal as Python's `len` does.
///
/// # Arguments
///
/// * `v` - The literal.
///
/// # Returns
///
/// A string's characters, or the bytes.
fn py_len(v: &Lit) -> usize {
    match v {
        Lit::Str(s) => s.chars().count(),
        _ => lit_bytes(v).len(),
    }
}

/// Writes a literal as Python's `str` does, for an integer constant.
///
/// # Arguments
///
/// * `v` - The literal.
///
/// # Returns
///
/// Its text.
fn py_str(v: &Lit) -> String {
    match v {
        Lit::Int(i) => i.to_string(),
        Lit::Float(x) => dump::float(*x),
        Lit::Bool(b) => if *b { "True" } else { "False" }.into(),
        _ => panic!("a number literal, not {v:?}"),
    }
}

/// Writes a signed 64-bit C constant.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// `INT64_C(v)`, or an expression for the smallest int64_t, which has no
/// literal.
fn slit(v: &BigInt) -> String {
    if *v == BigInt::from(i64::MIN) {
        "(-INT64_C(9223372036854775807) - 1)".into()
    } else {
        format!("INT64_C({v})")
    }
}

/// Names the tcsxtce.h type of an integer of more than 64 bits.
///
/// # Arguments
///
/// * `signed` - Whether it is signed.
///
/// # Returns
///
/// `xtce_i128` or `xtce_u128`.
fn wide_ctype(signed: bool) -> &'static str {
    if signed {
        "xtce_i128"
    } else {
        "xtce_u128"
    }
}

/// Writes the C expression giving an integer as a double, as a calibrator
/// takes it: one of more than 64 bits through the runtime, rounded to the
/// nearest double.
///
/// # Arguments
///
/// * `vt` - The integer's type.
/// * `x`  - The expression for the integer.
///
/// # Returns
///
/// The expression, a double.
fn int_to_double(vt: &VType, x: &str) -> String {
    if vt.wide() {
        format!("{}_to_f64({x})", wide_ctype(vt.signed()))
    } else {
        format!("(double)({x})")
    }
}

/// Writes the C expression giving the integer a double holds, as a
/// calibrated integer is rounded to: one of more than 64 bits through the
/// runtime.
///
/// # Arguments
///
/// * `vt` - The integer's type.
/// * `ct` - Its C type.
/// * `v`  - The expression for the double, a whole number its type holds.
///
/// # Returns
///
/// The expression, of the integer's C type.
fn int_from_double(vt: &VType, ct: &str, v: &str) -> String {
    if vt.wide() {
        format!("{}_from_f64({v})", wide_ctype(vt.signed()))
    } else {
        format!("({ct}){v}")
    }
}

/// Writes a C constant of an integer of more than 64 bits.
///
/// # Arguments
///
/// * `v`      - The value, which the type holds.
/// * `signed` - Whether its type is `xtce_i128`, else `xtce_u128`.
///
/// # Returns
///
/// An XTCE_I128_LIT or XTCE_U128_LIT of its high and low words.
fn wide_lit(v: &BigInt, signed: bool) -> String {
    let words = BigInt::from(1u8) << 64;
    let lo = ((v % &words) + &words) % &words;
    let hi = (v - &lo) / &words;
    if signed {
        format!("XTCE_I128_LIT({}, {})", slit(&hi), ulit(&lo))
    } else {
        format!("XTCE_U128_LIT({}, {})", ulit(&hi), ulit(&lo))
    }
}

/// Writes the call comparing a wide integer with another of its type.
///
/// # Arguments
///
/// * `signed` - Whether they are `xtce_i128`s, else `xtce_u128`s.
/// * `x`      - The first.
/// * `y`      - The second.
///
/// # Returns
///
/// The call, which gives -1, 0 or 1.
fn wide_cmp_fn(signed: bool, x: &str, y: &str) -> String {
    let s = if signed { 'i' } else { 'u' };
    format!("xtce_{s}128_cmp({x}, {y})")
}

/// Writes the test comparing two integers as 128-bit ones of tcsxtce.h,
/// signed or not.
///
/// # Arguments
///
/// * `a`  - The first, and whether it is an `xtce_i128`.
/// * `b`  - The second, and whether it is.
/// * `op` - The C comparison operator.
///
/// # Returns
///
/// The test.
fn wide_cmp(a: (String, bool), b: (String, bool), op: &str) -> String {
    match (a, b) {
        ((x, sa), (y, sb)) if sa == sb => {
            format!("{} {op} 0", wide_cmp_fn(sa, &x, &y))
        }
        ((x, false), (y, _)) => format!("xtce_u128_cmp_i128({x}, {y}) {op} 0"),
        ((x, _), (y, _)) => format!("0 {op} xtce_u128_cmp_i128({y}, {x})"),
    }
}

/// Writes a signed 64-bit C constant of a 64-bit value.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The constant, as [`slit`] writes it.
fn islit(v: i64) -> String {
    slit(&BigInt::from(v))
}

/// Writes an unsigned 64-bit C constant.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// `UINT64_C(v)`.
fn ulit(v: &BigInt) -> String {
    format!("UINT64_C({v})")
}

/// Writes a 64-bit C constant of a literal, as the Python's `slit` and
/// `ulit` write whatever they are given.
///
/// # Arguments
///
/// * `v`      - The literal.
/// * `signed` - Whether the constant is signed.
///
/// # Returns
///
/// The constant.
fn lit_c(v: &Lit, signed: bool) -> String {
    match (v, signed) {
        (Lit::Int(i), true) => slit(i),
        (Lit::Int(i), false) => ulit(i),
        (_, true) => format!("INT64_C({})", py_str(v)),
        (_, false) => format!("UINT64_C({})", py_str(v)),
    }
}

/// Writes a 64-bit C constant of a number of the model.
///
/// # Arguments
///
/// * `n`      - The number.
/// * `signed` - Whether the constant is signed.
///
/// # Returns
///
/// The constant.
fn num_c(n: &Num, signed: bool) -> String {
    lit_c(&num_lit(n), signed)
}

/// Builds the expression for a member or element inside a value.
///
/// # Arguments
///
/// * `x`    - The expression for the value.
/// * `path` - The steps to take: member names, and Index steps into
///            arrays (with a stride, an index counted from each group of
///            `per` elements).
///
/// # Returns
///
/// The expression for what `path` reaches.
fn access(x: &str, path: &[PathStep]) -> String {
    let mut x = x.to_string();
    for p in path {
        match p {
            PathStep::Field(n) => {
                x.push('.');
                x.push_str(n);
            }
            PathStep::Index(p) if p.stride != 0 => {
                let step = format!(
                    ".data[{} + {} * ({x}.len / {})]",
                    p.i, p.stride, p.per
                );
                x.push_str(&step);
            }
            PathStep::Index(p) => x.push_str(&format!(".data[{}]", p.i)),
        }
    }
    x
}

/// Gives the runtime's constant for how a value of a type is rounded to
/// an integer (see [`rounding`]).
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The constant's name.
fn round_mode(vt: &VType, mission: &Mission) -> &'static str {
    rounding_name(rounding(vt, mission))
}

/// Names a rounding as generated C names it.
///
/// # Arguments
///
/// * `r` - The rounding.
///
/// # Returns
///
/// The constant's name.
fn rounding_name(r: Rounding) -> &'static str {
    match r {
        Rounding::HalfAway => "XTCE_PK_ROUND_HALF_AWAY",
        Rounding::HalfUp => "XTCE_PK_ROUND_HALF_UP",
        Rounding::Trunc => "XTCE_PK_ROUND_TRUNC",
        Rounding::HalfEven => "XTCE_PK_ROUND_HALF_EVEN",
    }
}

/// Says whether a binary value's size varies from packet to packet.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether its encoding is a transform's, or binary whose size varies.
fn variable(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Binary(e) => e.variable(),
        Encoding::Xform(e) => e.variable(),
        _ => false,
    }
}

/// Joins conditions with `&&`, each in parentheses.
///
/// # Arguments
///
/// * `conds` - The C conditions.
///
/// # Returns
///
/// The conjunction, empty for none.
fn all_of(conds: &[String]) -> String {
    conds
        .iter()
        .map(|c| format!("({c})"))
        .collect::<Vec<_>>()
        .join(" && ")
}

/// Gives an include condition's criteria as the test of its `if`.
///
/// # Arguments
///
/// * `cond` - Its criteria, as one C expression; empty for none.
///
/// # Returns
///
/// The C expression, `1` if it has none.
fn criteria_cond(cond: String) -> String {
    if cond.is_empty() {
        "1".into()
    } else {
        cond
    }
}

/// Gives the address of a value, which names it while the generator
/// runs as the Python's `id` does.
///
/// # Arguments
///
/// * `x` - The value.
///
/// # Returns
///
/// Its address.
fn addr<T>(x: &T) -> usize {
    std::ptr::from_ref(x) as usize
}

/// What the free-standing parts of the generator read: the mission and
/// the prefix of the names.
#[derive(Clone, Copy)]
struct Cx<'m> {
    /// The compiled mission.
    m: &'m Mission,
    /// Its records, which its handles are indices into.
    recs: &'m Records,
    /// What every generated name starts with.
    p: &'m str,
    /// Whether the criteria being written read a field marked
    /// [`Local::withheld`] as absent when its ValidityCondition doesn't
    /// hold (see [`Exprs::holding`]).
    held: bool,
    /// The field they read as it is all the same: the one whose own
    /// condition they are.
    except: Option<Shared<Local>>,
    /// The C expression for the `const char**` that the call of a custom
    /// algorithm in a criterion sets to the algorithm's name when its
    /// function can't say whether the criterion holds: `&hook_failed_`,
    /// the variable that [`declare_failed`] declares in each function
    /// that uses it, or `failed`, the parameter of a function evaluating
    /// a ValidityCondition, which hands the failure to its caller.
    failed: &'static str,
}

impl<'m> Cx<'m> {
    /// Runs `f` with how decoding reaches values: the locals it read.
    ///
    /// # Arguments
    ///
    /// * `f` - What to run.
    ///
    /// # Returns
    ///
    /// What `f` gives.
    fn with_read<T>(self, f: impl FnOnce(CRef<'_>) -> T) -> T {
        let place = |lc: &Shared<Local>| self.read_acc(lc);
        let size = |d: &DynSize| self.size_source(d, &place);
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

    /// Names the variable of a hook.
    ///
    /// # Arguments
    ///
    /// * `h` - The hook.
    ///
    /// # Returns
    ///
    /// The prefix, `hook_` and the hook's name.
    fn hook(&self, h: &Shared<Hook>) -> String {
        format!("{}hook_{}", self.p, h.get(self.recs).ident)
    }

    /// Names a transform hook.
    ///
    /// # Arguments
    ///
    /// * `h` - The hook, or `None` for a way the document doesn't give.
    ///
    /// # Returns
    ///
    /// Its variable, or `NULL`.
    fn transform_hook(&self, h: Option<&Shared<Hook>>) -> String {
        h.map_or_else(|| "NULL".into(), |h| self.hook(h))
    }

    /// Gives what a call of the runtime is given for a checksum's or a
    /// transform's algorithm that has inputs: the statement declaring
    /// this use's inputs as `in<id>`, the header's function that calls
    /// the application's with them (NULL when that isn't set), and the
    /// inputs' address, which the runtime's `_ctx` functions pass it.
    ///
    /// # Arguments
    ///
    /// * `b`     - The use, as [`bound_call`] or [`bound_check`] plans
    ///             it, or `None` for one without inputs.
    /// * `place` - Gives the Acc of a Local.
    /// * `id`    - Tells this use's `in<id>` from others in scope.
    ///
    /// # Returns
    ///
    /// The declaration, the function and the address, or `None` for an
    /// algorithm without inputs, which the runtime calls as it is.
    fn bound_hook(
        &self,
        b: Option<BoundCall<'_>>,
        place: Place<'_>,
        id: &str,
    ) -> Option<Bound> {
        let b = b?;
        let mut args = Vec::new();
        for (hi, i) in b.hook.inputs.iter().zip(b.inputs) {
            args.extend(self.input_args(hi, i, place));
        }
        let (p, hk) = (self.p, b.hook);
        Some(Bound {
            decl: format!(
                "{p}{0}_inputs in{id} = {p}inputs_{0}({1});",
                hk.ident,
                args.join(", ")
            ),
            func: format!(
                "({} ? {p}ctx_{} : NULL)",
                self.hook(b.shared),
                hk.ident
            ),
            addr: format!("&in{id}"),
        })
    }

    /// Names the C type that holds a value.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type.
    ///
    /// # Returns
    ///
    /// The C type: a fixed-width integer, double or bool, or a generated
    /// list, string, bytes, wide integer, aggregate or enumeration type.
    fn ctype(&self, vt: &VType) -> String {
        let p = self.p;
        let u = if vt.signed() { "" } else { "u" };
        match (vt.kind.as_str(), &vt.enc) {
            ("array", Encoding::Array(e)) => {
                format!("{p}{}_list{}", self.tname(&e.elem), e.max_count())
            }
            ("aggregate", _) => format!("{p}{}", ident(vt)),
            ("binary", _) if variable(vt) => {
                format!("{p}varbytes{}", binary_cap(vt))
            }
            ("int", _) if vt.wide() => wide_ctype(vt.signed()).into(),
            ("int", _) => format!("{u}int{}_t", vt.width()),
            ("float", _) => "double".into(),
            ("bool", _) => "bool".into(),
            ("string", _) => format!("{p}str{}", str_cap(vt)),
            ("binary", e) => format!("{p}bytes{}", e.bytes()),
            _ => format!("{p}{}", ident(vt)),
        }
    }

    /// Names an element type inside the names of list types.
    ///
    /// # Arguments
    ///
    /// * `vt` - The element type.
    ///
    /// # Returns
    ///
    /// Its C type, without the prefix or a `_t` suffix.
    fn tname(&self, vt: &VType) -> String {
        let t = self.ctype(vt);
        let t = t.strip_prefix(self.p).unwrap_or(&t);
        t.strip_suffix("_t").unwrap_or(t).to_string()
    }

    /// Gives the initializer of a local holding a value of a type.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// `XTCE_PK_ZERO` for a struct, else `0`.
    fn zero(&self, vt: &VType) -> &'static str {
        if matches!(
            vt.kind.as_str(),
            "string" | "binary" | "array" | "aggregate"
        ) || vt.wide()
        {
            "XTCE_PK_ZERO"
        } else {
            "0"
        }
    }

    /// Writes a constant of a type as a C expression.
    ///
    /// # Arguments
    ///
    /// * `vt` - The constant's type.
    /// * `v`  - Its value.
    ///
    /// # Returns
    ///
    /// The C literal; a wide integer's is an XTCE_U128_LIT or
    /// XTCE_I128_LIT of its two words.
    fn literal(&self, vt: &VType, v: &Lit) -> String {
        let k = vt.kind.as_str();
        if matches!(k, "int" | "enum") && vt.wide() {
            return wide_lit(&lit_int(v), vt.signed());
        }
        match k {
            "int" => lit_c(v, vt.signed()),
            "float" => flt(Lang::C, lit_f64(v)),
            "enum" => lit_c(v, true),
            "bool" => tf(lit_truth(v)).into(),
            _ => cstr(lit_bytes(v)),
        }
    }

    /// Gives an integer as a 128-bit one of tcsxtce.h, to compare it with
    /// a wide one.
    ///
    /// # Arguments
    ///
    /// * `vt` - The integer's type (or an enumeration's).
    /// * `x`  - The expression for the value.
    ///
    /// # Returns
    ///
    /// The expression, an `xtce_u128` or `xtce_i128`, and whether it is
    /// signed.
    fn wide_operand(&self, vt: &VType, x: &str) -> (String, bool) {
        let signed = int_signed(vt);
        if vt.wide() {
            (format!("({x})"), signed)
        } else if signed {
            (format!("xtce_i128_from_i64((int64_t)({x}))"), true)
        } else {
            (format!("xtce_u128_from_u64((uint64_t)({x}))"), false)
        }
    }

    /// Lists the statements that set a field to its initialValue, an
    /// aggregate's members to theirs and an array's elements to theirs.
    ///
    /// # Arguments
    ///
    /// * `vt`   - The field's type.
    /// * `v`    - Its initialValue, as the model holds it, or `None`.
    /// * `x`    - The C expression of the field.
    /// * `zero` - Whether it is, or is part of, an argument that
    ///            `--resolve-open argument-no-value:zero` sends as zero
    ///            where the program sets nothing (see `Local::zero_fill`),
    ///            whose fixed-size arrays start full.
    /// * `out`  - Receives the statements.
    fn initial(
        &self,
        vt: &VType,
        v: Option<&Lit>,
        x: &str,
        zero: bool,
        out: &mut Vec<String>,
    ) {
        if let Encoding::Aggregate(e) = &vt.enc {
            if vt.kind == "aggregate" {
                // The aggregate's value, else its type's, gives each
                // member's, the member's own where it leaves one out.
                let whole = v.or(vt.initial.as_ref());
                for (i, m) in e.members.iter().enumerate() {
                    if m.fixed.is_some() {
                        continue;
                    }
                    let mv = match whole {
                        Some(Lit::Aggregate(vals)) => {
                            vals.get(i).and_then(Option::as_ref)
                        }
                        _ => m.initial.as_ref(),
                    };
                    self.initial(
                        &m.vtype,
                        mv,
                        &format!("{x}.{}", m.ident),
                        zero,
                        out,
                    );
                }
                return;
            }
        }
        let Some(v) = v else {
            // A fixed-size array whose elements have starting values starts
            // full, each element with its type's starting value, and under
            // zero any of a fixed size does, its elements zero where they
            // have none, as the struct starts zeroed.
            let full = starts_full(vt, zero);
            if let (Encoding::Array(a), true) = (&vt.enc, full) {
                let Count::Int(n) = a.count else {
                    unreachable!("a fixed count")
                };
                out.push(format!("{x}.len = {n};"));
                // One index for each array the element is in, so that an
                // array of arrays doesn't reuse its outer one's.
                let i = format!("i{}", x.matches(".data[").count());
                let mut each = Vec::new();
                self.initial(
                    &a.elem,
                    a.elem.initial.as_ref(),
                    &format!("{x}.data[{i}]"),
                    zero,
                    &mut each,
                );
                if !each.is_empty() {
                    out.push(format!(
                        "for (size_t {i} = 0; {i} < {n}; {i}++) {{"
                    ));
                    out.extend(each.into_iter().map(|e| format!("\t{e}")));
                    out.push("}".into());
                }
            }
            return;
        };
        match vt.kind.as_str() {
            "array" => {
                let (Encoding::Array(a), Lit::Array(items)) = (&vt.enc, v)
                else {
                    unreachable!("an array's initialValue is its elements'")
                };
                out.push(format!("{x}.len = {};", items.len()));
                for (k, item) in items.iter().enumerate() {
                    self.initial(
                        &a.elem,
                        Some(item),
                        &format!("{x}.data[{k}]"),
                        zero,
                        out,
                    );
                }
            }
            "string" => {
                let n = lit_bytes(v).len();
                out.push(format!("{x}.len = {n};"));
                out.push(format!(
                    "memcpy({x}.data, {}, {n});",
                    cstr(lit_bytes(v))
                ));
            }
            "binary" => {
                // Binary data whose size varies holds its length too.
                if variable(vt) {
                    out.push(format!("{x}.len = {};", py_len(v)));
                }
                out.push(format!(
                    "memcpy({x}.data, {}, {});",
                    cstr(lit_bytes(v)),
                    py_len(v)
                ));
            }
            _ => out.push(format!("{x} = {};", self.literal(vt, v))),
        }
    }

    /// Builds the C expression for a list of criteria that all must
    /// hold.
    ///
    /// # Arguments
    ///
    /// * `terms` - The criteria.
    /// * `place` - Gives the Acc of a Local.
    ///
    /// # Returns
    ///
    /// Each condition in parentheses, joined with `&&`; empty for none.
    fn terms(&self, terms: &[Term], place: Place<'_>) -> String {
        let t: Vec<String> =
            terms.iter().map(|t| self.term(t, place)).collect();
        all_of(&t)
    }

    /// Builds the C expression for one comparison criterion.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion: a value compared with a constant or with
    ///             another value.
    /// * `acc`   - How to reach the value compared.
    /// * `other` - How to reach the value it is compared with, or `None`
    ///             when that is a constant.
    ///
    /// # Returns
    ///
    /// The condition. An absent optional value compares as
    /// `--resolve-open absent-compare` says (see [`empty`]); a constant
    /// outside the field's range gives a constant result.
    fn condition(
        &self,
        c: &Criterion,
        acc: &Acc,
        other: Option<&Acc>,
    ) -> String {
        let vt: &VType = c.vtype(self.recs);
        // A raw value compared is already the member's or element's.
        let x = if c.raw {
            acc.expr.clone()
        } else {
            access(&acc.expr, &c.path)
        };
        let op = &c.op;
        let k = vt.kind.as_str();
        if let Some(other) = other {
            let cond = self.two_condition(c, &x, other);
            // One that may be absent compares as --resolve-open
            // absent-compare says: false, or as std::optional's do.
            let (pa, pb) = (acc.present.as_deref(), other.present.as_deref());
            if pa.is_none() && pb.is_none() {
                return cond;
            }
            let both: Vec<&str> = [pa, pb].into_iter().flatten().collect();
            let both = both.join(" && ");
            if resolved(self.m, "absent-compare:false") {
                return format!("({both} && ({cond}))");
            }
            // Absent, 0, is below present, 1.
            return format!(
                "(({both}) ? ({cond}) : ((int)({}) {op} (int)({})))",
                pa.unwrap_or("1"),
                pb.unwrap_or("1")
            );
        }
        let v = c.value.as_ref().expect("a criterion's value");
        let cond = match k {
            "int" | "enum" => {
                let signed = int_signed(vt);
                let (lo, hi) = if vt.wide() {
                    field_range(vt)
                } else if signed {
                    (BigInt::from(i64::MIN), BigInt::from(i64::MAX))
                } else {
                    (BigInt::from(0), BigInt::from(u64::MAX))
                };
                let vi = lit_int(v);
                if vi < lo || vi > hi {
                    // Every value of the field compares the same way.
                    let below = vi < lo;
                    let holds = match op.as_str() {
                        "==" => false,
                        "!=" => true,
                        "<" | "<=" => !below,
                        ">" | ">=" => below,
                        o => panic!("unknown comparison {o}"),
                    };
                    format!("((void)({x}), {})", u8::from(holds))
                } else if vt.wide() {
                    format!(
                        "{} {op} 0",
                        wide_cmp_fn(signed, &x, &self.literal(vt, v))
                    )
                } else if signed {
                    format!("xtce_pk_cmp_i({x}, {}) {op} 0", slit(&vi))
                } else {
                    format!("xtce_pk_cmp_u({x}, {}) {op} 0", ulit(&vi))
                }
            }
            "string" => format!(
                "xtce_pk_bytes_cmp({x}.data, {x}.len, {}, {}) {op} 0",
                cstr(lit_bytes(v)),
                lit_bytes(v).len()
            ),
            "binary" => format!(
                "xtce_pk_bytes_cmp({x}.data, {}, {}, {}) {op} 0",
                binary_len(vt, &x),
                cstr(lit_bytes(v)),
                py_len(v)
            ),
            _ => format!("{x} {op} {}", self.literal(vt, v)),
        };
        match &acc.present {
            None => cond,
            Some(p) if empty(self.m, op) => format!("!{p} || ({cond})"),
            Some(p) => format!("{p} && ({cond})"),
        }
    }

    /// Gives the condition comparing two values, both present.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion.
    /// * `x`     - The expression for the first value, reached.
    /// * `other` - How to reach the value it is compared with.
    ///
    /// # Returns
    ///
    /// The condition.
    fn two_condition(&self, c: &Criterion, x: &str, other: &Acc) -> String {
        let vt: &VType = c.vtype(self.recs);
        let op = &c.op;
        let k = vt.kind.as_str();
        let y = if c.other_raw {
            other.expr.clone()
        } else {
            access(&other.expr, &c.other_path)
        };
        let ovt: &VType = match &c.other_target {
            Some(t) => t,
            None => self
                .local(&c.other.expect("a comparison of two values"))
                .vt(),
        };
        // An integer and a float, compared exactly (--resolve-open
        // compare-kinds:numeric).
        if (k, ovt.kind.as_str()) == ("int", "float") {
            let s = if vt.signed() { "i" } else { "u" };
            return int_float_holds(&format!("xtce_pk_cmp_{s}f({x}, {y})"), op);
        }
        if (k, ovt.kind.as_str()) == ("float", "int") {
            let s = if ovt.signed() { "i" } else { "u" };
            let op = flipped_op(op);
            return int_float_holds(&format!("xtce_pk_cmp_{s}f({y}, {x})"), op);
        }
        let int = matches!(k, "int" | "enum");
        if int && (vt.wide() || ovt.wide()) {
            let a = self.wide_operand(vt, x);
            let b = self.wide_operand(ovt, &y);
            return wide_cmp(a, b, op);
        }
        if int {
            let a = if k == "enum" || vt.signed() { "i" } else { "u" };
            let b = if k == "enum" || ovt.signed() {
                "i"
            } else {
                "u"
            };
            let s = if a == b {
                a.to_string()
            } else {
                format!("{a}{b}")
            };
            return format!("xtce_pk_cmp_{s}({x}, {y}) {op} 0");
        }
        if k == "string" {
            return format!(
                "xtce_pk_bytes_cmp({x}.data, {x}.len, {y}.data, {y}.len) \
                 {op} 0"
            );
        }
        if k == "binary" {
            return format!(
                "xtce_pk_bytes_cmp({x}.data, {}, {y}.data, {}) {op} 0",
                binary_len(vt, x),
                binary_len(ovt, &y)
            );
        }
        format!("{x} {op} {y}")
    }

    /// Lists the parameters of a function given a custom algorithm's
    /// inputs field by field, as [`Cx::input_fields`] gives each input's.
    ///
    /// # Arguments
    ///
    /// * `hk` - The algorithm's hook.
    ///
    /// # Returns
    ///
    /// The parameters, in the order of the inputs' fields.
    fn input_params(&self, hk: &Hook) -> InputParams {
        let mut ps = InputParams::default();
        for hi in &hk.inputs {
            for (ty, name) in self.input_fields(hi) {
                ps.params.push(format!("{ty} {name}"));
                ps.sets.push(format!("in.{name} = {name};"));
                let d = if name == format!("has_{}", hi.ident) {
                    format!("Whether {} is there.", hi.name)
                } else if name == format!("{}_len", hi.ident) {
                    format!("How many of {} there are.", hi.name)
                } else {
                    format!("{}, as the inputs hold it.", hi.name)
                };
                ps.docs.push((name, d));
            }
        }
        ps
    }

    /// Lists the fields of a custom algorithm's inputs that one input
    /// has, which are also the parameters of the call that fills them in.
    ///
    /// # Arguments
    ///
    /// * `hi` - The input, as the hook has it.
    ///
    /// # Returns
    ///
    /// Each field's C type and name: `has_<name>` first for one that may
    /// be absent; a pointer and `<name>_len` for text (UTF-8, not
    /// NUL-terminated), binary data and an array's elements; a pointer
    /// for an aggregate; the value itself otherwise.
    fn input_fields(&self, hi: &HookInput) -> Vec<(String, String)> {
        let n = &hi.ident;
        let mut out = Vec::new();
        if hi.optional {
            out.push(("bool".to_string(), format!("has_{n}")));
        }
        let len = (String::from("size_t"), format!("{n}_len"));
        match (&hi.vtype, hi.raw) {
            (None, _) | (_, Some(RawInput::Text)) => {
                out.extend([("const char*".into(), n.clone()), len]);
            }
            (_, Some(RawInput::Bytes)) => {
                out.extend([("const uint8_t*".into(), n.clone()), len]);
            }
            (Some(vt), _) => match (vt.kind.as_str(), &vt.enc) {
                ("string", _) => {
                    out.extend([("const char*".into(), n.clone()), len]);
                }
                ("binary", _) => {
                    out.extend([("const uint8_t*".into(), n.clone()), len]);
                }
                ("array", Encoding::Array(e)) => out.extend([
                    (format!("const {}*", self.ctype(&e.elem)), n.clone()),
                    len,
                ]),
                ("aggregate", _) => {
                    out.push((format!("const {}*", self.ctype(vt)), n.clone()))
                }
                _ => out.push((self.ctype(vt), n.clone())),
            },
        }
        out
    }

    /// Gives the call of a custom algorithm's function, through the
    /// header's `<prefix>call_<algorithm>`, which fills in its inputs.
    ///
    /// # Arguments
    ///
    /// * `h`      - The algorithm's hook.
    /// * `inputs` - This use's inputs, in the hook's order.
    /// * `place`  - Gives the Acc of a Local.
    /// * `out`    - For an algorithm, where its outputs go.
    ///
    /// # Returns
    ///
    /// The call, which the caller makes only when the function is set.
    fn hook_call(
        &self,
        h: &Shared<Hook>,
        inputs: &[Input],
        place: Place<'_>,
        out: Option<&str>,
    ) -> String {
        let hk = h.get(self.recs);
        let mut args: Vec<String> = out.into_iter().map(String::from).collect();
        for (hi, i) in hk.inputs.iter().zip(inputs) {
            args.extend(self.input_args(hi, i, place));
        }
        format!("{}call_{}({})", self.p, hk.ident, args.join(", "))
    }

    /// Gives the arguments of the call of a custom algorithm's function
    /// that one input gives, as [`Cx::input_fields`] lists them.
    ///
    /// # Arguments
    ///
    /// * `hi`    - The input, as the hook has it.
    /// * `i`     - The input, as this use binds it.
    /// * `place` - Gives the Acc of a Local.
    ///
    /// # Returns
    ///
    /// The arguments. An absent value's storage is still there, so it is
    /// given as it is, with `has_<name>` false.
    fn input_args(
        &self,
        hi: &HookInput,
        i: &Input,
        place: Place<'_>,
    ) -> Vec<String> {
        let Input::Value(lc, path, vt, raw) = i else {
            let Input::Const(text) = i else {
                unreachable!()
            };
            return vec![cs(text), text.len().to_string()];
        };
        let a = place(lc);
        let mut out = Vec::new();
        if hi.optional {
            out.push(a.present.clone().unwrap_or_else(|| "true".into()));
        }
        let x = access(&a.expr, path);
        match raw {
            Some(RawInput::Kept) => out.push(self.raw_at(lc, path)),
            Some(RawInput::Text) => {
                let (one, zero) = (&vt.one_string, &vt.zero_string);
                out.push(format!("({x} ? {} : {})", cs(one), cs(zero)));
                out.push(format!(
                    "({x} ? (size_t){} : (size_t){})",
                    one.len(),
                    zero.len()
                ));
            }
            Some(RawInput::Bytes) => {
                out.push(format!("(const uint8_t*){x}.data"));
                out.push(format!("{x}.len"));
            }
            None => match vt.kind.as_str() {
                "string" | "array" => {
                    out.push(format!("{x}.data"));
                    out.push(format!("{x}.len"));
                }
                "binary" if variable(vt) => {
                    out.push(format!("{x}.data"));
                    out.push(format!("{x}.len"));
                }
                "binary" => {
                    let Encoding::Binary(e) = &vt.enc else {
                        unreachable!("binary data")
                    };
                    out.push(format!("{x}.data"));
                    out.push(format!("(size_t){}", e.bytes()));
                }
                "aggregate" => out.push(format!("&{x}")),
                _ => out.push(x),
            },
        }
        out
    }

    /// Gives where a raw value a value keeps is: `raw<id>`, or a member's
    /// or element's `raw<id>_<n>`.
    ///
    /// # Arguments
    ///
    /// * `lc`   - The value's Local.
    /// * `path` - The member and element steps into it.
    ///
    /// # Returns
    ///
    /// The variable.
    fn raw_at(&self, lc: &Shared<Local>, path: &[PathStep]) -> String {
        let l = self.local(lc);
        match l.raw_member(path) {
            Some(n) => format!("raw{}_{n}", l.id),
            None => format!("raw{}", l.id),
        }
    }

    /// Says how encoding code reaches a value.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet being encoded.
    /// * `lc`    - The value's Local.
    /// * `names` - The Acc of each of the packet's fields, by Local.
    ///
    /// # Returns
    ///
    /// The Acc of the field, of the computed size or count `d<id>`, of a
    /// checksum field's kept raw value `raw<id>`, of the current value
    /// table's field for a value read from it, or of the fixed constant's
    /// literal.
    fn place(
        &self,
        n: &Node,
        lc: &Shared<Local>,
        names: &HashMap<Shared<Local>, Acc>,
    ) -> Acc {
        if let Some(a) = names.get(lc) {
            return a.clone();
        }
        let l = self.local(lc);
        if from_table(l) {
            return self.table_acc(lc);
        }
        if n.derived.contains_key(lc) {
            return Acc::new(format!("d{}", l.id));
        }
        if l.computed() {
            // A checksum field holds no field of the packet: what reads it
            // reads the value received, which the record keeps.
            return Acc::new(format!("raw{}", l.id));
        }
        match n.fixed.get(lc).expect("a fixed value") {
            // An array or aggregate that argument assignments to its parts
            // fix: the local encoding declares (see `declare_fixed`).
            Lit::Array(_) | Lit::Aggregate(_) => {
                Acc::new(format!("fix{}", l.id))
            }
            v => Acc::new(self.literal(l.vt(), v)),
        }
    }

    /// Says how code reaches a value read from the current value table,
    /// `cvt`, which the decoding and encoding functions ending in `_with`
    /// take.
    ///
    /// # Arguments
    ///
    /// * `lc` - The value's Local.
    ///
    /// # Returns
    ///
    /// `cvt-><name>`, with `cvt->has_<name>` saying whether the table has
    /// a value of it.
    fn table_acc(&self, lc: &Shared<Local>) -> Acc {
        let k = kept_of(self.m, lc);
        Acc {
            expr: format!("cvt->{}", k.ident),
            present: Some(format!("cvt->has_{}", k.ident)),
        }
    }

    /// Says how decoding code reaches a value.
    ///
    /// # Arguments
    ///
    /// * `lc` - The value's Local.
    ///
    /// # Returns
    ///
    /// `v<id>`, with `h<id>` saying whether an optional one is present;
    /// for a value read from the current value table, the table's field.
    fn read_acc(&self, lc: &Shared<Local>) -> Acc {
        let l = self.local(lc);
        if from_table(l) {
            return self.table_acc(lc);
        }
        Acc {
            expr: format!("v{}", l.id),
            present: l.optional.then(|| format!("h{}", l.id)),
        }
    }

    /// Builds the expression for the value a bound DynSize adjusts.
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize.
    /// * `place` - Gives the Acc of a Local.
    ///
    /// # Returns
    ///
    /// The field's value, or the first matching value of a
    /// DiscreteLookupList (its default if none matches).
    fn size_source(&self, d: &DynSize, place: Place<'_>) -> String {
        let Some(lookup) = &d.lookup else {
            let lc = d.local.expect("a bound DynSize");
            return access(&place(&lc).expr, &d.path);
        };
        let mut x = islit(d.default);
        for (criteria, v) in lookup.iter().rev() {
            x = format!(
                "({}) ? {} : {x}",
                self.terms(criteria, place),
                islit(*v)
            );
        }
        format!("({x})")
    }

    /// Builds the test that a value lies in a band.
    ///
    /// # Arguments
    ///
    /// * `b`  - The band.
    /// * `x`  - The expression for the value.
    /// * `vt` - The value's type, or `None` when `x` is a double whatever
    ///          the type is, as a change is.
    ///
    /// # Returns
    ///
    /// The test, and whether it is a conjunction of bounds (`true` for
    /// none) rather than an xtce_pk_in_band call.
    fn band_test(
        &self,
        b: &Band,
        x: &str,
        vt: Option<&VType>,
    ) -> (String, bool) {
        let bounds = |f: &dyn Fn(&Num) -> String| {
            let mut parts = Vec::new();
            if let Some(lo) = &b.lo {
                parts.push(format!("{} >= 0", f(lo)));
            }
            if let Some(hi) = &b.hi {
                parts.push(format!("{} <= 0", f(hi)));
            }
            parts
        };
        let joined = |parts: Vec<String>| {
            if parts.is_empty() {
                "true".to_string()
            } else {
                parts.join(" && ")
            }
        };
        match vt {
            Some(vt) if vt.wide() => {
                let cmp = |v: &Num| {
                    let lit = self.literal(vt, &num_lit(v));
                    wide_cmp_fn(vt.signed(), x, &lit)
                };
                (joined(bounds(&cmp)), true)
            }
            Some(vt) if vt.kind == "int" => {
                let mut parts = Vec::new();
                if let Some(lo) = &b.lo {
                    parts.push(format!("{x} >= {}", num_c(lo, vt.signed())));
                }
                if let Some(hi) = &b.hi {
                    parts.push(format!("{x} <= {}", num_c(hi, vt.signed())));
                }
                (joined(parts), true)
            }
            _ => {
                let bound = |v: &Option<Num>| match v {
                    None => "false, 0.0".to_string(),
                    Some(v) => format!("true, {}", flt(Lang::C, v.as_f64())),
                };
                (
                    format!(
                        "xtce_pk_in_band({x}, {}, {}, {}, {})",
                        bound(&b.lo),
                        tf(b.lo_incl),
                        bound(&b.hi),
                        tf(b.hi_incl)
                    ),
                    false,
                )
            }
        }
    }

    /// Builds the C condition that a value lies in one of its type's valid
    /// ranges.
    ///
    /// # Arguments
    ///
    /// * `vt` - The value's type, an integer or a float with ranges.
    /// * `x`  - The expression for the value.
    ///
    /// # Returns
    ///
    /// The condition.
    fn valid_test(&self, vt: &VType, x: &str) -> String {
        vt.valid
            .iter()
            .map(|b| format!("({})", self.band_test(b, x, Some(vt)).0))
            .collect::<Vec<_>>()
            .join(" || ")
    }

    /// Builds the C condition under which a value its type doesn't allow
    /// is refused, and the error it is refused with: one outside its
    /// valid ranges, with XTCE_PK_OUT_OF_RANGE, which encoding always
    /// refuses and decoding refuses unless `--resolve-open
    /// valid-range:accept` was given; a string with a character whose
    /// code point its SizeRangeInCharacters doesn't allow, or that
    /// doesn't match its restrictionPattern, with XTCE_PK_OUT_OF_RANGE
    /// too; and an enumerated value no label
    /// lists, with XTCE_PK_INVALID_VALUE, unless `--resolve-open
    /// unlisted-enum:accept` was given.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The value's type.
    /// * `x`      - The expression for the value.
    /// * `encode` - Whether the value is being encoded, not decoded.
    ///
    /// # Returns
    ///
    /// The condition and the error, or `None` if the value needs no
    /// check.
    fn refusal(
        &self,
        vt: &VType,
        x: &str,
        encode: bool,
    ) -> Option<(String, &'static str)> {
        Some(match refusal(vt, self.m, encode)? {
            Refusal::Text {
                code_points,
                pattern,
            } => {
                let mut tests = Vec::new();
                if let Some((lo, hi)) = code_points {
                    if lo > 0 || hi != i64::MAX {
                        tests.push(format!(
                            "!xtce_pk_utf8_in_range(({x}).data, ({x}).len, \
                             {lo}, {})",
                            if hi == i64::MAX {
                                "INT64_MAX".to_string()
                            } else {
                                hi.to_string()
                            }
                        ));
                    }
                }
                if let Some(i) = pattern {
                    tests.push(format!(
                        "!xtce_pk_dfa_match(&{}, ({x}).data, ({x}).len)",
                        pattern_name(&format!("{}pattern", self.p), i)
                    ));
                }
                if tests.is_empty() {
                    return None;
                }
                (tests.join(" || "), "XTCE_PK_OUT_OF_RANGE")
            }
            Refusal::Unlisted => (
                format!("{}{}_label({x}) == NULL", self.p, ident(vt)),
                "XTCE_PK_INVALID_VALUE",
            ),
            Refusal::OutOfRange => (
                format!("!({})", self.valid_test(vt, x)),
                "XTCE_PK_OUT_OF_RANGE",
            ),
        })
    }
}

impl Exprs for Cx<'_> {
    type Acc = Acc;

    fn recs(&self) -> &Records {
        self.recs
    }

    fn lang(&self) -> Lang {
        Lang::C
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
        acc: Acc,
        _lc: &Shared<Local>,
        invalid: Option<&str>,
    ) -> Acc {
        let Some(i) = invalid else {
            return acc;
        };
        let present = match acc.present {
            Some(p) => format!("({p} && !{i})"),
            None => format!("!{i}"),
        };
        Acc {
            expr: acc.expr,
            present: Some(present),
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
            if seen.contains(&x) {
                continue;
            }
            seen.push(x);
            if let Some(p) = place(&x).present {
                parts.push(p);
            }
        }
        let t = self.terms(terms, place);
        let t = if t.is_empty() { "true".into() } else { t };
        parts.push(format!("!({t})"));
        format!("({})", parts.join(" && "))
    }

    fn member(
        &self,
        _lc: &Shared<Local>,
        acc: &Acc,
        path: &[PathStep],
    ) -> String {
        access(&acc.expr, path)
    }

    fn kept_raw(
        &self,
        lc: &Shared<Local>,
        _acc: &Acc,
        path: &[PathStep],
    ) -> String {
        self.raw_at(lc, path)
    }

    fn math_call(&self, op: &str, a: &str, b: &str) -> String {
        // xtce_pk_correctly_rounded is in libtcsxtce only with its
        // coremath-c feature, so that the code fails to link without it
        // rather than calibrate with libm.
        let f = if super::common::op_rounds_correctly(self.m, op) {
            "correctly_rounded"
        } else {
            "math"
        };
        format!("xtce_pk_{f}({}, {a}, {b})", super::common::c_op(op))
    }

    fn math_call_defined(
        &self,
        _op: &str,
        _a: &str,
        _b: &str,
        _f: &str,
    ) -> String {
        // C has no expression that fails: CEmitter::math_steps writes an
        // operation that may be undefined as a statement instead.
        unreachable!("C computes a checked MathOperation in statements")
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

    fn custom(&self, c: &Custom, place: Place<'_>) -> String {
        let f = self.hook(&c.hook);
        format!(
            "({f} && {})",
            self.hook_call(&c.hook, &c.inputs, place, Some(self.failed))
        )
    }

    fn held(&self, lc: &Shared<Local>, place: Place<'_>) -> String {
        place(lc).present.unwrap_or_else(|| "true".into())
    }

    fn either(&self, cond: &str, a: &str, b: &str) -> String {
        format!("(({cond}) ? ({a}) : ({b}))")
    }

    fn no_value_yet(&self, lc: &Shared<Local>) -> String {
        // C has no expression that fails: it names the parameter in the
        // function's no_value_yet_, which CEmitter::criteria_try checks
        // once the expression is evaluated.
        format!("(no_value_yet_ = {}, false)", cs(&self.local(lc).key))
    }

    fn kept_operand(&self, _lc: &Shared<Local>, x: String, _f: &str) -> String {
        // CEmitter::apply_cal checks that the table has the value before
        // the calibrator's statements (see CEmitter::kept_guards).
        x
    }

    fn criterion(&self, c: &Criterion, place: Place<'_>) -> String {
        // A raw value is in `raw<id>`, there when its value is.
        // A member's or element's in `raw<id>_<n>`.
        let reach = |lc: &Shared<Local>, raw: bool, path: &[PathStep]| {
            let a = place(lc);
            if raw {
                Acc {
                    expr: self.raw_at(lc, path),
                    present: a.present,
                }
            } else {
                a
            }
        };
        let other = c.other.map(|o| reach(&o, c.other_raw, &c.other_path));
        self.condition(c, &reach(&c.local, c.raw, &c.path), other.as_ref())
    }
}

/// Gives the number of bytes binary data holds.
///
/// # Arguments
///
/// * `vt` - Its type.
/// * `x`  - The expression for it.
///
/// # Returns
///
/// The expression: a variable size's bytes are those it holds, a fixed
/// size's its encoding's.
fn binary_len(vt: &VType, x: &str) -> String {
    if variable(vt) {
        format!("{x}.len")
    } else {
        vt.enc.bytes().to_string()
    }
}

/// The constant table of a calibrator's polynomial or spline.
#[derive(Debug, Clone)]
struct Table {
    /// The calibrator's address.
    addr: usize,
    /// The constant's name.
    name: String,
    /// The table's length.
    count: usize,
    /// The name of a spline's table of its segments' orders, if it has
    /// one.
    orders: Option<String>,
}

/// Writes the C header of a mission's packet codecs, line by line.
pub(super) struct CEmitter<'m> {
    /// What the generator reads.
    cx: Cx<'m>,
    /// The name of the XTCE documents, for the notice at the top.
    source: &'m str,
    /// The types of the values the mission's packets hold, inner ones
    /// first, each once.
    vtypes: Vec<Arc<VType>>,
    /// The name of each string type's spec constant, by the type's
    /// address: a parameter type and an argument type may share a
    /// qualified name.
    strings: Vec<(usize, String)>,
    /// The constant tables of the calibrators.
    tables: Vec<Table>,
    /// The automata of the string alarms' patterns, each with the name of
    /// its constant.
    dfas: Vec<(Arc<Dfa>, String)>,
    /// The lines written.
    out: Vec<String>,
    /// Where the value being read or written puts its raw value, when a
    /// comparison with `useCalibratedValue` false reads it: `raw<id>`,
    /// with its C type and the bytes of its type's width.
    keep: Option<(String, String, i64)>,
    /// The value being read or written, when it keeps the raw values of
    /// members or elements, in `raw<id>_<n>`.
    keep_local: Option<Local>,
    /// Where the statements being written stand among those members and
    /// elements.
    keep_at: Option<KeepAt>,
    /// How many aggregates have been written, which numbers the locals
    /// holding the members encoding fills in.
    aggs: usize,
    /// The C type of the kind whose decoder is being written, which names
    /// the tag of each packet it decodes.
    kind: String,
}

/// What [`CEmitter::cases`] calls to write the statements for a
/// context calibrator's case: given the emitter, the case's calibrator
/// (`None` for the default), the copy of the value and the indentation
/// level.
type CaseBody<'m, 'a> =
    dyn Fn(&mut CEmitter<'m>, Option<&Calibrator>, &str, usize) + 'a;

impl<'m> CEmitter<'m> {
    /// Writes a line.
    ///
    /// # Arguments
    ///
    /// * `s`     - The line, or nothing for an empty one.
    /// * `depth` - Its indentation level, eight columns each.
    fn line(&mut self, s: &str, depth: usize) {
        if s.is_empty() {
            self.out.push(String::new());
        } else {
            self.out.push(format!("{}{s}", INDENT.repeat(depth)));
        }
    }

    /// Writes an empty line.
    fn blank(&mut self) {
        self.out.push(String::new());
    }

    /// Writes, before a calibrator's statements, the check that fails the
    /// function with XTCE_PK_NO_VALUE_YET for each value it reads from the
    /// current value table, its parameter's previous calibrated value,
    /// while the table has none (`--resolve-open
    /// no-value-yet-calibrator:packet-error`, undefined 129).
    ///
    /// # Arguments
    ///
    /// * `refs`  - The values the calibrator reads.
    /// * `f`     - The C string literal naming the field calibrated.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `depth` - The indentation level.
    fn kept_guards(
        &mut self,
        refs: &[(Shared<Local>, Vec<PathStep>)],
        f: &str,
        err: &str,
        depth: usize,
    ) {
        let cx = self.cx;
        for (lc, _) in refs {
            if !from_table(cx.local(lc)) {
                continue;
            }
            let has = cx.table_acc(lc).present.expect("a table's flag");
            self.line(&format!("if (!{has})"), depth);
            self.line(
                &format!(
                    "return xtce_pk_fail({err}, XTCE_PK_NO_VALUE_YET, {f}, \
                     {});",
                    cs(&cx.local(lc).key)
                ),
                depth + 1,
            );
        }
    }

    /// Writes, when C code just evaluated calls a custom algorithm in a
    /// criterion, the check that fails the function with
    /// XTCE_PK_CRITERION_FAILED if the algorithm's function couldn't say
    /// whether the criterion holds (see [`Cx::failed`]); and, when it
    /// reads a value from the current value table, the check that fails it
    /// with XTCE_PK_NO_VALUE_YET if the table had none (see
    /// [`Exprs::no_value_yet`]).
    ///
    /// # Arguments
    ///
    /// * `code`  - The C code evaluated, such as a condition.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `depth` - The indentation level.
    fn criteria_try(&mut self, code: &str, err: &str, depth: usize) {
        if code.contains("hook_failed_") {
            self.line(
                &format!("XTCE_PK_CRITERIA_TRY(hook_failed_, {err});"),
                depth,
            );
        }
        if code.contains("no_value_yet_") {
            self.line(
                &format!("XTCE_PK_NO_VALUE_TRY(no_value_yet_, {err});"),
                depth,
            );
        }
    }

    /// Writes `if (cond) {`, evaluating `cond` first into a flag of its
    /// own, and checking it as [`CEmitter::criteria_try`] does, when it
    /// calls a custom algorithm in a criterion: the failure is then an
    /// error before either branch is taken.
    ///
    /// # Arguments
    ///
    /// * `cond`  - The condition.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `depth` - The indentation level.
    /// * `brace` - Whether the `if` opens a block; else the statement
    ///             that follows is its body.
    fn checked_if(&mut self, cond: &str, err: &str, depth: usize, brace: bool) {
        let open = if brace { " {" } else { "" };
        if calls_criterion(cond) {
            // Named by its line, unique in the header.
            let flag = format!("criteria{}", self.out.len());
            self.line(&format!("bool {flag} = {};", wrapped(cond)), depth);
            self.criteria_try(cond, err, depth);
            self.line(&format!("if ({flag}){open}"), depth);
        } else {
            self.line(&format!("if {}{open}", wrapped(cond)), depth);
        }
    }

    /// Writes the Doxygen header of a generated function, which starts a
    /// line.
    ///
    /// # Arguments
    ///
    /// * `summary` - What the function does.
    /// * `params`  - Each parameter, with what it means.
    /// * `returns` - What it returns, the error codes included, or `None`
    ///               if it returns nothing.
    fn doc(
        &mut self,
        summary: &str,
        params: &[(&str, &str)],
        returns: Option<&str>,
    ) {
        let fix = |s: &str| s.replace("*/", "* /");
        let ps: Vec<(String, String)> = params
            .iter()
            .map(|(n, d)| (n.to_string(), fix(d)))
            .collect();
        let ps: Vec<(&str, &str)> =
            ps.iter().map(|(n, d)| (n.as_str(), d.as_str())).collect();
        let returns = returns.map(fix);
        let lines = doc_header(
            Lang::C,
            &Doc {
                summary: &fix(summary),
                params: &ps,
                returns: returns.as_deref(),
                ..Doc::default()
            },
            0,
        );
        for text in lines {
            self.line(&text, 0);
        }
    }

    // -- types and constants --

    /// Lists the types of the values the mission's packets hold.
    ///
    /// # Returns
    ///
    /// Every type of a value and the types inside it, inner ones first,
    /// each once.
    fn list_vtypes(&self) -> Vec<Arc<VType>> {
        let recs = self.cx.recs;
        let mut seen: HashSet<usize> = HashSet::new();
        let mut out = Vec::new();
        for n in &self.cx.m.nodes {
            for it in walk_copies(&n.all_items(recs), recs) {
                if let Item::Value(v) = it {
                    let l = v.local.get(recs);
                    // The field holding a whole argument, and the part
                    // of it the packet holds.
                    let whole = l.whole.as_ref().map(|w| &w.vtype);
                    for top in whole.into_iter().chain([l.vt()]) {
                        for vt in tree(top) {
                            if seen.insert(addr::<VType>(&vt)) {
                                out.push(vt);
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Writes the typedefs of the strings and binary
    /// buffers that the packets' fields use, one for each size.
    fn declare_buffers(&mut self) {
        let p = self.cx.p;
        let vts = self.vtypes.clone();
        let strs: BTreeSet<i64> = vts
            .iter()
            .filter(|vt| vt.kind == "string")
            .map(|vt| str_cap(vt))
            .collect();
        let bins: BTreeSet<i64> = vts
            .iter()
            .filter(|vt| vt.kind == "binary" && !variable(vt))
            .map(|vt| vt.enc.bytes())
            .collect();
        let vbins: BTreeSet<i64> = vts
            .iter()
            .filter(|vt| vt.kind == "binary" && variable(vt))
            .map(|vt| binary_cap(vt))
            .collect();
        if !strs.is_empty() {
            self.blank();
            self.line(
                "/* Strings of at most N bytes of UTF-8; `data` is always \
                 NUL-terminated. */",
                0,
            );
            for n in strs {
                self.line(&format!("typedef struct {p}str{n} {{"), 0);
                self.line("size_t len;", 1);
                self.line(&format!("char data[{}];", n + 1), 1);
                self.line(&format!("}} {p}str{n};"), 0);
            }
        }
        if !bins.is_empty() {
            self.blank();
            self.line("/* Binary fields of exactly N bytes. */", 0);
            for n in bins {
                self.line(&format!("typedef struct {p}bytes{n} {{"), 0);
                self.line(&format!("uint8_t data[{}];", n.max(1)), 1);
                self.line(&format!("}} {p}bytes{n};"), 0);
            }
        }
        if !vbins.is_empty() {
            self.blank();
            self.line(
                "/* Binary fields of at most N bytes, whose size another \
                 field gives. */",
                0,
            );
            for n in vbins {
                self.line(&format!("typedef struct {p}varbytes{n} {{"), 0);
                self.line("size_t len;", 1);
                self.line(&format!("uint8_t data[{}];", n.max(1)), 1);
                self.line(&format!("}} {p}varbytes{n};"), 0);
            }
        }
    }

    /// Writes the array and aggregate types, each after the types inside
    /// it.
    fn declare_composites(&mut self) {
        let cx = self.cx;
        let mut done: HashSet<String> = HashSet::new();
        for vt in self.vtypes.clone() {
            let name = cx.ctype(&vt);
            if !matches!(vt.kind.as_str(), "array" | "aggregate")
                || !done.insert(name.clone())
            {
                continue;
            }
            self.blank();
            match &vt.enc {
                Encoding::Array(e) if vt.kind == "array" => {
                    let et = cx.ctype(&e.elem);
                    self.line(
                        &format!(
                            "/* Arrays of {et}: `len` values of `data`, in \
                             encoding order. */"
                        ),
                        0,
                    );
                    self.line(&format!("typedef struct {name} {{"), 0);
                    self.line("size_t len;", 1);
                    self.line(
                        &format!("{et} data[{}];", e.max_count().max(1)),
                        1,
                    );
                }
                Encoding::Aggregate(e) => {
                    self.line(
                        &format!(
                            "/* Aggregate {}; its members are encoded in \
                             this order. */",
                            vt.key
                        ),
                        0,
                    );
                    self.line(&format!("typedef struct {name} {{"), 0);
                    if e.members.iter().all(|m| m.fixed.is_some()) {
                        // C has no empty struct, and C++ gives one a byte.
                        self.line(
                            "uint8_t unused_; /* a copy with no values: \
                             unused, as C needs a member */",
                            1,
                        );
                    }
                    // A member a copy is fixed at is no member of it.
                    for m in e.members.iter().filter(|m| m.fixed.is_none()) {
                        if let Some(fl) = &m.fill {
                            self.line(
                                &format!(
                                    "bool has_{}; /* whether it is given; \
                                     if not, encoding fills it in from \
                                     the length of {} */",
                                    m.ident, fl.array
                                ),
                                1,
                            );
                        } else if m.optional {
                            self.line(
                                &format!(
                                    "bool has_{}; /* whether the copy has \
                                     it (its include condition holds) */",
                                    m.ident
                                ),
                                1,
                            );
                        }
                        self.line(
                            &format!(
                                "{} {}; /* {} */",
                                cx.ctype(&m.vtype),
                                m.ident,
                                field_comment(
                                    &m.name, "", &m.vtype, m.optional
                                )
                            ),
                            1,
                        );
                    }
                }
                _ => panic!("a composite type without its encoding"),
            }
            self.line(&format!("}} {name};"), 0);
        }
    }

    /// Writes the constant tables of the calibrators' polynomials and
    /// splines and the specs of the string types, and records their names,
    /// lengths and spline orders.
    fn declare_consts(&mut self) {
        let p = self.cx.p;
        let mut strings: Vec<(String, Arc<VType>)> = Vec::new();
        // Each table's name, calibrator, and the type or value it is of.
        let mut cals: Vec<(String, &Calibrator, String)> = Vec::new();
        let vts = self.vtypes.clone();
        // Each calibrator, and the type or value it is of: the types', and
        // those algorithms' outputs go through under --resolve-open
        // algorithm-output-value:raw (undefined 100).
        let mut found: Vec<(&Calibrator, String)> = Vec::new();
        for vt in &vts {
            if let Encoding::String(_) = &vt.enc {
                let name =
                    format!("{p}k{}", self.strings.len() + self.tables.len());
                self.strings.push((addr::<VType>(vt), name.clone()));
                strings.push((name, vt.clone()));
            }
            for cal in leaf_calibrators(vt.calibrator.as_ref()) {
                found.push((cal, vt.key.clone()));
            }
        }
        let recs = self.cx.recs;
        let nodes = self.cx.m.nodes.iter().map(|n| n.get(recs));
        for alg in nodes.flat_map(|n| n.algorithms.iter()) {
            for cal in leaf_calibrators(alg.cal.as_ref()) {
                found.push((cal, alg.key.clone()));
            }
        }
        for (cal, key) in found {
            if self.tables.iter().any(|t| t.addr == addr(cal)) {
                continue;
            }
            let name =
                format!("{p}k{}", self.strings.len() + self.tables.len());
            self.tables.push(Table {
                addr: addr(cal),
                name: name.clone(),
                count: 0,
                orders: None,
            });
            cals.push((name, cal, key));
        }
        if strings.is_empty() && cals.is_empty() {
            return;
        }
        self.blank();
        for (name, cal, key) in &cals {
            let k = self
                .tables
                .iter()
                .position(|t| t.addr == addr(*cal))
                .expect("a table just named");
            match cal {
                Calibrator::Poly(poly) => {
                    let terms: Vec<String> = poly
                        .terms
                        .iter()
                        .map(|(c, e)| format!("{{{}, {e}}}", flt(Lang::C, *c)))
                        .collect();
                    self.tables[k].count = poly.terms.len();
                    self.line(
                        &format!(
                            "static const xtce_pk_term {name}[{}] = {{{}}}; \
                             /* {} */",
                            poly.terms.len(),
                            terms.join(", "),
                            key
                        ),
                        0,
                    );
                }
                Calibrator::Spline(s) => {
                    let pts: Vec<String> = s
                        .points
                        .iter()
                        .map(|(a, b)| {
                            format!(
                                "{{{}, {}}}",
                                flt(Lang::C, *a),
                                flt(Lang::C, *b)
                            )
                        })
                        .collect();
                    self.tables[k].count = s.points.len();
                    self.line(
                        &format!(
                            "static const xtce_pk_point {name}[{}] = {{{}}}; \
                             /* {} */",
                            s.points.len(),
                            pts.join(", "),
                            key
                        ),
                        0,
                    );
                    if !s.orders.is_empty() {
                        self.tables[k].orders = Some(format!("{name}_orders"));
                        let orders: Vec<String> =
                            s.orders.iter().map(i64::to_string).collect();
                        self.line(
                            &format!(
                                "static const unsigned {name}_orders[{}] = \
                                 {{{}}};",
                                s.orders.len(),
                                orders.join(", ")
                            ),
                            0,
                        );
                    }
                }
                _ => panic!("a table of a polynomial or spline"),
            }
        }
        for (name, vt) in &strings {
            let s = string_spec(vt);
            let lit = s.term.map_or_else(
                || "NULL".to_string(),
                |t| format!("(const uint8_t*){}", cstr(t)),
            );
            let Encoding::String(e) = &vt.enc else {
                unreachable!("a string type")
            };
            let spec = [
                tf(s.fixed.is_some()).to_string(),
                s.fixed.unwrap_or(0).to_string(),
                s.max.to_string(),
                tf(s.term.is_some()).to_string(),
                lit,
                s.term.map_or(0, <[u8]>::len).to_string(),
                s.tag.to_string(),
                charset(&e.charset).to_string(),
                tf(s.tag_little).to_string(),
                // Every field is given, as a compiler warns of one left
                // out.
                (s.tag_unit as u8).to_string(),
                tf(s.must_fill).to_string(),
                tf(s.always_terminated).to_string(),
                // Set only by xtce_pk_string_spec_sized.
                "false".to_string(),
            ];
            self.line(
                &format!(
                    "static const xtce_pk_string_spec {name} = {{{}}}; /* {} \
                     */",
                    spec.join(", "),
                    vt.key
                ),
                0,
            );
        }
    }

    /// Finds a calibrator's constant table.
    ///
    /// # Arguments
    ///
    /// * `cal` - The calibrator, a polynomial or spline.
    ///
    /// # Returns
    ///
    /// The table.
    ///
    /// # Panics
    ///
    /// If the calibrator has none, which every one of a packet's values
    /// has.
    fn table_of(&self, cal: &Calibrator) -> &Table {
        self.tables
            .iter()
            .find(|t| t.addr == addr(cal))
            .expect("a calibrator's table")
    }

    /// Gives the arguments naming a calibrator's table.
    ///
    /// # Arguments
    ///
    /// * `cal` - The calibrator, a polynomial or spline.
    ///
    /// # Returns
    ///
    /// The table's name and length.
    fn table(&self, cal: &Calibrator) -> String {
        let t = self.table_of(cal);
        format!("{}, {}", t.name, t.count)
    }

    // -- reading and writing one value --

    /// Sets `dst` to `x` calibrated. Where the type's ValidRange applies to the
    /// raw value (`validRangeAppliesToCalibrated="false"`), a raw value outside
    /// it fails with XTCE_PK_OUT_OF_RANGE first, unless `valid-range:accept`
    /// takes it.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the raw value.
    /// * `dst`   - What receives the engineering value, a double.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the Acc of a Local the calibrator uses.
    #[allow(clippy::too_many_arguments)] // the C emitted and its context
    fn calibrate(
        &mut self,
        vt: &VType,
        x: &str,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        if vt.valid_raw.is_empty() || !checks_range(self.cx.m) {
            self.apply_cal(
                vt.calibrator.as_ref(),
                x,
                dst,
                f,
                depth,
                r.place,
                "r->err",
            );
            return;
        }
        self.line("{", depth);
        // A name of its own: `x` may read a local named `raw`, which a
        // `double raw` here would hide, leaving it read uninitialized.
        self.line(&format!("double cal_raw = {x};"), depth + 1);
        self.raw_refuse(vt, "cal_raw", "r->err", f, depth + 1);
        self.apply_cal(
            vt.calibrator.as_ref(),
            "cal_raw",
            dst,
            f,
            depth + 1,
            r.place,
            "r->err",
        );
        self.line("}", depth);
    }

    /// Writes the statement refusing a raw value outside the ValidRange
    /// that applies to it (`validRangeAppliesToCalibrated="false"`), with
    /// XTCE_PK_OUT_OF_RANGE.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type, with ranges in `valid_raw`.
    /// * `x`     - The expression for the raw value, a double.
    /// * `err`   - The expression for where the error goes.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn raw_refuse(
        &mut self,
        vt: &VType,
        x: &str,
        err: &str,
        f: &str,
        depth: usize,
    ) {
        let tests: Vec<String> = vt
            .valid_raw
            .iter()
            .map(|b| format!("({})", self.cx.band_test(b, x, None).0))
            .collect();
        self.line(&format!("if (!({}))", tests.join(" || ")), depth);
        self.line(
            &format!(
                "return xtce_pk_fail({err}, XTCE_PK_OUT_OF_RANGE, {f}, NULL);"
            ),
            depth + 1,
        );
    }

    /// Fails with XTCE_PK_OUT_OF_RANGE, in an encoder, for a calibrated
    /// integer's value that its type doesn't hold by its own `sizeInBits`
    /// and `signed`, though its field does: the inverse calibrator would
    /// make it a raw value that decodes to another value, or fails to
    /// decode. A type of more than 64 bits is compared in its 128-bit
    /// structure.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn refuse_past_type(&mut self, vt: &VType, x: &str, f: &str, depth: usize) {
        let t = if vt.wide() {
            let (lo, hi) = past_type_bounds(vt);
            let s = vt.signed();
            let tests: Vec<String> = [
                lo.map(|v| {
                    format!("{} < 0", wide_cmp_fn(s, x, &wide_lit(&v, s)))
                }),
                hi.map(|v| {
                    format!("{} > 0", wide_cmp_fn(s, x, &wide_lit(&v, s)))
                }),
            ]
            .into_iter()
            .flatten()
            .collect();
            if tests.is_empty() {
                return;
            }
            tests.join(" || ")
        } else {
            match past_type(vt, &format!("({x})")) {
                Some(t) => t,
                None => return,
            }
        };
        self.line(&format!("if ({t})"), depth);
        self.line(
            &format!(
                "return xtce_pk_fail(w->err, XTCE_PK_OUT_OF_RANGE, {f}, NULL);"
            ),
            depth + 1,
        );
    }

    /// Declares `double y`, the raw value whose calibration is `y`; where the
    /// type's ValidRange applies to the raw value
    /// (`validRangeAppliesToCalibrated="false"`), one outside it, rounded as an
    /// integer encoding rounds it, fails with XTCE_PK_OUT_OF_RANGE.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `y`     - The expression for the engineering value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the Acc of a Local the calibrator uses.
    fn uncalibrate(
        &mut self,
        vt: &VType,
        y: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        self.line("double y;", depth);
        self.invert_cal(
            vt.calibrator.as_ref(),
            y,
            "y",
            f,
            depth,
            r.place,
            "w->err",
            vt.refuse_inverse,
        );
        if vt.valid_raw.is_empty() {
            return;
        }
        // The raw value as an integer encoding rounds it.
        let Encoding::Int(e) = &vt.enc else {
            self.raw_refuse(vt, "y", "w->err", f, depth);
            return;
        };
        self.line("{", depth);
        self.line("double raw;", depth + 1);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_round_to_int(y, {}, INFINITY, {}, {f}, \
                 w->err, &raw));",
                if e.signed() { "-INFINITY" } else { "0.0" },
                round_mode(vt, self.cx.m)
            ),
            depth + 1,
        );
        self.raw_refuse(vt, "raw", "w->err", f, depth + 1);
        self.line("}", depth);
    }

    /// Writes an if-else chain over a context calibrator's cases.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The context calibrator.
    /// * `x`     - The expression for the value, which the chain copies
    ///             into a double first.
    /// * `depth` - The indentation level.
    /// * `place` - Gives the Acc of a Local that a case's criteria use.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `body`  - Writes, as `body(self, c, v, depth)`, the statements for
    ///             calibrator `c` of the first case that holds (or the
    ///             default) on the copy `v`.
    fn cases(
        &mut self,
        cal: &ContextCal,
        x: &str,
        depth: usize,
        place: Place<'_>,
        err: &str,
        body: &CaseBody<'m, '_>,
    ) {
        let recs = self.cx.recs;
        let v = format!("c{depth}");
        self.line("{", depth);
        self.line(&format!("double {v} = {x};"), depth + 1);
        self.line(&format!("(void){v};"), depth + 1);
        let refs: Vec<(Shared<Local>, Vec<PathStep>)> = cal
            .cases
            .iter()
            .flat_map(|case| match case {
                CalCase::Bound(terms, _) => {
                    terms.iter().flat_map(|t| t.paths(recs)).collect()
                }
                CalCase::Unbound(..) => Vec::new(),
            })
            .collect();
        self.element_guards(&refs, place, err, depth + 1);
        // Under validity-effect:withhold-calibration the cases read a
        // value its ValidityCondition withholds as absent (undefined 119).
        let hx = self.cx.holding(!cal.held.is_empty(), None);
        let hp = |x: &Shared<Local>| held_place(&hx, &cal.held, place, x);
        // A custom algorithm's failure in any case's criteria, evaluated
        // in turn until one holds, is checked first in whichever branch
        // is taken.
        let mut checked = String::new();
        for (k, case) in cal.cases.iter().enumerate() {
            let CalCase::Bound(terms, c) = case else {
                panic!("a context calibrator bound to the packet")
            };
            let cond = hx.terms(terms, &hp);
            let keyword = if k == 0 { "if" } else { "} else if" };
            let cond = if cond.is_empty() { "true".into() } else { cond };
            self.line(&format!("{keyword} ({cond}) {{"), depth + 1);
            checked += &cond;
            self.criteria_try(&checked, err, depth + 2);
            body(self, Some(c), &v, depth + 2);
        }
        self.line("} else {", depth + 1);
        self.criteria_try(&checked, err, depth + 2);
        body(self, cal.default.as_deref(), &v, depth + 2);
        self.line("}", depth + 1);
        self.line("}", depth);
    }

    /// Writes the statements that calibrate a raw value.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The calibrator, or `None` to copy the value.
    /// * `x`     - The expression for the raw value.
    /// * `dst`   - What receives the engineering value, a double.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `place` - Gives the Acc of a Local that the calibrator uses.
    /// * `err`   - The C expression for the xtce_pk_error to fail with, for
    ///             a spline that doesn't cover the value.
    #[allow(clippy::too_many_arguments)] // the C emitted and its context
    fn apply_cal(
        &mut self,
        cal: Option<&Calibrator>,
        x: &str,
        dst: &str,
        f: &str,
        depth: usize,
        place: Place<'_>,
        err: &str,
    ) {
        match cal {
            None => self.line(&format!("{dst} = {x};"), depth),
            Some(c @ Calibrator::Poly(p)) => {
                let t = self.table(c);
                let f = if super::common::poly_rounds_correctly(
                    self.cx.m, &p.terms,
                ) {
                    "correctly_rounded_polynomial"
                } else {
                    "polynomial"
                };
                self.line(&format!("{dst} = xtce_pk_{f}({x}, {t});"), depth);
            }
            Some(c @ Calibrator::Spline(s)) => {
                let ext = tf(s.extrapolate);
                let t = self.table(c);
                let text =
                    match &self.table_of(c).orders {
                        Some(o) => format!(
                            "XTCE_PK_TRY(xtce_pk_spline_orders({x}, {t}, {o}, \
                         {ext}, {f}, {err}, &{dst}));"
                        ),
                        // Under spline-point-order:step-above (undefined 118),
                        // the earliest of points at one raw value gives it.
                        None => format!(
                        "XTCE_PK_TRY(xtce_pk_spline{}({x}, {t}, {}, {ext}, \
                         {f}, {err}, &{dst}));",
                        if s.earlier_at_shared { "_step_above" } else { "" },
                        s.order
                    ),
                    };
                self.line(&text, depth);
            }
            Some(Calibrator::Math(m)) => {
                let recs = self.cx.recs;
                let refs: Vec<(Shared<Local>, Vec<PathStep>)> = m
                    .refs()
                    .iter()
                    .map(|r| {
                        let r = r.get(recs);
                        (r.local.expect("a bound value"), r.member.clone())
                    })
                    .collect();
                self.element_guards(&refs, place, err, depth);
                self.kept_guards(&refs, f, err, depth);
                if self.cx.undefined_fails() {
                    // Each operation in a statement of its own, which
                    // fails where it is undefined (undefined 47).
                    self.line("{", depth);
                    let e = self.math_steps(
                        &m.expr,
                        x,
                        (f, err),
                        place,
                        depth + 1,
                        &mut 0,
                    );
                    self.line(&format!("{dst} = {e};"), depth + 1);
                    self.line("}", depth);
                } else {
                    let e = self.cx.math_expr(&m.expr, x, f, place);
                    self.line(&format!("{dst} = {e};"), depth);
                }
            }
            Some(Calibrator::Context(c)) => {
                self.cases(c, x, depth, place, err, &|s: &mut Self, c, v, d| {
                    s.apply_cal(c, v, dst, f, d, place, err)
                })
            }
            // Its curve gives the raw value, so the engineering value is
            // the curve's inverse.
            Some(Calibrator::Direct(d)) => {
                let curve = Some(&*d.curve);
                self.invert_cal(curve, x, dst, f, depth, place, err, false)
            }
        }
    }

    /// Writes the statements that find the raw value of an engineering
    /// value, when encoding; a calibrator that can't be inverted, or that
    /// `refuse` refuses, fails with XTCE_PK_NOT_INVERTIBLE.
    ///
    /// # Arguments
    ///
    /// * `cal`    - The calibrator, or `None` to copy the value.
    /// * `y`      - The expression for the engineering value.
    /// * `dst`    - What receives the raw value, a double.
    /// * `f`      - The C string literal naming the field, for errors.
    /// * `depth`  - The indentation level.
    /// * `place`  - Gives the Acc of a Local that the calibrator uses.
    /// * `err`    - The C expression for the xtce_pk_error to fail with.
    /// * `refuse` - Whether a calibrator the document gives is refused
    ///              rather than inverted, as `--resolve-open
    ///              calibrator-inverse:reject` asks of a telemetry type's
    ///              (undefined 158); a context calibrator's criteria are
    ///              still evaluated, and refuse only where they pick one.
    #[allow(clippy::too_many_arguments)] // the C emitted and its context
    fn invert_cal(
        &mut self,
        cal: Option<&Calibrator>,
        y: &str,
        dst: &str,
        f: &str,
        depth: usize,
        place: Place<'_>,
        err: &str,
        refuse: bool,
    ) {
        let Some(cal) = cal else {
            self.line(&format!("{dst} = {y};"), depth);
            return;
        };
        let context = matches!(cal, Calibrator::Context(_));
        if !cal.invertible() || (refuse && !context) {
            self.line(
                &format!(
                    "return xtce_pk_fail({err}, XTCE_PK_NOT_INVERTIBLE, {f}, \
                     NULL);"
                ),
                depth,
            );
            return;
        }
        match cal {
            Calibrator::Poly(p) => self.line(
                &format!(
                    "{dst} = xtce_pk_polynomial_inverse({y}, {}, {});",
                    flt(Lang::C, p.intercept()),
                    flt(Lang::C, p.slope())
                ),
                depth,
            ),
            Calibrator::Spline(s) => {
                let t = self.table(cal);
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_spline_inverse({y}, {t}, {}, {f}, \
                         {err}, &{dst}));",
                        tf(s.extrapolate)
                    ),
                    depth,
                );
            }
            Calibrator::Context(c) => {
                self.cases(c, y, depth, place, err, &|s: &mut Self, k, v, d| {
                    let refuse = refuse && c.given(k);
                    s.invert_cal(k, v, dst, f, d, place, err, refuse)
                })
            }
            // Its curve gives the raw value of the engineering value.
            Calibrator::Direct(d) => {
                self.apply_cal(Some(&d.curve), y, dst, f, depth, place, err)
            }
            Calibrator::Math(_) => unreachable!("a MathOp isn't invertible"),
        }
    }

    /// Declares `size_t n`: a count, or the size or count that a value
    /// gives.
    ///
    /// # Arguments
    ///
    /// * `d`     - The count.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `r`     - Gives the expression for the value of a DynSize, and the
    ///             Acc of a Local.
    /// * `depth` - The indentation level.
    fn size(
        &mut self,
        d: &Count,
        err: &str,
        f: &str,
        r: CRef<'_>,
        depth: usize,
    ) {
        match d {
            Count::Int(n) => self.line(&format!("size_t n = {n};"), depth),
            Count::Dyn(d) => self.size_dyn(d, err, f, r, depth, "n"),
        }
    }

    /// Declares a `size_t`: the size or count that a value gives.
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize that gives it.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `r`     - Gives the expression for the value of a DynSize, and the
    ///             Acc of a Local.
    /// * `depth` - The indentation level.
    /// * `out`   - The name of the variable to declare.
    fn size_dyn(
        &mut self,
        d: &DynSize,
        err: &str,
        f: &str,
        r: CRef<'_>,
        depth: usize,
        out: &str,
    ) {
        self.size_guards(d, err, r, depth);
        let value = |d: &DynSize| match &d.wide_type {
            Some(wt) => math_value(wt, &r.call(d), Lang::C),
            None => format!("(double)({})", r.call(d)),
        };
        if let Some(m) = &d.minus {
            self.size_guards(m, err, r, depth);
        }
        let (x, slope, intercept) = size_span(Lang::C, d, value(d), value);
        // A DiscreteLookupList's criteria are checked before the size is.
        let x = if calls_criterion(&x) {
            let v = format!("{out}_x");
            self.line(&format!("double {v} = {x};"), depth);
            self.criteria_try(&x, err, depth);
            v
        } else {
            x
        };
        self.line(&format!("size_t {out};"), depth);
        let args = format!(
            "{x}, {}, {}, {}, {}, {f}, {err}, &{out}",
            flt(Lang::C, slope),
            flt(Lang::C, intercept),
            d.unit,
            d.max
        );
        self.line(
            &format!("XTCE_PK_TRY(xtce_pk_dynamic_size({args}));"),
            depth,
        );
        if d.positive {
            self.line(
                &format!("XTCE_PK_TRY(xtce_pk_positive({out}, {f}, {err}));"),
                depth,
            );
        }
        // The sizes of the other dimensions that other values give.
        for (k, t) in d.times.iter().enumerate() {
            let o = format!("{out}_{k}");
            self.size_dyn(t, err, f, r, depth, &o);
            self.line(&format!("{out} *= {o};"), depth);
        }
        if d.factor != 1 {
            self.line(&format!("{out} *= {};", d.factor), depth);
        }
    }

    /// Writes checks that the values a size or count reads are there:
    /// the elements of arrays whose count varies, and a value with an
    /// IncludeCondition (`--resolve-open size-absent:runtime-error`).
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `r`     - Gives the expression for the value of a DynSize, and the
    ///             Acc of a Local.
    /// * `depth` - The indentation level.
    fn size_guards(
        &mut self,
        d: &DynSize,
        err: &str,
        r: CRef<'_>,
        depth: usize,
    ) {
        let recs = self.cx.recs;
        if d.member.is_none() {
            let refs: Vec<(Shared<Local>, Vec<PathStep>)> = match &d.lookup {
                None => {
                    vec![(d.local.expect("a bound DynSize"), d.path.clone())]
                }
                Some(lookup) => lookup
                    .iter()
                    .flat_map(|(criteria, _)| criteria.iter())
                    .flat_map(|c| c.paths(recs))
                    .collect(),
            };
            self.element_guards(&refs, r.place, err, depth);
            if let Some(lc) = d.local.filter(|lc| lc.get(recs).optional) {
                // size-absent:runtime-error.
                if let Some(p) = (r.place)(&lc).present {
                    let name = cs(&lc.get(recs).name);
                    self.line(&format!("if (!({p}))"), depth);
                    self.line(
                        &format!(
                            "return xtce_pk_fail({err}, XTCE_PK_MISSING, \
                             {name}, NULL);"
                        ),
                        depth + 1,
                    );
                }
            }
        }
    }

    /// Writes checks that the array elements a set of references reads are
    /// there, for arrays whose count varies.
    ///
    /// # Arguments
    ///
    /// * `refs`  - The references: (Local, path) pairs.
    /// * `place` - Gives the Acc of a Local.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `depth` - The indentation level.
    fn element_guards(
        &mut self,
        refs: &[(Shared<Local>, Vec<PathStep>)],
        place: Place<'_>,
        err: &str,
        depth: usize,
    ) {
        let mut strided: Vec<(String, Index)> = Vec::new();
        let mut counted: Vec<(String, i64)> = Vec::new();
        for (lc, path) in refs {
            let mut x = place(lc).expr;
            let name = cs(&self.cx.local(lc).name);
            for p in path {
                let ix = match p {
                    PathStep::Field(n) => {
                        x.push('.');
                        x.push_str(n);
                        continue;
                    }
                    PathStep::Index(ix) => ix,
                };
                let sk = (x.clone(), ix.clone());
                let ck = (x.clone(), ix.i);
                if ix.stride != 0 && !strided.contains(&sk) {
                    strided.push(sk);
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_element_at({x}.len, {}, {}, \
                             {name}, {err}));",
                            ix.per, ix.need
                        ),
                        depth,
                    );
                } else if ix.count.is_none() && !counted.contains(&ck) {
                    counted.push(ck);
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_element({x}.len, {}, {name}, \
                             {err}));",
                            ix.i
                        ),
                        depth,
                    );
                }
                x = access(&x, std::slice::from_ref(p));
            }
        }
    }

    /// Gives the spec of a string type, declaring a sized copy `s` when
    /// another value gives its size.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The string type.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `r`     - Gives the expression for the value of a DynSize.
    /// * `depth` - The indentation level.
    ///
    /// # Returns
    ///
    /// The expression for the spec's address.
    fn string_spec(
        &mut self,
        vt: &VType,
        err: &str,
        f: &str,
        r: CRef<'_>,
        depth: usize,
    ) -> String {
        let k = self
            .strings
            .iter()
            .find(|s| s.0 == addr(vt))
            .map(|s| s.1.clone())
            .expect("a string type's spec");
        let Encoding::String(e) = &vt.enc else {
            panic!("a string type")
        };
        match &e.dyn_ {
            None => format!("&{k}"),
            Some(d) => {
                self.size_dyn(d, err, f, r, depth, "n");
                self.line(
                    &format!(
                        "xtce_pk_string_spec s = \
                         xtce_pk_string_spec_sized(&{k}, n);"
                    ),
                    depth,
                );
                "&s".into()
            }
        }
    }

    /// Writes the statements reading one value, with reader `r`.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `dst`   - What receives the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size or
    ///             count.
    fn read_value(
        &mut self,
        vt: &VType,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        if lsb_bytes(vt) {
            self.line("xtce_pk_read_set_lsb(r, true);", depth);
            self.read_bytes(vt, dst, f, depth, r);
            self.line("xtce_pk_read_set_lsb(r, false);", depth);
        } else {
            self.read_bytes(vt, dst, f, depth, r);
        }
        self.refuse(vt, dst, "r->err", f, false, depth);
    }

    /// Writes the statement refusing a value its type doesn't allow, as
    /// `Cx::refusal` says.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The value's type.
    /// * `x`      - The expression for the value.
    /// * `err`    - The expression for where the error goes.
    /// * `f`      - The C string literal naming the field, for errors.
    /// * `encode` - Whether the value is being encoded, not decoded.
    /// * `depth`  - The indentation level.
    fn refuse(
        &mut self,
        vt: &VType,
        x: &str,
        err: &str,
        f: &str,
        encode: bool,
        depth: usize,
    ) {
        let Some((cond, code)) = self.cx.refusal(vt, x, encode) else {
            return;
        };
        self.line(&format!("if ({cond})"), depth);
        self.line(
            &format!("return xtce_pk_fail({err}, {code}, {f}, NULL);"),
            depth + 1,
        );
    }

    /// Writes the statements reading a calibrated integer: calibrated,
    /// then rounded into its type's range.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The integer's type.
    /// * `x`     - The expression for the raw value, a double.
    /// * `dst`   - What receives the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a Local the calibrator uses.
    fn rounded(
        &mut self,
        vt: &VType,
        x: &str,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        let cx = self.cx;
        let (lo, lim) = eng_bounds(Lang::C, vt);
        self.line("double y, v;", depth);
        self.calibrate(vt, x, "y", f, depth, r);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_round_to_int(y, {lo}, {lim}, {}, {f}, \
                 r->err, &v));",
                round_mode(vt, cx.m)
            ),
            depth,
        );
        let v = int_from_double(vt, &cx.ctype(vt), "v");
        self.line(&format!("{dst} = {v};"), depth);
    }

    /// Writes the statements reading one value, like `read_value`, in the
    /// reader's usual bit order.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `dst`   - What receives the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size or
    ///             count.
    fn read_bytes(
        &mut self,
        vt: &VType,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        let cx = self.cx;
        match &vt.enc {
            Encoding::Aggregate(e) => {
                self.read_aggregate(e, dst, f, depth, r);
            }
            Encoding::Array(e) => self.read_array(e, dst, f, depth, r),
            Encoding::Xform(e) => {
                let h = cx.transform_hook(e.decode.as_ref());
                // The bytes on the wire, which another value may give.
                let (outer, depth) = (depth, depth + e.dyn_.is_some() as usize);
                let raw = match &e.dyn_ {
                    Some(dy) => {
                        self.line("{", outer);
                        self.size_dyn(dy, "r->err", f, r, depth, "rawn");
                        "rawn".to_string()
                    }
                    None => e.raw.to_string(),
                };
                // Without a size, the algorithm takes or makes what it
                // will of the rest of the packet
                // (negative-size:rest-of-packet).
                let has = tf(!e.rest);
                let kept = self.keep_wire_start("r", depth);
                let bound = cx.bound_hook(
                    bound_call(e.decode.as_ref(), &e.decode_inputs, cx.recs),
                    r.place,
                    "",
                );
                let (ctx, d) = self.open_bound(bound, "r", &h, depth, true);
                let text = if e.time {
                    format!(
                        "XTCE_PK_TRY(xtce_pk_read_time_from{ctx}, {has}, \
                         {raw}, {f}, &{dst}));"
                    )
                } else {
                    format!(
                        "XTCE_PK_TRY(xtce_pk_read_binary_from{ctx}, {has}, \
                         {raw}, {dst}.data, {}, {f}, &{dst}.len));",
                        e.cap
                    )
                };
                self.line(&text, d);
                self.close_bound(d, depth);
                if e.time && (e.scale, e.offset) != (1.0, 0.0) {
                    let t = scaled_time(Lang::C, e, dst);
                    self.line(&format!("{dst} = {t};"), depth);
                }
                self.keep_wire_end(kept, "r", "data", depth);
                if e.dyn_.is_some() {
                    self.line("}", outer);
                }
            }
            Encoding::Binary(e) if e.variable() => {
                self.line("{", depth);
                let d = depth + 1;
                match &e.dyn_ {
                    // In bits, where it need not be whole bytes.
                    Some(dy) if e.dyn_bits => {
                        self.size_dyn(&dy.in_bits(), "r->err", f, r, d, "n")
                    }
                    Some(dy) => self.size_dyn(dy, "r->err", f, r, d, "n"),
                    None => {
                        // The rest of the packet
                        // (negative-size:rest-of-packet).
                        self.line("size_t n;", d);
                        self.line(
                            &format!(
                                "XTCE_PK_TRY(xtce_pk_read_rest(r, {}, {f}, \
                                 &n));",
                                e.bits / 8
                            ),
                            d,
                        );
                    }
                }
                if vt.kind == "string" {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_read_utf8(r, n, {f}, \
                             {dst}.data, &{dst}.len));"
                        ),
                        d,
                    );
                } else if e.dyn_bits {
                    // A size in bits, occupying only its bits where it
                    // isn't whole bytes (incomplete 6).
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_read_binary(r, n, {f}, \
                             {dst}.data));"
                        ),
                        d,
                    );
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_read_check_binary_layout(\
                             r, n, {f}));"
                        ),
                        d,
                    );
                    self.line(&format!("{dst}.len = (n + 7) / 8;"), d);
                } else {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_read_bytes(r, n, {f}, \
                             {dst}.data));"
                        ),
                        d,
                    );
                    self.line(&format!("{dst}.len = n;"), d);
                }
                self.line("}", depth);
            }
            Encoding::Int(e) if int_width(vt, e) == IntWidth::Wide => {
                self.read_wide(vt, dst, f, depth)
            }
            Encoding::Int(e) if int_width(vt, e) == IntWidth::WideFlag => {
                self.read_wide_flag(vt, dst, f, depth)
            }
            Encoding::Int(e) if int_width(vt, e) == IntWidth::WideRaw => {
                self.read_wide_f64(vt, dst, f, depth, r)
            }
            Encoding::Float(e) => {
                self.line("{", depth);
                let d = depth + 1;
                self.read_raw(e, f, d, true);
                // A calibrated integer type in a float encoding (undefined
                // 65) is rounded as one in an integer encoding is.
                let int = vt.kind == "int";
                if e.native() {
                    let x = format!("xtce_pk_float_from_raw(raw, {})", e.bits);
                    self.keep_float(&x, d);
                    if int {
                        self.rounded(vt, &x, dst, f, d, r);
                    } else {
                        self.calibrate(vt, &x, dst, f, d, r);
                    }
                } else {
                    self.line("double x;", d);
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_float_decode({}, {}, hi, raw, \
                             {f}, r->err, &x));",
                            float_format(&e.fmt),
                            e.bits
                        ),
                        d,
                    );
                    self.keep_float("x", d);
                    if int {
                        self.rounded(vt, "x", dst, f, d, r);
                    } else {
                        self.calibrate(vt, "x", dst, f, d, r);
                    }
                }
                self.line("}", depth);
            }
            Encoding::Int(e) => {
                self.line("{", depth);
                let d = depth + 1;
                self.read_raw(e, f, d, false);
                let bits = e.bits;
                if e.bcd() {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_bcd_decode(raw, {bits}, {}, \
                             {f}, r->err, &raw));",
                            tf(e.packed())
                        ),
                        d,
                    );
                }
                self.keep_int(e, vt, d);
                let enc = enc_of(vt);
                let signed = format!("xtce_pk_to_signed(raw, {bits}, {enc})");
                let to_double =
                    format!("xtce_pk_int_to_double(raw, {bits}, {enc})");
                match int_role(vt) {
                    IntRole::Rounded => {
                        self.rounded(vt, &to_double, dst, f, d, r)
                    }
                    IntRole::Signed => self.line(
                        &format!("{dst} = ({})({signed});", cx.ctype(vt)),
                        d,
                    ),
                    IntRole::Unsigned => self
                        .line(&format!("{dst} = ({})(raw);", cx.ctype(vt)), d),
                    IntRole::Enum => {
                        let raw = if vt.signed() {
                            signed.as_str()
                        } else {
                            "(int64_t)raw"
                        };
                        self.line(&format!("{dst} = {raw};"), d);
                    }
                    IntRole::Flag => {
                        // A raw value other than 0 and 1 is refused
                        // (undefined 13).
                        if e.bits > 1 {
                            self.line(
                                &format!(
                                    "if (raw > 1u) return xtce_pk_fail(\
                                     r->err, XTCE_PK_INVALID_VALUE, {f}, \
                                     NULL);"
                                ),
                                d,
                            );
                        }
                        self.line(&format!("{dst} = raw != 0;"), d)
                    }
                    IntRole::Real => {
                        self.calibrate(vt, &to_double, dst, f, d, r)
                    }
                }
                self.line("}", depth);
            }
            Encoding::Binary(e) if vt.kind == "string" => self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_read_utf8(r, {}, {f}, {dst}.data, \
                     &{dst}.len));",
                    e.bits / 8
                ),
                depth,
            ),
            Encoding::Binary(e) if e.partial() => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_read_binary(r, {}, {f}, \
                         {dst}.data));",
                        e.bits
                    ),
                    depth,
                );
                // The rest of its last byte, where it is padded
                // (incomplete 6): unused bits.
                if e.pad > 0 {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_read_pad(r, {}, {f}));",
                            e.pad
                        ),
                        depth,
                    );
                }
            }
            Encoding::Binary(e) => self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_read_bytes(r, {}, {f}, {dst}.data));",
                    e.bits / 8
                ),
                depth,
            ),
            Encoding::String(_)
                if matches!(vt.kind.as_str(), "int" | "float") =>
            {
                self.read_number_text(vt, dst, f, depth, r);
            }
            Encoding::String(_) if vt.kind == "bool" => {
                // One of two strings.
                let cap = str_cap(vt);
                self.line("{", depth);
                let d = depth + 1;
                self.line(&format!("char s[{}];", cap + 1), d);
                self.line("size_t n;", d);
                let spec = self.string_spec(vt, "r->err", f, r, d);
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_read_string(r, {spec}, {f}, s, \
                         {cap}, &n));"
                    ),
                    d,
                );
                let (one, zero) = (&vt.one_string, &vt.zero_string);
                self.line(
                    &format!(
                        "if (n == {} && memcmp(s, {}, n) == 0) {dst} = true;",
                        one.len(),
                        cs(one)
                    ),
                    d,
                );
                self.line(
                    &format!(
                        "else if (n == {} && memcmp(s, {}, n) == 0) {dst} = \
                         false;",
                        zero.len(),
                        cs(zero)
                    ),
                    d,
                );
                self.line(
                    &format!(
                        "else return xtce_pk_fail(r->err, \
                         XTCE_PK_OUT_OF_RANGE, {f}, NULL);"
                    ),
                    d,
                );
                self.line("}", depth);
            }
            Encoding::String(_) => {
                self.line("{", depth);
                let spec = self.string_spec(vt, "r->err", f, r, depth + 1);
                let args = format!(
                    "r, {spec}, {f}, {dst}.data, {}, &{dst}.len",
                    str_cap(vt)
                );
                self.line(
                    &format!("XTCE_PK_TRY(xtce_pk_read_string({args}));"),
                    depth + 1,
                );
                self.line("}", depth);
            }
        }
    }

    /// Writes the statements reading a number held as text
    /// (`--resolve-open number-text:decimal-text`): the string, then its
    /// number.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The integer or float type, whose encoding is a string.
    /// * `dst`   - What receives the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size.
    fn read_number_text(
        &mut self,
        vt: &VType,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        let cap = str_cap(vt);
        self.line("{", depth);
        let d = depth + 1;
        self.line(&format!("char s[{}];", cap + 1), d);
        self.line("size_t n;", d);
        let spec = self.string_spec(vt, "r->err", f, r, d);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_read_string(r, {spec}, {f}, s, {cap}, \
                 &n));"
            ),
            d,
        );
        if vt.kind == "float" {
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_float_from_text(s, n, {f}, r->err, \
                     &{dst}));"
                ),
                d,
            );
        } else {
            let (t, u) = if vt.signed() {
                ("int64_t", "")
            } else {
                ("uint64_t", "u")
            };
            self.line(&format!("{t} v;"), d);
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_{u}int_from_text(s, n, {}, {f}, \
                     r->err, &v));",
                    vt.width_bits()
                ),
                d,
            );
            self.line(&format!("{dst} = ({})v;", self.cx.ctype(vt)), d);
        }
        self.line("}", depth);
    }

    /// Writes the statements giving the value of a member encoding fills
    /// in from the length of the array it counts when the application
    /// leaves it out (its `has_` flag false), as Yamcs does
    /// (`--match-implementation member-reference:yamcs`).
    ///
    /// # Arguments
    ///
    /// * `m`     - The member.
    /// * `fl`    - How it is filled in.
    /// * `x`     - The expression for the aggregate.
    /// * `s`     - The local the value goes in.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn fill_member(
        &mut self,
        m: &Member,
        fl: &MemberFill,
        x: &str,
        s: &str,
        f: &str,
        depth: usize,
    ) {
        let ct = self.cx.ctype(&m.vtype);
        let id = &m.ident;
        let z = format!("z_{s}");
        let len = format!("{x}.{}.len", fl.array);
        self.line(&format!("{ct} {s} = {x}.{id};"), depth);
        self.line(&format!("if (!{x}.has_{id}) {{"), depth);
        self.line(&format!("int64_t {z};"), depth + 1);
        if fl.size.positive {
            self.line(
                &format!("XTCE_PK_TRY(xtce_pk_positive({len}, {f}, w->err));"),
                depth + 1,
            );
        }
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_size_source({len}, {}, {f}, w->err, \
                 &{z}));",
                size_args(Lang::C, &fl.size)
            ),
            depth + 1,
        );
        let (lo, hi) = field_range(&m.vtype);
        let mut checks = Vec::new();
        if lo > BigInt::from(i64::MIN) {
            checks.push(format!("{z} < {}", slit(&lo)));
        }
        if hi < BigInt::from(i64::MAX) {
            checks.push(format!("{z} > {}", slit(&hi)));
        }
        if !checks.is_empty() {
            self.line(
                &format!(
                    "if ({}) return xtce_pk_fail(w->err, \
                     XTCE_PK_OUT_OF_RANGE, {f}, NULL);",
                    checks.join(" || ")
                ),
                depth + 1,
            );
        }
        self.line(&format!("{s} = ({ct}){z};"), depth + 1);
        self.line("}", depth);
    }

    /// Writes the statements reading an aggregate's members.
    ///
    /// # Arguments
    ///
    /// * `e`     - The aggregate's encoding, without a transform.
    /// * `dst`   - What receives the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size or
    ///             count.
    fn read_aggregate(
        &mut self,
        e: &AggregateEnc,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        let size = |d: &DynSize| match &d.member {
            // A member of an aggregate enclosing this one's.
            Some(_) if d.up > 0 => r.call(&outward(d)),
            Some(m) if !m.is_empty() => format!("{dst}.{m}"),
            _ => r.call(d),
        };
        let inner = Ref {
            size: &size,
            place: r.place,
        };
        // A copy of a repeated container, the one aggregate with members it
        // is fixed at or criteria of its own, is read by its entries
        // instead.
        debug_assert!(
            e.checks.is_empty() && e.members.iter().all(|m| m.fixed.is_none())
        );
        for m in &e.members {
            self.in_member(&m.ident, |me| {
                me.read_value(
                    &m.vtype,
                    &format!("{dst}.{}", m.ident),
                    f,
                    depth,
                    inner,
                )
            });
            // One encoding may fill in is there when decoded.
            if m.fill.is_some() {
                self.line(&format!("{dst}.has_{} = true;", m.ident), depth);
            }
        }
    }

    /// Writes the statements reading an array's elements.
    ///
    /// # Arguments
    ///
    /// * `e`     - The array's encoding.
    /// * `dst`   - What receives the value.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size or
    ///             count.
    fn read_array(
        &mut self,
        e: &ArrayEnc,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        // Indexes are numbered by depth: an aggregate element may hold
        // another array.
        let i = format!("i{depth}");
        // A fixed count needs no block to hold it.
        let (d, n) = match &e.count {
            Count::Int(c) => (depth, c.to_string()),
            Count::Dyn(_) => {
                self.line("{", depth);
                self.size(&e.count, "r->err", f, r, depth + 1);
                (depth + 1, "n".to_string())
            }
        };
        self.line(&format!("{dst}.len = {n};"), d);
        self.line(&format!("for (size_t {i} = 0; {i} < {n}; ++{i}) {{"), d);
        if has_gap(e) {
            self.gap(e, "read", f, r, &i, d + 1);
        }
        let at = format!("{dst}.data[{i}]");
        self.each_element(&i, &n, d + 1, |me, d| {
            me.read_value(&e.elem, &at, f, d, r)
        });
        self.line("}", d);
        if d != depth {
            self.line("}", depth);
        }
    }

    /// Writes the statements reading an integer of more than 64 bits.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The integer's type.
    /// * `dst`   - What receives the value, a tcsxtce.h integer.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn read_wide(&mut self, vt: &VType, dst: &str, f: &str, depth: usize) {
        let e = int_encoding(vt);
        let d = depth + 1;
        self.line("{", depth);
        self.read_wide_raw(e, f, d);
        if vt.signed() {
            self.line(
                &format!(
                    "{dst} = xtce_pk_wide_to_signed(raw, {}, {});",
                    e.bits,
                    enc_of(vt)
                ),
                d,
            );
        } else {
            self.line(&format!("{dst} = raw;"), d);
        }
        self.line("}", depth);
    }

    /// Writes the statements declaring `raw`, an `xtce_u128`, and reading
    /// a field of more than 64 bits into it, BCD decoded if it is BCD.
    ///
    /// # Arguments
    ///
    /// * `e`     - The integer encoding.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn read_wide_raw(
        &mut self,
        e: &tcsxtce_parse::model::IntEnc,
        f: &str,
        depth: usize,
    ) {
        self.line("xtce_u128 raw;", depth);
        let call = if e.order == Order::LeSpp {
            format!("xtce_pk_read_le_spp_wide(r, {}, {f}, &raw)", e.bits)
        } else {
            let args = self.order_args(e, depth);
            format!("xtce_pk_read_wide(r, {}, {args}, {f}, &raw)", e.bits)
        };
        self.line(&format!("XTCE_PK_TRY({call});"), depth);
        if e.bcd() {
            self.wide_bcd(e, f, "r", "decode", depth);
        }
    }

    /// Writes the statement decoding or encoding a wide integer's BCD
    /// digits in `raw`, in place.
    ///
    /// # Arguments
    ///
    /// * `e`     - The integer encoding.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `rw`    - `r` when decoding, `w` when encoding.
    /// * `what`  - `decode` or `encode`.
    /// * `depth` - The indentation level.
    fn wide_bcd(
        &mut self,
        e: &tcsxtce_parse::model::IntEnc,
        f: &str,
        rw: &str,
        what: &str,
        depth: usize,
    ) {
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_wide_bcd_{what}(raw, {}, {}, {f}, \
                 {rw}->err, &raw));",
                e.bits,
                tf(e.packed())
            ),
            depth,
        );
    }

    /// Writes the statements reading a boolean whose integer encoding has
    /// more than 64 bits: true for any raw value but 0.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The type, whose encoding is an IntEnc.
    /// * `dst`   - The place to read into.
    /// * `f`     - The field's name, as a C string literal, for errors.
    /// * `depth` - The indentation of the statements.
    fn read_wide_flag(&mut self, vt: &VType, dst: &str, f: &str, depth: usize) {
        let e = int_encoding(vt);
        let d = depth + 1;
        self.line("{", depth);
        self.read_wide_raw(e, f, d);
        // A raw value other than 0 and 1 is refused (undefined 13).
        self.line(
            &format!(
                "if (raw.hi != 0 || raw.lo > 1u) return xtce_pk_fail(r->err, \
                 XTCE_PK_INVALID_VALUE, {f}, NULL);"
            ),
            d,
        );
        self.line(&format!("{dst} = raw.lo != 0;"), d);
        self.line("}", depth);
    }

    /// Writes the statements writing a boolean whose integer encoding has
    /// more than 64 bits, as 1 or 0.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The type, whose encoding is an IntEnc.
    /// * `x`     - The value to write.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation of the statements.
    fn write_wide_flag(&mut self, vt: &VType, x: &str, f: &str, depth: usize) {
        let e = int_encoding(vt);
        let d = depth + 1;
        self.line("{", depth);
        self.line(
            &format!("xtce_u128 raw = xtce_u128_from_u64(({x}) ? 1u : 0u);"),
            d,
        );
        self.write_wide_raw(e, f, d);
        self.line("}", depth);
    }

    /// Writes the statements reading a float or calibrated integer whose
    /// integer encoding has more than 64 bits, through a double.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The type, whose encoding is an IntEnc.
    /// * `dst`   - The place to read into.
    /// * `f`     - The field's name, as a C string literal, for errors.
    /// * `depth` - The indentation of the statements.
    /// * `r`     - The expressions for values its calibrator uses.
    fn read_wide_f64(
        &mut self,
        vt: &VType,
        dst: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        let e = int_encoding(vt);
        let d = depth + 1;
        let enc = enc_of(vt);
        self.line("{", depth);
        self.read_wide_raw(e, f, d);
        self.keep_wide(e, vt, d);
        let x = format!("xtce_pk_wide_to_double(raw, {}, {enc})", e.bits);
        if int_role(vt) == IntRole::Rounded {
            self.rounded(vt, &x, dst, f, d, r);
        } else {
            self.calibrate(vt, &x, dst, f, d, r);
        }
        self.line("}", depth);
    }

    /// Writes the statements writing a float or calibrated integer whose
    /// integer encoding has more than 64 bits, through a double. They fail
    /// with XTCE_PK_OUT_OF_RANGE when the encoding can't hold the value.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The type, whose encoding is an IntEnc.
    /// * `x`     - The value to write.
    /// * `f`     - The field's name, as a C string literal, for errors.
    /// * `depth` - The indentation of the statements.
    /// * `r`     - The expressions for values its inverse calibrator uses.
    fn write_wide_f64(
        &mut self,
        vt: &VType,
        x: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        let cx = self.cx;
        let e = int_encoding(vt);
        let d = depth + 1;
        self.line("{", depth);
        self.line("xtce_u128 raw;", d);
        let y = if vt.kind == "int" {
            self.refuse_past_type(vt, x, f, d);
            int_to_double(vt, x)
        } else {
            x.to_string()
        };
        self.uncalibrate(vt, &y, f, d, r);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_double_to_wide(y, {}, {}, {}, {f}, \
                 w->err, &raw));",
                e.bits,
                enc_of(vt),
                round_mode(vt, cx.m)
            ),
            d,
        );
        self.keep_wide(e, vt, d);
        if e.bcd() {
            self.wide_bcd(e, f, "w", "encode", d);
        }
        self.write_wide_raw(e, f, d);
        self.line("}", depth);
    }

    /// Writes the statements writing an integer of more than 64 bits, which
    /// fail when the encoding can't hold it.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The integer's type.
    /// * `x`     - The expression for the value, a tcsxtce.h integer.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn write_wide(&mut self, vt: &VType, x: &str, f: &str, depth: usize) {
        let e = int_encoding(vt);
        let d = depth + 1;
        self.line("{", depth);
        self.line("xtce_u128 raw;", d);
        if vt.signed() {
            // BCD holds no sign: a negative value fails as out of range.
            let enc = if e.bcd() {
                "XTCE_PK_UNSIGNED".to_string()
            } else {
                enc_of(vt).to_string()
            };
            let bits = if e.bcd() { 128 } else { e.bits };
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_wide_from_signed({x}, {bits}, \
                     {enc}, {f}, w->err, &raw));"
                ),
                d,
            );
        } else {
            self.line(&format!("raw = {x};"), d);
            if !e.bcd() {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_wide_from_unsigned(raw, {}, \
                         {f}, w->err));",
                        e.bits
                    ),
                    d,
                );
            }
        }
        if e.bcd() {
            self.wide_bcd(e, f, "w", "encode", d);
        }
        self.write_wide_raw(e, f, d);
        self.line("}", depth);
    }

    /// Writes the statements writing a number as text
    /// (`--resolve-open number-text:decimal-text`): its text, then the string.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The integer or float type, whose encoding is a string.
    /// * `x`     - The value to write.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size.
    fn write_number_text(
        &mut self,
        vt: &VType,
        x: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
    ) {
        self.line("{", depth);
        let d = depth + 1;
        self.line("char t[XTCE_PK_NUMBER_TEXT_MAX];", d);
        if vt.kind == "float" {
            self.line(
                &format!("size_t n = xtce_pk_float_to_text({x}, t, sizeof t);"),
                d,
            );
        } else {
            let (t, u) = if vt.signed() {
                ("int64_t", "")
            } else {
                ("uint64_t", "u")
            };
            self.line("size_t n;", d);
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_{u}int_to_text(({t})({x}), {}, {f}, \
                     w->err, t, sizeof t, &n));",
                    vt.width_bits()
                ),
                d,
            );
        }
        let spec = self.string_spec(vt, "w->err", f, r, d);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_write_string(w, {spec}, t, n, {f}));"
            ),
            d,
        );
        self.line("}", depth);
    }

    /// Writes the statement writing `raw`, an `xtce_u128`, as a field of
    /// more than 64 bits.
    ///
    /// # Arguments
    ///
    /// * `e`     - The integer encoding.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    fn write_wide_raw(
        &mut self,
        e: &tcsxtce_parse::model::IntEnc,
        f: &str,
        depth: usize,
    ) {
        let call = if e.order == Order::LeSpp {
            format!("xtce_pk_write_le_spp_wide(w, {}, raw, {f})", e.bits)
        } else {
            let args = self.order_args(e, depth);
            format!("xtce_pk_write_wide(w, {}, {args}, raw)", e.bits)
        };
        self.line(&format!("XTCE_PK_TRY({call});"), depth);
    }

    /// Gives the bit order, byte order and order list arguments of the
    /// runtime's general reader and writer, declaring the list `order`
    /// when the encoding has one.
    ///
    /// # Arguments
    ///
    /// * `e`     - The integer or float encoding.
    /// * `depth` - The indentation level of the declaration.
    ///
    /// # Returns
    ///
    /// The three arguments, comma-separated.
    fn order_args(&mut self, e: &impl RawEnc, depth: usize) -> String {
        let (order, lst) = match e.order() {
            Order::List(v) => {
                let items: Vec<String> = v.iter().map(i64::to_string).collect();
                self.line(
                    &format!(
                        "static const uint8_t order[] = {{{}}};",
                        items.join(", ")
                    ),
                    depth,
                );
                ("XTCE_PK_LIST", "order")
            }
            Order::Be => ("XTCE_PK_BIG", "NULL"),
            _ => ("XTCE_PK_LITTLE", "NULL"),
        };
        format!("{}, {order}, {lst}", tf(e.lsb()))
    }

    /// Declares `raw` (and `hi`, for floats) and reads the raw value of an
    /// integer or float encoding into them.
    ///
    /// # Arguments
    ///
    /// * `e`     - The encoding.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `float` - Whether it is a float encoding, whose raw value may have
    ///             more than 64 bits.
    fn read_raw(
        &mut self,
        e: &impl RawEnc,
        f: &str,
        depth: usize,
        float: bool,
    ) {
        let bits = e.bits();
        if float {
            self.line("uint64_t raw, hi = 0;", depth);
            self.line("(void)hi;", depth);
        } else {
            self.line("uint64_t raw;", depth);
        }
        match raw_call(e) {
            RawCall::Fast(order) => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_read_{order}(r, {bits}, {f}, \
                         &raw));"
                    ),
                    depth,
                );
                return;
            }
            RawCall::LeSpp => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_read_le_spp(r, {bits}, {f}, \
                         &raw));"
                    ),
                    depth,
                );
                return;
            }
            RawCall::LeYamcs => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_read_le_yamcs(r, {bits}, {f}, \
                         &raw));"
                    ),
                    depth,
                );
                return;
            }
            RawCall::Ordered => {}
        }
        let args = self.order_args(e, depth);
        let text = if float {
            format!(
                "XTCE_PK_TRY(xtce_pk_read_ordered(r, {bits}, {args}, {f}, &hi, \
                 &raw));"
            )
        } else {
            format!(
                "XTCE_PK_TRY(xtce_pk_read_ordered64(r, {bits}, {args}, {f}, \
                 &raw));"
            )
        };
        self.line(&text, depth);
    }

    /// Writes the statement writing `raw` as the raw value of an integer
    /// or float encoding.
    ///
    /// # Arguments
    ///
    /// * `e`     - The encoding.
    /// * `depth` - The indentation level.
    /// * `hi`    - The expression for the bits above the low 64 of a
    ///             float's raw value.
    /// * `f`     - The C string literal naming the field, for errors.
    fn write_raw(&mut self, e: &impl RawEnc, depth: usize, hi: &str, f: &str) {
        let bits = e.bits();
        match raw_call(e) {
            RawCall::Fast(order) => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_{order}(w, {bits}, raw));"
                    ),
                    depth,
                );
                return;
            }
            RawCall::LeSpp => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_le_spp(w, {bits}, raw, \
                         {f}));"
                    ),
                    depth,
                );
                return;
            }
            RawCall::LeYamcs => {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_le_yamcs(w, {bits}, raw));"
                    ),
                    depth,
                );
                return;
            }
            RawCall::Ordered => {}
        }
        let args = self.order_args(e, depth);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_write_ordered(w, {bits}, {args}, {hi}, \
                 raw));"
            ),
            depth,
        );
    }

    /// Writes the statements writing one value, with writer `w`.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value: a field access, or the
    ///             literal of `fixed`.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size or
    ///             count.
    /// * `fixed` - The value when `x` is its literal, else `None`.
    fn write_value(
        &mut self,
        vt: &VType,
        x: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
        fixed: Option<&Lit>,
    ) {
        if lsb_bytes(vt) {
            self.line("xtce_pk_write_set_lsb(w, true);", depth);
            self.write_bytes(vt, x, f, depth, r, fixed);
            self.line("xtce_pk_write_set_lsb(w, false);", depth);
        } else {
            self.write_bytes(vt, x, f, depth, r, fixed);
        }
    }

    /// Writes the statements writing one value, like `write_value`, in the
    /// writer's usual bit order.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value: a field access, or the
    ///             literal of `fixed`.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `depth` - The indentation level.
    /// * `r`     - Gives the expression for a value that gives a size or
    ///             count.
    /// * `fixed` - The value when `x` is its literal, else `None`.
    fn write_bytes(
        &mut self,
        vt: &VType,
        x: &str,
        f: &str,
        depth: usize,
        r: CRef<'_>,
        fixed: Option<&Lit>,
    ) {
        let cx = self.cx;
        let bad = format!(
            "return xtce_pk_fail(w->err, XTCE_PK_BAD_SIZE, {f}, NULL);"
        );
        // The data and length of a binary value: the literal's, or the
        // field's.
        let bin = || match fixed {
            Some(v) => (format!("(const uint8_t*){x}"), py_len(v).to_string()),
            None => (format!("{x}.data"), format!("{x}.len")),
        };
        // The same of a string value: its UTF-8.
        let text = || match fixed {
            Some(v) => (x.to_string(), lit_bytes(v).len().to_string()),
            None => (format!("{x}.data"), format!("{x}.len")),
        };
        let too_long = |n: &str, cap: i64| {
            format!(
                "if ({n} > {cap}) return xtce_pk_fail(w->err, \
                 XTCE_PK_TOO_LONG, {f}, NULL);"
            )
        };
        match &vt.enc {
            Encoding::Aggregate(e) => {
                // A member encoding fills in is in s<n>_<member>, n the
                // aggregate's place among those written.
                self.aggs += 1;
                let k = self.aggs;
                let fill = |m: &str| {
                    e.members.iter().any(|x| x.ident == m && x.fill.is_some())
                };
                let size = |d: &DynSize| match &d.member {
                    // A member of an aggregate enclosing this one's.
                    Some(_) if d.up > 0 => r.call(&outward(d)),
                    Some(m) if fill(m) => format!("s{k}_{m}"),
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
                        v = format!("s{k}_{}", m.ident);
                        self.fill_member(m, fl, x, &v, f, depth);
                    }
                    self.in_member(&m.ident, |me| {
                        me.write_value(&m.vtype, &v, f, depth, inner, None)
                    });
                }
                return;
            }
            Encoding::Array(e) => {
                let i = format!("i{depth}");
                // A fixed count needs no block to hold it.
                let (d, n) = match &e.count {
                    Count::Int(c) => (depth, c.to_string()),
                    Count::Dyn(_) => {
                        self.line("{", depth);
                        self.size(&e.count, "w->err", f, r, depth + 1);
                        (depth + 1, "n".to_string())
                    }
                };
                // Copies that encoding writes one value into
                // (repeat-encode:same-value) are given that one.
                let (want, at) = if e.same {
                    ("1".to_string(), format!("{x}.data[0]"))
                } else {
                    (n.clone(), format!("{x}.data[{i}]"))
                };
                self.line(&format!("if ({x}.len != {want}) {bad}"), d);
                self.line(
                    &format!("for (size_t {i} = 0; {i} < {n}; ++{i}) {{"),
                    d,
                );
                if has_gap(e) {
                    self.gap(e, "write", f, r, &i, d + 1);
                }
                self.each_element(&i, &n, d + 1, |me, d| {
                    me.write_value(&e.elem, &at, f, d, r, None)
                });
                self.line("}", d);
                if d != depth {
                    self.line("}", depth);
                }
                return;
            }
            Encoding::Xform(e) => {
                let h = cx.transform_hook(e.encode.as_ref());
                // The bytes it must make, which another value may give.
                let (outer, depth) = (depth, depth + e.dyn_.is_some() as usize);
                let raw = match &e.dyn_ {
                    Some(dy) => {
                        self.line("{", outer);
                        self.size_dyn(dy, "w->err", f, r, depth, "rawn");
                        "rawn".to_string()
                    }
                    None => e.raw.to_string(),
                };
                // Without a size, the algorithm takes or makes what it
                // will of the rest of the packet
                // (negative-size:rest-of-packet).
                let has = tf(!e.rest);
                let kept = self.keep_wire_start("w", depth);
                let bound = cx.bound_hook(
                    bound_call(e.encode.as_ref(), &e.encode_inputs, cx.recs),
                    r.place,
                    "",
                );
                let (ctx, d) = self.open_bound(bound, "w", &h, depth, true);
                if e.time {
                    let x = unscaled_time(Lang::C, e, x);
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_write_time_to{ctx}, {x}, \
                             {has}, {raw}, {}, {f}));",
                            e.bits() / 8
                        ),
                        d,
                    );
                } else {
                    let (data, n) = bin();
                    self.line(&too_long(&n, e.cap), d);
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_write_binary_to{ctx}, \
                             {data}, {n}, {has}, {raw}, {}, {f}));",
                            e.bits() / 8
                        ),
                        d,
                    );
                }
                self.close_bound(d, depth);
                self.keep_wire_end(kept, "w", "buf", depth);
                if e.dyn_.is_some() {
                    self.line("}", outer);
                }
                return;
            }
            Encoding::Binary(e) if e.dyn_bits => {
                // A size in bits, held right-aligned in the bytes that
                // hold its bits, occupying only its bits where it isn't
                // whole bytes (incomplete 6).
                let (data, len) = bin();
                self.line("{", depth);
                let dy = e.dyn_.as_ref().expect("a binary size").in_bits();
                self.size_dyn(&dy, "w->err", f, r, depth + 1, "n");
                self.line(
                    &format!("if ({len} != (n + 7) / 8) {bad}"),
                    depth + 1,
                );
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_binary(w, {data}, {len}, \
                         n, {f}));"
                    ),
                    depth + 1,
                );
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_check_binary_layout(w, n, \
                         {f}));"
                    ),
                    depth + 1,
                );
                self.line("}", depth);
                return;
            }
            Encoding::Binary(e) if e.dyn_.is_some() => {
                let (n, put) = if vt.kind == "string" {
                    let (data, n) = text();
                    (n, format!("xtce_pk_write_utf8(w, {data}, n, {f})"))
                } else {
                    let (data, n) = bin();
                    (n, format!("xtce_pk_write_bytes(w, {data}, n)"))
                };
                self.line("{", depth);
                let dy = e.dyn_.as_ref().expect("a binary size");
                self.size_dyn(dy, "w->err", f, r, depth + 1, "n");
                self.line(&format!("if ({n} != n) {bad}"), depth + 1);
                self.line(&format!("XTCE_PK_TRY({put});"), depth + 1);
                self.line("}", depth);
                return;
            }
            _ => {}
        }
        self.refuse(vt, x, "w->err", f, true, depth);
        if matches!(vt.enc, Encoding::Int(_) | Encoding::Float(_))
            && matches!(vt.kind.as_str(), "float" | "int")
            && !invertible(vt)
        {
            self.line(
                &format!(
                    "return xtce_pk_fail(w->err, XTCE_PK_NOT_INVERTIBLE, {f}, \
                     NULL);"
                ),
                depth,
            );
            return;
        }
        match &vt.enc {
            Encoding::Int(e) if int_width(vt, e) == IntWidth::Wide => {
                self.write_wide(vt, x, f, depth)
            }
            Encoding::Int(e) if int_width(vt, e) == IntWidth::WideFlag => {
                self.write_wide_flag(vt, x, f, depth)
            }
            Encoding::Int(e) if int_width(vt, e) == IntWidth::WideRaw => {
                self.write_wide_f64(vt, x, f, depth, r)
            }
            Encoding::Float(e) => {
                self.line("{", depth);
                let d = depth + 1;
                if vt.kind == "int" {
                    // A calibrated integer type in a float encoding
                    // (undefined 65), taken back as a double.
                    self.refuse_past_type(vt, x, f, d);
                    let y = int_to_double(vt, x);
                    self.uncalibrate(vt, &y, f, d, r);
                } else {
                    self.uncalibrate(vt, x, f, d, r);
                }
                if refuses_overflow(self.cx.m, e) {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_float_fit(y, {}, {f}, \
                             w->err, &y));",
                            e.bits
                        ),
                        d,
                    );
                }
                if e.native() {
                    self.line(
                        &format!(
                            "uint64_t raw = xtce_pk_float_to_raw(y, {});",
                            e.bits
                        ),
                        d,
                    );
                    let x = format!("xtce_pk_float_from_raw(raw, {})", e.bits);
                    self.keep_float(&x, d);
                    self.write_raw(e, d, "0", f);
                } else {
                    self.line("uint64_t raw, hi;", d);
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_float_encode({}, {}, y, {f}, \
                             w->err, &hi, &raw));",
                            float_format(&e.fmt),
                            e.bits
                        ),
                        d,
                    );
                    if let Some((k, _, _)) = self.keep_now() {
                        // The raw value as the bits written hold it.
                        self.line(
                            &format!(
                                "XTCE_PK_TRY(xtce_pk_float_decode({}, {}, hi, \
                                 raw, {f}, w->err, &{k}));",
                                float_format(&e.fmt),
                                e.bits
                            ),
                            d,
                        );
                    }
                    self.write_raw(e, d, "hi", f);
                }
                self.line("}", depth);
            }
            Encoding::Int(e) => {
                let (bits, enc) = (e.bits, enc_of(vt));
                self.line("{", depth);
                let d = depth + 1;
                self.line("uint64_t raw;", d);
                let round = round_mode(vt, cx.m);
                let to_int = format!(
                    "XTCE_PK_TRY(xtce_pk_double_to_int(y, {bits}, {enc}, \
                     {round}, {f}, w->err, &raw));"
                );
                match int_role(vt) {
                    IntRole::Rounded => {
                        self.refuse_past_type(vt, x, f, d);
                        let y = int_to_double(vt, x);
                        self.uncalibrate(vt, &y, f, d, r);
                        self.line(&to_int, d);
                    }
                    IntRole::Signed => self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_from_signed((int64_t)({x}), \
                             {bits}, {enc}, {f}, w->err, &raw));"
                        ),
                        d,
                    ),
                    IntRole::Unsigned => self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_from_unsigned(\
                             (uint64_t)({x}), {bits}, {f}, w->err, &raw));"
                        ),
                        d,
                    ),
                    IntRole::Enum => self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_from_signed({x}, {bits}, \
                             {enc}, {f}, w->err, &raw));"
                        ),
                        d,
                    ),
                    IntRole::Flag => {
                        self.line(&format!("raw = ({x}) ? 1u : 0u;"), d)
                    }
                    IntRole::Real => {
                        self.uncalibrate(vt, x, f, d, r);
                        self.line(&to_int, d);
                    }
                }
                self.keep_int(e, vt, d);
                if e.bcd() {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_bcd_encode(raw, {bits}, {}, \
                             {f}, w->err, &raw));",
                            tf(e.packed())
                        ),
                        d,
                    );
                }
                self.write_raw(e, d, "0", f);
                self.line("}", depth);
            }
            Encoding::Binary(e) if vt.kind == "string" => {
                // Exactly the field's bytes, like binary values.
                let (data, n) = text();
                let size = e.bits / 8;
                self.line(&too_long(&n, size), depth);
                self.line(
                    &format!(
                        "if ({n} < {size}) return xtce_pk_fail(w->err, \
                         XTCE_PK_OUT_OF_RANGE, {f}, NULL);"
                    ),
                    depth,
                );
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_utf8(w, {data}, {size}, \
                         {f}));"
                    ),
                    depth,
                );
            }
            Encoding::Binary(e) if e.partial() => {
                let (data, _) = bin();
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_binary(w, {data}, {}, {}, \
                         {f}));",
                        e.bytes(),
                        e.bits
                    ),
                    depth,
                );
                // The rest of its last byte, where it is padded
                // (incomplete 6): zeros.
                if e.pad > 0 {
                    self.line(
                        &format!(
                            "XTCE_PK_TRY(xtce_pk_write_zeros(w, {}));",
                            e.pad
                        ),
                        depth,
                    );
                }
            }
            Encoding::Binary(e) if e.rest => {
                // All of it, which ends the packet
                // (negative-size:rest-of-packet).
                let (data, n) = bin();
                self.line(&too_long(&n, e.bits / 8), depth);
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_bytes(w, {data}, {n}));"
                    ),
                    depth,
                );
            }
            Encoding::Binary(e) => {
                let (data, _) = bin();
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_bytes(w, {data}, {}));",
                        e.bits / 8
                    ),
                    depth,
                );
            }
            Encoding::String(_)
                if matches!(vt.kind.as_str(), "int" | "float") =>
            {
                self.write_number_text(vt, x, f, depth, r);
            }
            Encoding::String(_) if vt.kind == "bool" => {
                let (one, zero) = (&vt.one_string, &vt.zero_string);
                self.line("{", depth);
                let spec = self.string_spec(vt, "w->err", f, r, depth + 1);
                let args = format!(
                    "({x}) ? {} : {}, ({x}) ? {} : {}",
                    cs(one),
                    cs(zero),
                    one.len(),
                    zero.len()
                );
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_string(w, {spec}, {args}, \
                         {f}));"
                    ),
                    depth + 1,
                );
                self.line("}", depth);
            }
            _ => {
                let (data, n) = text();
                self.line("{", depth);
                let spec = self.string_spec(vt, "w->err", f, r, depth + 1);
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_string(w, {spec}, {data}, \
                         {n}, {f}));"
                    ),
                    depth + 1,
                );
                self.line("}", depth);
            }
        }
    }

    // -- output --

    /// Writes the whole header.
    ///
    /// # Returns
    ///
    /// The header's text, one statement to a line; the caller wraps it to
    /// 80 columns.
    fn emit(mut self) -> String {
        let cx = self.cx;
        let (m, p, recs) = (cx.m, cx.p, cx.recs);
        let guard = if p.is_empty() {
            "XTCE_PACKETS_H".to_string()
        } else {
            format!("{}TCS_XTCE_H", p.to_uppercase())
        };
        for (i, h) in header_lines(m, self.source).iter().enumerate() {
            let lead = if i == 0 { "/* " } else { " * " };
            self.line(&format!("{lead}{h}"), 0);
        }
        self.line(" *", 0);
        self.line(
            &format!(
                " * Packet codecs for the {} mission, for C11 and C++. */",
                m.name
            ),
            0,
        );
        self.line(&format!("#ifndef {guard}"), 0);
        self.line(&format!("#define {guard}"), 0);
        self.blank();
        for h in ["stdbool.h", "stddef.h", "stdint.h", "string.h"] {
            self.line(&format!("#include <{h}>"), 0);
        }
        self.blank();
        self.line("#include \"tcsxtce.h\"", 0);
        self.blank();
        self.fp_contract(true);
        self.blank();
        self.line("#ifdef __cplusplus", 0);
        self.line("extern \"C\" {", 0);
        self.line("#endif", 0);
        // Wide enumerations hold the wide integers declared here.
        self.declare_buffers();
        for vt in &m.types {
            self.enum_type(vt);
        }
        for vt in &m.formats {
            self.number_format(vt);
        }
        self.declare_composites();
        self.declare_consts();
        for h in &m.hooks {
            let h = h.get(self.cx.recs);
            if has_inputs(h) {
                self.declare_inputs(h);
            }
        }
        self.declare_hooks();
        self.declare_monitor();
        self.declare_cvt();
        for n in &m.nodes {
            self.declare(n);
        }
        for k in &m.kinds {
            self.declare_kind(k.get(recs));
        }
        self.declare_dfas();
        for n in &m.nodes {
            self.define(n);
        }
        for k in &m.kinds {
            self.define_kind(k.get(recs));
        }
        for st in &m.streams {
            self.stream(st);
        }
        self.blank();
        self.line("#ifdef __cplusplus", 0);
        self.line("}", 0);
        self.line("#endif", 0);
        self.blank();
        self.fp_contract(false);
        self.blank();
        self.line(&format!("#endif /* {guard} */"), 0);
        declare_failed(&mut self.out);
        self.out.join("\n") + "\n"
    }

    /// Writes the pragmas that keep fused multiply-adds out of the code.
    ///
    /// A fused multiply-add rounds a * b + c once, where Rust and Python
    /// round the product first, so the generated code could give other
    /// values on a processor that has one. The pragmas are GCC's and
    /// clang's, as tcsxtce.h has them.
    ///
    /// # Arguments
    ///
    /// * `start` - True for the pragmas that turn contraction off, before
    ///             the code; false for those that put it back, after it.
    fn fp_contract(&mut self, start: bool) {
        if start {
            self.line(
                "/* No fused multiply-adds in this code, so that it rounds as \
                 Rust and",
                0,
            );
            self.line(" * Python do: see tcsxtce-packet.h. */", 0);
        }
        self.line("#if defined(__clang__)", 0);
        self.line(
            if start {
                "#pragma float_control(push)"
            } else {
                "#pragma float_control(pop)"
            },
            0,
        );
        if start {
            self.line("#pragma clang fp contract(off)", 0);
        }
        self.line("#elif defined(__GNUC__)", 0);
        if start {
            self.line("#pragma GCC push_options", 0);
            self.line("#pragma GCC optimize(\"fp-contract=off\")", 0);
        } else {
            self.line("#pragma GCC pop_options", 0);
        }
        self.line("#endif", 0);
    }

    /// Writes the constant holding an integer or float type's
    /// NumberFormat, which `xtce_pk_format_int`, `xtce_pk_format_uint`,
    /// `xtce_pk_format_i128`, `xtce_pk_format_u128` and
    /// `xtce_pk_format_float` show its values with.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type, which has a format.
    fn number_format(&mut self, vt: &VType) {
        let Some(f) = &vt.format else { return };
        let p = self.cx.p;
        self.blank();
        self.line(
            &format!(
                "/* How values of type {} are shown as text: its ToString's",
                vt.key
            ),
            0,
        );
        self.line(" * NumberFormat. */", 0);
        self.line(
            &format!(
                "static const xtce_pk_number_format {p}{} = {{",
                ident(vt)
            ),
            0,
        );
        for (field, v) in format_fields(f) {
            let v = match v {
                FormatValue::Named { c, name, .. } => format_c_name(c, name),
                FormatValue::Count(n) => format!("{n}u"),
                FormatValue::Most(Some(n)) => format!("{n}u"),
                FormatValue::Most(None) => "XTCE_PK_NO_MAXIMUM".to_string(),
                FormatValue::Text(t) => cstr(t.as_bytes()),
                FormatValue::Flag(b) => b.to_string(),
                FormatValue::Bits(n) => format!("{n}u"),
            };
            self.line(&format!("{v}, /* {field} */"), 1);
        }
        self.line("};", 0);
    }

    /// Writes an enumeration's typedef, its labels' macros and its _label
    /// and _describe functions.
    ///
    /// # Arguments
    ///
    /// * `vt` - The enumeration type.
    fn enum_type(&mut self, vt: &VType) {
        let cx = self.cx;
        let p = cx.p;
        let t = format!("{p}{}", ident(vt));
        let wide = vt.wide();
        self.blank();
        self.line(
            &format!(
                "/* Enumeration {}.  Holds the raw value, which only",
                vt.key
            ),
            0,
        );
        self.line(
            " * --resolve-open unlisted-enum:accept lets be one no label \
             lists. */",
            0,
        );
        if wide {
            // The 128-bit integer of its encoding's signedness.
            self.line(&format!("typedef {} {t};", wide_ctype(vt.signed())), 0);
        } else {
            self.line(&format!("typedef int64_t {t};"), 0);
        }
        for lab in &vt.labels {
            if wide {
                self.wide_define(&format!("{t}_{}", lab.ident), vt, lab.value);
            } else {
                self.line(
                    &format!("#define {t}_{} {}", lab.ident, islit(lab.value)),
                    0,
                );
            }
        }
        self.blank();
        if !vt.labels.is_empty() {
            self.line(
                &format!(
                    "/* The labels of {}, in the order it lists them, and \
                     the values each names. */",
                    vt.key
                ),
                0,
            );
            self.line(
                &format!("static const xtce_pk_label {t}_labels[] = {{"),
                0,
            );
            for lab in &vt.labels {
                self.line(
                    &format!(
                        "{{{}, {}, {}}},",
                        islit(lab.value),
                        islit(lab.max_value),
                        cs(&lab.label)
                    ),
                    1,
                );
            }
            self.line("};", 0);
            self.blank();
        }
        self.doc(
            &format!("Names a value of enumeration {}.", vt.key),
            &[("x", "The value.")],
            Some(
                "The value's label, or NULL if the enumeration doesn't list \
                 it.",
            ),
        );
        self.line(&format!("static inline const char* {t}_label({t} x) {{"), 0);
        for lab in &vt.labels {
            let test = if wide {
                let cmp = |lit: &str| wide_cmp_fn(vt.signed(), "x", lit);
                let lo = cmp(&format!("{t}_{}", lab.ident));
                if lab.value == lab.max_value {
                    format!("{lo} == 0")
                } else {
                    let hi = cx.literal(vt, &Lit::Int(lab.max_value.into()));
                    format!("{lo} >= 0 && {} <= 0", cmp(&hi))
                }
            } else if lab.value == lab.max_value {
                format!("x == {}", islit(lab.value))
            } else {
                format!(
                    "x >= {} && x <= {}",
                    islit(lab.value),
                    islit(lab.max_value)
                )
            };
            self.line(&format!("if ({test})"), 1);
            self.line(&format!("return {};", cs(&lab.label)), 2);
        }
        self.line("return NULL;", 1);
        self.line("}", 0);
        self.blank();
        self.doc(
            &format!(
                "Appends a value of enumeration {} to a packet's canonical \
                 text form: its label, or its number if the enumeration \
                 doesn't list it.",
                vt.key
            ),
            &[("t", "The text being written."), ("x", "The value.")],
            None,
        );
        self.line(
            &format!(
                "static inline void {t}_describe(xtce_pk_text* t, {t} x) {{"
            ),
            0,
        );
        self.line(&format!("const char* l = {t}_label(x);"), 1);
        self.line("if (l) {", 1);
        self.line("xtce_pk_text_label(t, l);", 2);
        if !vt.labels.is_empty() {
            // A label that names several values says which.
            self.line(
                &format!(
                    "if (xtce_pk_labels_several({t}_labels, \
                     XTCE_PK_COUNT({t}_labels), l)) {{"
                ),
                2,
            );
            self.line("xtce_pk_text_putc(t, '(');", 3);
            self.enum_number(vt, 3);
            self.line("xtce_pk_text_putc(t, ')');", 3);
            self.line("}", 2);
        }
        self.line("} else {", 1);
        self.enum_number(vt, 2);
        self.line("}", 1);
        self.line("}", 0);
        self.enum_scan(vt);
    }

    /// Writes the statement appending an enumeration's value `x` to the
    /// text `t` as a number.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The enumeration type.
    /// * `depth` - The indentation level.
    fn enum_number(&mut self, vt: &VType, depth: usize) {
        if vt.wide() {
            self.describe_wide(vt, "x", depth);
        } else {
            self.line("xtce_pk_text_int(t, x);", depth);
        }
    }

    /// Writes an enumeration's `_labels` table, before its `_describe`, and
    /// its `_scan`, which reads a value back from the text `_describe`
    /// writes.
    ///
    /// # Arguments
    ///
    /// * `vt` - The enumeration type.
    fn enum_scan(&mut self, vt: &VType) {
        let t = format!("{}{}", self.cx.p, ident(vt));
        let wide = vt.wide();
        self.blank();
        self.doc(
            &format!(
                "Reads a value of enumeration {} from the text _describe \
                 writes, which `s` is at: a label, or a number no label \
                 names.",
                vt.key
            ),
            &[
                ("s", "The scan, which keeps the first error."),
                ("f", "The field being read, for the error."),
            ],
            Some("The value; 0 after an error."),
        );
        self.line(
            &format!(
                "static inline {t} {t}_scan(xtce_pk_scan* s, const char* f) {{"
            ),
            0,
        );
        if !vt.labels.is_empty() {
            self.line("int64_t v = 0;", 1);
            self.line(
                &format!(
                    "if (xtce_pk_scan_label(s, {t}_labels, \
                     XTCE_PK_COUNT({t}_labels), {}, f, &v))",
                    cs(&vt.key)
                ),
                1,
            );
            let v = match (wide, vt.signed()) {
                (false, _) => "v",
                (true, true) => "xtce_i128_from_i64(v)",
                (true, false) => "xtce_u128_from_u64((uint64_t)v)",
            };
            self.line(&format!("return {v};"), 2);
        }
        let read = match (wide, vt.signed()) {
            (false, _) => "xtce_pk_scan_int(s, INT64_MIN, INT64_MAX, f)",
            (true, true) => "xtce_pk_scan_i128(s, f)",
            (true, false) => "xtce_pk_scan_u128(s, f)",
        };
        self.line(&format!("return {read};"), 1);
        self.line("}", 0);
    }

    /// Writes a packet's struct, its NAME, MAX_BYTES, ALARMS and
    /// ALGORITHMS macros and the prototypes of its functions.
    ///
    /// # Arguments
    ///
    /// * `ns` - The concrete container or meta-command.
    fn declare(&mut self, ns: &Shared<Node>) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let t = format!("{}{}", cx.p, n.ident);
        let what = if n.kind == "tm" {
            "Sequence container"
        } else {
            "Meta-command"
        };
        self.blank();
        self.line(&format!("/* {what} {}.", n.key), 0);
        let fixed = n.fixed.0.iter().map(|(lc, v)| (cx.local(lc), v));
        if let Some(text) = super::common::fixed_by_inheritance(fixed, "") {
            self.line(&format!(" * {text}"), 0);
        }
        for (lc, (c, _)) in &n.derived.0 {
            self.line(
                &format!(
                    " * {} gives the size of {}: computed from its length \
                     when encoding.",
                    cx.local(lc).name,
                    cx.local(c).name
                ),
                0,
            );
        }
        for note in notes(n, recs) {
            for text in tcs_xtce_format::textwrap::wrap(&note, 72, "", "") {
                self.line(&format!(" * {}", text.replace("*/", "* /")), 0);
            }
        }
        self.line(" */", 0);
        self.line(&format!("#define {t}_NAME {}", cs(&n.key)), 0);
        self.max_bytes(&t, &n.key, n.max_bytes);
        let raws = record_raws(n, recs);
        if !raws.is_empty() {
            self.line(
                &format!(
                    "/* The raw values of a decoded {} packet that its alarm",
                    n.key
                ),
                0,
            );
            self.line(" * and validity conditions compare. */", 0);
            self.line(&format!("typedef struct {t}_raws {{"), 0);
            for r in &raws {
                self.line(
                    &format!(
                        "{} {}; /* the raw value of {} */",
                        cx.ctype(&r.vt),
                        r.field,
                        raw_what(cx.local(&r.local), &r.path)
                    ),
                    1,
                );
            }
            self.line(&format!("}} {t}_raws;"), 0);
        }
        self.line(&format!("typedef struct {t} {{"), 0);
        for (name, lc) in &n.fields {
            let l = cx.local(lc);
            let vt = l.field_vt();
            if l.optional {
                self.line(
                    &format!(
                        "bool has_{name}; /* whether {name} is present (its \
                         include condition holds) */"
                    ),
                    1,
                );
            }
            self.line(
                &format!(
                    "{} {name}; /* {} */",
                    cx.ctype(vt),
                    field_comment(&l.key, "", vt, l.optional)
                ),
                1,
            );
        }
        if !raws.is_empty() {
            let rn = raws_field(n);
            self.line(
                &format!(
                    "bool has_{rn}; /* whether {rn} holds them: decoding \
                     sets it */"
                ),
                1,
            );
            self.line(
                &format!(
                    "{t}_raws {rn}; /* the raw values its alarm and \
                     validity conditions compare */"
                ),
                1,
            );
        }
        if n.fields.is_empty() {
            self.line("char unused_; /* C structs need a member */", 1);
        }
        self.line(&format!("}} {t};"), 0);
        self.line(
            "/* The most alarms it gives: one for each value with an alarm in \
             no",
            0,
        );
        self.line(
            " * array, and the largest count of each array's elements with \
             one. */",
            0,
        );
        let count: i64 = n.alarms.iter().map(|a| a.room).sum();
        self.line(&format!("#define {t}_ALARMS {count}"), 0);
        self.line("/* The number of MathAlgorithms it triggers. */", 0);
        self.line(&format!("#define {t}_ALGORITHMS {}", n.algorithms.len()), 0);
        self.line("/* The number of fields with a ValidityCondition. */", 0);
        self.line(&format!("#define {t}_VALIDITY {}", n.validity.len()), 0);
        self.packet_prototypes(&t, &n.key, false, &n.fields);
        let with = !table_reads(cx.m, ns, false).is_empty();
        self.with_prototypes(&t, &format!("{} packet", n.key), with);
    }

    /// Declares a packet type's `_scan` and defines its `_parse`, which
    /// read it back from the text its `_describe` writes.
    ///
    /// # Arguments
    ///
    /// * `t`    - The C type of the packet.
    /// * `what` - What it is, for the headers: "/Demo/Housekeeping packet".
    fn parse_prototypes(&mut self, t: &str, what: &str) {
        self.doc(
            &format!(
                "Reads a {what} from the text _describe writes, which `s` \
                 is at, into a packet _init has set; the raw values \
                 decoding keeps, which _describe leaves out, stay unset."
            ),
            &[
                ("s", "The scan, which keeps the first error."),
                ("p", "Receives the packet's fields."),
            ],
            None,
        );
        self.line(
            &format!("static inline void {t}_scan(xtce_pk_scan* s, {t}* p);"),
            0,
        );
        self.doc(
            &format!(
                "Reads a {what} from the text _describe writes: all of it, \
                 exactly as _describe writes it, and nothing else."
            ),
            &[
                ("out", "Receives the packet."),
                ("text", "The text, which needn't be NUL-terminated."),
                ("len", "The number of bytes at `text`."),
                (
                    "err",
                    "Receives what was expected, where, and what was \
                     found, on failure; may be NULL.",
                ),
            ],
            Some(
                "0 on success, else the XTCE_PK_SCAN_ code of the error, \
                 which is also stored in `*err`.",
            ),
        );
        self.line(
            &format!(
                "static inline int {t}_parse({t}* out, const char* text, \
                 size_t len, xtce_pk_scan_error* err) {{"
            ),
            0,
        );
        self.line("xtce_pk_scan s = xtce_pk_scan_init(text, len, err);", 1);
        self.line(&format!("{t}_init(out);"), 1);
        self.line(&format!("{t}_scan(&s, out);"), 1);
        self.line("return xtce_pk_scan_end(&s);", 1);
        self.line("}", 0);
    }

    /// Declares the functions of a packet type, with their headers.
    ///
    /// # Arguments
    ///
    /// * `t`      - The C type of the packet.
    /// * `key`    - The qualified XTCE name of its container or
    ///              meta-command, or for a kind the root container's.
    /// * `kind`   - Whether `t` is a kind: any concrete packet derived from
    ///              `key`.
    /// * `fields` - The packet's fields, as a Node's `fields` gives them,
    ///              whose initialValues its `_init` sets; none for a kind.
    fn packet_prototypes(
        &mut self,
        t: &str,
        key: &str,
        kind: bool,
        fields: &[(String, Shared<Local>)],
    ) {
        let cx = self.cx;
        let p = cx.p;
        let what = if kind {
            format!("packet derived from {key}")
        } else {
            format!("{key} packet")
        };
        let fail = "0 on success, else the XTCE_PK_ code of the error, which \
                    is also stored in `*err`.";
        let err = "Receives the error's code, the field or container it \
                   concerns and its detail on failure; may be NULL.";
        self.blank();
        let mut sets: Vec<String> = Vec::new();
        for (name, lc) in fields {
            let l = cx.local(lc);
            if !l.optional {
                cx.initial(
                    l.field_vt(),
                    l.field_initial(),
                    &format!("p->{name}"),
                    l.zero_fill,
                    &mut sets,
                );
            }
        }
        if sets.is_empty() {
            self.doc(
                &format!("Zeroes every field of a {what}."),
                &[("p", "The packet.")],
                None,
            );
            self.line(
                &format!(
                    "static inline void {t}_init({t}* p) {{ memset(p, 0, \
                     sizeof *p); }}"
                ),
                0,
            );
        } else {
            self.doc(
                &format!(
                    "Sets every field of a {what} to its initialValue, or \
                     else zero."
                ),
                &[("p", "The packet.")],
                None,
            );
            self.line(&format!("static inline void {t}_init({t}* p) {{"), 0);
            self.line("memset(p, 0, sizeof *p);", 1);
            for s in &sets {
                self.line(s, 1);
            }
            self.line("}", 0);
        }
        let pick = if kind {
            format!(" Reads the root's entries, then {}.", pick_words(cx.m))
        } else {
            String::new()
        };
        self.doc(
            &format!(
                "Decodes a {what} that starts at the first byte of \
                 `data`.{pick}"
            ),
            &[
                ("out", "Receives the packet."),
                ("data", "The packet's bytes, and any after it."),
                ("len", "The number of bytes at `data`."),
                ("err", err),
            ],
            Some(fail),
        );
        self.line(
            &format!(
                "static inline int {t}_decode({t}* out, const uint8_t* data, \
                 size_t len, xtce_pk_error* err);"
            ),
            0,
        );
        self.doc(
            &format!(
                "Decodes a {what} that starts at the first byte of `data`, \
                 like _decode, and says how many bytes it takes."
            ),
            &[
                ("out", "Receives the packet."),
                ("data", "The packet's bytes, and any after it."),
                ("len", "The number of bytes at `data`."),
                (
                    "used",
                    "Receives the number of bytes the packet takes, on \
                     success.",
                ),
                ("err", err),
            ],
            Some(fail),
        );
        self.line(
            &format!(
                "static inline int {t}_decode_prefix({t}* out, const uint8_t* \
                 data, size_t len, size_t* used, xtce_pk_error* err);"
            ),
            0,
        );
        self.doc(
            &format!(
                "Encodes a {what} with a writer, after what it has written."
            ),
            &[
                ("p", "The packet."),
                (
                    "w",
                    "The writer, whose `err` receives the error on failure.",
                ),
            ],
            Some("0 on success, else the XTCE_PK_ code of the error."),
        );
        self.line(
            &format!(
                "static inline int {t}_encode_into(const {t}* p, \
                 xtce_pk_writer* w);"
            ),
            0,
        );
        self.doc(
            &format!("Encodes a {what} into a buffer."),
            &[
                ("p", "The packet."),
                ("buf", "Where the packet's bytes go."),
                (
                    "cap",
                    "The number of bytes at `buf`; fewer than the packet \
                     needs fail with XTCE_PK_NO_SPACE.",
                ),
                ("len", "Receives the packet's size in bytes, on success."),
                ("err", err),
            ],
            Some(fail),
        );
        self.line(
            &format!(
                "static inline int {t}_encode(const {t}* p, uint8_t* buf, \
                 size_t cap, size_t* len, xtce_pk_error* err);"
            ),
            0,
        );
        self.doc(
            &format!(
                "Writes the canonical text form of a {what}, identical in \
                 every generated language, like snprintf."
            ),
            &[
                ("p", "The packet."),
                (
                    "buf",
                    "Where the text goes, truncated to fit and \
                     NUL-terminated when `cap` isn't 0.",
                ),
                ("cap", "The number of bytes at `buf`."),
            ],
            Some("The length of the whole text, without its NUL."),
        );
        self.line(
            &format!(
                "static inline size_t {t}_describe(const {t}* p, char* buf, \
                 size_t cap);"
            ),
            0,
        );
        self.parse_prototypes(t, &what);
        let alarms_out = format!(
            "Receives the alarms, {t}_ALARMS of them at most: the caller \
             owns it, made once at setup."
        );
        self.doc(
            &format!(
                "Evaluates the alarms of a {what}'s values.  Alarms that \
                 depend on earlier samples count only this one (see \
                 _monitor).  {}",
                alarms_return(cx.m)
            ),
            &[
                ("p", "The packet."),
                ("out", &alarms_out),
                ("n", "Receives the number of alarms stored in `out`."),
                ("err", "Receives the error, if any; may be NULL."),
            ],
            Some(ALARMS_C_RETURNS),
        );
        self.line(
            &format!(
                "static inline int {t}_alarms(const {t}* p, xtce_pk_alarm* \
                 out, size_t* n, xtce_pk_error* err);"
            ),
            0,
        );
        self.doc(
            &format!(
                "Evaluates the alarms of a {what}'s values like _alarms, \
                 counting the earlier samples for change ranges, \
                 minViolations and minConformance."
            ),
            &[
                ("p", "The packet."),
                (
                    "m",
                    "The state of the alarms that depend on earlier samples, \
                     which it reads and updates.",
                ),
                ("t", "This sample's time, in seconds."),
                ("out", &alarms_out),
                ("n", "Receives the number of alarms stored in `out`."),
                ("err", "Receives the error, if any; may be NULL."),
            ],
            Some(MONITOR_C_RETURNS),
        );
        self.line(
            &format!(
                "static inline int {t}_monitor(const {t}* p, \
                 {p}AlarmMonitor* m, double t, xtce_pk_alarm* out, size_t* n, \
                 xtce_pk_error* err);"
            ),
            0,
        );
        let algs_out = format!(
            "Receives the output of each, {t}_ALGORITHMS of them at most; one \
             that can't be computed is marked not present, and its form \
             says which of its fields holds its value."
        );
        self.doc(
            &format!("Evaluates the MathAlgorithms that a {what} triggers."),
            &[
                ("p", "The packet."),
                ("out", &algs_out),
                ("n", "Receives the number of outputs stored in `out`."),
                ("err", "Receives the error, if any; may be NULL."),
            ],
            Some(CRITERIA_C_RETURNS),
        );
        self.line(
            &format!(
                "static inline int {t}_algorithms(const {t}* p, \
                 xtce_pk_output* out, size_t* n, xtce_pk_error* err);"
            ),
            0,
        );
        let valid_out = format!(
            "Receives whether each holds, {t}_VALIDITY of them at most: 1 or \
             0, or XTCE_PK_ABSENT when the field or a value the condition \
             reads is absent."
        );
        self.doc(
            &format!(
                "Evaluates the ValidityCondition of each of a {what}'s fields \
                 that has one."
            ),
            &[
                ("p", "The packet."),
                ("out", &valid_out),
                ("n", "Receives the number of fields stored in `out`."),
                ("err", "Receives the error, if any; may be NULL."),
            ],
            Some(CRITERIA_C_RETURNS),
        );
        self.line(
            &format!(
                "static inline int {t}_validity(const {t}* p, \
                 xtce_pk_validity* out, size_t* n, xtce_pk_error* err);"
            ),
            0,
        );
    }

    /// Defines a packet type's MAX_BYTES, refusing to build where its size
    /// in bits doesn't fit in a size_t.
    ///
    /// # Arguments
    ///
    /// * `t`   - The packet's C type.
    /// * `key` - The qualified XTCE name of its container, for the error.
    /// * `n`   - The most bytes the packet takes.
    fn max_bytes(&mut self, t: &str, key: &str, n: i64) {
        self.line(&format!("#define {t}_MAX_BYTES {n}"), 0);
        if n > NARROW_MAX_BYTES {
            self.line(&format!("#if SIZE_MAX / 8 < {t}_MAX_BYTES"), 0);
            self.line(
                &format!(
                    "#error {}",
                    cs(&format!("{key} is too large for this size_t"))
                ),
                0,
            );
            self.line("#endif", 0);
        }
    }

    /// Writes the tagged union of a kind's members, its macros and the
    /// prototypes of its functions.
    ///
    /// # Arguments
    ///
    /// * `k` - The kind: every concrete packet derived from a root.
    fn declare_kind(&mut self, k: &Kind) {
        let cx = self.cx;
        let recs = cx.recs;
        let root = k.root.get(recs);
        let members: Vec<&Node> =
            k.members.iter().map(|m| m.get(recs)).collect();
        let t = format!("{}{}", cx.p, k.ident);
        self.blank();
        self.line(
            &format!("/* Every concrete packet derived from {}. */", root.key),
            0,
        );
        self.line(&format!("#define {t}_NAME {}", cs(&root.key)), 0);
        self.max_bytes(&t, &root.key, k.max_bytes);
        self.line(&format!("typedef enum {t}_tag {{"), 0);
        for mem in &members {
            self.line(&format!("{t}_{}_tag,", mem.ident), 1);
        }
        self.line(&format!("}} {t}_tag;"), 0);
        self.line(&format!("typedef struct {t} {{"), 0);
        self.line(&format!("{t}_tag tag;"), 1);
        self.line("union {", 1);
        for mem in &members {
            self.line(&format!("{}{} {};", cx.p, mem.ident, mem.ident), 2);
        }
        self.line("} u;", 1);
        self.line(&format!("}} {t};"), 0);
        self.line("/* The most alarms that a member gives. */", 0);
        let alarms = members
            .iter()
            .map(|m| m.alarms.iter().map(|a| a.room).sum::<i64>())
            .max()
            .unwrap_or(0);
        self.line(&format!("#define {t}_ALARMS {alarms}"), 0);
        self.line("/* The most MathAlgorithms that a member triggers. */", 0);
        let algs = members
            .iter()
            .map(|m| m.algorithms.len())
            .max()
            .unwrap_or(0);
        self.line(&format!("#define {t}_ALGORITHMS {algs}"), 0);
        self.line(
            "/* The most fields with a ValidityCondition that a member has. */",
            0,
        );
        let valid = members.iter().map(|m| m.validity.len()).max().unwrap_or(0);
        self.line(&format!("#define {t}_VALIDITY {valid}"), 0);
        self.packet_prototypes(&t, &root.key, true, &[]);
        let with = !table_reads(cx.m, &k.root, true).is_empty();
        self.with_prototypes(
            &t,
            &format!("packet derived from {}", root.key),
            with,
        );
    }

    /// Writes the statements computing an amount, and gives the expression
    /// for it.
    ///
    /// # Arguments
    ///
    /// * `a`      - The amount.
    /// * `err`    - The C expression for the xtce_pk_error to fail with.
    /// * `f`      - The C string literal naming the field, for errors.
    /// * `r`      - Gives the expression for the value of a DynSize, and
    ///              the Acc of a Local.
    /// * `depth`  - The indentation level.
    /// * `signed` - Whether to give it as an int64_t rather than a size_t.
    /// * `k`      - Numbers the variables it declares, `n0`, `n1` and so
    ///              on; it counts them.
    ///
    /// # Returns
    ///
    /// The expression.
    #[allow(clippy::too_many_arguments)] // the C emitted and its context
    fn amount(
        &mut self,
        a: &Amount<'_>,
        err: &str,
        f: &str,
        r: CRef<'_>,
        depth: usize,
        signed: bool,
        k: &mut usize,
    ) -> String {
        let cast = |x: String| if signed { format!("(int64_t){x}") } else { x };
        match a {
            Amount::Const(n) => n.to_string(),
            Amount::Dyn(d) => {
                let n = format!("n{k}");
                *k += 1;
                self.size_dyn(d, err, f, r, depth, &n);
                cast(n)
            }
            Amount::Span(count, each, gap, whole) => {
                let c = self.amount(count, err, f, r, depth, false, k);
                let g = self.amount(gap, err, f, r, depth, false, k);
                let bits = format!("xtce_pk_span_bits({c}, {each}, {g})");
                cast(if *whole {
                    super::expr::up_to_byte(&bits)
                } else {
                    bits
                })
            }
            Amount::Less(x, n) => {
                let x = self.amount(x, err, f, r, depth, signed, k);
                format!("{x} - {n}")
            }
            Amount::Plus(n, x) => {
                let x = self.amount(x, err, f, r, depth, signed, k);
                format!("{n} + {x}")
            }
            Amount::Minus(x, y) => {
                let x = self.amount(x, err, f, r, depth, signed, k);
                let y = self.amount(y, err, f, r, depth, signed, k);
                format!("{x} - {y}")
            }
            Amount::Sum(x, y) => {
                let x = self.amount(x, err, f, r, depth, signed, k);
                let y = self.amount(y, err, f, r, depth, signed, k);
                format!("{x} + {y}")
            }
        }
    }

    /// Writes the statements that move the reader or writer for a Seek,
    /// or for a TailSeek move the reader or pad the writer.
    ///
    /// # Arguments
    ///
    /// * `a`      - How far: the Seek's offset, or the bits the TailSeek
    ///              goes back from the end.
    /// * `call`   - Gives the statement moving, from the expression for
    ///              `a` and the C string literal naming the container.
    /// * `obj`    - `r` for the reader, `w` for the writer.
    /// * `r`      - Gives the value of an amount that a DynSize gives.
    /// * `where_` - The qualified name of the container, for errors.
    /// * `depth`  - The indentation level.
    fn moves(
        &mut self,
        a: &Amount<'_>,
        call: &dyn Fn(&str, &str) -> String,
        obj: &str,
        r: CRef<'_>,
        where_: &str,
        depth: usize,
    ) {
        let f = cs(where_);
        let block = !matches!(a, Amount::Const(_));
        let d = depth + usize::from(block);
        if block {
            self.line("{", depth);
        }
        let x = self.amount(a, &format!("{obj}->err"), &f, r, d, true, &mut 0);
        self.line(&call(&x, &f), d);
        if block {
            self.line("}", depth);
        }
    }

    /// Writes the statements that move the reader or writer for a Seek.
    ///
    /// # Arguments
    ///
    /// * `it`     - The Seek.
    /// * `side`   - `read` for the reader `r`, `write` for the writer `w`.
    /// * `r`      - Gives the value of an offset that a DynSize gives.
    /// * `where_` - The qualified name of the container, for errors.
    /// * `depth`  - The indentation level.
    fn seek(
        &mut self,
        it: &Seek,
        side: &str,
        r: CRef<'_>,
        where_: &str,
        depth: usize,
    ) {
        let obj = if side == "read" { "r" } else { "w" };
        let (op, from) = seek_call(it, &format!("{obj}->pos"));
        let call = |off: &str, f: &str| {
            format!(
                "XTCE_PK_TRY(xtce_pk_{side}_{op}({obj}, {from}{off}, {f}));"
            )
        };
        self.moves(&Amount::offset(it), &call, obj, r, where_, depth);
    }

    /// Writes the statements that move the reader, or pad the writer, for
    /// a TailSeek.
    ///
    /// # Arguments
    ///
    /// * `it`     - The TailSeek.
    /// * `side`   - `read` for the reader `r`, `write` for the writer `w`.
    /// * `r`      - Gives the value of a count or gap that its span uses.
    /// * `where_` - The qualified name of the container, for errors.
    /// * `depth`  - The indentation level.
    fn tail_seek(
        &mut self,
        it: &TailSeek,
        side: &str,
        r: CRef<'_>,
        where_: &str,
        depth: usize,
    ) {
        let obj = if side == "read" { "r" } else { "w" };
        // Back over bits already read, unless the TailSeek may only go
        // ahead.
        let op = if it.ahead {
            "seek_end"
        } else {
            "seek_end_back"
        };
        let call = |back: &str, f: &str| {
            if side == "read" {
                format!("XTCE_PK_TRY(xtce_pk_read_{op}(r, {back}, {f}));")
            } else {
                format!("XTCE_PK_TRY(xtce_pk_write_seek_tail(w, {back}));")
            }
        };
        self.moves(&Amount::tail(it), &call, obj, r, where_, depth);
    }

    /// Writes the statements that decode a container's entries with reader
    /// `r`, declaring `v<id>` for each value (and `h<id>` saying whether a
    /// conditional one is present).
    ///
    /// # Arguments
    ///
    /// * `items`  - The entries.
    /// * `depth`  - The indentation level.
    /// * `where_` - The qualified name of the container, for errors.
    /// * `nested` - Whether the entries are inside a condition, whose values
    ///              were declared before it.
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

    /// Writes the statements that decode one value of a container's
    /// entries into `v<id>`.
    ///
    /// # Arguments
    ///
    /// * `p`        - How: in a condition, `v<id>` was declared before it
    ///                and `h<id>` is set.
    /// * `depth`    - The indentation level.
    /// * `read_ref` - Gives the value that gives a size or count.
    fn read_item_value(
        &mut self,
        p: &ReadValue<'_>,
        depth: usize,
        read_ref: CRef<'_>,
    ) {
        let lc = p.local;
        let id = lc.id;
        let name = cs(&lc.name);
        if p.record_pos {
            match p.store {
                Store::Declare => {
                    self.line(&format!("size_t p{id} = r->pos;"), depth);
                    self.line(&format!("(void)p{id};"), depth);
                }
                Store::Assign => self.line(&format!("p{id} = r->pos;"), depth),
            }
        }
        if p.store == Store::Declare {
            self.declare_local(lc.vt(), &format!("v{id}"), depth);
            self.declare_raw(lc, depth);
        }
        self.keep_value(lc);
        if let Some(bits) = p.assembled {
            // Decode the value from its segments' bits.
            self.line("{", depth);
            let d = depth + 1;
            self.line("uint8_t b[8];", d);
            self.line("xtce_pk_reader sub;", d);
            self.line(&format!("xtce_pk_segment_bytes(b, s{id}, {bits});"), d);
            self.line("sub = xtce_pk_reader_init(b, 8, r->err);", d);
            self.line("{", d);
            self.line("xtce_pk_reader* r = &sub;", d + 1);
            self.read_value(lc.vt(), &format!("v{id}"), &name, d + 1, read_ref);
            self.line("}", d);
            self.line("}", depth);
        } else {
            self.read_value(lc.vt(), &format!("v{id}"), &name, depth, read_ref);
        }
        self.keep_value_end();
        if p.store == Store::Assign {
            self.line(&format!("h{id} = true;"), depth);
        }
        for c in &lc.constant {
            self.unchanged(lc, c, depth);
        }
    }

    /// Writes the statements failing with XTCE_PK_CHANGED unless the value
    /// just read of a parameter whose ParameterProperties give dataSource
    /// constant, or a member of it its initialValue gives, is what its
    /// current value, its initialValue, gives it, by their canonical texts
    /// (`--resolve-open constant-changed:runtime-error`, undefined 176).
    ///
    /// # Arguments
    ///
    /// * `lc`    - The parameter's value, in `v<id>`.
    /// * `c`     - The check: the member, if any, and the canonical text
    ///             it must have.
    /// * `depth` - The indentation level.
    fn unchanged(&mut self, lc: &Local, c: &ConstantCheck, depth: usize) {
        let id = lc.id;
        let expected = &c.expected;
        // Room for the expected text and more, and for more than the
        // error keeps, so that a text cut short is another.
        let room = expected.len().max(tcsxtce::packet::FOUND_MAX) + 2;
        let part = c
            .idents(lc.vt())
            .iter()
            .fold(format!("v{id}"), |at, m| format!("{at}.{m}"));
        self.line("{", depth);
        let d = depth + 1;
        self.line(&format!("uint8_t c{id}[{room}];"), d);
        self.line(
            &format!("xtce_pk_text t{id} = xtce_pk_text_init(c{id}, {room});"),
            d,
        );
        self.line(&format!("xtce_pk_text* t = &t{id};"), d);
        self.describe_value(c.part_type(lc.vt()), &part, d);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_constant(t, {}, {}, r->err));",
                cs(&c.name),
                cs(expected)
            ),
            d,
        );
        self.line("}", depth);
    }

    /// Writes the statements putting the values a copy of a repeated
    /// container's entries decoded in the copy.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The copy's aggregate type.
    /// * `fields` - Where each of its members is among the values.
    /// * `dst`    - The C expression for the copy.
    /// * `depth`  - The indentation level.
    fn copy_members(
        &mut self,
        vt: &VType,
        fields: &[CopyField],
        dst: &str,
        depth: usize,
    ) {
        let Encoding::Aggregate(a) = &vt.enc else {
            unreachable!("a copy is an aggregate")
        };
        for (m, f) in a.members.iter().zip(fields) {
            // A member the copy is fixed at is no field.
            if m.fixed.is_some() {
                continue;
            }
            let at = format!("{dst}.{}", m.ident);
            match f {
                CopyField::Value(lc) => {
                    let id = self.cx.local(lc).id;
                    self.line(&format!("{at} = v{id};"), depth);
                    if m.optional {
                        self.line(
                            &format!("{dst}.has_{} = h{id};", m.ident),
                            depth,
                        );
                    }
                }
                CopyField::Members(fs) => {
                    if m.optional {
                        // There, as the run-time codec has it, when any
                        // of its values was read.
                        let mut flags = Vec::new();
                        self.copy_flags(fs, &mut flags);
                        let any = if flags.is_empty() {
                            "false".to_string()
                        } else {
                            flags.join(" || ")
                        };
                        self.line(
                            &format!("{dst}.has_{} = {any};", m.ident),
                            depth,
                        );
                    }
                    self.copy_members(&m.vtype, fs, &at, depth)
                }
            }
        }
    }

    /// Lists the flags saying whether the values of a copy's members were
    /// read, for a member holding them that may be absent.
    ///
    /// # Arguments
    ///
    /// * `fields` - Where each of the members is among the values.
    /// * `flags`  - Gets the flag of each value that has one.
    fn copy_flags(&self, fields: &[CopyField], flags: &mut Vec<String>) {
        for f in fields {
            match f {
                CopyField::Value(lc) => {
                    let l = self.cx.local(lc);
                    if l.optional {
                        flags.push(format!("h{}", l.id));
                    }
                }
                CopyField::Members(fs) => self.copy_flags(fs, flags),
            }
        }
    }

    /// Gives where a value puts its raw value, when it keeps one.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    ///
    /// # Returns
    ///
    /// `raw<id>`, its C type and the bytes of its type's width, or `None`
    /// if it keeps none.
    fn kept(&self, l: &Local) -> Option<(String, String, i64)> {
        let rt = l.raw.as_ref()?;
        Some((format!("raw{}", l.id), self.cx.ctype(rt), rt.width() / 8))
    }

    /// Starts keeping the raw values of a value about to be read or
    /// written: its own, or its members' and elements'.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    fn keep_value(&mut self, l: &Local) {
        self.keep = self.kept(l);
        self.keep_at = KeepAt::all(l);
        self.keep_local = self.keep_at.map(|_| l.clone());
    }

    /// Stops keeping raw values, once a value is read or written.
    fn keep_value_end(&mut self) {
        self.keep = None;
        self.keep_at = None;
        self.keep_local = None;
    }

    /// Gives where the scalar being read or written keeps its raw value.
    ///
    /// # Returns
    ///
    /// `raw<id>` or `raw<id>_<n>`, its C type and the bytes of its type's
    /// width, or `None` if it keeps none.
    fn keep_now(&self) -> Option<(String, String, i64)> {
        if self.keep.is_some() {
            return self.keep.clone();
        }
        let l = self.keep_local.as_ref()?;
        let n = self.keep_at?.leaf(l)?;
        let rt = &l.raw_members[n].1;
        Some((
            format!("raw{}_{n}", l.id),
            self.cx.ctype(rt),
            rt.width() / 8,
        ))
    }

    /// Starts keeping the bytes on the wire of data a transform decodes or
    /// encodes, when its raw value is kept: notes where they start.
    ///
    /// # Arguments
    ///
    /// * `rw`    - The reader or writer, `r` or `w`.
    /// * `depth` - The indentation level.
    ///
    /// # Returns
    ///
    /// Where the raw value is kept, if it is.
    fn keep_wire_start(&mut self, rw: &str, depth: usize) -> Option<String> {
        let (k, _, _) = self.keep_now()?;
        self.line(&format!("size_t {k}_at = {rw}->pos / 8;"), depth);
        Some(k)
    }

    /// Keeps the bytes on the wire of data a transform has decoded or
    /// encoded, from where [`CEmitter::keep_wire_start`] noted.
    ///
    /// # Arguments
    ///
    /// * `kept`  - Where the raw value is kept, if it is.
    /// * `rw`    - The reader or writer, `r` or `w`.
    /// * `bytes` - Its field holding the packet's bytes.
    /// * `depth` - The indentation level.
    fn keep_wire_end(
        &mut self,
        kept: Option<String>,
        rw: &str,
        bytes: &str,
        depth: usize,
    ) {
        let Some(k) = kept else {
            return;
        };
        self.line(&format!("{k}.len = {rw}->pos / 8 - {k}_at;"), depth);
        self.line(
            &format!("memcpy({k}.data, {rw}->{bytes} + {k}_at, {k}.len);"),
            depth,
        );
    }

    /// Runs `f` for a member of the aggregate being read or written,
    /// keeping the raw values of its own members and elements that the
    /// aggregate keeps.
    ///
    /// # Arguments
    ///
    /// * `ident` - The member's field name.
    /// * `f`     - What writes the member's statements.
    fn in_member(&mut self, ident: &str, f: impl FnOnce(&mut Self)) {
        let at = self.keep_at;
        self.keep_at = match (&self.keep_local, at) {
            (Some(l), Some(k)) => k.member(l, ident),
            _ => None,
        };
        f(self);
        self.keep_at = at;
    }

    /// Writes the statements for an element of the array being read or
    /// written, in its loop: those for an element that keeps raw values
    /// apart, each under the condition that the loop is at it.
    ///
    /// # Arguments
    ///
    /// * `i`     - The loop's index.
    /// * `n`     - The expression for the array's elements.
    /// * `depth` - The indentation level.
    /// * `f`     - What writes an element's statements, at a depth.
    fn each_element(
        &mut self,
        i: &str,
        n: &str,
        depth: usize,
        mut f: impl FnMut(&mut Self, usize),
    ) {
        let at = self.keep_at;
        let each = match (&self.keep_local, at) {
            (Some(l), Some(k)) => k
                .elements(l)
                .into_iter()
                .map(|(ix, k)| (element_is(ix, i, n, "/"), k))
                .collect(),
            _ => Vec::new(),
        };
        if each.is_empty() {
            self.keep_at = None;
            f(self, depth);
            self.keep_at = at;
            return;
        }
        for (j, (cond, k)) in each.into_iter().enumerate() {
            let open = if j == 0 { "if" } else { "} else if" };
            self.line(&format!("{open} ({cond}) {{"), depth);
            self.keep_at = Some(k);
            f(self, depth + 1);
        }
        self.line("} else {", depth);
        self.keep_at = None;
        f(self, depth + 1);
        self.line("}", depth);
        self.keep_at = at;
    }

    /// Writes the statement putting the raw value of an integer encoding,
    /// in `raw`, where the value being read or written keeps it.
    ///
    /// # Arguments
    ///
    /// * `e`     - The encoding.
    /// * `vt`    - The value's type.
    /// * `depth` - The indentation level.
    fn keep_int(
        &mut self,
        e: &tcsxtce_parse::model::IntEnc,
        vt: &VType,
        depth: usize,
    ) {
        let Some((k, ct, _)) = self.keep_now() else {
            return;
        };
        let x = if e.signed() {
            format!("xtce_pk_to_signed(raw, {}, {})", e.bits, enc_of(vt))
        } else {
            "raw".into()
        };
        self.line(&format!("{k} = ({ct})({x});"), depth);
    }

    /// Writes the statement putting the raw value of an integer encoding
    /// of more than 64 bits, the `xtce_u128` `raw` (after any BCD
    /// decoding, before any BCD encoding), where the value being read or
    /// written keeps it: an `xtce_i128` when signed, else `raw` itself.
    ///
    /// # Arguments
    ///
    /// * `e`     - The encoding.
    /// * `vt`    - The value's type.
    /// * `depth` - The indentation level.
    fn keep_wide(
        &mut self,
        e: &tcsxtce_parse::model::IntEnc,
        vt: &VType,
        depth: usize,
    ) {
        let Some((k, _, _)) = self.keep_now() else {
            return;
        };
        if e.signed() {
            self.line(
                &format!(
                    "{k} = xtce_pk_wide_to_signed(raw, {}, {});",
                    e.bits,
                    enc_of(vt)
                ),
                depth,
            );
        } else {
            self.line(&format!("{k} = raw;"), depth);
        }
    }

    /// Writes the statement putting the raw value of a float encoding
    /// where the value being read or written keeps it.
    ///
    /// # Arguments
    ///
    /// * `x`     - The expression for the raw value, a double.
    /// * `depth` - The indentation level.
    fn keep_float(&mut self, x: &str, depth: usize) {
        if let Some((k, _, _)) = self.keep_now() {
            self.line(&format!("{k} = {x};"), depth);
        }
    }

    /// Declares, for encoding a packet, a local holding each array and
    /// aggregate that argument assignments to its parts fix, `fix<id>`,
    /// set to the value it is fixed at, so that code reads it as it does
    /// a field; C++, which the header serves too, has no compound
    /// literals to write it in place.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `depth` - The indentation level.
    fn declare_fixed(&mut self, n: &Node, depth: usize) {
        let cx = self.cx;
        for (lc, v) in &n.fixed.0 {
            if !matches!(v, Lit::Array(_) | Lit::Aggregate(_)) {
                continue;
            }
            let l = cx.local(lc);
            let x = format!("fix{}", l.id);
            self.line(&format!("{} {x};", cx.ctype(l.vt())), depth);
            self.line(&format!("memset(&{x}, 0, sizeof {x});"), depth);
            let mut out = Vec::new();
            cx.initial(l.vt(), Some(v), &x, false, &mut out);
            for line in out {
                self.line(&line, depth);
            }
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
            self.declare_local(rt, &format!("raw{}", l.id), depth);
        }
        for (n, (_, rt)) in l.raw_members.iter().enumerate() {
            self.declare_local(rt, &format!("raw{}_{n}", l.id), depth);
        }
    }

    /// Writes, at the start of a decoder, a failure for each argument the
    /// program gives a meta-command that no entry places but an
    /// IncludeCondition compares (undefined 171), and a declaration of
    /// its value, never reached, for the criteria and the packet below.
    /// Decoding fails first, as the run-time codec's does, since the
    /// packet never holds the value, before an assignment's criterion or
    /// a derived packet reads it.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node decoded, or the root of the kind decoded.
    /// * `key`   - The node's key, named as the container in the error.
    /// * `depth` - The indentation of the statements.
    fn given_bindings(&mut self, n: &Shared<Node>, key: &str, depth: usize) {
        let cx = self.cx;
        for (lc, text) in super::codec_plan::given_undecodable(n, cx.recs) {
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_fail(r->err, XTCE_PK_UNDECODABLE, \
                     {}, {}));",
                    cs(key),
                    cs(&text)
                ),
                depth,
            );
            let l = cx.local(&lc);
            self.declare_local(l.vt(), &format!("v{}", l.id), depth);
        }
    }

    /// Declares a local holding a value, initialized to zero.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `name`  - The local's name.
    /// * `depth` - The indentation level.
    fn declare_local(&mut self, vt: &VType, name: &str, depth: usize) {
        let cx = self.cx;
        self.line(
            &format!("{} {name} = {};", cx.ctype(vt), cx.zero(vt)),
            depth,
        );
        self.line(&format!("(void){name};"), depth);
    }

    /// Writes the statements that encode a container's entries with writer
    /// `w`.
    ///
    /// # Arguments
    ///
    /// * `n`      - The packet being encoded.
    /// * `items`  - The entries.
    /// * `depth`  - The indentation level.
    /// * `where_` - The qualified name of the container, for errors.
    /// * `names`  - The Acc of each of the packet's fields, by Local.
    fn write_items(
        &mut self,
        n: &'m Node,
        items: &'m [Item],
        depth: usize,
        where_: &str,
        names: &HashMap<Shared<Local>, Acc>,
    ) {
        let recs = self.cx.recs;
        let at = At {
            depth,
            where_,
            nested: false,
        };
        let mut w = CWrite {
            e: self,
            n,
            names: Cow::Borrowed(names),
        };
        walk_write(&mut w, n, recs, items, &at);
    }

    /// Writes the statements writing a value: a field, a computed size or
    /// count, or a fixed constant. An absent optional field that must be
    /// there fails with XTCE_PK_MISSING. A field holding a whole argument
    /// of which the packet holds part (see
    /// [`tcsxtce_parse::model::WholeArgument`]) writes that part, failing
    /// with XTCE_PK_BAD_SIZE unless it holds every element of the
    /// argument.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet being encoded.
    /// * `src`   - Where the value comes from.
    /// * `names` - The Acc of each of the packet's fields, by Local.
    /// * `depth` - The indentation level.
    fn write_place(
        &mut self,
        n: &Node,
        src: &WriteSource<'_>,
        names: &HashMap<Shared<Local>, Acc>,
        depth: usize,
    ) {
        let cx = self.cx;
        let l = cx.local(src.local);
        let f = cs(&l.name);
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
        let size = |d: &DynSize| cx.size_source(d, &place);
        let r = Ref {
            size: &size,
            place: &place,
        };
        self.keep_value(l);
        if let Source::Field { present } = src.source {
            let acc = &names[src.local];
            if present {
                let p = acc.present.as_ref().expect("an optional field's flag");
                self.line(
                    &format!(
                        "if (!{p}) return xtce_pk_fail(w->err, \
                         XTCE_PK_MISSING, {f}, NULL);"
                    ),
                    depth,
                );
            }
            match &l.whole {
                Some(w) => {
                    // Take the part the packet holds from the whole
                    // argument.
                    let id = l.id;
                    let x = &acc.expr;
                    self.line("{", depth);
                    let d = depth + 1;
                    self.line(
                        &format!(
                            "static const size_t at[] = {{{}}};",
                            at_list(w)
                        ),
                        d,
                    );
                    self.line(&format!("{} part{id};", cx.ctype(&src.vt)), d);
                    self.line(
                        &format!(
                            "if ({x}.len != {}) return xtce_pk_fail(w->err, \
                             XTCE_PK_BAD_SIZE, {f}, NULL);",
                            w.count()
                        ),
                        d,
                    );
                    self.line(&format!("part{id}.len = {};", w.at.len()), d);
                    self.line(
                        &format!(
                            "for (size_t k = 0; k < {}; k++) {{",
                            w.at.len()
                        ),
                        d,
                    );
                    self.line(
                        &format!("part{id}.data[k] = {x}.data[at[k]];"),
                        d + 1,
                    );
                    self.line("}", d);
                    let part = format!("part{id}");
                    self.write_value(&src.vt, &part, &f, d, r, None);
                    self.line("}", depth);
                }
                None => {
                    self.write_value(&src.vt, &acc.expr, &f, depth, r, None)
                }
            }
        } else if let Source::Derived = src.source {
            let vt = &src.vt;
            // A copy of the type shares its calibrators' tables.
            let keep = self.tables.len();
            let pairs: Vec<(usize, usize)> =
                leaf_calibrators(l.vt().calibrator.as_ref())
                    .into_iter()
                    .zip(leaf_calibrators(vt.calibrator.as_ref()))
                    .map(|(a, b)| (addr(a), addr(b)))
                    .collect();
            for (a, b) in pairs {
                if a != b {
                    let mut t = self
                        .tables
                        .iter()
                        .find(|t| t.addr == a)
                        .expect("a calibrator's table")
                        .clone();
                    t.addr = b;
                    self.tables.push(t);
                }
            }
            // And its string spec, for a number held as text.
            let keep_strings = self.strings.len();
            let (a, b) = (addr::<VType>(l.vt()), addr::<VType>(vt));
            if a != b {
                if let Some(s) = self.strings.iter().find(|s| s.0 == a) {
                    let name = s.1.clone();
                    self.strings.push((b, name));
                }
            }
            self.write_value(vt, &format!("d{}", l.id), &f, depth, r, None);
            self.tables.truncate(keep);
            self.strings.truncate(keep_strings);
        } else if let Source::Fixed(v) = src.source {
            match v {
                // Held in the local `declare_fixed` declares.
                Lit::Array(_) | Lit::Aggregate(_) => {
                    let x = format!("fix{}", l.id);
                    self.write_value(&src.vt, &x, &f, depth, r, None);
                }
                _ => {
                    let x = cx.literal(&src.vt, v);
                    self.write_value(&src.vt, &x, &f, depth, r, Some(v));
                }
            }
        }
        self.keep_value_end();
    }

    /// Writes the statements padding to the end of a container with a size,
    /// which fail with XTCE_PK_BAD_SIZE if its entries go past it, unless
    /// the size is only the least it takes (`size-overrun:entries-win`).
    /// Those of a container laid over others only check the size, padding
    /// nothing (incomplete 41).
    ///
    /// # Arguments
    ///
    /// * `it`    - The Fill.
    /// * `rw`    - `r` for the reader, `w` for the writer.
    /// * `r`     - Gives the value of a size that a DynSize gives.
    /// * `depth` - The indentation level.
    fn fill(&mut self, it: &Fill, rw: &str, r: CRef<'_>, depth: usize) {
        let f = cs(&it.container);
        self.line("{", depth);
        let d = depth + 1;
        self.size(&it.size, &format!("{rw}->err"), &f, r, d);
        self.line(&format!("size_t e = (size_t){} + n;", mark(it.start)), d);
        let step = if rw == "r" {
            format!("XTCE_PK_TRY(xtce_pk_read_pad(r, e - r->pos, {f}));")
        } else {
            "XTCE_PK_TRY(xtce_pk_write_zeros(w, e - w->pos));".to_string()
        };
        if it.fit == Fit::Floor {
            // The size is only the least the container takes
            // (size-overrun:entries-win): pad only up to it.
            self.line(&format!("if ({rw}->pos < e)"), d);
            self.line(&step, d + 1);
        } else {
            self.line(&format!("if ({rw}->pos > e)"), d);
            self.line(
                &format!(
                    "return xtce_pk_fail({rw}->err, XTCE_PK_BAD_SIZE, {f}, \
                     NULL);"
                ),
                d + 1,
            );
            if it.fit.pads() {
                self.line(&step, d);
            }
        }
        self.line("}", depth);
    }

    /// Writes the statements skipping the bits between an array's
    /// elements, before each but the first.
    ///
    /// # Arguments
    ///
    /// * `e`     - The array's encoding.
    /// * `side`  - `read` for the reader `r`, `write` for the writer `w`.
    /// * `f`     - The C string literal naming the field, for errors.
    /// * `r`     - Gives the value of a gap that a DynSize gives.
    /// * `i`     - The C variable holding the element's index.
    /// * `depth` - The indentation level.
    fn gap(
        &mut self,
        e: &ArrayEnc,
        side: &str,
        f: &str,
        r: CRef<'_>,
        i: &str,
        depth: usize,
    ) {
        let obj = if side == "read" { "r" } else { "w" };
        if let Count::Int(g) = &e.gap {
            self.line(
                &format!(
                    "if ({i}) XTCE_PK_TRY(xtce_pk_{side}_skip({obj}, {g}, \
                     {f}));"
                ),
                depth,
            );
            return;
        }
        self.line(&format!("if ({i}) {{"), depth);
        let n = self.amount(
            &Amount::count(&e.gap),
            &format!("{obj}->err"),
            f,
            r,
            depth + 1,
            true,
            &mut 0,
        );
        self.line(
            &format!("XTCE_PK_TRY(xtce_pk_{side}_skip({obj}, {n}, {f}));"),
            depth + 1,
        );
        self.line("}", depth);
    }

    /// Writes the statements failing with XTCE_PK_MISMATCH unless an
    /// included container's criteria hold.
    ///
    /// # Arguments
    ///
    /// * `it`    - The Require.
    /// * `place` - Gives the Acc of a Local.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `depth` - The indentation level.
    fn require(
        &mut self,
        it: &Require,
        place: Place<'_>,
        err: &str,
        depth: usize,
    ) {
        let recs = self.cx.recs;
        let refs: Vec<(Shared<Local>, Vec<PathStep>)> =
            it.criteria.iter().flat_map(|t| t.paths(recs)).collect();
        self.element_guards(&refs, place, err, depth);
        let cond = self.cx.terms(&it.criteria, place);
        self.checked_if(&format!("!({cond})"), err, depth, false);
        self.line(
            &format!(
                "return xtce_pk_fail({err}, XTCE_PK_MISMATCH, {}, {});",
                cs(&it.container),
                cs(&it.text)
            ),
            depth + 1,
        );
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
        checked: &[(Term, &str)],
        place: Place<'_>,
    ) {
        let recs = self.cx.recs;
        let late = late_requires(ns, recs);
        let terms = checked
            .iter()
            .map(|(t, _)| t)
            .chain(late.iter().flat_map(|r| &r.criteria));
        for f in check_fields(terms, recs) {
            let l = self.cx.local(&f);
            self.line(
                &format!(
                    "{3} k{0} = ({3})xtce_pk_write_read_back(w, l{0}, {1}, \
                     {2});",
                    l.id,
                    l.vt().enc.bits(),
                    tf(super::common::le(l.vt())),
                    self.cx.ctype(l.vt())
                ),
                1,
            );
        }
        let cx = self.cx;
        let read = |lc: &Shared<Local>| {
            if cx.local(lc).computed() {
                Acc::new(format!("k{}", cx.local(lc).id))
            } else {
                place(lc)
            }
        };
        for (c, key) in checked {
            self.element_guards(&c.paths(recs), &read, "w->err", 1);
            self.mismatch(c, key, &read, "w->err");
        }
        for r in &late {
            self.require(r, &read, "w->err", 1);
        }
    }

    /// Writes the statements checking the checksums when decoding ends.
    ///
    /// # Arguments
    ///
    /// * `ns`    - The packet being decoded.
    /// * `depth` - The indentation level.
    fn finish(&mut self, ns: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        for c in &ns.get(recs).checks {
            self.verify(c.get(recs), depth);
        }
    }

    /// Writes the statements of a check by a custom checksum with
    /// inputs, which a call of the runtime's `_ctx` function computes,
    /// in place of its spec `k`.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `place` - Gives the Acc of a Local.
    /// * `call`  - Gives the call, given the function, the inputs'
    ///             address and the C string literal naming the algorithm.
    /// * `d`     - The indentation level.
    ///
    /// # Returns
    ///
    /// Whether the check is one, and its statements are written.
    fn bound_sum(
        &mut self,
        c: &Check,
        place: Place<'_>,
        call: impl FnOnce(&str, &str, &str) -> String,
        d: usize,
    ) -> bool {
        let cx = self.cx;
        let Some(bc) = bound_check(c, cx.recs) else {
            return false;
        };
        let alg = cs(&bc.hook.name);
        let Some(b) = cx.bound_hook(Some(bc), place, "") else {
            return false;
        };
        self.line(&b.decl, d);
        self.line(&call(&b.func, &b.addr, &alg), d);

        true
    }

    /// Starts a transform's call of the runtime: for an algorithm with
    /// inputs, writes the declaration of this use's inputs, in a block of
    /// its own when asked, and names the runtime's `_ctx` function.
    ///
    /// # Arguments
    ///
    /// * `bound` - The use's inputs, as [`Cx::bound_hook`] gives them, or
    ///             `None` for an algorithm without inputs.
    /// * `first` - The call's arguments before the hook, such as `r`.
    /// * `hook`  - The hook's variable, for an algorithm without inputs.
    /// * `depth` - The indentation level of the call.
    /// * `block` - Whether the inputs are declared in a block of their
    ///             own, which [`CEmitter::close_bound`] ends.
    ///
    /// # Returns
    ///
    /// The call's suffix and its arguments up to the hook's, unclosed,
    /// such as `_ctx(r, f, &in` or `(r, hook`, and the indentation level
    /// of the call.
    fn open_bound(
        &mut self,
        bound: Option<Bound>,
        first: &str,
        hook: &str,
        depth: usize,
        block: bool,
    ) -> (String, usize) {
        let Some(b) = bound else {
            return (format!("({first}, {hook}"), depth);
        };
        let d = if block {
            self.line("{", depth);
            depth + 1
        } else {
            depth
        };
        self.line(&b.decl, d);
        (format!("_ctx({first}, {}, {}", b.func, b.addr), d)
    }

    /// Ends the block [`CEmitter::open_bound`] opened, if it opened one.
    ///
    /// # Arguments
    ///
    /// * `d`     - The indentation level it gave for the call.
    /// * `depth` - The indentation level it was given.
    fn close_bound(&mut self, d: usize, depth: usize) {
        if d != depth {
            self.line("}", depth);
        }
    }

    /// Writes the statements failing with XTCE_PK_BAD_CHECKSUM unless a
    /// check holds.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check: its field's Local, spec and region.
    /// * `depth` - The indentation level.
    fn verify(&mut self, c: &Check, depth: usize) {
        let cx = self.cx;
        let lc = cx.local(&c.local);
        let f = cs(&lc.name);
        // Only if the field is there, when it may be absent: `h<id>` says
        // whether it is.
        if guarded(c, cx.recs) {
            self.line(&format!("if (h{}) {{", lc.id), depth);
        } else {
            self.line("{", depth);
        }
        let d = depth + 1;
        let (start, end) = self.region(c, "r");
        self.line("uint64_t c;", d);
        let place = |l: &Shared<Local>| cx.read_acc(l);
        let call = |g: &str, a: &str, alg: &str| {
            format!(
                "XTCE_PK_TRY(xtce_pk_read_checksum_ctx(r, {g}, {a}, {start}, \
                 {end}, {f}, {alg}, &c));"
            )
        };
        if !self.bound_sum(c, &place, call, d) {
            self.line(
                &format!(
                    "{} xtce_pk_checksum_spec k = {};",
                    spec_decl(&c.spec),
                    checksum_spec(&c.spec, cx.p, cx.recs)
                ),
                d,
            );
            // Leaving the field out (check-span:exclude-field).
            let call = match self.skip(c, "r") {
                Some((p, n)) => format!(
                    "XTCE_PK_TRY(xtce_pk_read_checksum_skip(r, &k, {start}, \
                     {end}, {p}, {n}, {f}, &c));"
                ),
                None => format!(
                    "XTCE_PK_TRY(xtce_pk_read_checksum(r, &k, {start}, \
                     {end}, {f}, &c));"
                ),
            };
            self.line(&call, d);
        }
        let vt = lc.vt();
        if vt.wide() {
            // A wider field holds the value with zeros above it.
            self.line("uint64_t got = 0;", d);
            self.line(
                &format!(
                    "if (!xtce_u128_to_u64(v{}, &got) || c != got)",
                    lc.id
                ),
                d,
            );
        } else {
            let mask = checksum_mask(vt);
            self.line(
                &format!(
                    "if ((c & UINT64_C(0x{mask})) != (uint64_t)v{})",
                    lc.id
                ),
                d,
            );
        }
        self.line(
            &format!(
                "return xtce_pk_fail(r->err, XTCE_PK_BAD_CHECKSUM, {f}, NULL);"
            ),
            d + 1,
        );
        self.line("}", depth);
    }

    /// Writes the statement that computes a check and writes its value
    /// into its field, which was written as zeros, unless it is computed
    /// elsewhere: before a transform when it has a `stop`, and otherwise
    /// where the packet or its container ends.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check: its field's Local, spec and region.
    /// * `depth` - The indentation level.
    /// * `early` - Whether this is before the transform of its field.
    /// * `place` - Gives the Acc of a Local, for a custom checksum's
    ///             inputs.
    fn patch(
        &mut self,
        c: &Check,
        depth: usize,
        early: bool,
        place: Place<'_>,
    ) {
        let cx = self.cx;
        let lc = cx.local(&c.local);
        if !patched_at(c, early) {
            return;
        }
        let e = lc.vt().enc.bits();
        // Only if the field is there, when it may be absent: `l<id>` is
        // then SIZE_MAX until it is written.
        if guarded(c, cx.recs) {
            self.line(&format!("if (l{} != SIZE_MAX) {{", lc.id), depth);
        } else {
            self.line("{", depth);
        }
        let (start, end) = self.region(c, "w");
        let le = tf(super::common::le(lc.vt()));
        let name = cs(&lc.name);
        let call = |g: &str, a: &str, alg: &str| {
            format!(
                "XTCE_PK_TRY(xtce_pk_patch_checksum_ctx(w, {g}, {a}, {start}, \
                 {end}, l{}, {e}, {le}, {name}, {alg}));",
                lc.id
            )
        };

        if self.bound_sum(c, place, call, depth + 1) {
            self.line("}", depth);
            return;
        }
        self.line(
            &format!(
                "{} xtce_pk_checksum_spec k = {};",
                spec_decl(&c.spec),
                checksum_spec(&c.spec, cx.p, cx.recs)
            ),
            depth + 1,
        );
        let (start, end) = self.region(c, "w");
        // A field split into segments: each gets its bits of the value.
        for p in &c.parts {
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_patch_checksum_part(w, &k, {start}, \
                     {end}, m{}, {}, {}, {}, {}, {}));",
                    p.mark,
                    p.bits,
                    p.shift,
                    p.total,
                    tf(super::common::le(lc.vt())),
                    cs(&lc.name)
                ),
                depth + 1,
            );
        }
        if !c.parts.is_empty() {
            self.line("}", depth);
            return;
        }
        let le = tf(super::common::le(lc.vt()));
        // Leaving the field out (check-span:exclude-field).
        let call = match self.skip(c, "w") {
            Some((p, n)) => format!(
                "XTCE_PK_TRY(xtce_pk_patch_checksum_skip(w, &k, {start}, \
                 {end}, {p}, {n}, l{}, {e}, {le}, {}));",
                lc.id,
                cs(&lc.name)
            ),
            None => format!(
                "XTCE_PK_TRY(xtce_pk_patch_checksum(w, &k, {start}, {end}, \
                 l{}, {e}, {le}, {}));",
                lc.id,
                cs(&lc.name)
            ),
        };
        self.line(&call, depth + 1);
        self.line("}", depth);
    }

    /// Writes the statement writing a late check's value (see model.Check)
    /// into its transformed data, which it transforms again.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check: its field's Local, spec, region and data.
    /// * `depth` - The indentation level.
    fn late_patch(&mut self, c: &Check, depth: usize) {
        let cx = self.cx;
        let lc = cx.local(&c.local);
        let late = c.late.expect("a late check").get(cx.recs);
        let t = late.start;
        // Only if the field is there, when it may be absent: `l<id>` is
        // then SIZE_MAX until it is written.
        if guarded(c, cx.recs) {
            self.line(&format!("if (l{} != SIZE_MAX) {{", lc.id), depth);
        } else {
            self.line("{", depth);
        }
        self.line(
            &format!(
                "{} xtce_pk_checksum_spec k = {};",
                spec_decl(&c.spec),
                checksum_spec(&c.spec, cx.p, cx.recs)
            ),
            depth + 1,
        );
        let (start, end) = self.region(c, "w");
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_patch_transformed_checksum(w, &k, \
                 {start}, {end}, p{t}, n{t}, l{} - t{t}, {}, {}, t{t}, {}, {}, \
                 {}, {}));",
                lc.id,
                lc.vt().enc.bits(),
                tf(super::common::le(lc.vt())),
                cx.transform_hook(late.encode.as_ref()),
                py_opt(late.raw),
                late.out_cap,
                cs(&lc.name)
            ),
            depth + 1,
        );
        self.line("}", depth);
    }

    /// Gives the start and end of the bits a check covers.
    ///
    /// # Arguments
    ///
    /// * `c`  - The check.
    /// * `rw` - `r` for the reader, whose `p<id>` holds the position of the
    ///          check's field, or `w` for the writer, whose `l<id>` does.
    ///
    /// # Returns
    ///
    /// The C expressions for the start and end, in bits.
    fn region(&self, c: &Check, rw: &str) -> (String, String) {
        let id = self.cx.local(&c.local).id;
        let (start, end) = region(&CRegion, c, id, rw);
        (format!("({start})"), end)
    }

    /// Gives the bits a check leaves out of those it covers: its field's,
    /// when it is `exclude` (`--resolve-open check-span:exclude-field`).
    ///
    /// # Arguments
    ///
    /// * `c`  - The check.
    /// * `rw` - `r` for the reader or `w` for the writer, as
    ///          [`CEmitter::region`] takes it.
    ///
    /// # Returns
    ///
    /// The C expression for the field's position and its size in bits,
    /// or `None` when no bits are left out.
    fn skip(&self, c: &Check, rw: &str) -> Option<(String, i64)> {
        let lc = self.cx.local(&c.local);
        let p = region_skip(&CRegion, c, lc.id, rw).2?;
        Some((format!("({p})"), lc.vt().enc.bits()))
    }

    /// Writes the statements that put the part of an argument a packet
    /// holds, decoded into `v<id>`, into the field holding the whole
    /// argument (see [`tcsxtce_parse::model::WholeArgument`]): the
    /// elements the packet doesn't hold are those the field starts with,
    /// or zero where the argument has no starting value. An optional
    /// field is set only when it is present.
    ///
    /// # Arguments
    ///
    /// * `l`     - The value: the part.
    /// * `w`     - The whole argument.
    /// * `x`     - The C expression of the field.
    /// * `depth` - The indentation level.
    fn scatter(&mut self, l: &Local, w: &WholeArgument, x: &str, depth: usize) {
        let id = l.id;
        let mut sets = Vec::new();
        self.cx
            .initial(&w.vtype, w.initial.as_ref(), x, false, &mut sets);
        let open = if l.optional {
            format!("if (h{id}) {{")
        } else {
            "{".into()
        };
        self.line(&open, depth);
        let d = depth + 1;
        let at = at_list(w);
        self.line(&format!("static const size_t at[] = {{{at}}};"), d);
        self.line(&format!("memset(&{x}, 0, sizeof {x});"), d);
        for st in &sets {
            self.line(st, d);
        }
        self.line(&format!("{x}.len = {};", w.count()), d);
        self.line(
            &format!("for (size_t k = 0; k < {}; k++) {{", w.at.len()),
            d,
        );
        self.line(&format!("{x}.data[at[k]] = v{id}.data[k];"), d + 1);
        self.line("}", d);
        self.line("}", depth);
    }

    /// Writes the statements storing the decoded values in a packet's
    /// struct.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `out`   - The C expression for the pointer to the struct.
    /// * `depth` - The indentation level.
    fn construct(&mut self, n: &Node, out: &str, depth: usize) {
        for (name, lc) in &n.fields {
            let l = self.cx.local(lc);
            if l.optional {
                self.line(&format!("{out}->has_{name} = h{};", l.id), depth);
            }
            match &l.whole {
                Some(w) => {
                    let x = format!("{out}->{name}");
                    self.scatter(l, w, &x, depth);
                }
                None => {
                    self.line(&format!("{out}->{name} = v{};", l.id), depth)
                }
            }
        }
        let raws = record_raws(n, self.cx.recs);
        if !raws.is_empty() {
            let rn = raws_field(n);
            self.line(&format!("{out}->has_{rn} = true;"), depth);
            for r in &raws {
                self.line(
                    &format!("{out}->{rn}.{} = {};", r.field, r.var),
                    depth,
                );
            }
        }
    }

    /// Copies the raw values that some criteria of a packet's struct read
    /// into the locals criteria read them from, returning XTCE_PK_ABSENT
    /// from the function when the struct has none.
    ///
    /// # Arguments
    ///
    /// * `raws`  - Those read.
    /// * `name`  - The name of the struct's field holding them.
    /// * `depth` - The indentation level.
    fn bind_raws(&mut self, raws: &[&RecordRaw], name: &str, depth: usize) {
        if raws.is_empty() {
            return;
        }
        self.line(&format!("if (!p->has_{name}) {{"), depth);
        self.line("return XTCE_PK_ABSENT;", depth + 1);
        self.line("}", depth);
        for r in raws {
            self.line(
                &format!(
                    "{} {} = p->{name}.{};",
                    self.cx.ctype(&r.vt),
                    r.var,
                    r.field
                ),
                depth,
            );
        }
    }

    /// Declares the locals that algorithms read some kept raw values from,
    /// each zero when the packet's struct keeps none, as it doesn't for a
    /// packet the program builds.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `paths` - The values and steps whose raw values are read.
    /// * `depth` - The indentation level.
    fn declare_kept(
        &mut self,
        n: &Node,
        paths: &[(Shared<Local>, Vec<PathStep>)],
        depth: usize,
    ) {
        let raws = record_raws(n, self.cx.recs);
        let rn = raws_field(n);
        for r in raws_read(&raws, paths) {
            self.line(
                &format!(
                    "{} {} = p->has_{rn} ? p->{rn}.{} : 0;",
                    self.cx.ctype(&r.vt),
                    r.var,
                    r.field
                ),
                depth,
            );
        }
    }

    /// Declares the reader `r` of a decoding function's `data`, `len`
    /// bytes long, which fails with `err`.
    fn reader(&mut self) {
        self.line(
            "xtce_pk_reader r_ = xtce_pk_reader_init(data, len, err);",
            1,
        );
        self.line("xtce_pk_reader* r = &r_;", 1);
        self.line("(void)r;", 1);
        if check_unused(self.cx.m) {
            self.line("xtce_pk_read_set_check_unused(r, true);", 1);
        }
    }

    /// Writes the statements failing with XTCE_PK_MISMATCH unless a
    /// criterion holds.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion.
    /// * `key`   - The container whose it is, for the error.
    /// * `place` - Gives the Acc of a Local.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    fn mismatch(&mut self, c: &Term, key: &str, place: Place<'_>, err: &str) {
        let recs = self.cx.recs;
        let cond = format!("!({})", self.cx.term(c, place));
        self.checked_if(&cond, err, 1, true);
        self.line(
            &format!(
                "return xtce_pk_fail({err}, XTCE_PK_MISMATCH, {}, {});",
                cs(key),
                cs(&c.text(recs))
            ),
            2,
        );
        self.line("}", 1);
    }

    /// Writes the definitions of a packet's functions: _decode,
    /// _decode_prefix, _encode_into, _encode, _batch_add, _batch_next,
    /// _describe, _algorithms, _alarms and _monitor.
    ///
    /// # Arguments
    ///
    /// * `ns` - The concrete container or meta-command.
    fn define(&mut self, ns: &Shared<Node>) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let t = format!("{}{}", cx.p, n.ident);
        let with = !table_reads(cx.m, ns, false).is_empty();
        self.decode(&t, with);
        self.decode_prefix_open(&t, with);
        self.reader();
        self.need_hooks(&n.hooks, "err", 1);
        self.line("(void)out;", 1);
        self.given_bindings(ns, &n.key, 1);
        let read_acc = |lc: &Shared<Local>| cx.read_acc(lc);
        let chain = ns.chain(recs);
        // Criteria on checksum fields once the checks are verified.
        let mut checked = Vec::new();
        for node in &chain {
            let node = node.get(recs);
            // Criteria on its own entries once they are read.
            if node.criteria_after {
                self.read_items(&node.items, 1, &node.key, false);
            }
            for c in &node.criteria {
                if c.reads_check(recs) {
                    checked.push((c, &node.key));
                    continue;
                }
                self.element_guards(&c.paths(recs), &read_acc, "r->err", 1);
                self.mismatch(c, &node.key, &read_acc, "err");
            }
            if !node.criteria_after {
                self.read_items(&node.items, 1, &node.key, false);
            }
        }
        self.read_items(&n.own_items, 1, &n.key, false);
        for c in &n.own_criteria {
            self.element_guards(&c.paths(recs), &read_acc, "r->err", 1);
            self.mismatch(c, &n.key, &read_acc, "err");
        }
        self.finish(ns, 1);
        for (c, key) in checked {
            self.element_guards(&c.paths(recs), &read_acc, "r->err", 1);
            self.mismatch(c, key, &read_acc, "err");
        }
        for r in late_requires(ns, recs) {
            self.require(&r, &read_acc, "r->err", 1);
        }
        self.construct(n, "out", 1);
        self.used(n, 1);
        self.line("return 0;", 1);
        self.line("}", 0);
        self.encode_into_open(&t, with);
        self.line("(void)p;", 1);
        self.line("(void)w;", 1);
        let body = self.out.len();
        for l in kept_raws(ns, recs) {
            self.declare_raw(l, 1);
        }
        self.need_hooks(&n.hooks, "w->err", 1);
        self.declare_fixed(n, 1);
        let names = field_accs(cx, n);
        for (lc, (c, d)) in &n.derived.0 {
            // Sizes and counts come from the lengths of what they size,
            // in z<id>: s<id> holds a value's segments' bits.
            let l = cx.local(lc);
            let s = format!("z{}", l.id);
            let f = cs(&l.name);
            let cname = cs(&cx.local(c).name);
            let sized = &names[c].expr;
            self.line(&format!("int64_t {s};"), 1);
            if d.positive {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_positive({sized}.len, {cname}, \
                         w->err));"
                    ),
                    1,
                );
            }
            let args = format!(
                "{sized}.len, {}, {cname}, w->err, &{s}",
                size_args(Lang::C, d)
            );
            self.line(&format!("XTCE_PK_TRY(xtce_pk_size_source({args}));"), 1);
            let (lo, hi) = field_range(l.vt());
            let mut checks = Vec::new();
            if lo > BigInt::from(i64::MIN) {
                checks.push(format!("{s} < {}", slit(&lo)));
            }
            if hi < BigInt::from(i64::MAX) {
                checks.push(format!("{s} > {}", slit(&hi)));
            }
            if !checks.is_empty() {
                self.line(
                    &format!(
                        "if ({}) return xtce_pk_fail(w->err, \
                         XTCE_PK_OUT_OF_RANGE, {f}, NULL);",
                        checks.join(" || ")
                    ),
                    1,
                );
            }
            let ct = cx.ctype(l.vt());
            self.line(&format!("{ct} d{} = ({ct}){s};", l.id), 1);
        }
        let place = |lc: &Shared<Local>| cx.place(n, lc, &names);
        // An element of an array sized when it is sent that an assignment
        // gives a value must be there before a criterion reads it
        // (undefined 175).
        for (lc, at) in &n.assigned_elements {
            if let Some(acc) = names.get(lc) {
                self.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_assigned_element({}.len, {at}, \
                         {}, w->err));",
                        acc.expr,
                        cs(&cx.local(lc).name)
                    ),
                    1,
                );
            }
        }
        // The packet's own criteria, assignments a derived command
        // replaces, read a field only where the assignment leaves part of
        // an argument to the program.
        let all = || {
            chain
                .iter()
                .map(|node| {
                    let node = node.get(recs);
                    (&node.criteria, node.key.as_str())
                })
                .chain(std::iter::once((&n.own_criteria, n.key.as_str())))
        };
        for (criteria, _) in all() {
            // Those on checksum fields are guarded once the checks are
            // written.
            for c in criteria {
                if !c.reads_check(recs) {
                    self.element_guards(&c.paths(recs), &place, "w->err", 1);
                }
            }
        }
        let mut guards: Vec<((String, i64), String)> = Vec::new();
        for node in &chain {
            for c in &node.get(recs).criteria {
                for (lc, prefix, count) in c.indexes(recs) {
                    if let Some(acc) = names.get(&lc) {
                        let key = (access(&acc.expr, &prefix), count);
                        let name = cx.local(&lc).name.clone();
                        match guards.iter_mut().find(|g| g.0 == key) {
                            Some(g) => g.1 = name,
                            None => guards.push((key, name)),
                        }
                    }
                }
            }
        }
        for ((x, count), name) in &guards {
            // Criteria are checked before the arrays they index are
            // written.
            self.line(
                &format!(
                    "if ({x}.len != {count}) return xtce_pk_fail(w->err, \
                     XTCE_PK_BAD_SIZE, {}, NULL);",
                    cs(name)
                ),
                1,
            );
        }
        // Criteria on raw values once the values are written, and on
        // checksum fields once the checks are.
        let mut after = Vec::new();
        let mut checked = Vec::new();
        for (criteria, key) in all() {
            for c in criteria {
                if c.reads_check(recs) {
                    checked.push((c.clone(), key));
                    continue;
                }
                if !c.locals(recs).iter().any(|lc| names.contains_key(lc)) {
                    continue;
                }
                if c.checked_after(recs) {
                    after.push((c, key));
                } else {
                    self.mismatch(c, key, &place, "w->err");
                }
            }
        }
        for node in &chain {
            let node = node.get(recs);
            self.write_items(n, &node.items, 1, &node.key, &names);
        }
        self.write_items(n, &n.own_items, 1, &n.key, &names);
        for (c, key) in after {
            self.mismatch(c, key, &place, "w->err");
        }
        // Late checks first: transforming their data again changes what
        // the others cover.
        for c in &n.checks {
            let c = c.get(recs);
            if c.late.is_some() {
                self.late_patch(c, 1);
            }
        }
        for c in &n.checks {
            self.patch(c.get(recs), 1, false, &place);
        }
        self.after_checks(ns, &checked, &place);
        self.line("return 0;", 1);
        if let Some(c) = n.encode_missing {
            // A checksum field an algorithm takes as an input has no value
            // until the packet is written (--resolve-open
            // checksum-input:received): encoding fails with
            // XTCE_PK_MISSING, naming it, in place of the body.
            self.out.truncate(body);
            self.line(
                &format!(
                    "return xtce_pk_fail(w->err, XTCE_PK_MISSING, {}, NULL);",
                    cs(&cx.local(&c).name)
                ),
                1,
            );
        }
        self.line("}", 0);
        self.with_wrappers(&t, with);
        self.encode(&t, with);
        self.commit_node(&t, n);
        self.batch(&t, &n.key);
        self.blank();
        self.line(
            &format!(
                "static inline size_t {t}_describe(const {t}* p, char* buf, \
                 size_t cap) {{"
            ),
            0,
        );
        self.line("xtce_pk_text t_ = xtce_pk_text_init(buf, cap);", 1);
        self.line("xtce_pk_text* t = &t_;", 1);
        self.line("(void)p;", 1);
        self.line(
            &format!(
                "xtce_pk_text_puts(t, {});",
                cs(&format!("{}{{", n.ident))
            ),
            1,
        );
        for (i, (name, lc)) in n.fields.iter().enumerate() {
            let sep = if i > 0 { ", " } else { "" };
            self.line(
                &format!(
                    "xtce_pk_text_puts(t, {});",
                    cs(&format!("{sep}{name}="))
                ),
                1,
            );
            let l = cx.local(lc);
            if l.optional {
                self.line(&format!("if (p->has_{name}) {{"), 1);
                self.describe_value(l.field_vt(), &format!("p->{name}"), 2);
                self.line("} else {", 1);
                self.line("xtce_pk_text_puts(t, \"none\");", 2);
                self.line("}", 1);
            } else {
                self.describe_value(l.field_vt(), &format!("p->{name}"), 1);
            }
        }
        self.line("xtce_pk_text_putc(t, '}');", 1);
        self.line("return t->len;", 1);
        self.line("}", 0);
        self.blank();
        self.line(
            &format!("static inline void {t}_scan(xtce_pk_scan* s, {t}* p) {{"),
            0,
        );
        self.line("(void)p;", 1);
        self.line(
            &format!(
                "xtce_pk_scan_lit(s, {}, NULL);",
                cs(&format!("{}{{", n.ident))
            ),
            1,
        );
        for (i, (name, lc)) in n.fields.iter().enumerate() {
            let sep = if i > 0 { ", " } else { "" };
            self.line(
                &format!(
                    "xtce_pk_scan_lit(s, {}, {});",
                    cs(&format!("{sep}{name}=")),
                    cs(name)
                ),
                1,
            );
            let l = cx.local(lc);
            if l.optional {
                self.line("if (!xtce_pk_scan_none(s)) {", 1);
                self.line(&format!("p->has_{name} = true;"), 2);
                self.scan_value(l.field_vt(), &format!("p->{name}"), name, 2);
                self.line("}", 1);
            } else {
                self.scan_value(l.field_vt(), &format!("p->{name}"), name, 1);
            }
        }
        self.line("xtce_pk_scan_lit(s, \"}\", NULL);", 1);
        self.line("}", 0);
        self.alarms(n, &t);
    }

    /// Writes the statements that make the double an algorithm gave, in
    /// an output whose `present` and `value` are set, what the output
    /// becomes, as `--resolve-open algorithm-output` says.
    ///
    /// # Arguments
    ///
    /// * `alg`   - The algorithm's output.
    /// * `i`     - Its place in `out`.
    /// * `depth` - The indentation level.
    fn derive(&mut self, alg: &Algorithm, i: usize, depth: usize) {
        let mode = |r: &tcsxtce_parse::packet::Rounding| {
            rounding_name(Rounding::of(*r))
        };
        match &alg.form {
            OutForm::Double => {
                self.line(&format!("xtce_pk_output_float(&out[{i}]);"), depth)
            }
            OutForm::Int { lo, hi, rounding } => self.line(
                &format!(
                    "xtce_pk_output_int(&out[{i}], {}, {}, {});",
                    flt(Lang::C, *lo),
                    flt(Lang::C, *hi),
                    mode(rounding)
                ),
                depth,
            ),
            OutForm::Enum { labels, rounding } => {
                self.line("{", depth);
                self.line("static const xtce_pk_label labels[] = {", depth + 1);
                for l in labels {
                    self.line(
                        &format!(
                            "{{{}, {}, {}}},",
                            islit(l.value),
                            islit(l.max_value),
                            cs(&l.label)
                        ),
                        depth + 2,
                    );
                }
                if labels.is_empty() {
                    // C has no empty array: a label that holds no value.
                    self.line("{1, 0, NULL},", depth + 2);
                }
                self.line("};", depth + 1);
                self.line(
                    &format!(
                        "xtce_pk_output_enum(&out[{i}], {}, labels, {});",
                        mode(rounding),
                        labels.len().max(1)
                    ),
                    depth + 1,
                );
                self.line("}", depth);
            }
            OutForm::Bool => {
                self.line(&format!("xtce_pk_output_bool(&out[{i}]);"), depth)
            }
        }
    }

    /// Writes `<t>_math<i>`, which computes a MathAlgorithm's double one
    /// operation at a time, as [`CEmitter::math_steps`] does, failing with
    /// `XTCE_PK_UNDEFINED` where one is undefined (undefined 47).
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet, whose kept values the function declares.
    /// * `t`     - The packet's C type.
    /// * `i`     - The output's place in `out`.
    /// * `alg`   - The algorithm's output.
    /// * `expr`  - Its expression.
    /// * `place` - Gives the Acc of a Local the expression uses.
    fn output_math(
        &mut self,
        n: &Node,
        t: &str,
        i: usize,
        alg: &Algorithm,
        expr: &Expr,
        place: Place<'_>,
    ) {
        self.blank();
        self.doc(
            &format!(
                "Computes the MathAlgorithm {}'s value from a packet, one \
                 operation at a time.",
                alg.name
            ),
            &[("p", "The packet."), ("y", "Receives the value.")],
            Some(
                "0, or XTCE_PK_UNDEFINED if an operation is one XTCE leaves \
                 undefined, such as / by 0, which makes the output fail \
                 (undefined 47).",
            ),
        );
        self.line(
            &format!(
                "static inline int {t}_math{i}(const {t}* p, double* y) {{"
            ),
            0,
        );
        self.line("(void)p;", 1);
        let mut paths = Vec::new();
        expr_raw_paths(expr, self.cx.recs, &mut paths);
        self.declare_kept(n, &paths, 1);
        let f = cs(&alg.name);
        let e = self.math_steps(expr, "0.0", (&f, "NULL"), place, 1, &mut 0);
        self.line(&format!("*y = {e};"), 1);
        self.line("return 0;", 1);
        self.line("}", 0);
    }

    /// Writes the statements computing a MathOperation's tree one
    /// operation at a time, each through `xtce_pk_math_defined` (or
    /// `xtce_pk_correctly_rounded_defined`) into a double of its own,
    /// returning from the function with `XTCE_PK_UNDEFINED` where one is
    /// undefined, as `--resolve-open undefined-arithmetic:runtime-error`
    /// asks (undefined 47).
    ///
    /// # Arguments
    ///
    /// * `e`     - The tree.
    /// * `x`     - The expression for the value being calibrated, which
    ///             `Raw` stands for.
    /// * `fe`    - The C string literal naming the field or algorithm, and
    ///             the `xtce_pk_error*` to fill in, for the error.
    /// * `place` - Gives the Acc of a Local the tree uses.
    /// * `depth` - The statements' indentation level.
    /// * `n`     - The number of doubles written so far in this block,
    ///             named `m0`, `m1` and so on.
    ///
    /// # Returns
    ///
    /// The expression for the tree's value.
    fn math_steps(
        &mut self,
        e: &Expr,
        x: &str,
        fe: (&str, &str),
        place: Place<'_>,
        depth: usize,
        n: &mut usize,
    ) -> String {
        let Expr::Op(op, a) = e else {
            return self.cx.math_expr(e, x, fe.0, place);
        };
        let args: Vec<String> = a
            .iter()
            .map(|a| self.math_steps(a, x, fe, place, depth, n))
            .collect();
        let b = args.get(1).map_or("0.0", String::as_str);
        let m = format!("m{n}");
        *n += 1;
        let g = if super::common::op_rounds_correctly(self.cx.m, op) {
            "correctly_rounded_defined"
        } else {
            "math_defined"
        };
        let (f, err) = fe;
        self.line(&format!("double {m};"), depth);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_{g}({}, {}, {b}, {f}, {err}, &{m}));",
                super::common::c_op(op),
                args[0]
            ),
            depth,
        );
        m
    }

    /// Writes the function calibrating the double an algorithm gave,
    /// under `--resolve-open algorithm-output-value:raw` (undefined 100),
    /// which takes it as its output parameter's raw value: `<t>_output<i>`,
    /// which sets `*y` to the engineering value of `x`, and returns 0, or
    /// the XTCE_PK_* code of why the calibrator gives none.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet, whose kept values the function declares.
    /// * `t`     - The packet's C type.
    /// * `i`     - The output's place in `out`.
    /// * `alg`   - The algorithm's output.
    /// * `cal`   - Its output parameter type's calibrator, bound.
    /// * `place` - Gives the Acc of a Local the calibrator uses.
    fn output_cal(
        &mut self,
        n: &Node,
        t: &str,
        i: usize,
        alg: &Algorithm,
        cal: &Calibrator,
        place: Place<'_>,
    ) {
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_output{i}(const {t}* p, double x, \
                 double* y) {{"
            ),
            0,
        );
        self.line("xtce_pk_error e_ = XTCE_PK_ZERO;", 1);
        self.line("xtce_pk_error* err = &e_;", 1);
        self.line("(void)p;", 1);
        self.line("(void)err;", 1);
        let mut paths = Vec::new();
        cal_raw_paths(cal, self.cx.recs, &mut paths);
        self.declare_kept(n, &paths, 1);
        let f = cs(&alg.name);
        self.apply_cal(Some(cal), "x", "*y", &f, 1, place, "err");
        self.line("return 0;", 1);
        self.line("}", 0);
    }

    /// Writes the statements that make the double an algorithm gave, in
    /// an output whose `present` and `value` are set, what the output
    /// becomes: through `<t>_output<i>` first where it is calibrated
    /// under `--resolve-open algorithm-output-value:raw`, and then as
    /// [`CEmitter::derive`] does.
    ///
    /// # Arguments
    ///
    /// * `t`   - The packet's C type.
    /// * `alg` - The algorithm's output.
    /// * `i`   - Its place in `out`.
    fn derive_output(&mut self, t: &str, alg: &Algorithm, i: usize) {
        if alg.cal.is_none() {
            self.derive(alg, i, 1);
            return;
        }
        let form = output_form(alg);
        if self.cx.undefined_fails() {
            // The calibrator fails with XTCE_PK_UNDEFINED where an
            // operation of its is undefined (undefined 47).
            self.line(&format!("int c{i} = out[{i}].present ?"), 1);
            self.line(
                &format!(
                    "{t}_output{i}(p, out[{i}].value, &out[{i}].value) : 0;"
                ),
                3,
            );
            self.line(&format!("if (c{i} == XTCE_PK_UNDEFINED) {{"), 1);
            self.line(
                &format!("xtce_pk_output_undefined(&out[{i}], {form});"),
                2,
            );
            self.line(&format!("}} else if (c{i} != 0) {{"), 1);
            self.line(
                &format!("xtce_pk_output_uncalibrated(&out[{i}], {form});"),
                2,
            );
            self.line("} else {", 1);
            self.derive(alg, i, 2);
            self.line("}", 1);
            return;
        }
        self.line(&format!("if (out[{i}].present &&"), 1);
        self.line(
            &format!(
                "{t}_output{i}(p, out[{i}].value, &out[{i}].value) != 0) {{"
            ),
            3,
        );
        self.line(
            &format!("xtce_pk_output_uncalibrated(&out[{i}], {form});"),
            2,
        );
        self.line("} else {", 1);
        self.derive(alg, i, 2);
        self.line("}", 1);
    }

    /// Writes the definitions of a packet's _algorithms, _alarms and
    /// _monitor functions.
    ///
    /// # Arguments
    ///
    /// * `n` - The concrete container or meta-command.
    /// * `t` - Its C type.
    fn alarms(&mut self, n: &'m Node, t: &str) {
        let cx = self.cx;
        let recs = cx.recs;
        let names = field_accs(cx, n);
        let place = |lc: &Shared<Local>| cx.place(n, lc, &names);
        // Under validity-effect:withhold (undefined 119) the algorithms,
        // the alarms and the other fields' ValidityConditions read a field
        // its condition withholds as absent.
        let hx = cx.holding(withholds(n, recs), None);
        let invalid =
            |f: &str| format!("({t}_valid_{f}(p, &hook_failed_) == 0)");
        let hplace =
            |lc: &Shared<Local>| post_place(&hx, n, &place, lc, &invalid);
        // Under withheld-input:skip an algorithm given a withheld value
        // doesn't run, and so reads the others as they are.
        let (ax, aplace): (Cx<'_>, Place<'_>) = if n.skip_withheld {
            (cx, &place)
        } else {
            (hx, &hplace)
        };
        if hx.held {
            // The algorithms and alarms call the functions evaluating the
            // ValidityConditions, which are written after them.
            for (name, _, _) in &n.validity {
                self.line(
                    &format!(
                        "static inline int {t}_valid_{name}(const {t}* p, \
                         const char** failed);"
                    ),
                    0,
                );
            }
        }
        for (i, alg) in n.algorithms.iter().enumerate() {
            if let Some(cal) = &alg.cal {
                self.output_cal(n, t, i, alg, cal, &place);
            }
            if let (true, None, Some(e)) =
                (cx.undefined_fails(), &alg.hook, &alg.expr)
            {
                self.output_math(n, t, i, alg, e, aplace);
            }
        }
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_algorithms(const {t}* p, \
                 xtce_pk_output* out, size_t* n, xtce_pk_error* err) {{"
            ),
            0,
        );
        self.line("(void)p;", 1);
        self.line("(void)out;", 1);
        self.line("(void)err;", 1);
        // Nothing is stored until every output is worked out: a
        // ValidityCondition that can't be evaluated returns first.
        self.line("*n = 0;", 1);
        // The raw values read here: a custom algorithm's inputs', and a
        // MathAlgorithm's operands' where <t>_math<i> doesn't compute it.
        let mut paths = Vec::new();
        for alg in &n.algorithms {
            input_raw_paths(&alg.inputs, &mut paths);
            match &alg.expr {
                Some(e) if !cx.undefined_fails() => {
                    expr_raw_paths(e, recs, &mut paths)
                }
                _ => {}
            }
        }
        self.declare_kept(n, &paths, 1);
        let rn = raws_field(n);
        for (i, alg) in n.algorithms.iter().enumerate() {
            self.line(&format!("out[{i}].name = {};", cs(&alg.name)), 1);
            let mut skip: Vec<String> = skipped_by(n, alg, recs)
                .iter()
                .map(|f| format!("!{}", invalid(f)))
                .collect();
            // A packet the program builds keeps no raw values, and an
            // algorithm reading one is then absent.
            let mut read = Vec::new();
            alg.raw_paths(recs, &mut read);
            if !read.is_empty() {
                skip.push(format!("p->has_{rn}"));
            }
            if let Some(h) = &alg.hook {
                let f = cx.hook(h);
                let f = if skip.is_empty() {
                    f
                } else {
                    format!("{} && {f}", skip.join(" && "))
                };
                self.line("{", 1);
                self.line(&format!("double o[{}];", h.get(recs).outputs), 2);
                let present = format!(
                    "out[{i}].present = {f} && {};",
                    ax.hook_call(h, &alg.inputs, aplace, Some("o"))
                );
                self.line(&present, 2);
                self.criteria_try(&present, "err", 2);
                self.line(
                    &format!(
                        "out[{i}].value = out[{i}].present ? o[{}] : 0.0;",
                        alg.index
                    ),
                    2,
                );
                self.line("}", 1);
                self.derive_output(t, alg, i);
                continue;
            }
            let expr = alg.expr.as_ref().expect("a MathAlgorithm's expression");
            let mut present = skip;
            present.extend(
                inputs(expr, recs)
                    .iter()
                    .filter_map(|lc| aplace(lc).present),
            );
            let all = if present.is_empty() {
                "true".to_string()
            } else {
                present.join(" && ")
            };
            self.line(&format!("out[{i}].present = {all};"), 1);
            self.criteria_try(&all, "err", 1);
            if cx.undefined_fails() {
                // <t>_math<i> fails where an operation is undefined, which
                // fails the output (undefined 47).
                self.line(&format!("int u{i} = 0;"), 1);
                self.line(&format!("out[{i}].value = 0.0;"), 1);
                self.line(&format!("if (out[{i}].present)"), 1);
                self.line(
                    &format!("u{i} = {t}_math{i}(p, &out[{i}].value);"),
                    2,
                );
                self.line(
                    &format!(
                        "out[{i}].present = out[{i}].present && u{i} == 0;"
                    ),
                    1,
                );
                self.derive_output(t, alg, i);
                self.line(&format!("if (u{i} != 0)"), 1);
                self.line(
                    &format!(
                        "xtce_pk_output_undefined(&out[{i}], {});",
                        output_form(alg)
                    ),
                    2,
                );
                continue;
            }
            let value = ax.math_expr(expr, "x", &cs(&alg.name), aplace);
            if present.is_empty() {
                self.line(&format!("out[{i}].value = {value};"), 1);
            } else {
                self.line(
                    &format!(
                        "out[{i}].value = out[{i}].present ? {value} : 0.0;"
                    ),
                    1,
                );
            }
            self.derive_output(t, alg, i);
        }
        self.line(&format!("*n = {};", n.algorithms.len()), 1);
        self.line("return XTCE_PK_OK;", 1);
        self.line("}", 0);
        self.cx = hx;
        self.validity(n, t, &place);
        let raws = record_raws(n, cx.recs);
        let rn = raws_field(n);
        for a in &n.alarms {
            let mut paths = Vec::new();
            a.raw_paths(cx.recs, &mut paths);
            let read = raws_read(&raws, &paths);
            let kept = (&read[..], rn.as_str());
            // A value's alarm reads the value itself as it is, which its
            // own ValidityCondition mutes rather than withholds, as the
            // run-time codec reads it.
            let sx = hx.holding(hx.held, Some(a.local));
            let splace =
                |lc: &Shared<Local>| post_place(&sx, n, &place, lc, &invalid);
            self.cx = sx;
            self.site_level(t, a, &splace, false, kept);
            self.site_walk(n, t, a, &splace, false);
            if site_state(cx.m, a).is_some() {
                self.site_level(t, a, &splace, true, kept);
                self.site_walk(n, t, a, &splace, true);
            }
        }
        self.cx = cx;
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_alarms(const {t}* p, \
                 xtce_pk_alarm* out, size_t* n, xtce_pk_error* err) {{"
            ),
            0,
        );
        self.line("(void)p;", 1);
        self.line("(void)out;", 1);
        self.line("(void)err;", 1);
        self.line("*n = 0;", 1);
        self.site_calls(t, n, false);
        self.line("}", 0);
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_monitor(const {t}* p, \
                 {}AlarmMonitor* m, double t, xtce_pk_alarm* out, size_t* n, \
                 xtce_pk_error* err) {{",
                cx.p
            ),
            0,
        );
        self.line("(void)p;", 1);
        self.line("(void)out;", 1);
        self.line("(void)m;", 1);
        self.line("(void)t;", 1);
        self.line("(void)err;", 1);
        self.line("*n = 0;", 1);
        self.site_calls(t, n, true);
        self.line("}", 0);
    }

    /// Writes the statements of a packet's `_alarms` or `_monitor` that
    /// store each value's alarms and return: a value that can't be judged
    /// doesn't stop the others, and the first error is kept in `err` and
    /// returned once all are judged.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `n`    - The packet.
    /// * `live` - Whether it is `_monitor`, which counts earlier samples
    ///            where an alarm depends on them.
    fn site_calls(&mut self, t: &str, n: &Node, live: bool) {
        if n.alarms.is_empty() {
            self.line("return XTCE_PK_OK;", 1);
            return;
        }
        self.line("int rc = XTCE_PK_OK;", 1);
        for a in &n.alarms {
            let call = if live && site_state(self.cx.m, a).is_some() {
                format!("{t}_monitor_{}(p, m, t, out, n,", a.name)
            } else {
                format!("{t}_alarm_{}(p, out, n,", a.name)
            };
            self.line(
                &format!(
                    "int rc_{} = {call} rc == XTCE_PK_OK ? err : NULL);",
                    a.name
                ),
                1,
            );
            self.line(&format!("if (rc == XTCE_PK_OK) rc = rc_{};", a.name), 1);
        }
        self.line("return rc;", 1);
    }

    /// Writes the function that stores the alarms of one value with an
    /// alarm in `out`: `_alarm_<site>`, or `_monitor_<site>`, which counts
    /// earlier samples.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `t`     - Its C type.
    /// * `a`     - The value.
    /// * `place` - Gives the Acc of a Local.
    /// * `live`  - Whether to write `_monitor_<site>`.
    fn site_walk(
        &mut self,
        n: &Node,
        t: &str,
        a: &AlarmSite,
        place: Place<'_>,
        live: bool,
    ) {
        let cx = self.cx;
        let l = cx.local(&a.local);
        self.blank();
        let summary = format!(
            "Stores the alarm of {} ({}) in `out`{}.",
            a.pattern,
            l.key,
            if live {
                ", counting the earlier samples that `m` keeps and \
                 recording this one there"
            } else {
                ""
            }
        );
        let mut params = vec![("p", "The packet.")];
        if live {
            params.push((
                "m",
                "The state of the alarms that depend on earlier samples, \
                 which it reads and updates.",
            ));
            params.push(("t", "This sample's time, in seconds."));
        }
        params.push(("out", "The alarms."));
        params.push((
            "np",
            "How many `out` holds already; receives how many it holds after \
             them.",
        ));
        params.push(("err", "Receives the error, if any; may be NULL."));
        if live {
            self.doc(&summary, &params, Some(MONITOR_C_RETURNS));
            self.line(
                &format!(
                    "static inline int {t}_monitor_{}(const {t}* p, \
                     {}AlarmMonitor* m, double t, xtce_pk_alarm* out, \
                     size_t* np, xtce_pk_error* err) {{",
                    a.name, cx.p
                ),
                0,
            );
        } else {
            self.doc(&summary, &params, Some(ALARMS_C_RETURNS));
            self.line(
                &format!(
                    "static inline int {t}_alarm_{}(const {t}* p, \
                     xtce_pk_alarm* out, size_t* np, xtce_pk_error* err) {{",
                    a.name
                ),
                0,
            );
        }
        self.line("size_t n = *np;", 1);
        // The first error of an element that can't be judged, given once
        // the others are judged.
        self.line("int rc = XTCE_PK_OK;", 1);
        // What returning with the alarms stored so far is.
        let done = "*np = n; return rc;";
        self.line("unsigned ix[XTCE_PK_MAX_RANK] = {0};", 1);
        self.line("(void)p;", 1);
        match validity_of(n, a) {
            Some(v) => {
                self.line(
                    &format!(
                        "int valid = {t}_valid_{v}(p, &hook_failed_) != 0;"
                    ),
                    1,
                );
                // A ValidityCondition that can't be evaluated leaves the
                // value with no level, as one that doesn't hold does, and
                // is the error.
                self.line("if (hook_failed_ != NULL) {", 1);
                self.line(
                    "rc = xtce_pk_fail(err, XTCE_PK_CRITERION_FAILED, \
                     hook_failed_, NULL);",
                    2,
                );
                self.line("valid = 0;", 2);
                self.line("}", 1);
            }
            None => self.line("int valid = 1;", 1),
        }
        let pat = cs(&a.pattern);
        let acc = place(&a.local);
        let store = |rank: usize, level: &str| {
            [
                format!("out[n].pattern = {pat};"),
                "memcpy(out[n].index, ix, sizeof ix);".to_string(),
                format!("out[n].rank = {rank};"),
                format!("out[n].level = {level};"),
                "++n;".to_string(),
            ]
        };
        if let Some(present) = &acc.present {
            self.line(&format!("if (!({present})) {{"), 1);
            if !a.in_array() {
                for s in store(0, "XTCE_PK_ABSENT") {
                    self.line(&s, 2);
                }
            }
            self.line(done, 2);
            self.line("}", 1);
        }
        let plan = site_plan(l.vt(), a);
        let mut e = acc.expr.clone();
        // The loops are numbered on their own, not by the plan's steps.
        let (mut d, mut depth) = (0usize, 1usize);
        let mut k = "0".to_string();
        let mut loops = Vec::new();
        for step in &plan.steps {
            match *step {
                Walk::Member { member, .. } => {
                    e = format!("{e}.{}", member.ident);
                }
                Walk::Elements {
                    array,
                    sizes,
                    starts,
                    dims,
                    rank,
                    most,
                    ..
                } => {
                    let list = |v: &[u32]| {
                        v.iter()
                            .map(|x| format!("{x}u"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    // Each array's names differ, so they need no block.
                    self.line(
                        &format!(
                            "static const unsigned sizes{d}[] = {{{}}};",
                            list(&sizes[..dims])
                        ),
                        depth,
                    );
                    self.line(
                        &format!(
                            "static const unsigned starts{d}[] = {{{}}};",
                            list(&starts[..dims])
                        ),
                        depth,
                    );
                    self.line(&format!("size_t i{d};"), depth);
                    self.line(
                        &format!("for (i{d} = 0; i{d} < {e}.len; ++i{d}) {{"),
                        depth,
                    );
                    depth += 1;
                    self.line(
                        &format!(
                            "xtce_pk_alarm_index(i{d}, {e}.len, sizes{d}, \
                             starts{d}, ix + {rank}, {dims});"
                        ),
                        depth,
                    );
                    if array.column_major {
                        // The dimensions are listed last first.
                        for j in 0..dims / 2 {
                            let (a, b) = (rank + j, rank + dims - 1 - j);
                            self.line(
                                &format!(
                                    "{{ unsigned t = ix[{a}]; ix[{a}] = \
                                     ix[{b}]; ix[{b}] = t; }}"
                                ),
                                depth,
                            );
                        }
                    }
                    k = format!("({k}) * {most} + i{d}");
                    // A pointer to the element keeps the lines short.
                    self.line(
                        &format!(
                            "const {}* e{d} = &{e}.data[i{d}];",
                            self.cx.ctype(&array.elem)
                        ),
                        depth,
                    );
                    e = format!("(*e{d})");
                    loops.push(d);
                    d += 1;
                }
            }
        }
        let rank = plan.rank;
        let call = if live {
            let w = site_state(cx.m, a).expect("a monitored value");
            let i = if a.in_array() {
                format!("[{k}]")
            } else {
                String::new()
            };
            let h = if w.history != 0 {
                format!("m->{0}_values{i}, m->{0}_times{i}", w.ident)
            } else {
                "NULL, NULL".into()
            };
            format!(
                "{t}_watch_{}(p, {e}, &m->{}{i}, {h}, t, &rc, err)",
                a.name, w.ident
            )
        } else {
            format!("{t}_level_{}(p, {e}, &rc, err)", a.name)
        };
        self.line(&format!("int lv = valid ? {call} : XTCE_PK_ABSENT;"), depth);
        // One that can't be judged, its error recorded: no level.
        self.line("if (lv == XTCE_PK_UNJUDGED)", depth);
        self.line("lv = XTCE_PK_ABSENT;", depth + 1);
        for s in store(rank, "lv") {
            self.line(&s, depth);
        }

        for _ in loops {
            depth -= 1;
            self.line("}", depth);
        }
        self.line(done, 1);
        self.line("}", 0);
    }

    /// Writes the function giving the level one value's alarm gives it:
    /// `_level_<site>` on this sample alone, or `_watch_<site>`, counting
    /// the earlier samples its state keeps.
    ///
    /// # Arguments
    ///
    /// * `t`     - The packet's C type.
    /// * `a`     - The value.
    /// * `place` - Gives the Acc of a Local, for criteria.
    /// * `live`  - Whether to write `_watch_<site>`.
    /// * `raws`  - The struct's raw values its criteria read, and the name
    ///             of the struct's field holding them.
    fn site_level(
        &mut self,
        t: &str,
        a: &'m AlarmSite,
        place: Place<'_>,
        live: bool,
        raws: (&[&RecordRaw], &str),
    ) {
        let cx = self.cx;
        let vt = site_plan(cx.local(&a.local).vt(), a).leaf;
        let al = &a.alarm;
        self.blank();
        let summary = site_level_summary(Lang::C, &a.pattern, live);
        let mut params = vec![("p", "The packet."), ("x", "The value.")];
        if live {
            params.push(("s", "Its state, read and updated."));
            params.push(("values", "Its last values, or NULL for none."));
            params.push(("times", "Their times, or NULL."));
            params.push(("t", "This sample's time, in seconds."));
        }
        params.push((
            "rc",
            "The error of the values judged so far, XTCE_PK_OK for none; \
             set to this one's, recorded in `err`, if it is the first.",
        ));
        params.push(("err", "Receives the error, if any; may be NULL."));
        let unmatched = unmatched_no_level(cx.m, al);
        // Why the level may be XTCE_PK_ABSENT, no level.
        let mut absent = Vec::new();
        if !raws.0.is_empty() {
            absent.push("the packet's raw values weren't kept");
        }
        if live && al.waits() {
            absent.push(
                "its change ranges can't judge this sample (--resolve-open \
                 change-too-few:no-level or change-unjudged:no-level)",
            );
        }
        if unmatched {
            absent.push(
                "none of its contexts hold (--resolve-open \
                 context-none-active:no-level)",
            );
        }
        let returns = format!(
            "The level, XTCE_PK_NORMAL to XTCE_PK_SEVERE{}, or \
             XTCE_PK_UNJUDGED when it can't be judged: {}.",
            if absent.is_empty() {
                String::new()
            } else {
                format!(", XTCE_PK_ABSENT when {}", absent.join(", or when "))
            },
            if live && al.changes() {
                "a change range's change is a percentage of a sample of 0 \
                 (XTCE_PK_PERCENT_OF_ZERO), or a custom algorithm the alarm \
                 uses fails, as for _alarms"
            } else {
                "a custom algorithm the alarm uses fails, as for _alarms"
            }
        );
        self.doc(&summary, &params, Some(&returns));
        let ty = cx.ctype(vt);
        if live {
            self.line(
                &format!(
                    "static inline int {t}_watch_{}(const {t}* p, {ty} x, \
                     xtce_pk_alarm_state* s, double* values, double* times, \
                     double t, int* rc, xtce_pk_error* err) {{",
                    a.name
                ),
                0,
            );
            self.line("uint32_t mv = 1, mc = 1;", 1);
            self.line("(void)values;", 1);
            self.line("(void)times;", 1);
            self.line("(void)t;", 1);
        } else {
            self.line(
                &format!(
                    "static inline int {t}_level_{}(const {t}* p, {ty} x, \
                     int* rc, xtce_pk_error* err) {{",
                    a.name
                ),
                0,
            );
        }
        // Where the criteria evaluated start, to know whether they call
        // a custom algorithm.
        let body = self.out.len();
        self.line("(void)rc;", 1);
        self.line("(void)err;", 1);
        self.line("int lv = 0;", 1);
        if live && al.changes() {
            self.line("bool zero = false;", 1);
        }
        if (live && al.waits()) || unmatched {
            self.line("bool wait = false;", 1);
        }
        if live && al.carries() {
            self.line("bool carry = false;", 1);
        }
        self.line("(void)p;", 1);
        self.line("(void)x;", 1);
        self.bind_raws(raws.0, raws.1, 1);
        let history = live.then(|| al.history());
        let mut depth = 1;
        for step in context_steps(al, unmatched) {
            match step {
                Step::If(t) => {
                    self.line(
                        &format!("if ({}) {{", cx.terms(t, place)),
                        depth,
                    );
                    depth += 1;
                }
                Step::ElseIf(t) => self.line(
                    &format!("}} else if ({}) {{", cx.terms(t, place)),
                    depth - 1,
                ),
                Step::Else => self.line("} else {", depth - 1),
                Step::End => {
                    depth -= 1;
                    self.line("}", depth);
                }
                Step::Def(ad) => {
                    let pat = cs(&a.pattern);
                    self.alarm_def(ad, vt, place, depth, history, &pat)
                }
                Step::Off => {
                    self.line("/* Disabled: no alarm is active. */", depth);
                    if live {
                        self.line("mv = 1;", depth);
                        self.line("mc = 1;", depth);
                    }
                }
                Step::Unmatched => {
                    self.line("/* No context holds: no level. */", depth);
                    self.line("wait = true;", depth);
                }
            }
        }
        // A criterion whose custom algorithm can't say is the error,
        // before the sample is recorded.
        if self.out[body..].iter().any(|l| calls_criterion(l)) {
            self.line("if (hook_failed_ != NULL) {", 1);
            self.unjudged(
                "XTCE_PK_CRITERION_FAILED",
                "hook_failed_",
                "NULL",
                2,
            );
            self.line("}", 1);
        }
        if live {
            let h = al.history();
            if h != 0 {
                self.line(
                    &format!(
                        "xtce_pk_alarm_push(s, values, times, {h}, {}, t);",
                        math_value(vt, "x", Lang::C)
                    ),
                    1,
                );
            }
            if al.changes() {
                // A change that can't be judged: recorded, but not
                // counted.
                self.line("if (zero) {", 1);
                let pat = cs(&a.pattern);
                self.unjudged("XTCE_PK_PERCENT_OF_ZERO", &pat, "NULL", 2);
                self.line("}", 1);
            }

            if al.waits() || unmatched {
                // Recorded, but not counted.
                self.line("if (wait)", 1);
                self.line("return XTCE_PK_ABSENT;", 2);
            }
            if al.carries() {
                // Recorded, not counted, keeping the level last reported.
                self.line("if (carry)", 1);
                self.line("return s->level;", 2);
            }
            self.line("return xtce_pk_alarm_update(s, lv, mv, mc);", 1);
        } else {
            if unmatched {
                self.line("if (wait)", 1);
                self.line("return XTCE_PK_ABSENT;", 2);
            }
            self.line("return lv;", 1);
        }
        self.line("}", 0);
    }

    /// Writes a packet's `_validity`, and the function evaluating each
    /// field's ValidityCondition that it and the alarms call.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet.
    /// * `t`     - Its C type.
    /// * `place` - Gives the Acc of a Local.
    fn validity(&mut self, n: &'m Node, t: &str, place: Place<'_>) {
        let cx = self.cx;
        let raws = record_raws(n, cx.recs);
        let rn = raws_field(n);
        for (name, lc, terms) in &n.validity {
            self.blank();
            self.doc(
                &format!(
                    "Evaluates the ValidityCondition of field {name} ({}).",
                    cx.local(lc).key
                ),
                &[
                    ("p", "The packet."),
                    (
                        "failed",
                        "Set to the name of a custom algorithm whose function \
                         can't say whether its criterion holds, if it is \
                         still NULL; the caller checks it.",
                    ),
                ],
                Some(
                    "1 if it holds, 0 if not, XTCE_PK_ABSENT when the field \
                     or a value it reads is absent; 0 when a custom \
                     algorithm fails, as `*failed` says.",
                ),
            );
            self.line(
                &format!(
                    "static inline int {t}_valid_{name}(const {t}* p, const \
                     char** failed) {{"
                ),
                0,
            );
            self.line("(void)p;", 1);
            self.line("(void)failed;", 1);
            // Under validity-effect:withhold it reads the other fields
            // their conditions withhold as absent, and its own as it is.
            // A custom algorithm's failure goes to the caller.
            let ex = Cx {
                failed: "failed",
                ..cx.holding(cx.held, Some(*lc))
            };
            let invalid = |f: &str| format!("({t}_valid_{f}(p, failed) == 0)");
            let ep = |x: &Shared<Local>| post_place(&ex, n, place, x, &invalid);
            let absent: Vec<String> =
                validity_inputs(lc, terms, cx.recs, &|x| {
                    ex.local(x).optional || ex.held_read(x)
                })
                .iter()
                .map(|x| {
                    let f = ep(x).present.expect("an optional field's flag");
                    format!("!{f}")
                })
                .collect();
            if !absent.is_empty() {
                self.line(&format!("if ({}) {{", absent.join(" || ")), 1);
                self.line("return XTCE_PK_ABSENT;", 2);
                self.line("}", 1);
            }
            let mut paths = Vec::new();
            for t in terms {
                t.raw_paths(cx.recs, &mut paths);
            }
            self.bind_raws(&raws_read(&raws, &paths), &rn, 1);
            self.line(
                &format!("return ({}) ? 1 : 0;", ex.terms(terms, &ep)),
                1,
            );
            self.line("}", 0);
        }
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_validity(const {t}* p, \
                 xtce_pk_validity* out, size_t* n, xtce_pk_error* err) {{"
            ),
            0,
        );
        self.line("(void)p;", 1);
        self.line("(void)out;", 1);
        self.line("(void)err;", 1);
        // Nothing is counted until every condition is evaluated: one that
        // can't be returns first.
        self.line("*n = 0;", 1);
        for (i, (name, _, _)) in n.validity.iter().enumerate() {
            self.line(&format!("out[{i}].field = {};", cs(name)), 1);
            self.line(
                &format!(
                    "out[{i}].valid = {t}_valid_{name}(p, &hook_failed_);"
                ),
                1,
            );
            self.line("XTCE_PK_CRITERIA_TRY(hook_failed_, err);", 1);
        }
        self.line(&format!("*n = {};", n.validity.len()), 1);
        self.line("return XTCE_PK_OK;", 1);
        self.line("}", 0);
    }

    /// Writes the statements raising `lv` to the level that an alarm
    /// definition gives the value `x`.
    ///
    /// # Arguments
    ///
    /// * `ad`    - The alarm definition.
    /// * `vt`    - The type of `x`.
    /// * `place` - Gives the Acc of a Local that its conditions use.
    /// * `depth` - The indentation level.
    /// * `live`  - The length of the history in `values` and `times`, to
    ///             apply the change ranges too (on AlarmState `s`, at time
    ///             `t`) and set `mv` and `mc` to the minViolations and
    ///             minConformance; `None` for neither.
    /// * `field` - The C string literal naming the value, which a custom
    ///             alarm's errors give.
    fn alarm_def(
        &mut self,
        ad: &'m AlarmDef,
        vt: &VType,
        place: Place<'_>,
        depth: usize,
        live: Option<i64>,
        field: &str,
    ) {
        let cx = self.cx;
        for r in raises(ad, &vt.kind, live.is_some()) {
            match r {
                Raise::Change(c) => {
                    let history = live.expect("a change only when live");
                    let rule = c.rule();
                    let mut flags = Vec::new();
                    if rule.per_second {
                        flags.push("XTCE_PK_CHANGE_PER_SECOND");
                    }
                    if rule.percent {
                        flags.push("XTCE_PK_CHANGE_PERCENT");
                    }
                    match rule.percent_zero {
                        PercentZero::NoAlarm => {
                            flags.push("XTCE_PK_CHANGE_ZERO_NO_ALARM")
                        }
                        PercentZero::Infinite => {
                            flags.push("XTCE_PK_CHANGE_ZERO_INFINITE")
                        }
                        _ => {}
                    }
                    match rule.span_use {
                        SpanUse::PerSample => {
                            flags.push("XTCE_PK_CHANGE_PER_SAMPLE")
                        }
                        SpanUse::Decimate => {
                            flags.push("XTCE_PK_CHANGE_DECIMATE")
                        }
                        _ => {}
                    }
                    let flags = if flags.is_empty() {
                        "0".to_string()
                    } else {
                        flags.join(" | ")
                    };
                    self.line("{", depth);
                    self.line("double d;", depth + 1);
                    self.line(
                        &format!(
                            "int got = xtce_pk_alarm_change(s, values, times, \
                             {history}, {}, t, {}, {flags}, &d);",
                            math_value(vt, "x", Lang::C),
                            rule.span,
                        ),
                        depth + 1,
                    );
                    // Recorded, but not counted: the error comes after
                    // the sample is recorded.
                    self.line(
                        "if (got == XTCE_PK_DELTA_PERCENT_OF_ZERO)",
                        depth + 1,
                    );
                    self.line("zero = true;", depth + 2);
                    if c.no_level {
                        // Too few samples before it: no level, under
                        // change-too-few:no-level.
                        self.line("if (got == XTCE_PK_DELTA_WAIT)", depth + 1);
                        self.line("wait = true;", depth + 2);
                    }
                    // Between the samples judged: no level, or the last
                    // one, as change-unjudged says.
                    if c.unjudged_none || c.unjudged_carry {
                        self.line("if (got == XTCE_PK_DELTA_SKIP)", depth + 1);
                        self.line(
                            if c.unjudged_none {
                                "wait = true;"
                            } else {
                                "carry = true;"
                            },
                            depth + 2,
                        );
                    }
                    self.line("if (got == XTCE_PK_DELTA_CHANGE) {", depth + 1);
                    if c.absolute {
                        // change-sign:absolute compares the change's size.
                        self.line("if (d < 0) d = -d;", depth + 2);
                    }
                    for b in &c.bands {
                        self.band(b, "d", vt, depth + 2, true);
                    }
                    self.line("}", depth + 1);
                    self.line("}", depth);
                }
                Raise::Persist(mv, mc) => {
                    self.line(&format!("mv = {mv};"), depth);
                    self.line(&format!("mc = {mc};"), depth);
                }
                Raise::Band(b) => self.band(b, "x", vt, depth, false),
                Raise::Labels(labels, default) if vt.wide() => {
                    // The first range holding the value gives its level.
                    let cmp = |v: i64| {
                        let lit = cx.literal(vt, &Lit::Int(v.into()));
                        wide_cmp_fn(vt.signed(), "x", &lit)
                    };
                    self.line("{", depth);
                    self.line(&format!("int l = {default};"), depth + 1);
                    for (i, (lo, hi, lv)) in labels.iter().enumerate() {
                        let el = if i > 0 { "else " } else { "" };
                        self.line(
                            &format!(
                                "{el}if ({} >= 0 && {} <= 0)",
                                cmp(*lo),
                                cmp(*hi)
                            ),
                            depth + 1,
                        );
                        self.line(&format!("l = {lv};"), depth + 2);
                    }
                    self.line("if (l > lv) lv = l;", depth + 1);
                    self.line("}", depth);
                }
                Raise::Labels(labels, default) => {
                    self.line("{", depth);
                    if !labels.is_empty() {
                        self.line(
                            "static const xtce_pk_label_alarm labels[] = {",
                            depth + 1,
                        );
                        for (lo, hi, lv) in labels {
                            self.line(
                                &format!(
                                    "{{{}, {}, {lv}}},",
                                    islit(*lo),
                                    islit(*hi)
                                ),
                                depth + 2,
                            );
                        }
                        self.line("};", depth + 1);
                    }
                    // The library takes at least one: with none, the
                    // level is the default.
                    let l = if labels.is_empty() {
                        default.to_string()
                    } else {
                        format!(
                            "xtce_pk_enum_alarm(x, labels, {}, {default})",
                            labels.len()
                        )
                    };
                    self.line(&format!("int l = {l};"), depth + 1);
                    self.line("if (l > lv) lv = l;", depth + 1);
                    self.line("}", depth);
                }
                Raise::Patterns(patterns, default) => {
                    self.line("{", depth);
                    if !patterns.is_empty() {
                        self.line(
                            "static const xtce_pk_pattern patterns[] = {",
                            depth + 1,
                        );
                        for (dfa, lv) in patterns {
                            let name = self.dfa(dfa);
                            self.line(
                                &format!("{{&{name}, {lv}}},"),
                                depth + 2,
                            );
                        }
                        self.line("};", depth + 1);
                    }
                    // The library takes at least one: with none, the
                    // level is the default.
                    let l = if patterns.is_empty() {
                        default.to_string()
                    } else {
                        format!(
                            "xtce_pk_pattern_alarm(x.data, x.len, patterns, \
                             {}, {default})",
                            patterns.len()
                        )
                    };
                    self.line(&format!("int l = {l};"), depth + 1);
                    self.line("if (l > lv) lv = l;", depth + 1);
                    self.line("}", depth);
                }
                Raise::Custom(h, ins) => {
                    // A function that gives no level, or one above 5, is
                    // an error; one not set gives 0, normal.
                    let f = cx.hook(h);
                    let alg = cs(&h.get(cx.recs).name);
                    let d = depth + 1;
                    self.line(&format!("if ({f}) {{"), depth);
                    self.line("uint8_t l = 0;", d);
                    self.line(
                        &format!(
                            "if (!{}) {{",
                            cx.hook_call(h, ins, place, Some("&l"))
                        ),
                        d,
                    );
                    self.unjudged("XTCE_PK_ALARM_FAILED", field, &alg, d + 1);
                    self.line("}", d);
                    self.line("if (l > XTCE_PK_SEVERE) {", d);
                    self.line("if (*rc == XTCE_PK_OK) {", d + 1);
                    self.line(
                        &format!(
                            "*rc = xtce_pk_fail(err, XTCE_PK_ALARM_LEVEL, \
                             {field}, {alg});"
                        ),
                        d + 2,
                    );
                    // The level it gave, beside its name.
                    self.line("if (err != NULL)", d + 2);
                    self.line("err->bits = l;", d + 3);
                    self.line("}", d + 1);
                    self.line("return XTCE_PK_UNJUDGED;", d + 1);
                    self.line("}", d);
                    self.line("if (l > lv) lv = l;", d);
                    self.line("}", depth);
                }
                Raise::Condition(level, terms) => {
                    let cond = cx.terms(terms, place);
                    self.line(&format!("if {} {{", wrapped(&cond)), depth);
                    self.line(
                        &format!("if (lv < {level}) lv = {level};"),
                        depth + 1,
                    );
                    self.line("}", depth);
                }
            }
        }
    }

    /// Writes the statements of a level function that record its error,
    /// if it is the first of the values judged, and return
    /// XTCE_PK_UNJUDGED.
    ///
    /// # Arguments
    ///
    /// * `code`   - The XTCE_PK_ code.
    /// * `field`  - The C expression for the error's field.
    /// * `detail` - The C expression for the error's detail.
    /// * `depth`  - The indentation level.
    fn unjudged(
        &mut self,
        code: &str,
        field: &str,
        detail: &str,
        depth: usize,
    ) {
        self.line("if (*rc == XTCE_PK_OK)", depth);
        self.line(
            &format!("*rc = xtce_pk_fail(err, {code}, {field}, {detail});"),
            depth + 1,
        );
        self.line("return XTCE_PK_UNJUDGED;", depth);
    }

    /// Writes the statements raising `lv` to a Band's level if a value
    /// violates it.
    ///
    /// # Arguments
    ///
    /// * `b`           - The Band.
    /// * `x`           - The expression for the value.
    /// * `vt`          - The value's type.
    /// * `depth`       - The indentation level.
    /// * `float_value` - Whether `x` is a double whatever `vt` is, as a
    ///                   change is.
    fn band(
        &mut self,
        b: &Band,
        x: &str,
        vt: &VType,
        depth: usize,
        float_value: bool,
    ) {
        let int = vt.kind == "int" && !float_value;
        let (test, parts) = self.cx.band_test(b, x, int.then_some(vt));
        let test = if parts { format!("({test})") } else { test };
        let test = if b.inside { test } else { format!("!{test}") };
        self.line(&format!("if ({test}) {{"), depth);
        self.line(&format!("if (lv < {0}) lv = {0};", b.level), depth + 1);
        self.line("}", depth);
    }

    /// Names the constant holding a pattern's automaton.
    ///
    /// # Arguments
    ///
    /// * `dfa` - The automaton.
    ///
    /// # Returns
    ///
    /// The constant's name.
    fn dfa(&self, dfa: &Arc<Dfa>) -> String {
        self.dfas
            .iter()
            .find(|(d, _)| Arc::ptr_eq(d, dfa))
            .map(|(_, n)| n.clone())
            .expect("an automaton declared")
    }

    /// Writes a stream's struct, its sync spec and its _init and _push
    /// functions (and, for a stream fed by another, the link between
    /// them).
    ///
    /// # Arguments
    ///
    /// * `sm` - The FixedFrameStream, VariableFrameStream or CustomStream.
    fn stream(&mut self, sm: &Mut<Stream>) {
        let cx = self.cx;
        let recs = cx.recs;
        let p = cx.p;
        let st = sm.get(recs);
        let t = format!("{p}{}", st.ident);
        let functions =
            stream_functions(sm, recs).expect("the parser refuses loops");
        let fns: Vec<(&str, String)> = functions
            .iter()
            .map(|(k, x)| (*k, stream_fn(k, x.get(recs))))
            .collect();
        let ctx =
            |n: &str| format!("{}ctx", n.strip_suffix("decode").unwrap_or(n));
        // A function given Constants has the type declared for it.
        let fn_type = |k: &str, x: &Stream| -> String {
            match (k, stream_inputs(k, x).0.is_empty()) {
                ("decode", true) => "xtce_pk_stream_decode_fn".into(),
                _ => format!("{p}{}_fn", stream_fn(k, x)),
            }
        };
        let params: String = functions
            .iter()
            .map(|(k, x)| {
                let x = x.get(recs);
                let n = stream_fn(k, x);
                if *k == "decode" {
                    format!(", {} {n}, void* {}", fn_type(k, x), ctx(&n))
                } else if stream_inputs(k, x).0.is_empty() {
                    format!(", xtce_pk_invert_fn {n}")
                } else {
                    format!(", {} {n}", fn_type(k, x))
                }
            })
            .collect();
        let inv_in = inverter_inputs(st);
        for k in ["decode", "invert"] {
            self.stream_inputs(st, k);
        }
        self.blank();
        let mut doc = stream_doc(st);
        let feeder = st.feeder.map(|f| f.get(recs));
        if let Some(fd) = feeder {
            doc += &format!(
                " Its input is what stream {} gives, from the bytes pushed.",
                fd.key
            );
        }
        if !fns.is_empty() {
            let names: Vec<&str> =
                fns.iter().map(|(_, n)| n.as_str()).collect();
            // An InvertAlgorithm's function has no context.
            let with = if fns.iter().any(|(k, _)| *k == "decode") {
                ", each decoding function with the context it is called with"
            } else {
                ""
            };
            doc += &format!(
                " The application gives it its functions: {}{with}.",
                names.join(", ")
            );
        }
        doc +=
            &format!(" Initialize it with {t}_init, and don't copy it after.");
        for (k, text) in tcs_xtce_format::textwrap::wrap(&doc, 72, "", "")
            .iter()
            .enumerate()
        {
            let lead = if k == 0 { "/* " } else { " * " };
            self.line(&format!("{lead}{text}"), 0);
        }
        self.line(" */", 0);
        if !st.custom {
            self.line(
                &format!("#define {t}_CONTAINER {}", cs(&st.container)),
                0,
            );
        }
        self.line(&format!("typedef struct {t} {{"), 0);
        let sync = if st.fixed { "frame" } else { "flag" };
        if st.custom {
            self.line(&format!("{} decode;", fn_type("decode", st)), 1);
            self.line("void* ctx;", 1);
        } else {
            let (bits, size) = st.sync_capacity();
            self.line(&format!("xtce_pk_{sync}_sync sync;"), 1);
            self.line(&format!("uint8_t bits[{bits}];"), 1);
            self.line(&format!("uint8_t frame[{size}];"), 1);
        }
        if inv_in {
            self.line(&format!("{} invert;", fn_type("invert", st)), 1);
        }
        if let Some(fd) = feeder {
            self.line(&format!("{p}{} feeder;", fd.ident), 1);
        }
        self.line(&format!("}} {t};"), 0);
        self.blank();
        if inv_in {
            let n = stream_fn("invert", st);
            self.doc(
                &format!(
                    "Calls the InvertAlgorithm {} of stream {} with its \
                     Constants.",
                    st.inverter, st.key
                ),
                &[
                    ("c", "The stream."),
                    (
                        "bit",
                        if st.invert_bits {
                            "The decoded bit, 0 or 1."
                        } else {
                            "The level of the line, 0 or 1."
                        },
                    ),
                    ("out", "Where the answer goes, 0 or 1."),
                ],
                Some(&format!(
                    "Whether it answered, putting into *out {}.",
                    invert_gives(st)
                )),
            );
            self.line(
                &format!(
                    "static inline bool {p}{n}_ctx_(const void* c, \
                     uint8_t bit, uint8_t* out) {{"
                ),
                0,
            );
            self.line(
                &format!(
                    "return ((const {t}*)c)->invert(&{p}{n}_inputs_, bit, \
                     out);"
                ),
                1,
            );
            self.line("}", 0);
            self.blank();
        }
        let pcm = format!("XTCE_PK_{}", st.pcm.to_uppercase())
            .replace("BIPHASE", "BIPHASE_");
        if st.custom {
            // The application's decoding function finds what it gives.
        } else if st.fixed {
            let n = ((st.pattern_bits + 7) / 8) as usize;
            for (name, v) in [("pattern", &st.pattern), ("mask", &st.mask)] {
                let b = hex_items(&int_bytes(v, n, false, false));
                self.line(
                    &format!("static const uint8_t {t}_{name}[{n}] = {{{b}}};"),
                    0,
                );
            }
            self.line(
                &format!(
                    "static const xtce_pk_frame_spec {t}_spec = {{{}, \
                     {t}_pattern, {t}_mask, {}, {}, {}, {}, {}, {}, {}, {}, \
                     {}, UINT64_C({}), {pcm}, {}, {}, {}, {}, {}, {}, {}, \
                     {}}};",
                    st.frame_bits,
                    st.pattern_bits,
                    st.location,
                    st.max_errors,
                    st.aperture,
                    st.verify,
                    st.check,
                    tf(st.check_relock),
                    tf(st.check_within),
                    frames_given(&st.frames_given).1,
                    st.invert_after,
                    tf(st.inverted),
                    st.invert_fails,
                    tf(st.invert_revert),
                    tf(st.invert_bits),
                    tf(st.invert_start),
                    tf(st.start_one),
                    cs(&st.key),
                    if st.inverter.is_empty() {
                        "NULL".to_string()
                    } else {
                        cs(&st.inverter)
                    }
                ),
                0,
            );
            self.blank();
        } else {
            self.line(
                &format!(
                    "static const xtce_pk_flag_spec {t}_spec = {{{}, {}, {}, \
                     {pcm}, {}, {}, {}, {}, {}, {}}};",
                    st.flag_bits,
                    tf(st.flag_ones),
                    st.max_bits,
                    tf(st.inverted),
                    tf(st.invert_bits),
                    tf(st.invert_start),
                    tf(st.start_one),
                    long_frames(&st.frame_too_long).1,
                    cs(&st.key)
                ),
                0,
            );
            self.blank();
        }
        let mut fparams: Vec<(String, String)> =
            vec![("s".into(), "The stream.".into())];
        for (k, x) in &functions {
            let x = x.get(recs);
            let n = stream_fn(k, x);
            if *k == "decode" {
                fparams.push((
                    n.clone(),
                    format!(
                        "The DecodingAlgorithm {} of stream {}, which gives \
                         the bytes it decodes from those it is given and \
                         returns true, or returns false if it can't decode \
                         them, which stops the stream with an error.",
                        x.decoder, x.key
                    ),
                ));

                fparams.push((ctx(&n), format!("What {n} is called with.")));
            } else {
                fparams.push((
                    n,
                    format!(
                        "The InvertAlgorithm {} of stream {}: puts into \
                         *out {}, 0 or 1, and returns true, or returns \
                         false if it can't say. False, or any other answer, \
                         stops the stream with an error.",
                        x.inverter,
                        x.key,
                        invert_gives(x)
                    ),
                ));
            }
        }
        let fp: Vec<(&str, &str)> = fparams
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        self.doc(
            &format!(
                "Initializes a stream {} with nothing pushed to it yet.",
                st.key
            ),
            &fp,
            None,
        );
        self.line(
            &format!("static inline void {t}_init({t}* s{params}) {{"),
            0,
        );
        if st.custom {
            let n = stream_fn("decode", st);
            self.line(&format!("s->decode = {n};"), 1);
            self.line(&format!("s->ctx = {};", ctx(&n)), 1);
        } else {
            let (bits, _) = st.sync_capacity();
            self.line(
                &format!(
                    "xtce_pk_{sync}_sync_init(&s->sync, &{t}_spec, s->bits, \
                     {bits}, s->frame);"
                ),
                1,
            );
            if inv_in {
                self.line(
                    &format!("s->invert = {};", stream_fn("invert", st)),
                    1,
                );
            } else if !st.inverter.is_empty() {
                self.line(
                    &format!("s->sync.invert = {};", stream_fn("invert", st)),
                    1,
                );
            }
        }
        if let (Some(fm), Some(fd)) = (st.feeder, feeder) {
            let args: String = stream_functions(&fm, recs)
                .expect("the parser refuses loops")
                .iter()
                .map(|(k, x)| {
                    let n = stream_fn(k, x.get(recs));
                    if *k == "decode" {
                        format!(", {n}, {}", ctx(&n))
                    } else {
                        format!(", {n}")
                    }
                })
                .collect();
            self.line(&format!("{p}{}_init(&s->feeder{args});", fd.ident), 1);
        }
        self.line("}", 0);
        if let Some(fd) = feeder {
            // What the feeder gives goes on to this stream.
            self.blank();
            self.line(&format!("typedef struct {t}_link_ {{"), 0);
            self.line(&format!("{t}* s;"), 1);
            self.line("xtce_pk_frame_fn f;", 1);
            self.line("void* ctx;", 1);
            self.line("xtce_pk_error* err;", 1);
            self.line("int rc;", 1);
            self.line(&format!("}} {t}_link_;"), 0);
            self.blank();
            let c_doc = format!(
                "The {t}_link_ that says which stream, and where its output \
                 goes."
            );
            self.doc(
                &format!(
                    "Passes what stream {} gives on to stream {}, until \
                     stream {} fails, keeping its error in the link.",
                    fd.key, st.key, st.key
                ),
                &[
                    ("c", &c_doc),
                    ("data", "The bytes given."),
                    ("len", "The number of bytes at `data`."),
                ],
                None,
            );
            self.line(
                &format!(
                    "static inline void {t}_feed_(void* c, const uint8_t* \
                     data, size_t len) {{"
                ),
                0,
            );
            self.line(&format!("{t}_link_* k = ({t}_link_*)c;"), 1);
            if st.custom {
                // Nothing more once it has failed.
                self.line("if (k->rc != XTCE_PK_OK) return;", 1);
                self.line(
                    &format!(
                        "if (!k->s->decode({}k->s->ctx, data, len, k->f, \
                         k->ctx))",
                        stream_given(p, "decode", st)
                    ),
                    1,
                );
                self.line(
                    &format!(
                        "k->rc = xtce_pk_fail(k->err, XTCE_PK_DECODE_FAILED, \
                         {}, {});",
                        cs(&st.key),
                        cs(&st.decoder)
                    ),
                    2,
                );
            } else if inv_in {
                self.line("if (k->rc != XTCE_PK_OK) return;", 1);
                self.line(
                    &format!(
                        "k->rc = xtce_pk_frame_sync_push_ctx(&k->s->sync, \
                         data, len, k->f, k->ctx, {p}{}_ctx_, k->s, k->err);",
                        stream_fn("invert", st)
                    ),
                    1,
                );
            } else if st.fixed {
                self.line("if (k->rc != XTCE_PK_OK) return;", 1);
                self.line(
                    "k->rc = xtce_pk_frame_sync_push(&k->s->sync, data, len, \
                     k->f, k->ctx, k->err);",
                    1,
                );
            } else {
                self.line("if (k->rc != XTCE_PK_OK) return;", 1);
                self.line(
                    "k->rc = xtce_pk_flag_sync_push(&k->s->sync, data, len, \
                     k->f, k->ctx, k->err);",
                    1,
                );
            }
            self.line("}", 0);
        }
        self.blank();
        let what = if st.custom {
            "the bytes it decodes"
        } else {
            "each frame they complete"
        };
        let f_doc = if st.custom {
            format!(
                "Called with each piece of the bytes that {} decodes.",
                st.decoder
            )
        } else {
            format!(
                "Called with the bytes of each frame, a {} packet, padded \
                 with zeros.",
                st.container
            )
        };
        self.doc(
            &format!(
                "Takes the next bytes of stream {}, and gives `f` {what}.",
                st.key
            ),
            &[
                ("s", "The stream."),
                ("data", "The stream's next bytes, in the order they arrive."),
                ("len", "The number of bytes at `data`."),
                ("f", &f_doc),
                ("ctx", "What `f` is called with."),
                ("err", "Where an error is recorded, or NULL."),
            ],
            Some(
                "XTCE_PK_OK; XTCE_PK_INVERT_FAILED or \
                 XTCE_PK_INVERT_ANSWER, naming the stream and its \
                 InvertAlgorithm, when the InvertAlgorithm of this stream, \
                 or of one its input comes from, gives no answer, or one \
                 that is neither 0 nor 1; XTCE_PK_FRAME_OUTSIDE_LOCK, \
                 naming the stream and the state, when under \
                 --resolve-open frames-given:reject the bytes complete a \
                 frame of one of them whose pattern was found outside \
                 Lock; XTCE_PK_FRAME_TOO_LONG, naming the stream, when \
                 under --resolve-open frame-too-long:reject they complete \
                 a frame of one of them longer than the largest container \
                 it holds; or XTCE_PK_DECODE_FAILED, naming the stream and its \
                 DecodingAlgorithm, when the DecodingAlgorithm of such a \
                 CustomStream returns false. Any of these stops it: the \
                 rest of the bytes are not taken.",
            ),
        );
        self.line(
            &format!(
                "static inline int {t}_push({t}* s, const uint8_t* data, \
                 size_t len, xtce_pk_frame_fn f, void* ctx, xtce_pk_error* \
                 err) {{"
            ),
            0,
        );
        if let Some(fd) = feeder {
            self.line(&format!("{t}_link_ k;"), 1);
            self.line("k.s = s;", 1);
            self.line("k.f = f;", 1);
            self.line("k.ctx = ctx;", 1);
            self.line("k.err = err;", 1);
            self.line("k.rc = XTCE_PK_OK;", 1);
            self.line(
                &format!(
                    "XTCE_PK_TRY({p}{}_push(&s->feeder, data, len, {t}_feed_, \
                     &k, err));",
                    fd.ident
                ),
                1,
            );
            self.line("return k.rc;", 1);
        } else if st.custom {
            self.line(
                &format!(
                    "if (!s->decode({}s->ctx, data, len, f, ctx))",
                    stream_given(p, "decode", st)
                ),
                1,
            );
            self.line(
                &format!(
                    "return xtce_pk_fail(err, XTCE_PK_DECODE_FAILED, {}, {});",
                    cs(&st.key),
                    cs(&st.decoder)
                ),
                2,
            );
            self.line("return XTCE_PK_OK;", 1);
        } else if inv_in {
            self.line(
                &format!(
                    "return xtce_pk_frame_sync_push_ctx(&s->sync, data, len, \
                     f, ctx, {p}{}_ctx_, s, err);",
                    stream_fn("invert", st)
                ),
                1,
            );
        } else if st.fixed {
            self.line(
                "return xtce_pk_frame_sync_push(&s->sync, data, len, f, ctx, \
                 err);",
                1,
            );
        } else {
            self.line(
                "return xtce_pk_flag_sync_push(&s->sync, data, len, f, ctx, \
                 err);",
                1,
            );
        }
        self.line("}", 0);
    }

    /// Declares the Constants of a stream's function, when it has some:
    /// their type, their values, and the function's type, which takes
    /// them first.
    ///
    /// # Arguments
    ///
    /// * `st`   - The stream.
    /// * `kind` - `decode` or `invert`.
    fn stream_inputs(&mut self, st: &Stream, kind: &str) {
        let (ins, vals) = stream_inputs(kind, st);
        if ins.is_empty() {
            return;
        }
        let p = self.cx.p;
        let n = stream_fn(kind, st);
        let t = format!("{p}{n}_inputs");
        let (alg, what) = stream_algorithm(kind, st);
        self.blank();
        self.comment(
            &format!(
                "The Constants of the {what} {alg} of stream {}, as its \
                 function is given them: each text (UTF-8, not \
                 NUL-terminated) and its length.",
                st.key
            ),
            0,
        );
        self.line(&format!("typedef struct {t} {{"), 0);
        let mut init = Vec::new();
        for (i, v) in ins.iter().zip(vals) {
            self.comment(&format!("{}: a Constant.", i.name), 1);
            self.line(&format!("const char* {};", i.ident), 1);
            self.line(&format!("size_t {}_len;", i.ident), 1);
            init.push(format!("{}, {}", cs(v), v.len()));
        }
        self.line(&format!("}} {t};"), 0);
        self.comment(&format!("What {n} is given."), 0);
        self.line(
            &format!(
                "static const {t} {p}{n}_inputs_ = {{{}}};",
                init.join(", ")
            ),
            0,
        );
        if kind == "decode" {
            self.comment(
                "As xtce_pk_stream_decode_fn, the Constants given first.",
                0,
            );
            self.line(
                &format!(
                    "typedef bool (*{p}{n}_fn)(const {t}* in, void* ctx, \
                     const uint8_t* data, size_t len, void (*out)(void* \
                     out_ctx, const uint8_t* bytes, size_t n), void* \
                     out_ctx);"
                ),
                0,
            );
        } else {
            self.comment(
                &format!(
                    "Puts into *out {}, 0 or 1, the Constants given first, \
                     and returns true, or returns false if it can't say.",
                    invert_gives(st)
                ),
                0,
            );
            self.line(
                &format!(
                    "typedef bool (*{p}{n}_fn)(const {t}* in, uint8_t bit, \
                     uint8_t* out);"
                ),
                0,
            );
        }
    }

    /// Writes the statements failing with XTCE_PK_NO_ALGORITHM while any
    /// of the hooks a function calls isn't set.
    ///
    /// # Arguments
    ///
    /// * `hooks` - The hooks.
    /// * `err`   - The C expression for the xtce_pk_error to fail with.
    /// * `depth` - The indentation level.
    fn need_hooks(&mut self, hooks: &[Shared<Hook>], err: &str, depth: usize) {
        let cx = self.cx;
        for h in hooks {
            self.line(
                &format!(
                    "if (!{}) return xtce_pk_fail({err}, XTCE_PK_NO_ALGORITHM, \
                     {}, NULL);",
                    cx.hook(h),
                    cs(&h.get(cx.recs).ident)
                ),
                depth,
            );
        }
    }

    /// Declares the function pointers the application sets for the
    /// document's custom algorithms, defined in the one file that defines
    /// the HOOKS macro before including the header.
    fn declare_hooks(&mut self) {
        let cx = self.cx;
        let up = cx.p.to_uppercase();
        let macro_ = format!("{up}HOOKS");
        self.blank();
        self.line(
            "/* The functions the application supplies for the document's \
             custom algorithms:",
            0,
        );
        self.line(
            " * set them before decoding or encoding a packet that needs \
             them, or it fails",
            0,
        );
        self.line(
            &format!(
                " * with XTCE_PK_NO_ALGORITHM.  Define {macro_} in exactly one \
                 file before it"
            ),
            0,
        );
        self.line(" * includes this header, to define them there. */", 0);
        self.line(&format!("#ifdef {macro_}"), 0);
        self.line(&format!("#define {up}HOOK"), 0);
        self.line("#else", 0);
        self.line(&format!("#define {up}HOOK extern"), 0);
        self.line("#endif", 0);
        for h in &cx.m.hooks {
            let hk = h.get(cx.recs);
            let text = format!("{}, {}", hk.name, hook_doc(&hk.kind));
            for (k, t) in tcs_xtce_format::textwrap::wrap(&text, 72, "", "")
                .iter()
                .enumerate()
            {
                let lead = if k == 0 { "/* " } else { " * " };
                self.line(&format!("{lead}{t}"), 0);
            }
            self.line(" */", 0);
            self.line(
                &format!("{up}HOOK {} {};", hook_type(cx.p, hk), cx.hook(h)),
                0,
            );
        }
        for h in &cx.m.hooks {
            let hk = h.get(cx.recs);
            if bytes_inputs(hk) {
                self.declare_bound(h);
            } else if has_inputs(hk) {
                self.declare_caller(h);
            }
        }
    }

    /// Writes a comment, wrapped to fit.
    ///
    /// # Arguments
    ///
    /// * `text`  - What it says.
    /// * `depth` - The indentation level.
    fn comment(&mut self, text: &str, depth: usize) {
        let width = 74 - 8 * depth;
        let lines = tcs_xtce_format::textwrap::wrap(text, width, "", "");
        let last = lines.len() - 1;
        for (k, t) in lines.iter().enumerate() {
            let lead = if k == 0 { "/* " } else { " * " };
            let end = if k == last { " */" } else { "" };
            self.line(&format!("{lead}{t}{end}"), depth);
        }
    }

    /// Declares a custom algorithm's inputs and its function's type.
    ///
    /// # Arguments
    ///
    /// * `h` - The algorithm's hook.
    fn declare_inputs(&mut self, h: &Hook) {
        let cx = self.cx;
        let t = format!("{}{}_inputs", cx.p, h.ident);
        self.blank();
        let text = format!(
            "The inputs of {}, in its InputSet's order, as its function is \
             given them.",
            h.name
        );
        self.comment(&text, 0);
        self.line(&format!("typedef struct {t} {{"), 0);
        for hi in &h.inputs {
            let what = match (&hi.vtype, hi.raw) {
                (None, _) => "a Constant".to_string(),
                (Some(vt), None) => vt.key.clone(),
                (Some(vt), Some(_)) => format!("the raw value, {}", vt.key),
            };
            let absent = if hi.optional {
                format!("; has_{} says whether it is there", hi.ident)
            } else {
                String::new()
            };
            self.comment(&format!("{}: {what}{absent}.", hi.name), 1);
            for (ty, name) in cx.input_fields(hi) {
                self.line(&format!("{ty} {name};"), 1);
            }
        }
        if h.inputs.is_empty() {
            self.comment("None: the algorithm has no inputs.", 1);
            self.line("char none;", 1);
        }
        self.line(&format!("}} {t};"), 0);
        let f = format!("{}{}_fn", cx.p, h.ident);
        let sig = match h.kind.as_str() {
            "criterion" => format!("bool (*{f})(const {t}* in, bool* out)"),
            "algorithm" => {
                format!("bool (*{f})(const {t}* in, double* out)")
            }
            "alarm" => format!("bool (*{f})(const {t}* in, uint8_t* out)"),
            k => {
                let (ret, params) = bytes_sig(k);
                format!("{ret} (*{f})(const {t}* in, {params})")
            }
        };
        let doc = match h.kind.as_str() {
            "criterion" => {
                "Stores in `*out` whether the criterion holds for the \
                 inputs and returns true, or returns false if it can't \
                 say, which is an error, XTCE_PK_CRITERION_FAILED, naming \
                 the algorithm, never a criterion that doesn't hold."
            }
            "algorithm" => {
                "Stores the algorithm's outputs in `out` and returns true, \
                 or returns false when it gives none."
            }
            "alarm" => {
                "Stores in `*out` the alarm's level, XTCE_PK_NORMAL to \
                 XTCE_PK_SEVERE, and returns true, or returns false if it \
                 can't give one. False is an error, XTCE_PK_ALARM_FAILED, \
                 and a level above XTCE_PK_SEVERE one too, \
                 XTCE_PK_ALARM_LEVEL, each naming the value and the \
                 algorithm: that value has no level."
            }
            "checksum" => {
                "As xtce_pk_checksum_fn, the inputs given first: stores the \
                 checksum of the bits from `start` to `end` in `*out` and \
                 returns true, or returns false if it can't compute it."
            }
            _ => {
                "As the runtime's xtce_pk_<kind>_fn of its kind, the inputs \
                 given first: what the transform makes."
            }
        };
        self.comment(doc, 0);
        self.line(&format!("typedef {sig};"), 0);
    }

    /// Defines, for a checksum's or a transform's algorithm with inputs,
    /// the function that makes its inputs from its parameters, one for
    /// each field, and the function of the runtime's `_ctx` form that
    /// calls the application's with them.
    ///
    /// # Arguments
    ///
    /// * `h` - The algorithm's hook.
    fn declare_bound(&mut self, h: &Shared<Hook>) {
        let cx = self.cx;
        let hk = h.get(cx.recs);
        let (p, id) = (cx.p, &hk.ident);
        let t = format!("{p}{id}_inputs");
        let ps = cx.input_params(hk);
        self.blank();
        self.input_doc(
            &format!("/** Makes {}'s inputs of their parts.", hk.name),
            &ps.docs,
            "The inputs.",
        );
        self.line(
            &format!(
                "static inline {t} {p}inputs_{id}({}) {{",
                ps.params.join(", ")
            ),
            0,
        );
        self.input_body(&t, &ps.sets, "in");
        let (ret, sig) = bytes_sig(&hk.kind);
        let names: Vec<&str> = sig
            .split(", ")
            .map(|x| x.rsplit(['*', ' ']).next().unwrap_or(x))
            .collect();
        self.blank();
        self.line(
            &format!(
                "/** Calls {}'s function, which must be set, with the \
                 inputs at `ctx`, for the runtime's `_ctx` functions.",
                hk.name
            ),
            0,
        );
        self.line(" *", 0);
        self.line(" * @param ctx  The inputs, made by the function above.", 0);
        self.line(
            " * The others are as the runtime's function of its kind.",
            0,
        );
        self.line(" * @return    What the function returns. */", 0);
        self.line(
            &format!(
                "static inline {ret} {p}ctx_{id}(const void* ctx, {sig}) {{"
            ),
            0,
        );
        self.line(
            &format!(
                "return {}((const {t}*)ctx, {});",
                cx.hook(h),
                names.join(", ")
            ),
            1,
        );
        self.line("}", 0);
    }

    /// Defines the call of a custom algorithm's function that fills in
    /// its inputs from its parameters, one for each field, so that a use
    /// of the function is an expression in C and C++ alike.
    ///
    /// # Arguments
    ///
    /// * `h` - The algorithm's hook.
    fn declare_caller(&mut self, h: &Shared<Hook>) {
        let cx = self.cx;
        let hk = h.get(cx.recs);
        let t = format!("{}{}_inputs", cx.p, hk.ident);
        let mut ps = cx.input_params(hk);
        // What comes first: where the answer goes, or, for a criterion,
        // where the name of the first algorithm that can't say goes.
        let first = match hk.kind.as_str() {
            "algorithm" => Some(("double* out", "Where its outputs go.")),
            "alarm" => Some(("uint8_t* out", "Where its level goes.")),
            "criterion" => Some((
                "const char** failed",
                "Set to the algorithm's name if the function can't say \
                 whether the criterion holds and it is still NULL, so that \
                 it names the first such.",
            )),
            _ => None,
        };
        if let Some((param, doc)) = first {
            ps.params.insert(0, param.to_string());
            let name = param.rsplit(['*', ' ']).next().unwrap_or(param);
            ps.docs.insert(0, (name.into(), doc.into()));
        }
        let call = match hk.kind.as_str() {
            "algorithm" | "alarm" => format!("{}(&in, out)", cx.hook(h)),
            _ => format!("{}(&in, &holds)", cx.hook(h)),
        };
        let returns = if hk.kind == "criterion" {
            "Whether it holds; false if the function can't say."
        } else {
            "What the function returns."
        };
        let params = if ps.params.is_empty() {
            "void".to_string()
        } else {
            ps.params.join(", ")
        };
        self.blank();
        self.input_doc(
            &format!(
                "/** Calls {}'s function, which must be set, with the \
                 inputs given.",
                hk.name
            ),
            &ps.docs,
            returns,
        );
        self.line(
            &format!(
                "static inline bool {}call_{}({params}) {{",
                cx.p, hk.ident
            ),
            0,
        );
        if hk.kind != "criterion" {
            self.input_body(&t, &ps.sets, &call);
            return;
        }
        self.line("bool holds = false;", 1);
        self.input_fill(&t, &ps.sets);
        self.line(&format!("if (!{call}) {{"), 1);
        self.line("if (*failed == NULL)", 2);
        self.line(&format!("*failed = {};", cs(&hk.name)), 3);
        self.line("return false;", 2);
        self.line("}", 1);
        self.line("return holds;", 1);
        self.line("}", 0);
    }

    /// Writes the Doxygen header of a function given a custom
    /// algorithm's inputs field by field, as [`Cx::input_params`] lists
    /// them.
    ///
    /// # Arguments
    ///
    /// * `first`   - Its first line, which opens the comment.
    /// * `params`  - Each parameter's name and what it means.
    /// * `returns` - What the function returns.
    fn input_doc(
        &mut self,
        first: &str,
        params: &[(String, String)],
        returns: &str,
    ) {
        let w = params.iter().map(|d| d.0.len()).max().unwrap_or(0).max(6);
        self.line(first, 0);
        self.line(" *", 0);
        for (name, d) in params {
            let lead = format!(" * @param {name:<w$}  ");
            let pad = " ".repeat(lead.len() - 2);
            for (k, t) in
                tcs_xtce_format::textwrap::wrap(d, 77 - lead.len(), "", "")
                    .iter()
                    .enumerate()
            {
                if k == 0 {
                    self.line(&format!("{lead}{t}"), 0);
                } else {
                    self.line(&format!(" *{pad}{t}"), 0);
                }
            }
        }
        self.line(&format!(" * @return {:<w$} {returns} */", ""), 0);
    }

    /// Writes the body of a function given a custom algorithm's inputs
    /// field by field: it fills in the inputs and returns a value made
    /// with them.
    ///
    /// # Arguments
    ///
    /// * `t`    - The C type of the inputs.
    /// * `sets` - The statements setting each field, from its parameter.
    /// * `ret`  - What the function returns, which `in` names.
    fn input_body(&mut self, t: &str, sets: &[String], ret: &str) {
        self.input_fill(t, sets);
        self.line(&format!("return {ret};"), 1);
        self.line("}", 0);
    }

    /// Writes the statements of a function given a custom algorithm's
    /// inputs field by field that declare the inputs, `in`, and fill them
    /// in.
    ///
    /// # Arguments
    ///
    /// * `t`    - The C type of the inputs.
    /// * `sets` - The statements setting each field, from its parameter.
    fn input_fill(&mut self, t: &str, sets: &[String]) {
        self.line(&format!("{t} in;"), 1);
        self.line("memset(&in, 0, sizeof in);", 1);
        for x in sets {
            self.line(x, 1);
        }
    }

    /// Writes the AlarmMonitor struct, which keeps the state of each
    /// parameter whose alarms depend on earlier samples, and its _init
    /// function.
    fn declare_monitor(&mut self) {
        let cx = self.cx;
        let t = format!("{}AlarmMonitor", cx.p);
        self.blank();
        self.line(
            "/* The alarm state of each value whose alarms depend on earlier \
             samples, one",
            0,
        );
        self.line(
            &format!(
                " * for each element of one in an array, which the packets' \
                 _monitor functions read and update; {t}_init"
            ),
            0,
        );
        self.line(" * clears it. */", 0);
        self.line(&format!("typedef struct {t} {{"), 0);
        for w in &cx.m.monitored {
            let (ident, h) = (&w.ident, w.history);
            // One for each element of a value in an array.
            let each = if w.elements > 0 {
                format!("[{}]", w.elements)
            } else {
                String::new()
            };
            self.line(
                &format!("xtce_pk_alarm_state {ident}{each}; /* {} */", w.key),
                1,
            );
            if h != 0 {
                self.line(&format!("double {ident}_values{each}[{h}];"), 1);
                self.line(&format!("double {ident}_times{each}[{h}];"), 1);
            }
        }
        if cx.m.monitored.is_empty() {
            self.line("char unused_; /* C structs need a member */", 1);
        }
        self.line(&format!("}} {t};"), 0);
        self.blank();
        self.doc(
            "Clears the state of every alarm that depends on earlier samples.",
            &[("m", "The state.")],
            None,
        );
        self.line(&format!("static inline void {t}_init({t}* m) {{"), 0);
        self.line("memset(m, 0, sizeof *m);", 1);
        self.line("}", 0);
    }

    /// Writes the automata of the string alarms' patterns, and records
    /// their names, then those of the strings' restrictionPatterns, which
    /// are named by their places in the mission's `patterns`.
    fn declare_dfas(&mut self) {
        let cx = self.cx;
        let recs = cx.recs;
        for n in &cx.m.nodes {
            for site in &n.get(recs).alarms {
                for d in site.alarm.defs() {
                    for (dfa, _) in &d.patterns {
                        if self.dfas.iter().any(|(x, _)| Arc::ptr_eq(x, dfa)) {
                            continue;
                        }
                        let name = format!("{}dfa{}", cx.p, self.dfas.len());
                        self.dfas.push((dfa.clone(), name.clone()));
                        self.write_dfa(&name, dfa);
                    }
                }
            }
        }
        for (i, dfa) in cx.m.patterns.iter().enumerate() {
            let name = pattern_name(&format!("{}pattern", cx.p), i);
            self.write_dfa(&name, dfa);
        }
    }

    /// Writes the constant of an automaton, with the arrays it points to.
    ///
    /// # Arguments
    ///
    /// * `name` - The constant's name.
    /// * `dfa`  - The automaton.
    fn write_dfa(&mut self, name: &str, dfa: &Dfa) {
        self.blank();
        self.line(
            &format!(
                "/* The automaton matching {}. */",
                dfa.pattern.replace("*/", "* /")
            ),
            0,
        );
        let starts: Vec<String> =
            dfa.starts.iter().map(u16::to_string).collect();
        self.line(
            &format!(
                "static const uint16_t {name}_starts[] = {{{}}};",
                starts.join(", ")
            ),
            0,
        );
        let none = [(0, 0, 0)];
        let trans = if dfa.trans.is_empty() {
            &none[..]
        } else {
            &dfa.trans[..]
        };
        let trans: Vec<String> = trans
            .iter()
            .map(|(a, b, c)| format!("{{{a}, {b}, {c}}}"))
            .collect();
        self.line(
            &format!(
                "static const xtce_pk_dfa_trans {name}_trans[] = {{{}}};",
                trans.join(", ")
            ),
            0,
        );
        let accept: Vec<&str> = dfa.accept.iter().map(|a| tf(*a)).collect();
        self.line(
            &format!(
                "static const bool {name}_accept[] = {{{}}};",
                accept.join(", ")
            ),
            0,
        );
        self.line(
            &format!(
                "static const xtce_pk_dfa {name} = {{{name}_starts, {}, \
                 {name}_trans, {}, {name}_accept, {}}};",
                dfa.starts.len(),
                dfa.trans.len(),
                dfa.accept.len()
            ),
            0,
        );
    }

    /// Writes the definition of a packet type's _decode, which calls its
    /// _decode_prefix, and for one that reads the current value table its
    /// _decode_with, which calls its _decode_prefix_with.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `with` - Whether it reads the current value table.
    fn decode(&mut self, t: &str, with: bool) {
        self.decode_fn(t, "", "", "");
        if with {
            self.decode_fn(t, "_with", ", const {p}Cvt* cvt", ", cvt");
        }
    }

    /// Writes the definition of one of a packet type's _decode functions.
    ///
    /// # Arguments
    ///
    /// * `t`      - The packet's C type.
    /// * `suffix` - What ends its name and its _decode_prefix's: empty, or
    ///              `_with` for the one that takes the current value table.
    /// * `param`  - The parameter it takes before `err`, empty for none,
    ///              with `{p}` for the generated code's prefix.
    /// * `arg`    - What it passes its _decode_prefix before `err`.
    fn decode_fn(&mut self, t: &str, suffix: &str, param: &str, arg: &str) {
        let param = param.replace("{p}", self.cx.p);
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_decode{suffix}({t}* out, const uint8_t* \
                 data, size_t len{param}, xtce_pk_error* err) {{"
            ),
            0,
        );
        // Set, though decode_prefix sets it on success, since GCC can't
        // always see that (-Wmaybe-uninitialized).
        self.line("size_t used = 0;", 1);
        if ignores_trailing(self.cx.m) {
            self.line(
                &format!(
                    "return {t}_decode_prefix{suffix}(out, data, len, &used\
                     {arg}, err);"
                ),
                1,
            );
        } else {
            // Bytes after the packet fail (trailing-data:runtime-error).
            self.line(
                &format!(
                    "XTCE_PK_TRY({t}_decode_prefix{suffix}(out, data, len, \
                     &used{arg}, err));"
                ),
                1,
            );
            self.line("if (used < len)", 1);
            self.line(
                &format!(
                    "return xtce_pk_fail(err, XTCE_PK_TRAILING, {t}_NAME, \
                     NULL);"
                ),
                2,
            );
            self.line("return XTCE_PK_OK;", 1);
        }
        self.line("}", 0);
    }

    /// Writes the definitions of a packet type's _batch_add and
    /// _batch_next, with their headers.
    ///
    /// # Arguments
    ///
    /// * `t`   - The packet's C type.
    /// * `key` - What the headers call the packet: its container's
    ///           qualified XTCE name, or for a kind the root's followed by
    ///           "derived".
    fn batch(&mut self, t: &str, key: &str) {
        self.blank();
        let err = "Receives the error's code, the field or container it \
                   concerns and its detail on failure; may be NULL.";
        let fail = "0 on success, else the XTCE_PK_ code of the error, which \
                    is also stored in `*err`.";
        self.doc(
            &format!(
                "Encodes a {key} packet after the packets already in a batch."
            ),
            &[
                ("p", "The packet."),
                (
                    "b",
                    "The batch; it is left as it was on failure, \
                     XTCE_PK_NO_SPACE if the packet doesn't fit.",
                ),
                ("err", err),
            ],
            Some(fail),
        );
        self.line(
            &format!(
                "static inline int {t}_batch_add(const {t}* p, xtce_pk_batch* \
                 b, xtce_pk_error* err) {{"
            ),
            0,
        );
        self.line("size_t n;", 1);
        self.line(
            &format!(
                "XTCE_PK_TRY({t}_encode(p, xtce_pk_batch_tail(b), \
                 xtce_pk_batch_room(b), &n, err));"
            ),
            1,
        );
        self.line("xtce_pk_batch_added(b, n);", 1);
        self.line("return 0;", 1);
        self.line("}", 0);
        self.blank();
        self.doc(
            &format!(
                "Decodes the next packet of a batch, which must be a {key} \
                 packet."
            ),
            &[
                ("out", "Receives the packet."),
                ("b", "The batch, which moves past the packet on success."),
                ("err", err),
            ],
            Some(fail),
        );
        self.line(
            &format!(
                "static inline int {t}_batch_next({t}* out, xtce_pk_batch* b, \
                 xtce_pk_error* err) {{"
            ),
            0,
        );
        // Set, though decode_prefix sets it on success, since GCC can't
        // always see that (-Wmaybe-uninitialized).
        self.line("size_t used = 0;", 1);
        self.line(
            &format!(
                "XTCE_PK_TRY({t}_decode_prefix(out, b->buf + b->pos, \
                 xtce_pk_batch_remaining(b), &used, err));"
            ),
            1,
        );
        self.line("b->pos += used;", 1);
        self.line("return 0;", 1);
        self.line("}", 0);
    }

    /// Writes the definition of a packet type's _encode, which calls its
    /// _encode_into with a writer over the caller's buffer, and for one
    /// that reads the current value table its _encode_with, which calls
    /// its _encode_into_with.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `with` - Whether it reads the current value table.
    fn encode(&mut self, t: &str, with: bool) {
        let p = self.cx.p;
        let forms: &[(&str, String, &str)] = if with {
            &[
                ("", String::new(), ""),
                ("_with", format!(", const {p}Cvt* cvt"), ", cvt"),
            ]
        } else {
            &[("", String::new(), "")]
        };
        for (suffix, param, arg) in forms {
            self.blank();
            self.line(
                &format!(
                    "static inline int {t}_encode{suffix}(const {t}* p, \
                     uint8_t* buf, size_t cap, size_t* len{param}, \
                     xtce_pk_error* err) {{"
                ),
                0,
            );
            self.line(
                "xtce_pk_writer w = xtce_pk_writer_init(buf, cap, err);",
                1,
            );
            self.line(
                &format!("XTCE_PK_TRY({t}_encode_into{suffix}(p, &w{arg}));"),
                1,
            );
            self.line("*len = w.len;", 1);
            self.line("return 0;", 1);
            self.line("}", 0);
        }
    }

    /// Writes the start of a packet type's _decode_prefix or, for one that
    /// reads the current value table, of its _decode_prefix_with, which
    /// fails with XTCE_PK_NEEDS_TABLE when given no table.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `with` - Whether it reads the current value table.
    fn decode_prefix_open(&mut self, t: &str, with: bool) {
        let p = self.cx.p;
        let (suffix, param) = if with {
            ("_with", format!(", const {p}Cvt* cvt"))
        } else {
            ("", String::new())
        };
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_decode_prefix{suffix}({t}* out, const \
                 uint8_t* data, size_t len, size_t* used{param}, \
                 xtce_pk_error* err) {{"
            ),
            0,
        );
        if with {
            self.line("if (cvt == NULL)", 1);
            self.line(
                &format!(
                    "return xtce_pk_fail(err, XTCE_PK_NEEDS_TABLE, {t}_NAME, \
                     NULL);"
                ),
                2,
            );
        }
    }

    /// Writes the start of a packet type's _encode_into or, for one that
    /// reads the current value table, of its _encode_into_with, which
    /// fails with XTCE_PK_NEEDS_TABLE when given no table.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `with` - Whether it reads the current value table.
    fn encode_into_open(&mut self, t: &str, with: bool) {
        let p = self.cx.p;
        let (suffix, param) = if with {
            ("_with", format!(", const {p}Cvt* cvt"))
        } else {
            ("", String::new())
        };
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_encode_into{suffix}(const {t}* p, \
                 xtce_pk_writer* w{param}) {{"
            ),
            0,
        );
        if with {
            self.line("if (cvt == NULL)", 1);
            self.line(
                &format!(
                    "return xtce_pk_fail(w->err, XTCE_PK_NEEDS_TABLE, \
                     {t}_NAME, NULL);"
                ),
                2,
            );
        }
    }

    /// Writes, for a packet type that reads the current value table, its
    /// _decode_prefix and _encode_into, which take no table and so call
    /// the functions ending in _with with none, failing with
    /// XTCE_PK_NEEDS_TABLE.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `with` - Whether it reads the table: nothing is written if not.
    fn with_wrappers(&mut self, t: &str, with: bool) {
        if !with {
            return;
        }
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_decode_prefix({t}* out, const uint8_t* \
                 data, size_t len, size_t* used, xtce_pk_error* err) {{"
            ),
            0,
        );
        self.line(
            &format!(
                "return {t}_decode_prefix_with(out, data, len, used, NULL, \
                 err);"
            ),
            1,
        );
        self.line("}", 0);
        self.blank();
        self.line(
            &format!(
                "static inline int {t}_encode_into(const {t}* p, \
                 xtce_pk_writer* w) {{"
            ),
            0,
        );
        self.line(&format!("return {t}_encode_into_with(p, w, NULL);"), 1);
        self.line("}", 0);
    }

    /// Writes the declaration of the current value table, `<p>Cvt`, and
    /// its `_init`, when a packet reads values from it (see
    /// `docs/cvt-design.rst`, "Values the generated codecs keep, and the
    /// following packet"): one field for each parameter whose last value a
    /// packet reads, with `has_` saying whether the table has one.
    fn declare_cvt(&mut self) {
        let cx = self.cx;
        let (m, p) = (cx.m, cx.p);
        if m.kept.is_empty() {
            return;
        }
        self.blank();
        for d in [
            "/* The current value table: the last value of each parameter \
             that a packet",
            " * reads from one packet to the next, as a condition on a \
             value the packet",
            " * leaves out (undefined 37) or a calibrator's previous value \
             (ambiguous 23)",
            " * reads it. A packet's _commit records its values; decoding \
             and encoding read",
            " * it through the functions ending in _with. Several threads \
             may read one table",
            " * at once; _commit and _init need it to themselves. */",
        ] {
            self.line(d, 0);
        }
        self.line(&format!("typedef struct {p}Cvt {{"), 0);
        for k in &m.kept {
            self.line(
                &format!(
                    "bool has_{}; /* whether the table has a value of {} */",
                    k.ident, k.key
                ),
                1,
            );
            self.line(
                &format!(
                    "{} {}; /* the last value of {} */",
                    cx.ctype(&k.vtype),
                    k.ident,
                    k.key
                ),
                1,
            );
        }
        self.line(&format!("}} {p}Cvt;"), 0);
        self.blank();
        self.doc(
            "Sets each field of a current value table to its parameter's \
             initialValue, and has_ false where it has none.",
            &[("cvt", "The table.")],
            None,
        );
        self.line(
            &format!("static inline void {p}Cvt_init({p}Cvt* cvt) {{"),
            0,
        );
        self.line("memset(cvt, 0, sizeof *cvt);", 1);
        for k in &m.kept {
            let Some(v) = &k.initial else {
                continue;
            };
            let mut sets = Vec::new();
            cx.initial(
                &k.vtype,
                Some(v),
                &format!("cvt->{}", k.ident),
                false,
                &mut sets,
            );
            for x in sets {
                self.line(&x, 1);
            }
            self.line(&format!("cvt->has_{} = true;", k.ident), 1);
        }
        self.line("}", 0);
    }

    /// Writes the prototypes of the functions of a packet type that reads
    /// the current value table, _decode_with, _decode_prefix_with,
    /// _encode_into_with and _encode_with, and its _commit when there is a
    /// table.
    ///
    /// # Arguments
    ///
    /// * `t`    - The packet's C type.
    /// * `what` - What the headers call the packet.
    /// * `with` - Whether it reads the table.
    fn with_prototypes(&mut self, t: &str, what: &str, with: bool) {
        let p = self.cx.p;
        let fail = "0 on success, else the XTCE_PK_ code of the error, which \
                    is also stored in `*err`: XTCE_PK_NEEDS_TABLE when `cvt` \
                    is NULL, XTCE_PK_NO_VALUE_YET when a value it reads isn't \
                    in the table yet.";
        let err = "Receives the error's code, the field or container it \
                   concerns and its detail on failure; may be NULL.";
        let cvt = ("cvt", "The current value table.");
        if with {
            self.doc(
                &format!(
                    "Decodes a {what} as _decode does, reading values kept \
                     from earlier packets from the current value table."
                ),
                &[
                    ("out", "Receives the packet."),
                    ("data", "The packet's bytes, and any after it."),
                    ("len", "The number of bytes at `data`."),
                    cvt,
                    ("err", err),
                ],
                Some(fail),
            );
            self.line(
                &format!(
                    "static inline int {t}_decode_with({t}* out, const \
                     uint8_t* data, size_t len, const {p}Cvt* cvt, \
                     xtce_pk_error* err);"
                ),
                0,
            );
            self.doc(
                &format!(
                    "Decodes a {what} as _decode_prefix does, reading values \
                     kept from earlier packets from the current value table."
                ),
                &[
                    ("out", "Receives the packet."),
                    ("data", "The packet's bytes, and any after it."),
                    ("len", "The number of bytes at `data`."),
                    (
                        "used",
                        "Receives the number of bytes the packet takes, on \
                         success.",
                    ),
                    cvt,
                    ("err", err),
                ],
                Some(fail),
            );
            self.line(
                &format!(
                    "static inline int {t}_decode_prefix_with({t}* out, \
                     const uint8_t* data, size_t len, size_t* used, const \
                     {p}Cvt* cvt, xtce_pk_error* err);"
                ),
                0,
            );
            self.doc(
                &format!(
                    "Encodes a {what} as _encode_into does, reading values \
                     kept from earlier packets from the current value table."
                ),
                &[
                    ("p", "The packet."),
                    (
                        "w",
                        "The writer, whose `err` receives the error on \
                         failure.",
                    ),
                    cvt,
                ],
                Some(
                    "0 on success, else the XTCE_PK_ code of the error: \
                     XTCE_PK_NEEDS_TABLE when `cvt` is NULL.",
                ),
            );
            self.line(
                &format!(
                    "static inline int {t}_encode_into_with(const {t}* p, \
                     xtce_pk_writer* w, const {p}Cvt* cvt);"
                ),
                0,
            );
            self.doc(
                &format!(
                    "Encodes a {what} into a buffer as _encode does, reading \
                     values kept from earlier packets from the current value \
                     table."
                ),
                &[
                    ("p", "The packet."),
                    ("buf", "Where the packet's bytes go."),
                    ("cap", "The number of bytes at `buf`."),
                    ("len", "Receives the packet's size in bytes, on success."),
                    cvt,
                    ("err", err),
                ],
                Some(fail),
            );
            self.line(
                &format!(
                    "static inline int {t}_encode_with(const {t}* p, uint8_t* \
                     buf, size_t cap, size_t* len, const {p}Cvt* cvt, \
                     xtce_pk_error* err);"
                ),
                0,
            );
        }
        if !self.cx.m.kept.is_empty() {
            self.doc(
                &format!(
                    "Records in the current value table the values of a \
                     {what} that it keeps, once the packet is accepted; a \
                     value the packet leaves out leaves the table's as it is."
                ),
                &[("p", "The packet."), ("cvt", "The table.")],
                None,
            );
            self.line(
                &format!(
                    "static inline void {t}_commit(const {t}* p, {p}Cvt* cvt);"
                ),
                0,
            );
        }
    }

    /// Writes the definition of a packet type's _commit (see
    /// [`CEmitter::with_prototypes`]), when there is a current value table.
    ///
    /// # Arguments
    ///
    /// * `t` - The packet's C type.
    /// * `n` - The packet.
    fn commit_node(&mut self, t: &str, n: &Node) {
        let cx = self.cx;
        let p = cx.p;
        if cx.m.kept.is_empty() {
            return;
        }
        self.blank();
        self.line(
            &format!(
                "static inline void {t}_commit(const {t}* p, {p}Cvt* cvt) {{"
            ),
            0,
        );
        let fields = committed(cx.m, n);
        if fields.is_empty() {
            self.line("(void)p;", 1);
            self.line("(void)cvt;", 1);
        }
        for (name, lc, k) in fields {
            let id = &k.ident;
            if cx.local(lc).optional {
                self.line(&format!("if (p->has_{name}) {{"), 1);
                self.line(&format!("cvt->{id} = p->{name};"), 2);
                self.line(&format!("cvt->has_{id} = true;"), 2);
                self.line("}", 1);
            } else {
                self.line(&format!("cvt->{id} = p->{name};"), 1);
                self.line(&format!("cvt->has_{id} = true;"), 1);
            }
        }
        self.line("}", 0);
    }

    /// Writes the definition of a kind's _commit, which calls its
    /// member's, when there is a current value table.
    ///
    /// # Arguments
    ///
    /// * `t`       - The kind's C type.
    /// * `members` - Its members.
    fn commit_kind(&mut self, t: &str, members: &[&Node]) {
        let p = self.cx.p;
        if self.cx.m.kept.is_empty() {
            return;
        }
        self.blank();
        self.line(
            &format!(
                "static inline void {t}_commit(const {t}* p, {p}Cvt* cvt) {{"
            ),
            0,
        );
        self.line("switch (p->tag) {", 1);
        for mem in members {
            let i = &mem.ident;
            self.line(&format!("case {t}_{i}_tag:"), 1);
            self.line(&format!("{p}{i}_commit(&p->u.{i}, cvt);"), 2);
            self.line("break;", 2);
        }
        self.line("}", 1);
        self.line("}", 0);
    }

    /// Writes the statements appending a value's canonical text to the text
    /// `t`.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value.
    /// * `depth` - The indentation level.
    fn describe_value(&mut self, vt: &VType, x: &str, depth: usize) {
        let p = self.cx.p;
        match (vt.kind.as_str(), &vt.enc) {
            ("aggregate", Encoding::Aggregate(e)) => {
                self.line("xtce_pk_text_putc(t, '{');", depth);
                let fields = e.members.iter().filter(|m| m.fixed.is_none());
                for (j, m) in fields.enumerate() {
                    let sep = if j > 0 { ", " } else { "" };
                    self.line(
                        &format!(
                            "xtce_pk_text_puts(t, {});",
                            cs(&format!("{sep}{}=", m.ident))
                        ),
                        depth,
                    );
                    if m.optional {
                        self.line(
                            &format!(
                                "if (!{x}.has_{}) xtce_pk_text_puts(t, \
                                 \"none\"); else {{",
                                m.ident
                            ),
                            depth,
                        );
                    }
                    let d = depth + m.optional as usize;
                    self.describe_value(
                        &m.vtype,
                        &format!("{x}.{}", m.ident),
                        d,
                    );
                    if m.optional {
                        self.line("}", depth);
                    }
                }
                self.line("xtce_pk_text_putc(t, '}');", depth);
            }
            ("array", Encoding::Array(e)) => {
                let i = format!("i{depth}");
                self.line("xtce_pk_text_putc(t, '[');", depth);
                // `len` is checked against the storage, as callers may set
                // it.
                let cap = format!("sizeof {x}.data / sizeof {x}.data[0]");
                self.line(
                    &format!(
                        "for (size_t {i} = 0; {i} < {x}.len && {i} < {cap}; \
                         ++{i}) {{"
                    ),
                    depth,
                );
                self.line(
                    &format!("if ({i}) xtce_pk_text_puts(t, \", \");"),
                    depth + 1,
                );
                self.describe_value(
                    &e.elem,
                    &format!("{x}.data[{i}]"),
                    depth + 1,
                );
                self.line("}", depth);
                self.line("xtce_pk_text_putc(t, ']');", depth);
            }
            ("binary", _) if variable(vt) => {
                let n = format!(
                    "({x}.len < sizeof {x}.data ? {x}.len : sizeof {x}.data)"
                );
                self.line(
                    &format!("xtce_pk_text_bytes(t, {x}.data, {n});"),
                    depth,
                );
            }
            ("float", _) => {
                self.line(&format!("xtce_pk_text_double(t, {x});"), depth)
            }
            ("string", _) => self.line(
                &format!("xtce_pk_text_str(t, {x}.data, {x}.len);"),
                depth,
            ),
            ("binary", e) => self.line(
                &format!("xtce_pk_text_bytes(t, {x}.data, {});", e.bytes()),
                depth,
            ),
            ("enum", _) => {
                self.line(&format!("{p}{}_describe(t, {x});", ident(vt)), depth)
            }
            ("bool", _) => self.line(
                &format!("xtce_pk_text_puts(t, {x} ? \"true\" : \"false\");"),
                depth,
            ),
            _ if vt.wide() => self.describe_wide(vt, x, depth),
            _ if vt.signed() => {
                self.line(&format!("xtce_pk_text_int(t, {x});"), depth)
            }
            _ => self.line(&format!("xtce_pk_text_uint(t, {x});"), depth),
        }
    }

    /// Writes the statements reading a value back from the canonical text
    /// its describe writes, with the scan `s`.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for where the value goes.
    /// * `field` - The field, member or element's name, for errors.
    /// * `depth` - The indentation level.
    fn scan_value(&mut self, vt: &VType, x: &str, field: &str, depth: usize) {
        let p = self.cx.p;
        let f = cs(field);
        match (vt.kind.as_str(), &vt.enc) {
            ("aggregate", Encoding::Aggregate(e)) => {
                self.line(&format!("xtce_pk_scan_lit(s, \"{{\", {f});"), depth);
                let fields = e.members.iter().filter(|m| m.fixed.is_none());
                for (j, m) in fields.enumerate() {
                    let sep = if j > 0 { ", " } else { "" };
                    self.line(
                        &format!(
                            "xtce_pk_scan_lit(s, {}, {});",
                            cs(&format!("{sep}{}=", m.ident)),
                            cs(&m.ident)
                        ),
                        depth,
                    );
                    let at = format!("{x}.{}", m.ident);
                    if m.optional {
                        self.line("if (!xtce_pk_scan_none(s)) {", depth);
                        self.line(
                            &format!("{x}.has_{} = true;", m.ident),
                            depth + 1,
                        );
                        self.scan_value(&m.vtype, &at, &m.ident, depth + 1);
                        self.line("}", depth);
                    } else {
                        self.scan_value(&m.vtype, &at, &m.ident, depth);
                    }
                    // Given in the text, as decoding gives it.
                    if m.fill.is_some() {
                        self.line(
                            &format!("{x}.has_{} = true;", m.ident),
                            depth,
                        );
                    }
                }
                self.line(&format!("xtce_pk_scan_lit(s, \"}}\", {f});"), depth);
            }
            ("array", Encoding::Array(e)) => {
                self.line(&format!("xtce_pk_scan_lit(s, \"[\", {f});"), depth);
                self.line(&format!("{x}.len = 0;"), depth);
                let cap = format!("sizeof {x}.data / sizeof {x}.data[0]");
                self.line(
                    &format!(
                        "while (xtce_pk_scan_next(s, {x}.len, {cap}, {f})) {{"
                    ),
                    depth,
                );
                self.scan_value(
                    &e.elem,
                    &format!("{x}.data[{x}.len]"),
                    field,
                    depth + 1,
                );
                self.line(&format!("{x}.len++;"), depth + 1);
                self.line("}", depth);
            }
            ("binary", _) if variable(vt) => self.line(
                &format!(
                    "{x}.len = xtce_pk_scan_bytes(s, {x}.data, sizeof \
                     {x}.data, false, {f});"
                ),
                depth,
            ),
            ("binary", _) => self.line(
                &format!(
                    "xtce_pk_scan_bytes(s, {x}.data, sizeof {x}.data, true, \
                     {f});"
                ),
                depth,
            ),
            ("float", _) => {
                self.line(&format!("{x} = xtce_pk_scan_double(s, {f});"), depth)
            }
            ("string", _) => self.line(
                &format!(
                    "{x}.len = xtce_pk_scan_str(s, {x}.data, sizeof {x}.data, \
                     {f});"
                ),
                depth,
            ),
            ("enum", _) => self
                .line(&format!("{x} = {p}{}_scan(s, {f});", ident(vt)), depth),
            ("bool", _) => {
                self.line(&format!("{x} = xtce_pk_scan_bool(s, {f});"), depth)
            }
            _ if vt.wide() => {
                let w = if vt.signed() { "i128" } else { "u128" };
                self.line(&format!("{x} = xtce_pk_scan_{w}(s, {f});"), depth)
            }
            _ if vt.signed() => {
                let w = vt.width();
                self.line(
                    &format!(
                        "{x} = (int{w}_t)xtce_pk_scan_int(s, INT{w}_MIN, \
                         INT{w}_MAX, {f});"
                    ),
                    depth,
                )
            }
            _ => {
                let w = vt.width();
                self.line(
                    &format!(
                        "{x} = (uint{w}_t)xtce_pk_scan_uint(s, UINT{w}_MAX, \
                         {f});"
                    ),
                    depth,
                )
            }
        }
    }

    /// Writes a macro for a constant of a wide enumeration, wrapped to fit
    /// 80 columns, as the macro's lines are not reflowed.
    ///
    /// # Arguments
    ///
    /// * `name` - The macro's name.
    /// * `vt`   - The enumeration's type.
    /// * `v`    - The constant's value.
    fn wide_define(&mut self, name: &str, vt: &VType, v: i64) {
        self.line(&format!("#define {name} \\"), 0);
        self.line(&wide_lit(&BigInt::from(v), vt.signed()), 1);
    }

    /// Writes the statements appending a wide integer, or a wide
    /// enumeration's value, to the text `t` in decimal.
    ///
    /// # Arguments
    ///
    /// * `vt`    - The value's type.
    /// * `x`     - The expression for the value, a tcsxtce.h integer.
    /// * `depth` - The indentation level.
    fn describe_wide(&mut self, vt: &VType, x: &str, depth: usize) {
        let s = if vt.signed() { 'i' } else { 'u' };
        self.line("{", depth);
        self.line("char d[XTCE_INT128_STR_MAX];", depth + 1);
        self.line(&format!("xtce_{s}128_to_str({x}, d, sizeof d);"), depth + 1);
        self.line("xtce_pk_text_puts(t, d);", depth + 1);
        self.line("}", depth);
    }

    /// Writes the definitions of a kind's functions, which decode the root
    /// and its children and hand the rest to the member the tag names.
    ///
    /// # Arguments
    ///
    /// * `k` - The kind: every concrete packet derived from a root.
    fn define_kind(&mut self, k: &Kind) {
        let cx = self.cx;
        let recs = cx.recs;
        let p = cx.p;
        let root = k.root.get(recs);
        let members: Vec<&Node> =
            k.members.iter().map(|m| m.get(recs)).collect();
        let t = format!("{p}{}", k.ident);
        let with = !table_reads(cx.m, &k.root, true).is_empty();
        self.decode(&t, with);
        self.decode_prefix_open(&t, with);
        self.reader();
        self.need_hooks(&items_hooks(&root.items, recs), "err", 1);
        self.given_bindings(&k.root, &root.key, 1);
        self.read_items(&root.items, 1, &root.key, false);
        self.kind = t.clone();
        self.dispatch(&k.root, 1);
        self.line("}", 0);
        self.encode_into_open(&t, with);
        self.line("switch (p->tag) {", 1);
        for mem in &k.members {
            let i = &mem.get(recs).ident;
            self.line(&format!("case {t}_{i}_tag:"), 2);
            let call = if table_reads(cx.m, mem, false).is_empty() {
                format!("{p}{i}_encode_into(&p->u.{i}, w)")
            } else {
                format!("{p}{i}_encode_into_with(&p->u.{i}, w, cvt)")
            };
            self.line(&format!("return {call};"), 3);
        }
        self.line("}", 1);
        self.line(
            &format!(
                "return xtce_pk_fail(w->err, XTCE_PK_NO_MATCH, {t}_NAME, \
                 NULL);"
            ),
            1,
        );
        self.line("}", 0);
        self.with_wrappers(&t, with);
        self.encode(&t, with);
        self.commit_kind(&t, &members);
        self.batch(&t, &format!("{} derived", root.key));
        self.blank();
        self.line(
            &format!(
                "static inline size_t {t}_describe(const {t}* p, char* buf, \
                 size_t cap) {{"
            ),
            0,
        );
        self.switch(&t, &members, "describe", "buf, cap");
        self.line("if (cap) buf[0] = 0;", 1);
        self.line("return 0;", 1);
        self.line("}", 0);
        self.blank();
        self.line(
            &format!("static inline void {t}_scan(xtce_pk_scan* s, {t}* p) {{"),
            0,
        );
        let names: Vec<String> = members.iter().map(|m| cs(&m.ident)).collect();
        self.line(
            &format!(
                "static const char* const names[] = {{{}}};",
                names.join(", ")
            ),
            1,
        );
        self.line(
            &format!(
                "switch (xtce_pk_scan_packet(s, {}, names, {})) {{",
                cs(&k.ident),
                members.len()
            ),
            1,
        );
        for (i, mem) in members.iter().enumerate() {
            let m = &mem.ident;
            self.line(&format!("case {i}:"), 1);
            self.line(&format!("p->tag = {t}_{m}_tag;"), 2);
            self.line(&format!("{p}{m}_init(&p->u.{m});"), 2);
            self.line(&format!("{p}{m}_scan(s, &p->u.{m});"), 2);
            self.line("break;", 2);
        }
        self.line("default:", 1);
        self.line("break;", 2);
        self.line("}", 1);
        self.line("}", 0);
        self.blank();
        // Each member's function, or none stored for a tag no member has.
        for (func, out) in [
            ("alarms", "xtce_pk_alarm"),
            ("algorithms", "xtce_pk_output"),
            ("validity", "xtce_pk_validity"),
        ] {
            self.line(
                &format!(
                    "static inline int {t}_{func}(const {t}* p, {out}* out, \
                     size_t* n, xtce_pk_error* err) {{"
                ),
                0,
            );
            self.switch(&t, &members, func, "out, n, err");
            self.line("(void)out;", 1);
            self.line("(void)err;", 1);
            self.line("*n = 0;", 1);
            self.line("return XTCE_PK_OK;", 1);
            self.line("}", 0);
            self.blank();
        }
        self.line(
            &format!(
                "static inline int {t}_monitor(const {t}* p, \
                 {p}AlarmMonitor* m, double t, xtce_pk_alarm* out, size_t* n, \
                 xtce_pk_error* err) {{"
            ),
            0,
        );
        self.switch(&t, &members, "monitor", "m, t, out, n, err");
        self.line("(void)m;", 1);
        self.line("(void)t;", 1);
        self.line("(void)out;", 1);
        self.line("(void)err;", 1);
        self.line("*n = 0;", 1);
        self.line("return XTCE_PK_OK;", 1);
        self.line("}", 0);
    }

    /// Writes a switch on a kind's tag that returns what the member's own
    /// function gives.
    ///
    /// # Arguments
    ///
    /// * `t`       - The kind's C type.
    /// * `members` - Its concrete packets.
    /// * `func`    - The function, such as `describe`.
    /// * `args`    - Its arguments after the packet.
    fn switch(&mut self, t: &str, members: &[&Node], func: &str, args: &str) {
        let p = self.cx.p;
        self.line("switch (p->tag) {", 1);
        for mem in members {
            let i = &mem.ident;
            self.line(&format!("case {t}_{i}_tag:"), 2);
            self.line(&format!("return {p}{i}_{func}(&p->u.{i}, {args});"), 3);
        }
        self.line("}", 1);
    }

    /// Writes the statement setting `*used` to the bytes a decoded packet
    /// took, checking the bits after its last entry with `--resolve-open
    /// unused-bits:must-be-zero`.
    ///
    /// # Arguments
    ///
    /// * `n`     - The packet's node.
    /// * `depth` - The indentation level.
    fn used(&mut self, n: &Node, depth: usize) {
        if check_unused(self.cx.m) {
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_read_{}(r, {}, used));",
                    used_checked_name(n, self.cx.recs()),
                    cs(&n.key)
                ),
                depth,
            );
        } else {
            self.line("*used = xtce_pk_read_used(r);", depth);
        }
    }
}

impl<'m> Dispatch<'m> for CEmitter<'m> {
    fn mission(&self) -> &'m Mission {
        self.cx.m
    }

    fn criteria_test(&mut self, cs_: &Shared<Node>, depth: usize) -> String {
        let cx = self.cx;
        let recs = cx.recs;
        let c = cs_.get(recs);
        let read_acc = |lc: &Shared<Local>| cx.read_acc(lc);
        let refs: Vec<(Shared<Local>, Vec<PathStep>)> =
            c.criteria.iter().flat_map(|x| x.paths(recs)).collect();
        self.element_guards(&refs, &read_acc, "r->err", depth);
        let conds: Vec<String> =
            c.criteria.iter().map(|x| cx.term(x, &read_acc)).collect();
        let cond = match conds.len() {
            0 => "1".to_string(),
            1 => conds[0].clone(),
            _ => all_of(&conds),
        };
        self.need_hooks(&terms_hooks(&c.criteria, recs), "err", depth);
        if c.criteria.iter().any(|t| t.reads_check(recs)) {
            // Criteria on a checksum field once the checks hold.
            self.need_hooks(&checks_hooks(&c.checks, recs), "err", depth);
            self.finish(cs_, depth);
        }
        cond
    }

    fn read_derived(&mut self, cs_: &Shared<Node>, depth: usize) {
        let recs = self.cx.recs;
        let c = cs_.get(recs);
        self.need_hooks(&items_hooks(&c.items, recs), "err", depth);
        self.read_items(&c.items, depth, &c.key, false);
    }

    fn own_test(&mut self, cs_: &Shared<Node>, depth: usize) -> Option<String> {
        let cx = self.cx;
        let recs = cx.recs;
        let n = cs_.get(recs);
        if n.own_criteria.is_empty() {
            return None;
        }
        let read_acc = |lc: &Shared<Local>| cx.read_acc(lc);
        let refs: Vec<(Shared<Local>, Vec<PathStep>)> =
            n.own_criteria.iter().flat_map(|x| x.paths(recs)).collect();
        self.element_guards(&refs, &read_acc, "r->err", depth);
        Some(format!("({})", cx.terms(&n.own_criteria, &read_acc)))
    }

    fn open_if(&mut self, test: &str, depth: usize) {
        self.checked_if(test, "err", depth, true);
    }

    fn open_scope(&mut self, depth: usize) -> usize {
        self.line("{", depth);
        depth + 1
    }

    fn close(&mut self, depth: usize) {
        self.line("}", depth);
    }

    fn save(&mut self, name: &str, depth: usize) {
        self.line(&format!("xtce_pk_reader {name} = *r;"), depth);
    }

    fn restore(&mut self, name: &str, depth: usize) {
        self.line(&format!("*r = {name};"), depth);
    }

    fn declare_flag(&mut self, name: &str, depth: usize) {
        self.line(&format!("int {name};"), depth);
    }

    fn set_flag(
        &mut self,
        name: &str,
        test: &str,
        declare: bool,
        depth: usize,
    ) {
        let t = if declare { "int " } else { "" };
        self.line(&format!("{t}{name} = {};", wrapped(test)), depth);
        self.criteria_try(test, "err", depth);
    }

    fn ambiguous_if_many(&mut self, n: &Node, flags: &[String], depth: usize) {
        let sum: Vec<String> =
            flags.iter().map(|f| format!("({f} != 0)")).collect();
        self.line(&format!("if ({} > 1) {{", sum.join(" + ")), depth);
        self.line(
            &format!(
                "return xtce_pk_fail(err, XTCE_PK_AMBIGUOUS, {}, NULL);",
                cs(&n.key)
            ),
            depth + 1,
        );
        self.line("}", depth);
    }

    fn declare_best(&mut self, n: usize, depth: usize) {
        self.line(&format!("size_t best{n} = 0;"), depth);
        self.line(&format!("size_t level{n} = 0;"), depth);
        self.line(&format!("int tie{n} = 0;"), depth);
    }

    fn note_best(&mut self, n: usize, level: usize, id: usize, depth: usize) {
        self.line(&format!("if (level{n} < {level}) {{"), depth);
        self.line(&format!("level{n} = {level};"), depth + 1);
        self.line(&format!("best{n} = {id};"), depth + 1);
        self.line(&format!("tie{n} = 0;"), depth + 1);
        self.line(&format!("}} else if (level{n} == {level}) {{"), depth);
        self.line(&format!("tie{n} = 1;"), depth + 1);
        self.line("}", depth);
    }

    fn ambiguous_if_tie(&mut self, n: &Node, index: usize, depth: usize) {
        self.line(&format!("if (tie{index}) {{"), depth);
        self.line(
            &format!(
                "return xtce_pk_fail(err, XTCE_PK_AMBIGUOUS, {}, NULL);",
                cs(&n.key)
            ),
            depth + 1,
        );
        self.line("}", depth);
    }

    fn best_in(&self, n: usize, ids: &[usize]) -> String {
        let ids: Vec<String> =
            ids.iter().map(|i| format!("best{n} == {i}")).collect();
        format!("({})", ids.join(" || "))
    }

    fn own(&mut self, ns: &Shared<Node>, depth: usize) {
        let cx = self.cx;
        let recs = cx.recs;
        let n = ns.get(recs);
        let read_acc = |lc: &Shared<Local>| cx.read_acc(lc);
        if n.abstract_ {
            self.line(
                &format!(
                    "return xtce_pk_fail(err, XTCE_PK_NO_MATCH, {}, NULL);",
                    cs(&n.key)
                ),
                depth,
            );
            return;
        }
        let t = self.kind.clone();
        // What it has only as the packet.
        self.read_items(&n.own_items, depth, &n.key, false);
        if !n.own_criteria.is_empty() {
            // Assignments that a derived command replaces hold only for
            // this one.
            let refs: Vec<(Shared<Local>, Vec<PathStep>)> =
                n.own_criteria.iter().flat_map(|x| x.paths(recs)).collect();
            self.element_guards(&refs, &read_acc, "r->err", depth);
            let cond = cx.terms(&n.own_criteria, &read_acc);
            self.checked_if(&format!("!({cond})"), "err", depth, true);
            self.line(
                &format!(
                    "return xtce_pk_fail(err, XTCE_PK_NO_MATCH, {}, NULL);",
                    cs(&n.key)
                ),
                depth + 1,
            );
            self.line("}", depth);
        }
        self.need_hooks(&checks_hooks(&n.checks, recs), "err", depth);
        self.finish(ns, depth);
        for r in late_requires(ns, recs) {
            self.require(&r, &read_acc, "r->err", depth);
        }
        self.line(&format!("out->tag = {t}_{}_tag;", n.ident), depth);
        self.line("{", depth);
        self.line(
            &format!("{}{}* o = &out->u.{};", cx.p, n.ident, n.ident),
            depth + 1,
        );
        // A packet without fields leaves o unused.
        self.line("(void)o;", depth + 1);
        self.construct(n, "o", depth + 1);
        self.line("}", depth);
        self.used(n, depth);
        self.line("return 0;", depth);
    }
}

/// Says whether an array has bits between its elements, as the Python's
/// truth test of its gap does.
///
/// # Arguments
///
/// * `e` - The array's encoding.
///
/// # Returns
///
/// True for a gap another value gives, or a fixed one but 0.
fn has_gap(e: &ArrayEnc) -> bool {
    !matches!(e.gap, Count::Int(0))
}

/// Writes the places, among a whole argument's elements, of the elements
/// of the part of it a packet holds, as the items of a C array.
///
/// # Arguments
///
/// * `w` - The whole argument.
///
/// # Returns
///
/// The items, separated by commas.
fn at_list(w: &WholeArgument) -> String {
    let items: Vec<String> = w.at.iter().map(usize::to_string).collect();
    items.join(", ")
}

/// Says how encoding code reaches a packet's fields.
///
/// # Arguments
///
/// * `cx` - What the generator reads.
/// * `n`  - The packet.
///
/// # Returns
///
/// The Acc of each field, `p-><name>`, by Local, with `p->has_<name>` for
/// an optional one.
fn field_accs(cx: Cx<'_>, n: &Node) -> HashMap<Shared<Local>, Acc> {
    n.fields
        .iter()
        .map(|(name, lc)| {
            let present =
                cx.local(lc).optional.then(|| format!("p->has_{name}"));
            (
                *lc,
                Acc {
                    expr: format!("p->{name}"),
                    present,
                },
            )
        })
        .collect()
}

/// Writes the C/C++ header of a mission's packet codecs.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `source`  - The name of the XTCE documents, for the notice at the top.
/// * `prefix`  - The prefix of every C name, or `None` for the root
///               SpaceSystem's name in snake case, then `_`.
///
/// # Returns
///
/// The header's source, before it is wrapped.
///
/// # Errors
///
/// None yet: the Result is the generators' common contract.
pub fn emit(
    mission: &Mission,
    source: &str,
    prefix: Option<&str>,
) -> Result<String, Error> {
    let p = prefix.map_or_else(|| snake(&mission.name) + "_", str::to_string);
    let mut e = CEmitter {
        cx: Cx {
            m: mission,
            recs: &mission.recs,
            p: &p,
            held: false,
            except: None,
            failed: "&hook_failed_",
        },
        source,
        vtypes: Vec::new(),
        strings: Vec::new(),
        tables: Vec::new(),
        dfas: Vec::new(),
        out: Vec::new(),
        keep: None,
        keep_local: None,
        keep_at: None,
        aggs: 0,
        kind: String::new(),
    };
    e.vtypes = e.list_vtypes();
    Ok(e.emit())
}

/// Says whether C code calls a custom algorithm in a criterion, or reads a
/// value from the current value table that may have none, whose failure
/// it must check: whether it names `hook_failed_` (see [`Cx::failed`]) or
/// `no_value_yet_` (see [`Exprs::no_value_yet`]).
///
/// # Arguments
///
/// * `code` - The code.
///
/// # Returns
///
/// Whether it does.
fn calls_criterion(code: &str) -> bool {
    code.contains("hook_failed_") || code.contains("no_value_yet_")
}

/// Declares `hook_failed_`, NULL at first, at the start of each function
/// whose body uses it: the variable the calls of custom algorithms in its
/// criteria set to the name of the first whose function can't say whether
/// its criterion holds (see [`Cx::failed`]); and `no_value_yet_` likewise,
/// which reading a value the current value table has none of sets to the
/// parameter's name (see [`Exprs::no_value_yet`]). Criteria are written deep in
/// expressions of every kind, so whether a function needs it is known only
/// once the function is written; declaring it only there keeps C from
/// warning about an unused variable.
///
/// # Arguments
///
/// * `out` - The lines of the header, each whole, before wrapping; a
///           function starts with a line at the left margin beginning
///           `static inline` and ending with `{`, and ends with a line
///           holding only `}`.
fn declare_failed(out: &mut Vec<String>) {
    let mut i = 0;
    while i < out.len() {
        let line = &out[i];
        if !(line.starts_with("static inline ") && line.ends_with('{')) {
            i += 1;
            continue;
        }
        let end = (i + 1..out.len())
            .find(|&k| out[k] == "}")
            .unwrap_or(out.len());
        let body = &out[i + 1..end];
        let mut added = 0;
        if body.iter().any(|l| l.contains("no_value_yet_")) {
            debug_assert!(
                body.iter().any(|l| l.contains("XTCE_PK_NO_VALUE_TRY(")),
                "{} reads the table but never checks it",
                out[i]
            );
            out.insert(
                i + 1,
                format!("{INDENT}const char* no_value_yet_ = NULL;"),
            );
            added = 1;
        }
        let body = &out[i + 1 + added..end + added];
        let end = end + added;
        if body.iter().any(|l| l.contains("hook_failed_")) {
            // A failure recorded and never looked at would be a criterion
            // that silently doesn't hold.
            debug_assert!(
                body.iter().any(|l| l.contains("(hook_failed_")),
                "{} records failed criteria but never checks them",
                out[i]
            );
            out.insert(
                i + 1,
                format!("{INDENT}const char* hook_failed_ = NULL;"),
            );
            i = end + 2;
        } else {
            i = end + 1;
        }
    }
}

/// A C condition in the parentheses an `if` needs, adding none where it
/// is already wrapped in a pair of its own: `((x == 1))` makes clang warn
/// that the parentheses are extraneous.
///
/// # Arguments
///
/// * `cond` - The condition.
///
/// # Returns
///
/// `cond` in one pair of parentheses.
fn wrapped(cond: &str) -> String {
    // Whether the first parenthesis closes only at the end, counting none
    // in string or character constants.
    let b = cond.as_bytes();
    let (mut depth, mut quote, mut escaped) = (0usize, None, false);
    let mut whole = b.first() == Some(&b'(');
    for (i, &c) in b.iter().enumerate() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == b'\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            b'"' | b'\'' => quote = Some(c),
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 && i + 1 < b.len() {
            whole = false;
        }
    }
    if whole {
        cond.to_string()
    } else {
        format!("({cond})")
    }
}

impl<'m> ReadItems<'m> for CEmitter<'m> {
    fn read_seek(&mut self, at: &At<'_>, s: &'m Seek) {
        let cx = self.cx;
        cx.with_read(|r| self.seek(s, "read", r, at.where_, at.depth));
    }

    fn read_mark(&mut self, at: &At<'_>, id: i64) {
        self.line(&format!("size_t m{id} = r->pos;"), at.depth);
        self.line(&format!("(void)m{id};"), at.depth);
    }

    fn read_pad(&mut self, at: &At<'_>, bits: i64) {
        let w = cs(at.where_);
        self.line(
            &format!("XTCE_PK_TRY(xtce_pk_read_pad(r, {bits}, {w}));"),
            at.depth,
        );
    }

    fn read_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek) {
        let cx = self.cx;
        cx.with_read(|r| self.tail_seek(t, "read", r, at.where_, at.depth));
    }

    fn read_tail_pad(&mut self, at: &At<'_>, bits: &'m Count) {
        // The packet's last bits, which encoding fills with zeros.
        let cx = self.cx;
        let call = |n: &str, f: &str| {
            format!("XTCE_PK_TRY(xtce_pk_read_skip(r, {n}, {f}));")
        };
        cx.with_read(|r| {
            self.moves(&Amount::count(bits), &call, "r", r, at.where_, at.depth)
        });
    }

    fn read_fixed(&mut self, at: &At<'_>, f: &'m Fixed) {
        let w = cs(at.where_);
        // Each part read, and, under fixed-value-check:check, checked.
        let check = check_fixed(self.cx.m);
        let read = |me: &mut Self, b: i64, v: u64, d: usize| {
            me.line(
                &format!("XTCE_PK_TRY(xtce_pk_read_be(r, {b}, {w}, &pad));"),
                d,
            );
            if check {
                me.line(
                    &format!(
                        "if (pad != UINT64_C(0x{v:x})) return \
                         xtce_pk_fail(r->err, XTCE_PK_INVALID_VALUE, {w}, \
                         NULL);"
                    ),
                    d,
                );
            }
        };
        if !f.varies() {
            self.line("{", at.depth);
            self.line("uint64_t pad;", at.depth + 1);
            read(self, f.bits, f.parts().next().unwrap().1, at.depth + 1);
            self.line("}", at.depth);
            return;
        }
        // Each repeat's bits are the entry's, not unused bits; the gaps
        // between them are.
        let d = at.depth;
        self.line("{", d);
        self.line("uint64_t pad;", d + 1);
        let mut k = 0;
        let cx = self.cx;
        let (n, g) = cx.with_read(|r| {
            let n = self.amount(
                &Amount::count(&f.count),
                "r->err",
                &w,
                r,
                d + 1,
                false,
                &mut k,
            );
            let g = self.amount(
                &Amount::count(&f.gap),
                "r->err",
                &w,
                r,
                d + 1,
                false,
                &mut k,
            );
            (n, g)
        });
        self.line(
            &format!("for (size_t fixed_i = 0; fixed_i < {n}; fixed_i++) {{"),
            d + 1,
        );
        self.line(
            &format!(
                "if (fixed_i) XTCE_PK_TRY(xtce_pk_read_pad(r, {g}, {w}));"
            ),
            d + 2,
        );
        for (b, v) in f.parts() {
            read(self, b, v, d + 2);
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
        let read_acc = |lc: &Shared<Local>| cx.read_acc(lc);
        self.require(r, &read_acc, "r->err", at.depth);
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
        let depth = at.depth;
        if s.first {
            self.line(&format!("uint64_t s{} = 0;", lc.id), depth);
        }
        self.line("{", depth);
        self.line("uint64_t b;", depth + 1);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_read_be(r, {}, {}, &b));",
                s.bits,
                cs(&lc.name)
            ),
            depth + 1,
        );
        self.line(&format!("s{} |= b << {};", lc.id, s.shift), depth + 1);
        self.line("}", depth);
    }

    fn read_value(&mut self, at: &At<'_>, p: &ReadValue<'m>) {
        let cx = self.cx;
        cx.with_read(|r| self.read_item_value(p, at.depth, r));
    }

    fn open_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>) {
        let cx = self.cx;
        let recs = cx.recs;
        let depth = at.depth;
        let read_acc = |lc: &Shared<Local>| cx.read_acc(lc);
        for l in &c.declare {
            self.line(&format!("bool h{} = false;", l.id), depth);
            self.line(&format!("(void)h{};", l.id), depth);
            self.declare_local(l.vt(), &format!("v{}", l.id), depth);
            self.declare_raw(l, depth);
        }
        for l in &c.positions {
            self.line(&format!("size_t p{} = 0;", l.id), depth);
            self.line(&format!("(void)p{};", l.id), depth);
        }
        if let Some(text) = &c.undecodable {
            // A condition on an argument decoding hasn't read yet
            // (contradictory 79), whose value isn't declared yet: an
            // error, and the entry, never reached, still written for the
            // values it declares.
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_fail(r->err, XTCE_PK_UNDECODABLE, \
                     {}, {}));",
                    cs(at.where_),
                    cs(text)
                ),
                depth,
            );
            self.line("if (0) {", depth);
            return;
        }
        let refs: Vec<(Shared<Local>, Vec<PathStep>)> =
            c.criteria.iter().flat_map(|t| t.paths(recs)).collect();
        self.element_guards(&refs, &read_acc, "r->err", depth);
        let a = c.alternative;
        let o = Alternative::overlaid(a);
        if let Some(o) = o.as_ref().filter(|o| o.first) {
            self.line(&format!("size_t {} = r->pos;", o.start), depth);
            self.line(&format!("size_t {} = {};", o.far, o.start), depth);
        }
        let cond = criteria_cond(cx.terms(c.criteria, &read_acc));
        self.checked_if(&cond, "r->err", depth, true);
        if let Some(o) = o {
            let w = cs(at.where_);
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_read_seek(r, {}, 0, {w}));",
                    o.start
                ),
                depth + 1,
            );
        }
    }

    fn close_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>) {
        let o = Alternative::overlaid(c.alternative);
        if let Some(o) = &o {
            let f = &o.far;
            self.line(
                &format!("{f} = r->pos > {f} ? r->pos : {f};"),
                at.depth + 1,
            );
        }
        self.line("}", at.depth);
        if let Some(o) = o.filter(|o| o.last) {
            let w = cs(at.where_);
            self.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_read_seek(r, {}, 0, {w}));",
                    o.far
                ),
                at.depth,
            );
        }
    }

    fn open_copies(&mut self, at: &At<'_>, c: &Copies<'m>) {
        let cx = self.cx;
        let (l, e, depth) = (c.local, c.array, at.depth);
        let (id, f) = (l.id, cs(&l.name));
        if c.store == Store::Declare {
            self.declare_local(l.vt(), &format!("v{id}"), depth);
        }
        let n = match &e.count {
            Count::Int(k) => k.to_string(),
            Count::Dyn(d) => {
                let n = format!("n{id}");
                cx.with_read(|r| self.size_dyn(d, "r->err", &f, r, depth, &n));
                n
            }
        };
        self.line(&format!("v{id}.len = {n};"), depth);
        let i = format!("i{id}");
        self.line(&format!("for (size_t {i} = 0; {i} < {n}; ++{i}) {{"), depth);
        if has_gap(e) {
            cx.with_read(|r| self.gap(e, "read", &f, r, &i, depth + 1));
        }
        // The copy's own values are in a scope of their own.
        self.line("{", depth + 1);
    }

    fn close_copies(&mut self, at: &At<'_>, c: &Copies<'m>) {
        let (l, depth) = (c.local, at.depth);
        let dst = format!("v{0}.data[i{0}]", l.id);
        self.copy_members(&c.array.elem, &c.body.fields, &dst, depth + 2);
        self.line("}", depth + 1);
        self.line("}", depth);
        if c.store == Store::Assign {
            self.line(&format!("h{} = true;", l.id), depth);
        }
    }

    fn read_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        // Read its items from what the transform makes of its bytes.
        let cx = self.cx;
        let recs = cx.recs;
        let depth = at.depth;
        let (s, f) = (t.start, cs(&t.name));
        let raw = match &t.dyn_ {
            Some(d) => {
                // The bytes on the wire, which a value before it gives.
                self.line(&format!("size_t z{s};"), depth);
                self.line("{", depth);
                let a = Amount::Dyn(d);
                let n = cx.with_read(|r| {
                    self.amount(&a, "r->err", &f, r, depth + 1, false, &mut 0)
                });
                self.line(&format!("z{s} = {n};"), depth + 1);
                self.line("}", depth);
                format!("z{s}")
            }
            None => t.raw.unwrap_or(0).to_string(),
        };
        let has = t.raw.is_some() || t.dyn_.is_some();
        self.line(&format!("size_t k{s};"), depth);
        self.line(&format!("uint8_t t{s}[{}];", t.cap), depth);
        let id = s.to_string();
        let b = bound_call(t.decode.as_ref(), &t.decode_inputs, recs);
        let bound = cx.with_read(|r| cx.bound_hook(b, r.place, &id));
        let h = cx.transform_hook(t.decode.as_ref());
        // The use's start number tells its inputs from others in scope.
        let (ctx, _) = self.open_bound(bound, "r", &h, depth, false);
        self.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_read_binary_from{ctx}, {}, \
                 {raw}, t{s}, {}, {f}, &k{s}));",
                tf(has),
                t.cap
            ),
            depth,
        );
        self.line(
            &format!(
                "xtce_pk_reader s{s} = xtce_pk_reader_init(t{s}, \
                 k{s}, r->err);"
            ),
            depth,
        );
        self.line(&format!("xtce_pk_reader* rr{s} = r;"), depth);
        self.line(&format!("r = &s{s};"), depth);
        walk_read(self, recs, &t.items, at);
        self.line(&format!("r = rr{s};"), depth);
    }
}

/// Writes a packet's items for encoding: the generator, with the packet
/// and the accesses of its fields.
pub(super) struct CWrite<'e, 'm> {
    /// The generator.
    e: &'e mut CEmitter<'m>,
    /// The packet being encoded.
    n: &'m Node,
    /// The Acc of each of the packet's fields, by Local, and, while a copy
    /// of a repeated container is written, of each value of its entries:
    /// its member of the copy, or what the copy is fixed at.
    names: Cow<'e, HashMap<Shared<Local>, Acc>>,
}

impl<'m> CWrite<'_, 'm> {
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
        f: impl FnOnce(&mut CEmitter<'m>, CRef<'_>) -> T,
    ) -> T {
        let (cx, n, names) = (self.e.cx, self.n, &*self.names);
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
        let size = |d: &DynSize| cx.size_source(d, &place);
        f(
            self.e,
            Ref {
                size: &size,
                place: &place,
            },
        )
    }
}

impl<'m> WriteItems<'m> for CWrite<'_, 'm> {
    fn write_seek(&mut self, at: &At<'_>, s: &'m Seek) {
        self.with_write(|e, r| e.seek(s, "write", r, at.where_, at.depth));
    }

    fn write_mark(&mut self, at: &At<'_>, id: i64) {
        self.e.line(&format!("size_t m{id} = w->pos;"), at.depth);
        self.e.line(&format!("(void)m{id};"), at.depth);
    }

    fn write_fixed(&mut self, at: &At<'_>, f: &'m Fixed) {
        let be = |b: i64, v: u64| {
            format!("XTCE_PK_TRY(xtce_pk_write_be(w, {b}, UINT64_C(0x{v:x})));")
        };
        let parts: Vec<(i64, u64)> = f.parts().collect();
        if !f.varies() {
            for (b, v) in parts {
                self.e.line(&be(b, v), at.depth);
            }
            return;
        }
        let w = cs(at.where_);
        let d = at.depth;
        self.e.line("{", d);
        let mut k = 0;
        let (n, g) = self.with_write(|e, r| {
            let n = e.amount(
                &Amount::count(&f.count),
                "w->err",
                &w,
                r,
                d + 1,
                false,
                &mut k,
            );
            let g = e.amount(
                &Amount::count(&f.gap),
                "w->err",
                &w,
                r,
                d + 1,
                false,
                &mut k,
            );
            (n, g)
        });
        self.e.line(
            &format!("for (size_t fixed_i = 0; fixed_i < {n}; fixed_i++) {{"),
            d + 1,
        );
        self.e.line(
            &format!("if (fixed_i) XTCE_PK_TRY(xtce_pk_write_zeros(w, {g}));"),
            d + 2,
        );
        for (b, v) in parts {
            self.e.line(&be(b, v), d + 2);
        }
        self.e.line("}", d + 1);
        self.e.line("}", d);
    }

    fn write_zeros(&mut self, at: &At<'_>, bits: i64) {
        self.e.line(
            &format!("XTCE_PK_TRY(xtce_pk_write_zeros(w, {bits}));"),
            at.depth,
        );
    }

    fn write_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek) {
        self.with_write(|e, r| e.tail_seek(t, "write", r, at.where_, at.depth));
    }

    fn write_tail_pad(&mut self, at: &At<'_>, bits: &'m Count) {
        let call = |n: &str, _: &str| {
            format!("XTCE_PK_TRY(xtce_pk_write_zeros(w, {n}));")
        };
        self.with_write(|e, r| {
            e.moves(&Amount::count(bits), &call, "w", r, at.where_, at.depth)
        });
    }

    fn write_require(&mut self, at: &At<'_>, q: &'m Require) {
        if q.late {
            // Checked once the checks are written.
            return;
        }
        let (cx, n, names) = (self.e.cx, self.n, &*self.names);
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
        self.e.require(q, &place, "w->err", at.depth);
    }

    fn write_patch(&mut self, at: &At<'_>, c: &'m Check, early: bool) {
        let (cx, n, names) = (self.e.cx, self.n, &*self.names);
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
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
            self.e.line(&format!("uint64_t s{id};"), depth);
            self.e.line("{", depth);
            let d = depth + 1;
            self.e.line("uint8_t b[8] = {0};", d);
            self.e.line(
                "xtce_pk_writer sub = xtce_pk_writer_init(b, 8, w->err);",
                d,
            );
            self.e.line("{", d);
            self.e.line("xtce_pk_writer* w = &sub;", d + 1);
            self.e.write_place(self.n, src, &self.names, d + 1);
            self.e.line("}", d);
            self.e
                .line(&format!("s{id} = xtce_pk_segment_bits(b, {total});"), d);
            self.e.line("}", depth);
        }
        let mask = mask_hex(s.bits);
        self.e.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_write_be(w, {}, (s{id} >> \
                 {}) & UINT64_C(0x{mask})));",
                s.bits, s.shift
            ),
            depth,
        );
    }

    fn write_value(&mut self, at: &At<'_>, v: &WriteValue<'m>) {
        match v {
            WriteValue::Computed { local: lc, store } => {
                let pos = match store {
                    Store::Declare => format!("size_t l{} = w->pos;", lc.id),
                    Store::Assign => format!("l{} = w->pos;", lc.id),
                };
                self.e.line(&pos, at.depth);
                self.e.line(
                    &format!(
                        "XTCE_PK_TRY(xtce_pk_write_zeros(w, {}));",
                        lc.vt().enc.bits()
                    ),
                    at.depth,
                );
            }
            WriteValue::Whole(src) => {
                self.e.write_place(self.n, src, &self.names, at.depth)
            }
        }
    }

    fn open_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>) {
        let (cx, n, names) = (self.e.cx, self.n, &*self.names);
        let recs = cx.recs;
        for lc in &c.positions {
            self.e
                .line(&format!("size_t l{} = SIZE_MAX;", lc.id), at.depth);
        }
        let place = |lc: &Shared<Local>| cx.place(n, lc, names);
        let refs: Vec<(Shared<Local>, Vec<PathStep>)> =
            c.criteria.iter().flat_map(|t| t.paths(recs)).collect();
        self.e.element_guards(&refs, &place, "w->err", at.depth);
        let a = c.alternative;
        let o = Alternative::overlaid(a);
        if let Some(o) = o.as_ref().filter(|o| o.first) {
            let (s, f) = (&o.start, &o.far);
            self.e.line(&format!("size_t {s} = w->pos;"), at.depth);
            self.e.line(&format!("size_t {f} = {s};"), at.depth);
            self.e
                .line(&format!("uint8_t {}[{}];", o.saved, o.bytes), at.depth);
        }
        let cond = criteria_cond(cx.terms(c.criteria, &place));
        let arm = c.choice.as_ref().filter(|a| a.checked);
        let arm = arm.filter(|_| refuses_excluded(cx.m));
        if let Some(a) = arm.filter(|a| a.index == 0) {
            // The alternatives taken, for the check after the last.
            self.e.line(
                &format!("bool {}[{}] = {{false}};", a.taken(), a.count),
                at.depth,
            );
        }
        self.e.checked_if(&cond, "w->err", at.depth, true);
        if let Some(a) = arm {
            self.e.line(
                &format!("{}[{}] = true;", a.taken(), a.index),
                at.depth + 1,
            );
        }
        if let Some(o) = o {
            let w = cs(at.where_);
            self.e.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_write_overlay_open(w, {}, {}, {}, \
                     {}, {w}));",
                    o.start, o.far, o.saved, o.bytes
                ),
                at.depth + 1,
            );
        }
    }

    fn close_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>) {
        let o = Alternative::overlaid(c.alternative);
        let w = cs(at.where_);
        if let Some(o) = &o {
            self.e.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_write_overlay_close(w, {}, &{}, \
                     {}, {}, {w}));",
                    o.start, o.far, o.saved, o.bytes
                ),
                at.depth + 1,
            );
        }
        let cx = self.e.cx;
        if !c.excluded.is_empty() && refuses_excluded(cx.m) {
            // A value given for an entry left out (undefined 97).
            self.e.line("} else {", at.depth);
            let text = cs(&c.text);
            for lc in &c.excluded {
                let acc = cx.place(self.n, lc, &self.names);
                let p = acc.present.as_ref().expect("an optional field's flag");
                self.e.line(&format!("if ({p})"), at.depth + 1);
                self.e.line(
                    &format!(
                        "return xtce_pk_fail(w->err, XTCE_PK_EXCLUDED, {}, \
                         {text});",
                        cs(&cx.local(lc).name)
                    ),
                    at.depth + 2,
                );
            }
        }
        self.e.line("}", at.depth);
        if let Some(o) = o.filter(|o| o.last) {
            self.e.line(
                &format!(
                    "XTCE_PK_TRY(xtce_pk_write_seek(w, {}, 0, {w}));",
                    o.far
                ),
                at.depth,
            );
        }
        let check =
            c.choice.as_ref().and_then(|a| Some((a, a.check.as_ref()?)));
        if let Some((a, k)) = check.filter(|_| refuses_excluded(cx.m)) {
            // A value given that the group leaves out (undefined 97): why,
            // by the first alternative taken, the last for none.
            let (taken, why, d) = (a.taken(), a.why(), at.depth);
            self.e.line(
                &format!("static const char *const {why}_text[] = {{"),
                d,
            );
            for r in &k.reasons {
                self.e.line(&format!("{},", cs(r)), d + 1);
            }
            self.e.line("};", d);
            let n = a.count;
            self.e
                .line(&format!("const char *{why} = {why}_text[{n}];"), d);
            self.e.line(
                &format!("for (size_t {why}_k = {n}; {why}_k-- > 0;)"),
                d,
            );
            self.e.line(&format!("if ({taken}[{why}_k])"), d + 1);
            self.e.line(&format!("{why} = {why}_text[{why}_k];"), d + 2);
            for (lc, holding) in &k.values {
                let acc = cx.place(self.n, lc, &self.names);
                let p = acc.present.as_ref().expect("an optional field's flag");
                let t: Vec<String> =
                    holding.iter().map(|h| format!("!{taken}[{h}]")).collect();
                self.e.line(&format!("if ({p} && {})", t.join(" && ")), d);
                self.e.line(
                    &format!(
                        "return xtce_pk_fail(w->err, XTCE_PK_EXCLUDED, {}, \
                         {why});",
                        cs(&cx.local(lc).name)
                    ),
                    d + 1,
                );
            }
        }
    }

    fn open_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        self.e
            .line(&format!("size_t t{} = w->pos;", t.start), at.depth);
    }

    fn keep_transformed(&mut self, at: &At<'_>, t: &'m Transform) {
        // For checks of what follows it (see late_patch).
        let s = t.start;
        self.e.line(&format!("uint8_t p{s}[{}];", t.cap), at.depth);
        self.e.line(&format!("size_t n{s};"), at.depth);
        self.e.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_write_copy_out(w, t{s}, p{s}, {}, \
                 &n{s}, {}));",
                t.cap,
                cs(&t.name)
            ),
            at.depth,
        );
    }

    fn close_transform(&mut self, at: &At<'_>, t: &'m Transform) {
        let cx = self.e.cx;
        let (s, f, depth) = (t.start, cs(&t.name), at.depth);
        let raw = match &t.dyn_ {
            Some(d) => {
                // The bytes it must make, which a value before it gives.
                self.e.line(&format!("size_t z{s};"), depth);
                self.e.line("{", depth);
                let a = Amount::Dyn(d);
                let n = self.with_write(|e, r| {
                    e.amount(&a, "w->err", &f, r, depth + 1, false, &mut 0)
                });
                self.e.line(&format!("z{s} = {n};"), depth + 1);
                self.e.line("}", depth);
                format!("z{s}")
            }
            None => t.raw.unwrap_or(0).to_string(),
        };
        let has = t.raw.is_some() || t.dyn_.is_some();
        let id = s.to_string();
        let b = bound_call(t.encode.as_ref(), &t.encode_inputs, cx.recs);
        let bound = self.with_write(|_, r| cx.bound_hook(b, r.place, &id));
        let h = cx.transform_hook(t.encode.as_ref());
        let (ctx, d) =
            self.e
                .open_bound(bound, &format!("w, t{s}"), &h, depth, true);
        self.e.line(
            &format!(
                "XTCE_PK_TRY(xtce_pk_write_transform{ctx}, {}, {raw}, {}, \
                 {f}));",
                tf(has),
                t.out_cap,
            ),
            d,
        );
        self.e.close_bound(d, depth);
    }

    fn open_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>) {
        let cx = self.e.cx;
        let (l, e, d) = (c.copies.local, c.copies.array, at.depth);
        let (id, f) = (l.id, cs(&l.name));
        let acc = cx.place(self.n, c.source.local, &self.names);
        if let (Source::Field { present: true }, Some(p)) =
            (&c.source.source, &acc.present)
        {
            self.e.line(
                &format!(
                    "if (!{p}) return xtce_pk_fail(w->err, \
                     XTCE_PK_MISSING, {f}, NULL);"
                ),
                d,
            );
        }
        let x = acc.expr;
        self.e.line("{", d);
        let n = match &e.count {
            Count::Int(k) => k.to_string(),
            Count::Dyn(dy) => {
                let n = format!("n{id}");
                self.with_write(|me, r| {
                    me.size_dyn(dy, "w->err", &f, r, d + 1, &n)
                });
                n
            }
        };
        // Copies that encoding writes one value into
        // (repeat-encode:same-value) are given that one.
        let i = format!("i{id}");
        let (want, copy) = if e.same {
            ("1".to_string(), "0".to_string())
        } else {
            (n.clone(), i.clone())
        };
        self.e.line(
            &format!(
                "if ({x}.len != {want}) return xtce_pk_fail(w->err, \
                 XTCE_PK_BAD_SIZE, {f}, NULL);"
            ),
            d + 1,
        );
        self.e
            .line(&format!("for (size_t {i} = 0; {i} < {n}; ++{i}) {{"), d + 1);
        if has_gap(e) {
            self.with_write(|me, r| me.gap(e, "write", &f, r, &i, d + 2));
        }
        let names = self.names.to_mut();
        for en in &c.entries {
            let last = en.path.last().expect("a member");
            let acc = match &last.fixed {
                Some(fx) => Acc::new(cx.literal(&last.vtype, &fx.value)),
                None => {
                    // There when every member leading to it that a copy
                    // may lack, which an IncludeCondition holds, is.
                    let (mut x, mut has) =
                        (format!("{x}.data[{copy}]"), Vec::new());
                    for m in &en.path {
                        if m.optional {
                            has.push(format!("{x}.has_{}", m.ident));
                        }
                        x = format!("{x}.{}", m.ident);
                    }
                    Acc {
                        expr: x,
                        present: match has.len() {
                            0 => None,
                            1 => has.pop(),
                            _ => Some(format!("({})", has.join(" && "))),
                        },
                    }
                }
            };
            names.insert(en.local, acc);
        }
    }

    fn close_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>) {
        let names = self.names.to_mut();
        for en in &c.entries {
            names.remove(&en.local);
        }
        self.e.line("}", at.depth + 1);
        self.e.line("}", at.depth);
    }
}

/// Gives the condition an `xtce_pk_cmp_if` or `xtce_pk_cmp_uf` call's
/// result makes for a comparison operator, evaluating the call once: the
/// call gives -1, 0 or 1, or 2 where the float is NaN, when only `!=`
/// holds.
///
/// # Arguments
///
/// * `call` - The call, comparing the integer with the float.
/// * `op`   - The operator, the integer on its left.
///
/// # Returns
///
/// The condition.
fn int_float_holds(call: &str, op: &str) -> String {
    match op {
        "==" => format!("{call} == 0"),
        "!=" => format!("{call} != 0"),
        "<" => format!("{call} == -1"),
        ">" => format!("{call} == 1"),
        // -1 or 0, and 0 or 1, as unsigned numbers at most 1.
        "<=" => format!("(unsigned)({call} + 1) <= 1u"),
        _ => format!("(unsigned)({call}) <= 1u"),
    }
}

/// Gives the operator that compares two values the other way round, so
/// that `a op b` is `b flipped_op(op) a`.
///
/// # Arguments
///
/// * `op` - The comparison operator.
///
/// # Returns
///
/// The flipped operator.
fn flipped_op(op: &str) -> &str {
    match op {
        "<" => ">",
        "<=" => ">=",
        ">" => "<",
        ">=" => "<=",
        o => o,
    }
}

#[cfg(test)]
mod wrapped_tests {
    use super::wrapped;

    #[test]
    fn one_pair_only() {
        assert_eq!(wrapped("x == 1"), "(x == 1)");
        assert_eq!(wrapped("(x == 1)"), "(x == 1)");
        assert_eq!(wrapped("(a) && (b)"), "((a) && (b))");
        assert_eq!(wrapped("(a == \"(\") && (b)"), "((a == \"(\") && (b))");
        assert_eq!(wrapped("(a == ')')"), "(a == ')')");
        assert_eq!(wrapped("f(x)"), "(f(x))");
    }
}
