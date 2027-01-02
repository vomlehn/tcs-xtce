//! Helpers shared by the generators: ported from the Python parser's
//! `common.py`, which it replaced, giving the same text.
//!
//! What `tcsxtce-parse` has already, the hooks that criteria, checks and
//! entries call and the sizes of strings on the wire, is re-exported from
//! it rather than written again.

use std::sync::Arc;

use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};
use tcsxtce_parse::dump::{self, Shared};
use tcsxtce_parse::model::TagUnit;
use tcsxtce_parse::model::{
    AggregateEnc, AlarmSite, CalCase, Calibrator, Check, CopyField,
    DerivedPick, DynSize, Encoding, Expr, FloatEnc, Hook, HookInput, Input,
    IntEnc, Item, Kept, Lit, Local, Mission, Node, Num, Order, PathStep,
    Records, Require, Seek, Spec, Stream, TableRead, Term, VType, Watched,
    XformEnc,
};
use tcsxtce_parse::names::{camel, snake};
use tcsxtce_parse::pyfmt;

use super::expr::{Exprs, PlaceOf};

pub use tcsxtce_parse::compile::mission::{
    checks_hooks, items_hooks, term_hooks, terms_hooks,
};
pub use tcsxtce_parse::compile::types::field_range;
pub use tcsxtce_parse::text::{
    code_unit, encode_text, find_unit, whole_field, wire_cap,
};

/// The tcs-xtce repository, which every generated file names.
pub const REPOSITORY: &str = "https://github.com/vomlehn/tcs-xtce";
/// The packet runtime's crate, which every generated file names.
pub const RUNTIME_CRATE: &str = "https://crates.io/crates/tcsxtce";

/// The widest line of generated code.
pub const WIDTH: usize = 80;

/// A language the generators write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// Rust.
    Rust,
    /// C and C++, which share one header.
    C,
    /// Python.
    Python,
}

/// Writes what a node's inheritance fixes, as its generated type's
/// comment says it: each value's qualified name and its value in
/// canonical text, once each, in the order first found, a value fixed
/// the same in several copies of an included container saying how many.
/// The manual ("Values fixed by inheritance" in docs/tcs-xtce.rst)
/// declares the form stable, for tools that read generated code: change
/// it only with the manual and the tests that check it.
///
/// # Arguments
///
/// * `fixed` - Each fixed value and what it is fixed to.
/// * `quote` - What the language's comments put around a name.
///
/// # Returns
///
/// The sentence, or `None` if nothing is fixed.
pub fn fixed_by_inheritance<'a>(
    fixed: impl IntoIterator<Item = (&'a Local, &'a Lit)>,
    quote: &str,
) -> Option<String> {
    let mut seen: Vec<((String, String), usize)> = Vec::new();
    for (l, v) in fixed {
        let f = (l.key.clone(), canonical_lit(v, l.vt()));
        match seen.iter_mut().find(|(g, _)| *g == f) {
            Some((_, n)) => *n += 1,
            None => seen.push((f, 1)),
        }
    }
    if seen.is_empty() {
        return None;
    }
    let terms: Vec<String> = seen
        .iter()
        .map(|((name, value), n)| match n {
            1 => format!("{quote}{name}{quote} = {value}"),
            n => format!(
                "{quote}{name}{quote} = {value} in each of its {n} copies"
            ),
        })
        .collect();
    Some(format!("Fixed by its inheritance: {}.", terms.join(", ")))
}

/// Gives a value as describe writes it (the manual's "Canonical text"),
/// for comments that name values, such as what inheritance fixes.
///
/// # Arguments
///
/// * `v`  - The value.
/// * `vt` - Its type.
///
/// # Returns
///
/// The text.
pub fn canonical_lit(v: &Lit, vt: &VType) -> String {
    let mut out = String::new();
    // Writing to a String never fails.
    let _ = write_canonical(v, vt, &mut out);
    out
}

/// Writes a value as describe does, for [`canonical_lit`].
///
/// # Arguments
///
/// * `v`   - The value.
/// * `vt`  - Its type.
/// * `out` - Where to write it.
///
/// # Errors
///
/// Any error from `out`.
fn write_canonical(v: &Lit, vt: &VType, out: &mut String) -> std::fmt::Result {
    use std::fmt::Write as _;
    use tcsxtce::packet::{describe_bytes, describe_f64, describe_str};
    match (vt.kind.as_str(), v) {
        ("float", _) => describe_f64(lit_f64(v), out),
        ("bool", _) => {
            out.write_str(if lit_truth(v) { "true" } else { "false" })
        }
        ("enum", Lit::Int(i)) => match i.to_i64() {
            Some(n) => tcsxtce::scan::describe_enum(&vt.labels, n, out),
            None => write!(out, "{i}"),
        },
        ("string", Lit::Str(s)) => describe_str(s, out),
        ("binary", Lit::Bytes(b)) => describe_bytes(b, out),
        ("array", Lit::Array(items)) => {
            out.write_char('[')?;
            for (i, e) in items.iter().enumerate() {
                if i > 0 {
                    out.write_str(", ")?;
                }
                write_canonical(e, vt.elem(), out)?;
            }
            out.write_char(']')
        }
        ("aggregate", Lit::Aggregate(items)) => {
            let Encoding::Aggregate(e) = &vt.enc else {
                return out.write_str(&lit_repr(v));
            };
            out.write_char('{')?;
            let mut first = true;
            for (m, item) in e.members.iter().zip(items) {
                if m.fixed.is_some() {
                    continue;
                }
                if !first {
                    out.write_str(", ")?;
                }
                first = false;
                write!(out, "{}=", m.ident)?;
                match item {
                    Some(x) => write_canonical(x, &m.vtype, out)?,
                    None => out.write_str("none")?,
                }
            }
            out.write_char('}')
        }
        (_, Lit::Int(i)) => write!(out, "{i}"),
        _ => out.write_str(&lit_repr(v)),
    }
}

/// Gives the reading of `--resolve-open frames-given` (undefined 188) a
/// fixed frame stream's synchronizer takes, as each runtime names it.
///
/// # Arguments
///
/// * `given` - The model's reading: `reject`, `locked-only` or
///             `from-locking-frame`; any other text is read as `reject`,
///             the most restrictive.
///
/// # Returns
///
/// The Rust runtime's `FramesGiven` variant, the C runtime's
/// `XTCE_PK_FRAMES_*` constant and the Python runtime's name, in that
/// order.
pub fn frames_given(given: &str) -> (&'static str, &'static str, &'static str) {
    match given {
        "locked-only" => {
            ("LockedOnly", "XTCE_PK_FRAMES_LOCKED_ONLY", "locked-only")
        }
        "from-locking-frame" => (
            "FromLockingFrame",
            "XTCE_PK_FRAMES_FROM_LOCKING",
            "from-locking-frame",
        ),
        _ => ("Reject", "XTCE_PK_FRAMES_REJECT", "reject"),
    }
}

/// Gives the reading of `--resolve-open frame-too-long` (undefined 193)
/// a variable frame stream's synchronizer takes, as each runtime names
/// it.
///
/// # Arguments
///
/// * `reading` - The model's reading: `truncate` or `reject`; any other
///               text is read as `reject`, the most restrictive.
///
/// # Returns
///
/// The Rust runtime's `LongFrames` variant, the C runtime's
/// `XTCE_PK_LONG_*` constant and the Python runtime's name, in that
/// order.
pub fn long_frames(
    reading: &str,
) -> (&'static str, &'static str, &'static str) {
    match reading {
        "truncate" => ("Truncate", "XTCE_PK_LONG_TRUNCATE", "truncate"),
        _ => ("Reject", "XTCE_PK_LONG_REJECT", "reject"),
    }
}

/// Names the runtimes' integer encoding of an XTCE integer encoding: BCD
/// values are decoded to unsigned ones.
///
/// # Arguments
///
/// * `encoding` - The XTCE encoding, such as `twosComplement`.
///
/// # Returns
///
/// The runtimes' name, such as `TwosComplement`.
///
/// # Panics
///
/// For an encoding XTCE doesn't have, which the parser never gives.
pub fn encoding_name(encoding: &str) -> &'static str {
    match encoding {
        "unsigned" | "BCD" | "packedBCD" => "Unsigned",
        "twosComplement" => "TwosComplement",
        "signMagnitude" => "SignMagnitude",
        "onesComplement" => "OnesComplement",
        e => panic!("unknown integer encoding {e}"),
    }
}

/// Writes a double literal in a language, infinities and NaN included.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `x`    - The value.
///
/// # Returns
///
/// A finite value's literal, with a decimal point or exponent so that it
/// is a float in every language; or the language's own name for an
/// infinity or NaN: Rust's `f64::INFINITY`, `f64::NEG_INFINITY` and
/// `f64::NAN`, C's `INFINITY`, `-INFINITY` and `NAN` (from math.h, which
/// tcsxtce.h includes), and Python's `float('inf')`, `float('-inf')` and
/// `float('nan')`.
pub fn flt(lang: Lang, x: f64) -> String {
    let name = if x.is_nan() {
        ("f64::NAN", "NAN", "float('nan')")
    } else if x == f64::INFINITY {
        ("f64::INFINITY", "INFINITY", "float('inf')")
    } else if x == f64::NEG_INFINITY {
        ("f64::NEG_INFINITY", "-INFINITY", "float('-inf')")
    } else {
        return dump::float(x);
    };
    match lang {
        Lang::Rust => name.0,
        Lang::C => name.1,
        Lang::Python => name.2,
    }
    .into()
}

/// Writes the time a transformed time's decoding algorithm gives, in
/// seconds, after its units, scale and offset
/// (`time-scale-order:after-transform`): an expression valid in Rust, C
/// and Python.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `e`    - The transformed time's encoding.
/// * `x`    - The expression for what the algorithm gives, a double.
///
/// # Returns
///
/// `x`, or `(x * scale + offset)` when they change it.
pub fn scaled_time(lang: Lang, e: &XformEnc, x: &str) -> String {
    if (e.scale, e.offset) == (1.0, 0.0) {
        return x.to_string();
    }
    format!("({x} * {} + {})", flt(lang, e.scale), flt(lang, e.offset))
}

/// Writes what a transformed time's encoding algorithm is given for a
/// time in seconds, undoing its units, scale and offset: the inverse of
/// [`scaled_time`].
///
/// # Arguments
///
/// * `lang` - The language.
/// * `e`    - The transformed time's encoding.
/// * `x`    - The expression for the time in seconds, a double.
///
/// # Returns
///
/// `x`, or `((x - offset) / scale)` when they change it.
pub fn unscaled_time(lang: Lang, e: &XformEnc, x: &str) -> String {
    if (e.scale, e.offset) == (1.0, 0.0) {
        return x.to_string();
    }
    format!("(({x} - {}) / {})", flt(lang, e.offset), flt(lang, e.scale))
}

/// Names the runtimes' integer encoding of a type's integer encoding.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is an IntEnc.
///
/// # Returns
///
/// The runtimes' name of its encoding.
///
/// # Panics
///
/// If the type's encoding isn't an integer's.
pub fn int_enc(vt: &VType) -> &'static str {
    match &vt.enc {
        Encoding::Int(e) => encoding_name(&e.encoding),
        _ => panic!("int_enc of a type that is not encoded as an integer"),
    }
}

/// Says whether a type's integer or float encoding is little endian in
/// whole bytes.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is; false for any other encoding.
pub fn le(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Int(e) => e.little_endian(),
        Encoding::Float(e) => e.little_endian(),
        _ => false,
    }
}

/// An integer or float encoding, whose raw bits the runtimes read and
/// write alike.
pub trait RawEnc {
    /// Gives its size in bits.
    ///
    /// # Returns
    ///
    /// The bits.
    fn bits(&self) -> i64;

    /// Gives its byte order.
    ///
    /// # Returns
    ///
    /// The order.
    fn order(&self) -> &Order;

    /// Says whether its least significant bit is first.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn lsb(&self) -> bool;

    /// Says whether it is little endian in whole bytes.
    ///
    /// # Returns
    ///
    /// Whether its order is `le`.
    fn little_endian(&self) -> bool {
        *self.order() == Order::Le
    }
}

impl RawEnc for IntEnc {
    fn bits(&self) -> i64 {
        self.bits
    }

    fn order(&self) -> &Order {
        &self.order
    }

    fn lsb(&self) -> bool {
        self.lsb
    }
}

impl RawEnc for FloatEnc {
    fn bits(&self) -> i64 {
        self.bits
    }

    fn order(&self) -> &Order {
        &self.order
    }

    fn lsb(&self) -> bool {
        self.lsb
    }
}

/// Gives the value a size or location uses (`size` for a DynSize), and how
/// generated code reaches a Local (`place`), for calibrators and for size
/// code that checks first that the elements it reads are there.
///
/// `P` is what `place` gives: the text of an expression, or what a
/// generator keeps of one.
pub struct Ref<'a, P = String> {
    /// Gives the expression for the value a DynSize uses.
    pub size: &'a (dyn Fn(&DynSize) -> String + Sync + 'a),
    /// Gives how generated code reaches a Local.
    pub place: &'a (dyn Fn(&Shared<Local>) -> P + Sync + 'a),
}

impl<P> Clone for Ref<'_, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for Ref<'_, P> {}

impl<P> Ref<'_, P> {
    /// Gives the expression for the value a DynSize uses.
    ///
    /// # Arguments
    ///
    /// * `d` - The DynSize.
    ///
    /// # Returns
    ///
    /// The expression.
    pub fn call(&self, d: &DynSize) -> String {
        (self.size)(d)
    }
}

/// Names a MathOperationCalibrator operator as the Rust runtime's
/// MathOperator does; the C runtime's `XTCE_PK_OP_` names are made from
/// it ([`c_op`]). `+`, `-` and `*` are plain arithmetic, and have none.
///
/// # Arguments
///
/// * `op` - The operator, as XTCE writes it.
///
/// # Returns
///
/// The name, such as `RevPow` for `y^x`.
///
/// # Panics
///
/// For an operator XTCE doesn't have, which the parser never gives.
pub fn math_op(op: &str) -> &'static str {
    match op {
        "/" => "Div",
        "%" => "Mod",
        "^" => "Pow",
        "y^x" => "RevPow",
        "ln" => "Ln",
        "log" => "Log10",
        "e^x" => "Exp",
        "1/x" => "Inv",
        "x!" => "Factorial",
        "tan" => "Tan",
        "cos" => "Cos",
        "sin" => "Sin",
        "atan" => "Atan",
        "atan2" => "Atan2",
        "acos" => "Acos",
        "asin" => "Asin",
        "tanh" => "Tanh",
        "cosh" => "Cosh",
        "sinh" => "Sinh",
        "atanh" => "Atanh",
        "acosh" => "Acosh",
        "asinh" => "Asinh",
        "<<" => "Shl",
        ">>" => "Shr",
        "&" => "BitAnd",
        "|" => "BitOr",
        "xor" => "BitXor",
        "~" => "BitNot",
        "&&" => "And",
        "||" => "Or",
        "!" => "Not",
        "abs" => "Abs",
        "div" => "EuclidDiv",
        "int" => "Trunc",
        ">" => "Gt",
        ">=" => "Ge",
        "<" => "Lt",
        "<=" => "Le",
        "==" => "Eq",
        "!=" => "Ne",
        "min" => "Min",
        "max" => "Max",
        // % read as truncated (--resolve-open modulo-sign:truncated).
        "rem" => "Rem",
        // % read as Euclidean (--resolve-open modulo-sign:euclidean).
        "emod" => "EuclidMod",
        // Written as plain arithmetic but where undefined operations fail
        // (--resolve-open undefined-arithmetic:runtime-error).
        "+" => "Add",
        "-" => "Sub",
        "*" => "Mul",
        o => panic!("unknown MathOperation operator {o}"),
    }
}

/// Names a MathOperationCalibrator operator as the C runtime does.
///
/// # Arguments
///
/// * `op` - The operator, as XTCE writes it.
///
/// # Returns
///
/// `XTCE_PK_OP_` and its [`math_op`] name in upper snake case, such as
/// `XTCE_PK_OP_REV_POW`.
pub fn c_op(op: &str) -> String {
    let mut out = String::from("XTCE_PK_OP_");
    for (i, c) in math_op(op).chars().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            out.push('_');
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

/// Finds the polynomials and splines in a calibrator.
///
/// # Arguments
///
/// * `cal` - The calibrator, if any.
///
/// # Returns
///
/// The polynomials and splines it uses, a context calibrator's cases'
/// first and its default's last; none for another kind.
pub fn leaf_calibrators(cal: Option<&Calibrator>) -> Vec<&Calibrator> {
    match cal {
        Some(Calibrator::Context(c)) => {
            let mut out: Vec<&Calibrator> = c
                .cases
                .iter()
                .flat_map(|case| {
                    let inner = match case {
                        CalCase::Bound(_, x) | CalCase::Unbound(_, _, x) => x,
                    };
                    leaf_calibrators(Some(inner))
                })
                .collect();
            out.extend(leaf_calibrators(c.default.as_deref()));
            out
        }
        Some(c @ (Calibrator::Poly(_) | Calibrator::Spline(_))) => vec![c],
        Some(Calibrator::Direct(d)) => leaf_calibrators(Some(&d.curve)),
        _ => Vec::new(),
    }
}

/// Writes the expression converting a value to a double, for a
/// calibrator, an algorithm or an alarm.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `x`    - The expression for the value.
/// * `lang` - The language.
///
/// # Returns
///
/// The expression. An integer of more than 64 bits is rounded to the
/// nearest double, ties to even, as Rust's `as` converts.
pub fn math_value(vt: &VType, x: &str, lang: Lang) -> String {
    let k = vt.kind.as_str();
    if vt.wide() {
        return match lang {
            Lang::Rust => {
                let e = if k == "enum" { ".0" } else { "" };
                format!("(({x}{e}) as f64)")
            }
            Lang::C => {
                let s = if vt.signed() { 'i' } else { 'u' };
                format!("xtce_{s}128_to_f64({x})")
            }
            Lang::Python => format!("pk.int_float({x})"),
        };
    }
    match (lang, k) {
        (Lang::Rust, "float") => format!("({x})"),
        (Lang::Rust, "enum") => format!("(({x}).0 as f64)"),
        (Lang::Rust, "bool") => format!("(if {x} {{ 1.0 }} else {{ 0.0 }})"),
        (Lang::Rust, _) => format!("(({x}) as f64)"),
        (Lang::C, "bool") => format!("(({x}) ? 1.0 : 0.0)"),
        (Lang::C, _) => format!("((double)({x}))"),
        (Lang::Python, "bool") => format!("(1.0 if {x} else 0.0)"),
        (Lang::Python, _) => format!("float({x})"),
    }
}

/// Says whether the runtimes' plain reader and writer (`be` and `le`)
/// handle an integer or float encoding: most significant bit first, big
/// endian or little endian in whole bytes, at most 64 bits.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// Whether they do.
pub fn fast_order(e: &impl RawEnc) -> bool {
    !e.lsb()
        && e.bits() <= 64
        && (*e.order() == Order::Be
            || (*e.order() == Order::Le && e.bits() % 8 == 0))
}

/// How the runtimes read and write the raw value of an integer or float
/// encoding, as [`raw_call`] chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawCall {
    /// With the fast calls, `"be"` or `"le"`: see [`fast_order`].
    Fast(&'static str),
    /// With the calls for SPP's little-endian order.
    LeSpp,
    /// With the calls for Yamcs's little-endian layout.
    LeYamcs,
    /// Bit by bit, in the encoding's bit and byte order.
    Ordered,
}

/// Chooses how the runtimes read and write the raw value of an integer or
/// float encoding, which every language's generated code decides alike.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// The calls to use.
pub fn raw_call(e: &impl RawEnc) -> RawCall {
    if fast_order(e) {
        RawCall::Fast(if e.little_endian() { "le" } else { "be" })
    } else if let Order::LeSpp = e.order() {
        RawCall::LeSpp
    } else if let Order::LeYamcs = e.order() {
        RawCall::LeYamcs
    } else {
        RawCall::Ordered
    }
}

/// Says how a value of a type is rounded to an integer, as
/// `--resolve-open calibrated-rounding` chose for the mission (see
/// `tcsxtce_parse::resolve::rounding`).
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// How.
pub fn rounding(vt: &VType, mission: &Mission) -> Rounding {
    let reading = mission
        .resolve_open
        .iter()
        .find_map(|r| r.strip_prefix("calibrated-rounding:"))
        .unwrap_or("reject");
    Rounding::of(tcsxtce_parse::resolve::rounding(
        tcsxtce_parse::resolve::round_all(reading),
        vt.calibrator.is_some(),
    ))
}

/// How a value is rounded to an integer, as the runtime's
/// `tcsxtce::packet::Rounding` has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    /// Half away from zero.
    HalfAway,
    /// Half up, towards +infinity; a value that rounds below 0 is out of
    /// range for an unsigned integer, decoded or encoded.
    HalfUp,
    /// Towards zero.
    Trunc,
    /// Half to even.
    HalfEven,
}

impl Rounding {
    /// Gives the rounding the runtime's is.
    ///
    /// # Arguments
    ///
    /// * `r` - The runtime's rounding.
    ///
    /// # Returns
    ///
    /// The rounding.
    ///
    /// # Panics
    ///
    /// For a rounding the runtime has and the generators don't know, which
    /// a new one would be until they are taught it.
    pub fn of(r: tcsxtce_parse::packet::Rounding) -> Rounding {
        use tcsxtce_parse::packet::Rounding as R;
        match r {
            R::HalfAway => Rounding::HalfAway,
            R::HalfUp => Rounding::HalfUp,
            R::Trunc => Rounding::Trunc,
            R::HalfEven => Rounding::HalfEven,
            _ => panic!("the generators don't know the rounding {r:?}"),
        }
    }
}

/// Gives the bounds of the values a calibrated integer's type holds by
/// its own `sizeInBits` and `signed` where they are narrower than its
/// generated field's: encoding refuses a value past them with OutOfRange
/// before the inverse calibrator could make it a raw value that decodes
/// to another value, or fails to decode.
///
/// # Arguments
///
/// * `vt` - The integer's type.
///
/// # Returns
///
/// The smallest value, where the field holds smaller ones, and the
/// largest, where the field holds larger ones.
pub fn past_type_bounds(vt: &VType) -> (Option<BigInt>, Option<BigInt>) {
    let (lo, lim) = tcsxtce_parse::compile::types::eng_limits(vt);
    let (flo, fhi) = field_range(vt);
    let hi = lim - 1;
    ((lo > flo).then_some(lo), (hi < fhi).then_some(hi))
}

/// Gives the test that a calibrated integer's value is outside the
/// values its type holds by its own `sizeInBits` and `signed`, though its
/// wider generated field holds it (see [`past_type_bounds`]), for a field
/// of a native integer type.
///
/// # Arguments
///
/// * `vt` - The integer's type.
/// * `x`  - The expression for the value, in the field's type.
///
/// # Returns
///
/// The test, comparing `x` with integer literals, in a form Rust, C and
/// C++ all read; `None` when the field holds only what the type does.
pub fn past_type(vt: &VType, x: &str) -> Option<String> {
    let (lo, hi) = past_type_bounds(vt);
    let tests: Vec<String> = [
        lo.map(|v| format!("{x} < {v}")),
        hi.map(|v| format!("{x} > {v}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!tests.is_empty()).then(|| tests.join(" || "))
}

/// Gives the engineering bounds a calibrated integer is rounded into.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `vt`   - The integer's type.
///
/// # Returns
///
/// Its least value and the bound above its greatest, as double literals;
/// infinity for a bound a double can't hold.
pub fn eng_bounds(lang: Lang, vt: &VType) -> (String, String) {
    let (lo, lim) = tcsxtce_parse::compile::types::eng_limits(vt);
    let f = |b: &BigInt| flt(lang, b.to_f64().unwrap_or(f64::INFINITY));
    (f(&lo), f(&lim))
}

/// Says whether the generated encoders refuse a value given for a field
/// of an entry whose include condition doesn't hold, which is left out of
/// the packet, as `--resolve-open excluded-value:runtime-error`, the
/// default, asks (undefined 97); `excluded-value:ignore` drops it.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether they do.
pub fn refuses_excluded(mission: &Mission) -> bool {
    !resolved(mission, "excluded-value:ignore")
}

/// Says whether the generated `decode` functions ignore bytes after the
/// packet, as `--resolve-open trailing-data:ignore-trailing` asks, rather
/// than fail with `Trailing` (undefined 92).
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether they do.
pub fn ignores_trailing(mission: &Mission) -> bool {
    resolved(mission, "trailing-data:ignore-trailing")
}

/// Says whether the generated decoders check that the bits no entry
/// occupies are zero, as `--resolve-open unused-bits:must-be-zero` asks.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether they do.
pub fn check_unused(mission: &Mission) -> bool {
    resolved(mission, "unused-bits:must-be-zero")
}

/// Names the reader's function that gives the bytes a decoded packet took
/// after checking, as `--resolve-open unused-bits:must-be-zero` asks, that
/// the bits no entry occupies are zero: `used_checked_fill` where the
/// packet's last byte, where it isn't whole, holds a value that fills
/// octets from their least significant bit, whose unused bits are the
/// byte's most significant ones (see `layout::tail_fill`), and
/// `used_checked` otherwise.
///
/// # Arguments
///
/// * `n`    - The packet's node.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The function's name, as Rust and Python call it; C's is it after
/// `xtce_pk_read_`.
pub fn used_checked_name(n: &Node, recs: &Records) -> &'static str {
    let mut items = n.base.map_or_else(Vec::new, |b| b.all_items(recs));
    items.extend(n.items.iter().cloned());
    items.extend(n.own_items.iter().cloned());
    if tcsxtce_parse::compile::layout::tail_fill(&items, recs) == Some(true) {
        "used_checked_fill"
    } else {
        "used_checked"
    }
}

/// Says how the generated decoders pick the packet among the containers
/// or meta-commands derived from one whose criteria hold, as
/// `--resolve-open derived-match` reads it.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The pick.
pub fn derived_pick(mission: &Mission) -> DerivedPick {
    DerivedPick::of(
        mission
            .resolve_open
            .iter()
            .find_map(|r| r.strip_prefix("derived-match:"))
            .unwrap_or("reject"),
    )
}

/// Says whether a node derived from one is tried in decoding: one that
/// failed to compile is left out.
///
/// # Arguments
///
/// * `n` - The node.
///
/// # Returns
///
/// Whether it is tried.
pub fn tried(n: &Node) -> bool {
    !n.error.as_deref().is_some_and(|e| !e.is_empty())
}

/// Lists, under `--resolve-open derived-match:runtime-error`, the nodes
/// derived from one whose criteria the generated decoder tests together
/// before taking any, to fail with Ambiguous where more than one hold:
/// those tried that aren't Messages, which are tried after them, where
/// there are two or more.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `n`       - The node decoded.
///
/// # Returns
///
/// The nodes, empty unless that reading is chosen.
pub fn counted(mission: &Mission, n: &Node) -> Vec<Shared<Node>> {
    if derived_pick(mission) != DerivedPick::RuntimeError {
        return Vec::new();
    }
    let out: Vec<Shared<Node>> = n
        .children
        .iter()
        .filter(|c| {
            let c = c.get(&mission.recs);
            tried(c) && !c.message
        })
        .copied()
        .collect();
    // One alone can't be ambiguous.
    if out.len() < 2 {
        return Vec::new();
    }
    out
}

/// Says how a kind's decoder picks the packet, for its documentation, as
/// `--resolve-open derived-match` reads it.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The words, which follow "reads the root's entries, then".
pub fn pick_words(mission: &Mission) -> &'static str {
    match derived_pick(mission) {
        DerivedPick::First => {
            "picks the first child (in document order) whose criteria \
             match, recursively"
        }
        DerivedPick::RuntimeError => {
            "picks the first child (in document order) whose criteria \
             match, recursively, failing where those of more than one match"
        }
        DerivedPick::MostDerived => {
            "picks the one reached through the most derivations whose \
             criteria match, failing where two are as deep"
        }
    }
}

/// Lists the nodes derived from one that `--resolve-open
/// derived-match:most-derived` searches for the packet: those tried that
/// aren't Messages, which are tried after, and below which, or which
/// themselves, are candidates (see [`candidates`]).
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `n`       - The node decoded.
///
/// # Returns
///
/// The nodes, in document order.
pub fn contenders(mission: &Mission, n: &Shared<Node>) -> Vec<Shared<Node>> {
    n.get(&mission.recs)
        .children
        .iter()
        .filter(|c| {
            let cn = c.get(&mission.recs);
            tried(cn) && !cn.message && !candidates(mission, c).is_empty()
        })
        .copied()
        .collect()
}

/// Lists the numbers of the candidates that a node derived from one
/// stands for under `--resolve-open derived-match:most-derived`: itself
/// if it is concrete, and those of its [`contenders`]. A number is the
/// node's index plus one, so that 0 stands for none.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `n`       - The node.
///
/// # Returns
///
/// The numbers.
pub fn candidates(mission: &Mission, n: &Shared<Node>) -> Vec<usize> {
    let mut out = Vec::new();
    if !n.get(&mission.recs).abstract_ {
        out.push(n.index() + 1);
    }
    for c in contenders(mission, n) {
        out.extend(candidates(mission, &c));
    }
    out
}

/// Says whether the generated decoders check that a FixedValueEntry's
/// bits are its value, as `--resolve-open fixed-value-check:check` asks.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether they do.
pub fn check_fixed(mission: &Mission) -> bool {
    resolved(mission, "fixed-value-check:check")
}

/// Says whether the generated encoders refuse a finite value that a
/// float encoding would hold as an infinity, as `--resolve-open
/// float-overflow:reject` asks (undefined 98): an IEEE 754 encoding
/// narrower than a double, unless `float-overflow:ieee-overflow` lets it
/// round to infinity. The other formats refuse such a value under both.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `e`       - The float encoding.
///
/// # Returns
///
/// Whether they do.
pub fn refuses_overflow(mission: &Mission, e: &FloatEnc) -> bool {
    e.fmt == "IEEE754"
        && e.bits < 64
        && !resolved(mission, "float-overflow:ieee-overflow")
}

/// Says whether `--resolve-open` chose a resolution of an issue other
/// than its default, for the mission.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `choice`  - The issue and resolution, as `issue:resolution`.
///
/// # Returns
///
/// Whether it was chosen.
pub fn resolved(mission: &Mission, choice: &str) -> bool {
    mission.resolve_open.iter().any(|r| r == choice)
}

/// Says whether the code computes the elementary functions correctly
/// rounded, with CORE-MATH, as `--resolve-open
/// calibration-precision:correctly-rounded` asks, rather than with libm,
/// the default.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether it does.
pub fn correctly_rounded(mission: &Mission) -> bool {
    resolved(mission, "calibration-precision:correctly-rounded")
}

/// Says whether an operation of a MathOperation that XTCE leaves undefined,
/// such as `/` by 0, fails, as `--resolve-open
/// undefined-arithmetic:runtime-error`, the default, asks, rather than
/// giving its floating-point result (undefined 47).
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether it does.
pub fn undefined_fails(mission: &Mission) -> bool {
    !resolved(mission, "undefined-arithmetic:float-result")
}

/// Says whether a MathOperation operator is computed correctly rounded:
/// an elementary function, under [`correctly_rounded`].
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `op`      - The operator's XTCE symbol.
///
/// # Returns
///
/// Whether it is.
pub fn op_rounds_correctly(mission: &Mission, op: &str) -> bool {
    correctly_rounded(mission)
        && tcsxtce::packet::MathOperator::from_name(op)
            .is_some_and(|o| o.is_elementary())
}

/// Says whether a polynomial calibrator is computed correctly rounded: one
/// with a term that needs a power, under [`correctly_rounded`].
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `terms`   - Its (coefficient, exponent) terms.
///
/// # Returns
///
/// Whether it is.
pub fn poly_rounds_correctly(mission: &Mission, terms: &[(f64, i64)]) -> bool {
    correctly_rounded(mission)
        && terms
            .iter()
            .any(|(_, e)| tcsxtce::packet::term_is_elementary(*e))
}

/// Says whether the generated decoders refuse a value outside its type's
/// valid ranges, as `--resolve-open valid-range:runtime-error`, the default,
/// asks; encoders always refuse one.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether they do.
pub fn checks_range(mission: &Mission) -> bool {
    !resolved(mission, "valid-range:accept")
}

/// Says whether the generated decoders and encoders refuse an enumerated
/// value that no label lists, as `--resolve-open unlisted-enum:runtime-error`,
/// the default, asks.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// Whether they do.
pub fn checks_labels(mission: &Mission) -> bool {
    !resolved(mission, "unlisted-enum:accept")
}

/// Says whether a type's raw value is an integer.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether its encoding is an IntEnc.
pub fn raw_is_int(vt: &VType) -> bool {
    matches!(vt.enc, Encoding::Int(_))
}

/// Says whether encoding may take a type's engineering value back
/// through its calibrator, if it has one, for some value: whether the
/// calibrator can be inverted, and, where the type's `refuse_inverse`
/// refuses to invert one the document gives (`--resolve-open
/// calibrator-inverse:reject`, undefined 158), whether some value
/// reaches none, as a context calibrator's may.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it has none, or one that some value may be encoded through.
pub fn invertible(vt: &VType) -> bool {
    vt.calibrator.as_ref().is_none_or(|c| {
        c.invertible() && !(vt.refuse_inverse && always_given(c))
    })
}

/// Says whether every value encoded through a calibrator meets one the
/// document gives: always, but for a context calibrator, where none of
/// whose cases holds there may be no calibrator, or only one made for a
/// time's scale and offset, or an error that no case holds, which is
/// kept, as the run-time codec gives it.
///
/// # Arguments
///
/// * `cal` - The calibrator.
///
/// # Returns
///
/// Whether it does.
fn always_given(cal: &Calibrator) -> bool {
    match cal {
        Calibrator::Context(c) => c.given(c.default.as_deref()),
        _ => true,
    }
}

/// Names Python's codec of an XTCE string encoding. UTF-16 and UTF-32
/// start with a byte order mark; `UTF-16/LE` and `UTF-32/LE` are those
/// with leastSignificantByteFirst, little endian after the mark.
///
/// # Arguments
///
/// * `charset` - The XTCE string encoding.
///
/// # Returns
///
/// The codec, such as `utf-16-be`.
///
/// # Panics
///
/// For an encoding XTCE doesn't have, which the parser never gives.
pub fn codec(charset: &str) -> &'static str {
    match charset {
        "UTF-8" => "utf-8",
        "US-ASCII" => "ascii",
        "ISO-8859-1" => "latin-1",
        "Windows-1252" => "cp1252",
        "UTF-16" | "UTF-16BE" | "UTF-16/J" => "utf-16-be",
        "UTF-16/LE" | "UTF-16LE" => "utf-16-le",
        "UTF-32" | "UTF-32BE" | "UTF-32/J" => "utf-32-be",
        "UTF-32/LE" | "UTF-32LE" => "utf-32-le",
        c => panic!("unknown character set {c}"),
    }
}

/// The encodings that start with a byte order mark.
pub const BOM_CHARSETS: [&str; 5] =
    ["UTF-16", "UTF-16/LE", "UTF-16/J", "UTF-32", "UTF-32/LE"];

/// The parts of a string encoding that the runtimes' string specs hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StringSpec<'a> {
    /// The bits it always occupies, for a fixed size.
    pub fixed: Option<i64>,
    /// The most bits the whole field takes.
    pub max: i64,
    /// The bytes that end the content, if any.
    pub term: Option<&'a [u8]>,
    /// The bits of the size tag before the content, 0 for none.
    pub tag: i64,
    /// Whether a size tag of more than a byte, least significant bit
    /// first, has its 8-bit groups combined least significant first.
    pub tag_little: bool,
    /// What the size tag counts.
    pub tag_unit: TagUnit,
    /// Whether encoding refuses a string that doesn't fill a fixed size
    /// with neither a terminator nor a size tag.
    pub must_fill: bool,
    /// Whether a terminator always follows the characters, even where
    /// they fill the field.
    pub always_terminated: bool,
}

impl StringSpec<'_> {
    /// Says whether any of the fields that the runtimes' string specs
    /// added after the first is set, so that generated code need give
    /// them only then.
    ///
    /// # Returns
    ///
    /// True when the tag counts anything but bytes, or `must_fill` or
    /// `always_terminated` is set.
    pub fn has_flags(&self) -> bool {
        self.tag_unit != TagUnit::Bytes
            || self.must_fill
            || self.always_terminated
    }
}

/// Gives the parts of a string type's encoding that the runtimes' string
/// specs hold.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is a StringEnc.
///
/// # Returns
///
/// Its fixed size, maximum size, terminator and size tag.
///
/// # Panics
///
/// If the type's encoding isn't a string's.
pub fn string_spec(vt: &VType) -> StringSpec<'_> {
    match &vt.enc {
        Encoding::String(e) => StringSpec {
            fixed: e.fixed_bits,
            max: e.max_bits,
            term: e.terminator.as_deref(),
            tag: e.size_tag_bits.unwrap_or(0),
            tag_little: e.tag_little,
            tag_unit: e.tag_unit,
            must_fill: e.must_fill,
            always_terminated: e.always_terminated,
        },
        _ => panic!("string_spec of a type that is not encoded as a string"),
    }
}

/// Gives the most bytes a string field occupies on the wire.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is a StringEnc.
///
/// # Returns
///
/// The bytes.
pub fn wire_region(vt: &VType) -> i64 {
    let s = string_spec(vt);
    let dyn_ = matches!(&vt.enc, Encoding::String(e) if e.dyn_.is_some());
    match s.fixed {
        Some(f) if !dyn_ => f / 8,
        _ => s.max / 8,
    }
}

/// Gives the most bytes a binary value holds.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is binary or transformed.
///
/// # Returns
///
/// The bytes.
pub fn binary_cap(vt: &VType) -> i64 {
    match &vt.enc {
        Encoding::Xform(e) => e.cap,
        e => e.bytes(),
    }
}

/// Says how much UTF-8 a string field's storage must hold.
///
/// In a charset other than UTF-8 and US-ASCII, the C runtime reads the
/// field's bytes into the end of the storage and converts them into its
/// start, so the storage holds the most UTF-8 the whole field can give.
///
/// # Arguments
///
/// * `vt` - The type of a string field, or of a boolean encoded as a string,
///          or of a string encoded as binary.
///
/// # Returns
///
/// The most bytes of UTF-8 the field can hold.
pub fn str_cap(vt: &VType) -> i64 {
    let cs = match &vt.enc {
        Encoding::String(e)
            if !matches!(e.charset.as_str(), "UTF-8" | "US-ASCII") =>
        {
            e.charset.as_str()
        }
        _ => return wire_cap(vt),
    };
    let w = wire_region(vt);
    if cs == "ISO-8859-1" {
        2 * w
    } else if cs == "Windows-1252" {
        3 * w
    } else if cs.contains("16") {
        (3 * w + 1) / 2
    } else {
        w
    }
}

/// Writes the arguments after the length that `size_source` takes for a
/// DynSize, in every language.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `d`    - The DynSize.
///
/// # Returns
///
/// Its slope, intercept, unit and factor, separated by commas.
pub fn size_args(lang: Lang, d: &DynSize) -> String {
    format!(
        "{}, {}, {}, {}",
        flt(lang, d.slope),
        flt(lang, d.intercept),
        d.unit,
        d.factor
    )
}

/// Writes the value a DynSize's size comes from, with the
/// LinearAdjustment still to apply to it, in every language: the value
/// itself, or, when another value gives an array dimension's
/// StartingIndex, the EndingIndex's adjusted value less the
/// StartingIndex's, adjusted no further.
///
/// # Arguments
///
/// * `lang`  - The language.
/// * `d`     - The DynSize.
/// * `x`     - The expression for the value it uses, as a double.
/// * `minus` - Gives the expression, as a double, for the value the
///             DynSize of its StartingIndex uses.
///
/// # Returns
///
/// The expression, and the slope and intercept still to apply.
pub fn size_span(
    lang: Lang,
    d: &DynSize,
    x: String,
    minus: impl FnOnce(&DynSize) -> String,
) -> (String, f64, f64) {
    match &d.minus {
        Some(m) => (
            format!(
                "({} * {x} + {} - ({} * {} + {}))",
                flt(lang, d.slope),
                flt(lang, d.intercept),
                flt(lang, m.slope),
                minus(m),
                flt(lang, m.intercept)
            ),
            1.0,
            0.0,
        ),
        None => (x, d.slope, d.intercept),
    }
}

/// Pairs each node of a packet's inheritance chain below the root with
/// its restriction criteria.
///
/// # Arguments
///
/// * `node` - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// (node, criteria) for each, the root's child first.
pub fn criteria_by_node(
    node: &Shared<Node>,
    recs: &Records,
) -> Vec<(Shared<Node>, Vec<tcsxtce_parse::model::Term>)> {
    node.chain(recs)
        .into_iter()
        .skip(1)
        .map(|n| (n, n.get(recs).criteria.clone()))
        .collect()
}

/// Names the parameter that gives a stream's type the application's
/// function of one kind for a stream.
///
/// # Arguments
///
/// * `kind` - `decode` or `invert`.
/// * `st`   - The stream whose function it is.
///
/// # Returns
///
/// The stream's name in snake case, `_` and the kind.
pub fn stream_fn(kind: &str, st: &Stream) -> String {
    let last = st.key.rsplit('/').next().unwrap_or(&st.key);
    format!("{}_{kind}", snake(last))
}

/// Says what a stream's InvertAlgorithm gives, for the comments of the
/// generated code: under `--resolve-open invert-target:decoded-bits`, a
/// decoded bit in place of its complement; under `levels`, a level of the
/// line in place of its inversion, before the levels are decoded.
///
/// # Arguments
///
/// * `st` - The stream.
///
/// # Returns
///
/// The words, from "what", with no full stop.
pub fn invert_gives(st: &Stream) -> &'static str {
    if st.invert_bits {
        "what a decoded bit is once AutoInvert has inverted the stream, in \
         place of its complement"
    } else {
        "what a level of the line is once AutoInvert has inverted the \
         stream, in place of its inversion, before the levels are decoded"
    }
}

/// Gives the Constants a stream's function is given: its
/// DecodingAlgorithm's or its InvertAlgorithm's.
///
/// # Arguments
///
/// * `kind` - `decode` or `invert`.
/// * `st`   - The stream.
///
/// # Returns
///
/// Each Constant as the function is given it, and its text, in order;
/// both empty for an algorithm without inputs.
pub fn stream_inputs<'s>(
    kind: &str,
    st: &'s Stream,
) -> (&'s [HookInput], &'s [String]) {
    if kind == "decode" {
        (&st.decoder_inputs, &st.decoder_values)
    } else {
        (&st.inverter_inputs, &st.inverter_values)
    }
}

/// Names the type of a stream function's Constants, in every language:
/// the function's name in CamelCase, then `Inputs`.
///
/// # Arguments
///
/// * `kind` - `decode` or `invert`.
/// * `st`   - The stream.
///
/// # Returns
///
/// The name, such as `ScrambledDecodeInputs`.
pub fn stream_inputs_type(kind: &str, st: &Stream) -> String {
    format!("{}Inputs", camel(&stream_fn(kind, st)))
}

/// Names the algorithm behind a stream's function, for the generated
/// documentation of its Constants.
///
/// # Arguments
///
/// * `kind` - `decode` or `invert`.
/// * `st`   - The stream.
///
/// # Returns
///
/// The algorithm's name and the XTCE element giving it, such as
/// `DecodingAlgorithm`.
pub fn stream_algorithm<'s>(
    kind: &str,
    st: &'s Stream,
) -> (&'s str, &'static str) {
    if kind == "decode" {
        (&st.decoder, "DecodingAlgorithm")
    } else {
        (&st.inverter, "InvertAlgorithm")
    }
}

/// Says whether a stream's InvertAlgorithm is given Constants, which
/// makes the inverter the stream's own to call, not its frame sync's.
///
/// # Arguments
///
/// * `st` - The stream.
///
/// # Returns
///
/// Whether it has an inverter with Constants.
pub fn inverter_inputs(st: &Stream) -> bool {
    !st.inverter.is_empty() && !st.inverter_inputs.is_empty()
}

/// Describes a stream, for its generated type's documentation.
///
/// # Arguments
///
/// * `st` - The stream.
///
/// # Returns
///
/// One or two sentences saying what kind of stream it is and what it
/// gives: frames of its container or service, or the bytes its
/// DecodingAlgorithm decodes.
pub fn stream_doc(st: &Stream) -> String {
    if st.custom {
        return format!(
            "Custom stream {}: gives the bytes that the application's \
             DecodingAlgorithm {} decodes from its input.",
            st.key, st.decoder
        );
    }
    let what = if st.fixed { "Fixed" } else { "Variable" };
    if !st.service.is_empty() {
        return format!(
            "{what} frame stream {}: finds its frames, each a packet of \
             service {}: {}.",
            st.key,
            st.container,
            st.service.join(", ")
        );
    }
    format!(
        "{what} frame stream {}: finds its frames, each a {} packet.",
        st.key, st.container
    )
}

/// Says whether a kind of hook is given a custom algorithm's inputs, as
/// one generated inputs type per algorithm.
///
/// # Arguments
///
/// * `kind` - The kind, such as `criterion`.
///
/// # Returns
///
/// Whether it is: for a criterion, an algorithm's outputs or an alarm.
pub fn takes_inputs(kind: &str) -> bool {
    matches!(kind, "criterion" | "algorithm" | "alarm")
}

/// Says whether a hook's function is given an inputs type: always for
/// the kinds [`takes_inputs`] names, and for one given bytes, such as a
/// checksum or a transform, when its algorithm has inputs.
///
/// # Arguments
///
/// * `h` - The hook.
///
/// # Returns
///
/// Whether it is.
pub fn has_inputs(h: &Hook) -> bool {
    takes_inputs(&h.kind) || !h.inputs.is_empty()
}

/// Says whether a hook given bytes, such as a checksum's or a
/// transform's, is also given its algorithm's inputs: when it has some.
///
/// # Arguments
///
/// * `h` - The hook.
///
/// # Returns
///
/// Whether it is.
pub fn bytes_inputs(h: &Hook) -> bool {
    !takes_inputs(&h.kind) && !h.inputs.is_empty()
}

/// One use of a hook given bytes, such as a checksum's or a transform's,
/// whose algorithm has inputs: what every language's call of it is made
/// from. A use of one without inputs has none, and each language calls
/// the application's function as it is.
#[derive(Debug, Clone, Copy)]
pub struct BoundCall<'a> {
    /// The hook, as the model refers to it.
    pub shared: &'a Shared<Hook>,
    /// The hook itself.
    pub hook: &'a Hook,
    /// This use's inputs, in the order of the hook's.
    pub inputs: &'a [Input],
}

/// Plans a use of a transform's hook: whether it is given its
/// algorithm's inputs, and which.
///
/// # Arguments
///
/// * `h`      - The hook, or `None` for a way the document doesn't give.
/// * `inputs` - This use's inputs, in the order of the hook's.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The plan, or `None` for no hook or one without inputs.
pub fn bound_call<'a>(
    h: Option<&'a Shared<Hook>>,
    inputs: &'a [Input],
    recs: &'a Records,
) -> Option<BoundCall<'a>> {
    let shared = h?;
    let hook = shared.get(recs);
    bytes_inputs(hook).then_some(BoundCall {
        shared,
        hook,
        inputs,
    })
}

/// Plans a check's checksum, as [`bound_call`] plans a transform's hook.
///
/// # Arguments
///
/// * `c`    - The check.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The plan, or `None` for a checksum the runtime computes or a custom
/// one without inputs.
pub fn bound_check<'a>(
    c: &'a Check,
    recs: &'a Records,
) -> Option<BoundCall<'a>> {
    match &c.spec {
        Spec::Custom(h) => bound_call(Some(h), &c.inputs, recs),
        _ => None,
    }
}

/// Names the type of a custom algorithm's inputs, in every language: the
/// hook's identifier in CamelCase, then `Inputs`.
///
/// # Arguments
///
/// * `h` - The hook.
///
/// # Returns
///
/// The name, such as `MinMaxInputs`.
pub fn inputs_type(h: &Hook) -> String {
    format!("{}Inputs", camel(&h.ident))
}

/// Says what a kind of hook computes, for the generated documentation;
/// the manual gives each language's signatures.
///
/// # Arguments
///
/// * `kind` - The kind, such as `checksum`.
///
/// # Returns
///
/// What it computes, as the end of a sentence.
///
/// # Panics
///
/// For a kind of hook the parser doesn't make.
pub fn hook_doc(kind: &str) -> &'static str {
    match kind {
        "criterion" => {
            "a criterion: whether it holds for the inputs, or nothing if it \
             can't say, which is an error naming the algorithm."
        }
        "algorithm" => "an algorithm: its outputs from the inputs.",
        "alarm" => {
            "an alarm: the level for the inputs, 0 (normal) to 5 (severe), \
             or nothing if it can't give one; nothing, or a level above 5, \
             is an error naming the value and the algorithm."
        }
        "checksum" => {
            "a checksum: the value of a range of the packet's bits, or \
             nothing if it can't compute it, which is an error naming the \
             field and the algorithm."
        }
        "binary_from" => {
            "a transform: how many of the bytes given it takes and the bytes \
             it makes of them, or nothing if it can't."
        }
        "binary_to" => {
            "a transform: the bytes it makes of the bytes given, or nothing \
             if it can't."
        }
        "time_from" => {
            "a time decoder: how many of the bytes given it takes and the \
             time they hold, in seconds, or nothing if it can't."
        }
        "time_to" => {
            "a time encoder: the bytes of the time given, in seconds, or \
             nothing if it can't."
        }
        k => panic!("unknown kind of hook {k}"),
    }
}

/// Gives the type of a value as a packet writes it: a size or count it
/// computes from what it sizes isn't checked against its valid ranges,
/// since what it sizes is, with a better error (BadSize).
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `lc`   - The value.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The value's type, without its valid ranges if the packet computes it.
pub fn written(n: &Node, lc: &Shared<Local>, recs: &Records) -> Arc<VType> {
    let vt = lc.get(recs).vt();
    if n.derived.contains_key(lc) && !vt.valid.is_empty() {
        let mut copy = VType::clone(vt);
        copy.valid = Vec::new();
        return Arc::new(copy);
    }
    vt.clone()
}

/// Says what the generated documentation of a packet says it leaves out,
/// and which of its fields encoding writes one value of into every copy.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// A sentence for each alarm, alarm context and ValidityCondition left
/// out, and for each field whose copies encoding writes one value into,
/// as `--resolve-open repeat-encode:same-value` reads its RepeatEntry.
pub fn notes(n: &Node, recs: &Records) -> Vec<String> {
    let mut out: Vec<String> = n
        .dropped
        .iter()
        .map(|x| format!("Skipped as unsupported: {x}."))
        .collect();
    for (_, lc) in &n.fields {
        let l = lc.get(recs);
        if matches!(&l.vt().enc, Encoding::Array(a) if a.same) {
            out.push(format!(
                "Encoding writes the one value given for {} into every \
                 copy (repeat-encode:same-value).",
                l.name
            ));
        }
    }
    out
}

/// A raw value that a packet's record keeps when it is decoded, for the
/// alarm and validity conditions that compare it.
#[derive(Debug, Clone)]
pub struct RecordRaw {
    /// The value's Local.
    pub local: Shared<Local>,
    /// The member and element steps into the value whose raw value it is.
    pub path: Vec<PathStep>,
    /// Its field's name in the packet's raw values: the value's field's,
    /// then the steps', joined by `_`.
    pub field: String,
    /// The local that decoding and criteria keep it in: `raw<id>`, or
    /// `raw<id>_<n>` for a member's or element's.
    pub var: String,
    /// The number of the member's or element's raw value among its
    /// value's, `n` above, or `None` for the whole value's.
    pub member: Option<usize>,
    /// Its type.
    pub vt: Arc<VType>,
}

/// Lists the raw values a packet's record keeps (see
/// `Node::record_raws`).
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Each, in the order `Node::record_raws` gives.
pub fn record_raws(n: &Node, recs: &Records) -> Vec<RecordRaw> {
    n.record_raws(recs)
        .into_iter()
        .map(|(lc, path)| {
            let l = lc.get(recs);
            let mut field = n
                .fields
                .iter()
                .find(|f| f.1 == lc)
                .map_or_else(|| snake(&l.name), |f| f.0.clone());
            for step in &path {
                match step {
                    PathStep::Field(m) => field += &format!("_{}", snake(m)),
                    PathStep::Index(i) => field += &format!("_{}", i.i),
                }
            }
            let member = l.raw_member(&path);
            let (var, vt) = match member {
                Some(k) => {
                    (format!("raw{}_{k}", l.id), l.raw_members[k].1.clone())
                }
                None => (
                    format!("raw{}", l.id),
                    l.raw.clone().expect("a kept raw value"),
                ),
            };
            RecordRaw {
                local: lc,
                path,
                field,
                var,
                member,
                vt,
            }
        })
        .collect()
}

/// Names a value, or a member or element of one, as XTCE does.
///
/// # Arguments
///
/// * `l`    - The value's Local.
/// * `path` - The member and element steps into it.
///
/// # Returns
///
/// Its qualified name, then `.member` and `[index]` for each step.
pub fn raw_what(l: &Local, path: &[PathStep]) -> String {
    let mut what = l.key.clone();
    for step in path {
        match step {
            PathStep::Field(m) => what += &format!(".{m}"),
            PathStep::Index(i) => what += &format!("[{}]", i.i),
        }
    }
    what
}

/// Gives the name of a packet's record's field holding its raw values:
/// `raw_values`, with `_` after it while a field of the packet has that
/// name.
///
/// # Arguments
///
/// * `n` - The packet.
///
/// # Returns
///
/// The name.
pub fn raws_field(n: &Node) -> String {
    let mut name = "raw_values".to_string();
    while n.fields.iter().any(|f| f.0 == name) {
        name.push('_');
    }
    name
}

/// Picks out those of a packet's kept raw values that some criteria read.
///
/// # Arguments
///
/// * `all`   - The packet's, from [`record_raws`].
/// * `paths` - The values and steps the criteria read the raw values of.
///
/// # Returns
///
/// Those read, in the order of `all`.
pub fn raws_read<'a>(
    all: &'a [RecordRaw],
    paths: &[(Shared<Local>, Vec<PathStep>)],
) -> Vec<&'a RecordRaw> {
    all.iter()
        .filter(|r| paths.iter().any(|p| p.0 == r.local && p.1 == r.path))
        .collect()
}

/// Lists the values that may be absent which a field's validity depends
/// on: the field itself, and the values its ValidityCondition reads.
///
/// # Arguments
///
/// * `lc`     - The field's Local.
/// * `terms`  - The condition's criteria, bound to the packet.
/// * `recs`   - The records of the model.
/// * `absent` - Says whether the code may find a value absent: one with
///              an IncludeCondition, or one it reads as withheld by its
///              own ValidityCondition (see [`Exprs::holding`]).
///
/// # Returns
///
/// Those that may be absent, each once, the field first.
pub fn validity_inputs(
    lc: &Shared<Local>,
    terms: &[Term],
    recs: &Records,
    absent: &dyn Fn(&Shared<Local>) -> bool,
) -> Vec<Shared<Local>> {
    let mut out: Vec<Shared<Local>> = Vec::new();
    let all = std::iter::once(*lc)
        .chain(terms.iter().flat_map(|t| t.paths(recs)).map(|p| p.0));
    for x in all {
        if absent(&x) && !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// Gives how code evaluated after decoding (alarms, algorithms and
/// validity) reaches a value: as absent, when the writer reads it as
/// withheld (see [`Exprs::holding`]) and the packet's function evaluating
/// its ValidityCondition says the condition doesn't hold.
///
/// # Arguments
///
/// * `e`       - The writer.
/// * `n`       - The packet.
/// * `base`    - Gives how the code reaches a value itself.
/// * `lc`      - The value.
/// * `invalid` - Gives the boolean expression calling the function of a
///               field, by its name, and true when it says the condition
///               doesn't hold.
///
/// # Returns
///
/// How the code reaches it.
pub fn post_place<E: Exprs>(
    e: &E,
    n: &Node,
    base: PlaceOf<'_, E::Acc>,
    lc: &Shared<Local>,
    invalid: &dyn Fn(&str) -> String,
) -> E::Acc {
    let acc = base(lc);
    if !e.held_read(lc) {
        return acc;
    }
    let inv = n
        .validity
        .iter()
        .find(|v| v.1 == *lc)
        .map(|v| invalid(&v.0));
    e.held_acc(acc, lc, inv.as_deref())
}

/// Says whether a packet's fields include one that a false
/// ValidityCondition withholds from what is evaluated after decoding,
/// as `--resolve-open validity-effect:withhold` reads it.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Whether they do.
pub fn withholds(n: &Node, recs: &Records) -> bool {
    n.validity.iter().any(|v| v.1.get(recs).withheld)
}

/// Lists the fields that a false ValidityCondition withholds which an
/// algorithm is given, for `--resolve-open withheld-input:skip`, which
/// doesn't run it when one is withheld.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `alg`  - The algorithm.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Their names in `n.validity`, each once; empty unless `n` skips such
/// algorithms.
pub fn skipped_by<'n>(
    n: &'n Node,
    alg: &tcsxtce_parse::model::Algorithm,
    recs: &Records,
) -> Vec<&'n str> {
    if !n.skip_withheld {
        return Vec::new();
    }
    let mut reads: Vec<Shared<Local>> = alg
        .inputs
        .iter()
        .filter_map(|i| match i {
            Input::Value(l, ..) => Some(*l),
            Input::Const(_) => None,
        })
        .collect();
    if let Some(e) = &alg.expr {
        reads.extend(inputs(e, recs));
    }
    n.validity
        .iter()
        .filter(|v| v.1.get(recs).withheld && reads.contains(&v.1))
        .map(|v| v.0.as_str())
        .collect()
}

/// Gives the name of the field whose validity takes away an alarm's
/// level, as a packet's `validity()` lists it.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `site` - The value with the alarm.
///
/// # Returns
///
/// The field's name, or `None` if its parameter has no
/// ValidityCondition the packet evaluates, or one that leaves its alarm
/// alone (`--resolve-open validity-effect:mark-only`).
pub fn validity_of<'n>(n: &'n Node, site: &AlarmSite) -> Option<&'n str> {
    if !site.mute_invalid {
        return None;
    }
    n.validity
        .iter()
        .find(|v| v.1 == site.local)
        .map(|v| v.0.as_str())
}

/// Finds the monitor state of a value whose alarm depends on earlier
/// samples.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `site` - The value.
///
/// # Returns
///
/// Its state, or `None` when its alarm counts only one sample.
pub fn site_state<'m>(m: &'m Mission, site: &AlarmSite) -> Option<&'m Watched> {
    if !site.alarm.stateful() {
        return None;
    }
    m.monitored.iter().find(|w| w.key == site.alarm.key)
}

/// Gives the text of the generated documentation of the values whose
/// alarms a packet's `alarms` and `monitor` give.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The text, saying what a value whose ValidityCondition doesn't hold
/// gives, as `--resolve-open validity-effect` reads it.
pub fn alarms_return(m: &Mission) -> String {
    let marked = m
        .nodes
        .iter()
        .flat_map(|n| n.get(&m.recs).alarms.iter())
        .any(|a| !a.mute_invalid);
    let invalid = if marked {
        "A value whose parameter's ValidityCondition doesn't hold has its \
         level all the same."
    } else {
        "A value whose parameter's ValidityCondition doesn't hold has no \
         level, and the monitor neither counts nor records it."
    };
    format!(
        "Each value with an alarm, a field or a member or element of one, \
         gives one: a value in no array always one, with no level when it is \
         absent; an array's elements one each for those decoded, none when \
         the array is absent. {invalid}"
    )
}

/// Lists the values that a MathOperation uses.
///
/// # Arguments
///
/// * `e`    - The operation's tree.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The Locals of the values it refers to, each once, in the order it first
/// uses them.
///
/// # Panics
///
/// If a value it refers to isn't bound, which it is in a packet.
pub fn inputs(e: &Expr, recs: &Records) -> Vec<Shared<Local>> {
    match e {
        Expr::Value(r) => vec![r.get(recs).local.expect("a bound value")],
        Expr::Const(_) | Expr::Raw | Expr::Previous => Vec::new(),
        Expr::Op(_, args) => {
            let mut out: Vec<Shared<Local>> = Vec::new();
            for a in args {
                for lc in inputs(a, recs) {
                    if !out.contains(&lc) {
                        out.push(lc);
                    }
                }
            }
            out
        }
    }
}

/// Lists the values of a packet's entries and its bases', outside
/// conditions.
///
/// # Arguments
///
/// * `node` - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The Locals of their Values, in order.
pub fn values(node: &Shared<Node>, recs: &Records) -> Vec<Shared<Local>> {
    node.all_items(recs)
        .into_iter()
        .filter_map(|it| match it {
            Item::Value(v) => Some(v.local),
            _ => None,
        })
        .collect()
}

/// Wraps text at spaces as Python's `textwrap.wrap` does with
/// `break_long_words=False` and `break_on_hyphens=False`, which is how the
/// generators wrap their prose.
///
/// The words are wrapped by `tcs_xtce_format::textwrap::wrap`, the one
/// port of `textwrap.wrap`, which this is the one caller of with those
/// options.
///
/// # Arguments
///
/// * `text`  - The text to wrap.
/// * `width` - The widest line, in columns.
/// * `first` - What starts the first line.
/// * `rest`  - What starts each later line.
///
/// # Returns
///
/// The lines, without line ends; none for text without words.
pub fn wrap_words(
    text: &str,
    width: usize,
    first: &str,
    rest: &str,
) -> Vec<String> {
    let opts = tcs_xtce_format::textwrap::Options {
        initial_indent: first,
        subsequent_indent: rest,
        break_long_words: false,
        break_on_hyphens: false,
    };
    tcs_xtce_format::textwrap::wrap_with(text, width, &opts)
}

/// Wraps an option and its comma-separated values into lines of at most
/// `width` columns, breaking only after a comma, so that the lines joined
/// again give the option exactly as it was given.
///
/// # Arguments
///
/// * `lead`  - What comes before the values, ending with the option's `=`.
/// * `items` - The values, none holding a comma or white space.
/// * `width` - The widest line, in columns.
///
/// # Returns
///
/// The lines, without line ends; a value longer than a line is left whole.
pub fn wrap_list(lead: &str, items: &[String], width: usize) -> Vec<String> {
    // Spaces after the commas give textwrap its only places to break;
    // they are taken out again, so no value is ever split.
    let text = format!("{lead}{}", items.join(", "));
    wrap_words(&text, width, "", "")
        .into_iter()
        .map(|l| l.replace(", ", ","))
        .collect()
}

/// Writes the notice at the top of every generated file.
///
/// # Arguments
///
/// * `mission` - The compiled mission, whose SpaceSystems it names.
/// * `source`  - The name of the XTCE documents it was generated from.
///
/// # Returns
///
/// The notice's lines, without comment markers; the first sentence, which
/// names the documents, is wrapped at 76 columns.
pub fn header_lines(mission: &Mission, source: &str) -> Vec<String> {
    let spaces: Vec<String> =
        mission.spaces.iter().map(|s| pyfmt::repr(s)).collect();
    let plural = if mission.spaces.len() > 1 { "s" } else { "" };
    // The names of several documents may not fit one line.
    let mut out = wrap_words(
        &format!(
            "@generated automatically by tcs-xtce from {source} \
             (SpaceSystem{plural} {}).",
            spaces.join(", ")
        ),
        76,
        "",
        "",
    );
    out.push(
        "Any changes made to this file will be lost when it is regenerated;"
            .into(),
    );
    out.push(format!(
        "change the XTCE document{plural} instead and rerun `tcs-xtce`."
    ));
    out.push(format!("tcs-xtce: {REPOSITORY}"));
    out.push(format!("Runtime crate: {RUNTIME_CRATE}"));
    if !mission.resolve_named.is_empty() {
        out.extend(wrap_list(
            "Open XTCE issues resolved with --resolve-open=",
            &mission.resolve_named,
            76,
        ));
    }
    if !mission.match_named.is_empty() {
        out.extend(wrap_list(
            "Departures from XTCE copied with --match-implementation=",
            &mission.match_named,
            76,
        ));
    }
    out
}

/// Wraps text at spaces into lines of at most `width` columns.
///
/// # Arguments
///
/// * `text`  - The text to wrap.
/// * `first` - What starts the first line.
/// * `rest`  - What starts each later line.
/// * `width` - The widest line, in columns.
///
/// # Returns
///
/// The lines; a word longer than a line is left whole.
fn fill(text: &str, first: &str, rest: &str, width: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let out = wrap_words(&words.join(" "), width, first, rest);
    if out.is_empty() {
        vec![first.trim_end().to_string()]
    } else {
        out
    }
}

/// What a generated function's documentation header says.
#[derive(Debug, Clone, Copy, Default)]
pub struct Doc<'a> {
    /// What the function does, one or more sentences.
    pub summary: &'a str,
    /// Each parameter, in order, with what it means; for Rust and Python
    /// without the receiver.
    pub params: &'a [(&'a str, &'a str)],
    /// What the function returns, or `None` if it returns nothing. In C it
    /// should say what the error codes are.
    pub returns: Option<&'a str>,
    /// For Rust, when the function returns an error (its `# Errors`
    /// section); ignored in the other languages.
    pub errors: Option<&'a str>,
    /// For Python, each exception the function raises, with when; ignored
    /// in the other languages.
    pub raises: &'a [(&'a str, &'a str)],
}

/// Formats the documentation header of a generated function.
///
/// The header follows the language's convention: rustdoc for Rust,
/// Doxygen for C and C++, a Google style docstring for Python. Each
/// parameter's description, continuation lines included, starts in one
/// column, and every line fits [`WIDTH`] columns after `indent`.
///
/// # Arguments
///
/// * `lang`   - The language.
/// * `doc`    - What the header says.
/// * `indent` - The columns the lines will be indented by.
///
/// # Returns
///
/// The header's lines without that indentation: for Rust `///` lines, for
/// C one `/** ... */` comment, for Python the docstring with its quotes.
pub fn doc_header(lang: Lang, doc: &Doc<'_>, indent: usize) -> Vec<String> {
    let width = WIDTH - indent;
    let names: Vec<&str> = doc.params.iter().map(|p| p.0).collect();
    let len = |s: &str| s.chars().count();
    match lang {
        Lang::Rust => {
            let mut out = fill(doc.summary, "/// ", "/// ", width);
            if !doc.params.is_empty() {
                out.extend(["///", "/// # Arguments", "///"].map(String::from));
                let col = names.iter().map(|n| len(n) + 2).max().unwrap_or(0);
                for (n, d) in doc.params {
                    let head = format!("/// * {:<col$} - ", format!("`{n}`"));
                    let rest = format!("///{}", " ".repeat(len(&head) - 3));
                    out.extend(fill(d, &head, &rest, width));
                }
            }
            for (title, text) in
                [("Returns", doc.returns), ("Errors", doc.errors)]
            {
                if let Some(text) = text {
                    out.extend([
                        "///".into(),
                        format!("/// # {title}"),
                        "///".into(),
                    ]);
                    out.extend(fill(text, "/// ", "/// ", width));
                }
            }
            out
        }
        Lang::C => {
            let mut out = fill(doc.summary, "/** ", " * ", width);
            if !doc.params.is_empty() || doc.returns.is_some() {
                out.push(" *".into());
                let col =
                    names.iter().map(|n| len(n)).max().unwrap_or(0).max(1) + 2;
                let tag = len(" * @param ") + col;
                for (n, d) in doc.params {
                    let rest = format!(" *{}", " ".repeat(tag - 2));
                    out.extend(fill(
                        d,
                        &format!(" * @param {n:<col$}"),
                        &rest,
                        width,
                    ));
                }
                if let Some(r) = doc.returns {
                    let head = if doc.params.is_empty() {
                        " * @return ".to_string()
                    } else {
                        format!(" * {:<w$}", "@return", w = tag - 3)
                    };
                    let rest = format!(" *{}", " ".repeat(len(&head) - 2));
                    out.extend(fill(r, &head, &rest, width));
                }
            }
            // Close the comment on its last line when it fits, else below
            // it.
            let last = out.last_mut().expect("a summary line");
            if len(last) + 3 <= width {
                last.push_str(" */");
            } else {
                out.push(" */".into());
            }
            out
        }
        Lang::Python => {
            let mut out = fill(doc.summary, "\"\"\"", "", width);
            if !doc.params.is_empty() {
                out.extend(["", "Args:"].map(String::from));
                let col = names.iter().map(|n| len(n)).max().unwrap_or(0) + 2;
                for (n, d) in doc.params {
                    let head = format!("    {:<col$}", format!("{n}:"));
                    out.extend(fill(d, &head, &" ".repeat(4 + col), width));
                }
            }
            if let Some(r) = doc.returns {
                out.extend(["", "Returns:"].map(String::from));
                out.extend(fill(r, "    ", "    ", width));
            }
            if !doc.raises.is_empty() {
                out.extend(["", "Raises:"].map(String::from));
                for (exc, d) in doc.raises {
                    out.extend(fill(
                        d,
                        &format!("    {exc}: "),
                        "        ",
                        width,
                    ));
                }
            }
            if out.len() == 1 && len(&out[0]) + 3 <= width {
                out[0].push_str("\"\"\"");
            } else {
                out.push("\"\"\"".into());
            }
            out
        }
    }
}

/// Writes a literal value of the document as Python's `repr` does, as the
/// generated documentation shows the values a packet's inheritance fixes.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// Its text, such as `5`, `2.5`, `True`, `'on'` or `b'\x01'`.
pub fn lit_repr(v: &tcsxtce_parse::model::Lit) -> String {
    use tcsxtce_parse::model::Lit;
    match v {
        Lit::Int(i) => i.to_string(),
        Lit::Float(x) => dump::float(*x),
        Lit::Bool(b) => if *b { "True" } else { "False" }.into(),
        Lit::Str(s) => pyfmt::repr(s),
        Lit::Bytes(b) => pyfmt::repr_bytes(b),
        Lit::Array(v) => format!(
            "[{}]",
            v.iter().map(lit_repr).collect::<Vec<_>>().join(", ")
        ),
        Lit::Aggregate(v) => format!(
            "({})",
            v.iter()
                .map(|m| m.as_ref().map_or_else(|| "None".into(), lit_repr))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Writes a boolean as C, Rust and Python's `str(...).lower()` write it:
/// as the Python generators' `bool_lit` and `str(b).lower()` did.
///
/// # Arguments
///
/// * `b` - The boolean.
///
/// # Returns
///
/// `true` or `false`.
pub fn tf(b: bool) -> &'static str {
    if b {
        "true"
    } else {
        "false"
    }
}

/// Writes a number of the model as Python's `str` does.
///
/// # Arguments
///
/// * `n` - The number.
///
/// # Returns
///
/// An int in decimal, a float as Python's `repr`.
pub fn num_str(n: &Num) -> String {
    match n {
        Num::Int(i) => i.to_string(),
        Num::Float(x) => dump::float(*x),
    }
}

/// Turns a number of the model into a literal value.
///
/// # Arguments
///
/// * `n` - The number.
///
/// # Returns
///
/// The literal.
pub fn num_lit(n: &Num) -> Lit {
    match n {
        Num::Int(i) => Lit::Int(i.clone()),
        Num::Float(x) => Lit::Float(*x),
    }
}

/// Gives a literal's value as an integer.
///
/// # Arguments
///
/// * `v` - The literal: an int, or a boolean.
///
/// # Returns
///
/// The integer.
///
/// # Panics
///
/// For a literal that isn't an integer, where the Python would fail too.
pub fn lit_int(v: &Lit) -> BigInt {
    match v {
        Lit::Int(i) => i.clone(),
        Lit::Bool(b) => BigInt::from(u8::from(*b)),
        _ => panic!("an integer literal, not {v:?}"),
    }
}

/// Gives a literal's value as a float.
///
/// # Arguments
///
/// * `v` - The literal: a number, or a boolean.
///
/// # Returns
///
/// The float.
///
/// # Panics
///
/// For a literal that isn't a number.
pub fn lit_f64(v: &Lit) -> f64 {
    match v {
        Lit::Float(x) => *x,
        Lit::Int(i) => i.to_f64().unwrap_or(f64::INFINITY),
        Lit::Bool(b) => f64::from(u8::from(*b)),
        _ => panic!("a number literal, not {v:?}"),
    }
}

/// Says whether a literal is true, as Python's truth testing does.
///
/// # Arguments
///
/// * `v` - The literal.
///
/// # Returns
///
/// False for false, zero and empty values.
pub fn lit_truth(v: &Lit) -> bool {
    match v {
        Lit::Bool(b) => *b,
        Lit::Int(i) => !i.is_zero(),
        Lit::Float(x) => *x != 0.0,
        Lit::Str(s) => !s.is_empty(),
        Lit::Bytes(b) => !b.is_empty(),
        Lit::Array(v) => !v.is_empty(),
        Lit::Aggregate(v) => !v.is_empty(),
    }
}

/// Writes an integer's bytes, as Python's `int.to_bytes` does.
///
/// # Arguments
///
/// * `v`      - The integer.
/// * `n`      - The bytes to write.
/// * `little` - Whether the least significant byte is first.
/// * `signed` - Whether it is two's complement.
///
/// # Returns
///
/// The `n` bytes.
pub fn int_bytes(v: &BigInt, n: usize, little: bool, signed: bool) -> Vec<u8> {
    let mut b = if signed {
        v.to_signed_bytes_le()
    } else {
        v.to_bytes_le().1
    };
    let fill = if signed && v.sign() == num_bigint::Sign::Minus {
        0xff
    } else {
        0
    };
    b.resize(n.max(b.len()), fill);
    b.truncate(n);
    if !little {
        b.reverse();
    }
    b
}

/// Writes bytes as the items of a C or Rust array.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// Each as `0x` and two hexadecimal digits, separated by commas.
pub fn hex_items(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("0x{x:02x}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Says what `<absent value> op <constant>` gives, as `--resolve-open
/// absent-compare` says: false, under `false`; or as with `std::optional`
/// in C++, an absent value less than any, under `absent-lowest`, which
/// `tcsxtce-0` gives too.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `op`      - The comparison operator.
///
/// # Returns
///
/// Whether the comparison holds.
///
/// # Panics
///
/// For an operator criteria don't have.
pub fn empty(mission: &Mission, op: &str) -> bool {
    let holds = match op {
        "==" | ">" | ">=" => false,
        "!=" | "<" | "<=" => true,
        o => panic!("unknown comparison {o}"),
    };
    holds && !resolved(mission, "absent-compare:false")
}

/// Says whether a comparison operator orders, rather than tests
/// equality.
///
/// # Arguments
///
/// * `op` - The operator, such as `<`.
///
/// # Returns
///
/// True for `<`, `<=`, `>` and `>=`.
pub fn ordering(op: &str) -> bool {
    !matches!(op, "==" | "!=")
}

/// Says whether a type is a string or binary value whose bytes are least
/// significant bit first.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is.
pub fn lsb_bytes(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::String(e) => e.lsb,
        Encoding::Binary(e) => e.lsb,
        _ => false,
    }
}

/// Gives the integer encoding of a type.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is an IntEnc.
///
/// # Returns
///
/// The encoding.
///
/// # Panics
///
/// If its encoding isn't an integer's.
pub fn int_encoding(vt: &VType) -> &IntEnc {
    match &vt.enc {
        Encoding::Int(e) => e,
        _ => panic!("a type encoded as an integer"),
    }
}

/// Gives the comment each generated field and aggregate member carries,
/// in every language: its XTCE name, then in parentheses its type's
/// qualified name, the type's note if it has one, and whether the field
/// may be absent. The manual ("Field comments" in docs/tcs-xtce.rst)
/// declares the form stable, for tools that read generated code: change
/// it only with the manual and the tests that check it.
///
/// # Arguments
///
/// * `name`     - The field's qualified XTCE name, or the member's name.
/// * `quote`    - What the language marks the name with on each side:
///                `` ` `` in Rust, ```` `` ```` in Python, nothing in C.
/// * `vt`       - The field's type.
/// * `optional` - Whether it is present only when its include condition
///                holds.
///
/// # Returns
///
/// The comment's text, without the language's comment markers.
pub fn field_comment(
    name: &str,
    quote: &str,
    vt: &VType,
    optional: bool,
) -> String {
    let doc = if vt.doc.is_empty() {
        String::new()
    } else {
        format!("; {}", vt.doc)
    };
    let cond = if optional {
        "; present only when its include condition holds"
    } else {
        ""
    };
    format!("{quote}{name}{quote} ({}{doc}{cond})", vt.key)
}

/// Gives the generated name of an enumeration or aggregate type.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The name the mission gave it, or nothing if it gave none.
pub fn ident(vt: &VType) -> &str {
    vt.ident.get().map_or("", String::as_str)
}

/// Writes an optional number as Python's `str` does.
///
/// # Arguments
///
/// * `n` - The number, if any.
///
/// # Returns
///
/// The number, or `None`.
pub fn py_opt(n: Option<i64>) -> String {
    n.map_or_else(|| "None".into(), |n| n.to_string())
}

/// Names the position of a Mark in generated code.
///
/// # Arguments
///
/// * `i` - The Mark, 0 for the packet's start.
///
/// # Returns
///
/// `0`, or `m` and its number.
pub fn mark(i: i64) -> String {
    if i == 0 {
        "0".into()
    } else {
        format!("m{i}")
    }
}

/// Gives how generated code reaches a Local.
pub type Place<'a> = &'a (dyn Fn(&Shared<Local>) -> String + Sync + 'a);

/// When a packet's or a value's `monitor` method fails: a change range's
/// change that can't be judged, or one of [`ALARMS_FAIL`].
pub const MONITOR_FAILS: &str =
    "When a change range's change is a percentage of a sample of 0, which \
     can't be judged under --resolve-open percent-change-baseline-zero:error \
     (PercentOfZero, naming the value): that value has no level, and its \
     sample is recorded but not counted; or when the function of a custom \
     algorithm the alarms use fails, as for `alarms`: that value has no \
     level. The first error, when more than one value fails, is returned \
     once the other values are judged and their levels given.";

/// When a packet's `alarms` method fails: a custom alarm algorithm's
/// function that gives no level, or one that is no level, or a custom
/// algorithm in a criterion that gives no answer.
pub const ALARMS_FAIL: &str =
    "When the function of a value's custom alarm algorithm reports that it \
     can't give a level (AlarmFailed), or gives one above 5, severe \
     (AlarmLevel), each naming the value and the algorithm, or when the \
     function of a custom algorithm in an alarm's context or condition, or \
     in a ValidityCondition the alarm reads, reports that it can't say \
     whether it holds (CriterionFailed, naming the algorithm); the first, \
     when more than one fails: that value has no level, while the other \
     values are still judged and their levels given. A custom alarm whose \
     function isn't set gives level 0, normal.";

/// When a packet's `validity` or `algorithms` method fails: a custom
/// algorithm in a criterion that gives no answer.
pub const CRITERIA_FAIL: &str =
    "CriterionFailed, naming the algorithm, when the function of a custom \
     algorithm in a ValidityCondition it evaluates reports that it can't \
     say whether the condition holds.";

/// When a generated Python packet's `alarms` method raises: as
/// [`ALARMS_FAIL`], with the levels on the exception.
pub const ALARMS_FAIL_PY: &str =
    "When the function of a value's custom alarm algorithm returns None, \
     saying it can't give a level (AlarmFailed), or gives one above 5, \
     severe (AlarmLevel), each naming the value and the algorithm, or when \
     the function of a custom algorithm in an alarm's context or \
     condition, or in a ValidityCondition the alarm reads, returns None, \
     saying it can't say whether it holds (CriterionFailed, naming the \
     algorithm); the first, when more than one fails: that value has no \
     level, while the other values are still judged. The exception's \
     attribute `levels` holds the list that would have been returned. A \
     custom alarm whose function isn't set gives level 0, normal; what a \
     function raises is raised as it is, and a level below 0 or above 255 \
     is a ValueError.";

/// When a generated Python packet's `monitor` method raises: as
/// [`MONITOR_FAILS`], with the levels on the exception.
pub const MONITOR_FAILS_PY: &str =
    "When a change range's change is a percentage of a sample of 0, which \
     can't be judged under --resolve-open percent-change-baseline-zero:error \
     (PercentOfZero, naming the value): that value has no level, and its \
     sample is recorded but not counted; or as for `alarms`, when the \
     function of a custom algorithm the alarms use fails: that value has \
     no level. The first error, when more than one value fails, is raised \
     once the other values are judged; the exception's attribute `levels` \
     holds the list that would have been returned.";

/// What a generated Python `_alarm_<site>` or `_monitor_<site>` method
/// returns.
pub const MONITOR_SITE_RETURNS: &str =
    "None, or the PacketError of the first of its values that can't be \
     judged: a change range's change that is a percentage of a sample of \
     0, which can't be judged under --resolve-open \
     percent-change-baseline-zero:error (PercentOfZero), whose sample is \
     recorded but not counted, or a custom algorithm whose function fails \
     (CriterionFailed, AlarmFailed or AlarmLevel). That value has no \
     level, while the others are still judged.";

/// What a generated C `_monitor` function returns.
pub const MONITOR_C_RETURNS: &str =
    "XTCE_PK_OK; XTCE_PK_PERCENT_OF_ZERO when a change range's change is a \
     percentage of a sample of 0, which can't be judged under \
     --resolve-open percent-change-baseline-zero:error, `err` naming the \
     value: that value's level is XTCE_PK_ABSENT, and its sample is \
     recorded but not counted; or one of the errors of _alarms, when a \
     custom algorithm the alarms use fails: that value's level is \
     XTCE_PK_ABSENT. The first error, when more than one value can't be \
     judged, is returned once the other values are judged and their \
     levels stored.";

/// The parameters of the generated monitor methods, in Rust and Python.
pub const MONITOR_PARAMS: [(&str, &str); 2] = [
    (
        "m",
        "The state of the alarms that depend on earlier samples, which the \
         method reads and updates.",
    ),
    ("t", "This sample's time, in seconds."),
];

/// How a language writes the parts of a check's region, the bits it
/// covers, which [`region`] puts together.
pub trait RegionSyntax {
    /// Gives the start of the region.
    ///
    /// # Arguments
    ///
    /// * `base` - The Mark it is counted from, as [`mark`] names it.
    /// * `skip` - The bits after it the region starts, if any.
    ///
    /// # Returns
    ///
    /// The expression.
    fn start(&self, base: &str, skip: Option<i64>) -> String;

    /// Gives the end of the packet.
    ///
    /// # Arguments
    ///
    /// * `rw` - `r` for the reader, `w` for the writer.
    ///
    /// # Returns
    ///
    /// The expression.
    fn packet_end(&self, rw: &str) -> String;

    /// Gives a position less some bits, but no less than 0.
    ///
    /// # Arguments
    ///
    /// * `e` - The position.
    /// * `n` - The bits.
    ///
    /// # Returns
    ///
    /// The expression.
    fn minus(&self, e: &str, n: i64) -> String;

    /// Gives the field's position when it is at or after the start, and
    /// otherwise the end.
    ///
    /// # Arguments
    ///
    /// * `pos`   - The field's position.
    /// * `start` - The region's start.
    /// * `end`   - The region's end, when the field is before it.
    ///
    /// # Returns
    ///
    /// The expression.
    fn pick(&self, pos: &str, start: &str, end: &str) -> String;
}

/// Gives the start and end of the bits a check covers.
///
/// # Arguments
///
/// * `s`  - How the language writes them.
/// * `c`  - The check.
/// * `id` - The number of the check's field's Local.
/// * `rw` - `r` when decoding, where `p<id>` holds the position of the
///          field, or `w` when encoding, where `l<id>` does; for a field
///          split into segments, the Mark of its first does.
///
/// # Returns
///
/// The expressions for the start and the end, in bits.
pub fn region(
    s: &impl RegionSyntax,
    c: &Check,
    id: i64,
    rw: &str,
) -> (String, String) {
    let (start, end, _) = region_skip(s, c, id, rw);
    (start, end)
}

/// Gives the start and end of the bits a check covers, as [`region`]
/// does, and where the field it leaves out of them starts, when it is
/// `exclude` (`--resolve-open check-span:exclude-field`).
///
/// # Arguments
///
/// * `s`  - How the language writes them.
/// * `c`  - The check.
/// * `id` - The number of the check's field's Local.
/// * `rw` - `r` when decoding or `w` when encoding, as [`region`] takes
///          it.
///
/// # Returns
///
/// The expressions for the start and the end, in bits, and for the
/// field's position if its bits are left out.
pub fn region_skip(
    s: &impl RegionSyntax,
    c: &Check,
    id: i64,
    rw: &str,
) -> (String, String, Option<String>) {
    // A field split into segments is where its first segment is.
    let pos = match c.parts.first() {
        Some(p) => format!("m{}", p.mark),
        None => format!("{}{id}", if rw == "r" { 'p' } else { 'l' }),
    };
    let skip = (c.skip != 0 && !c.from_end).then_some(c.skip);
    let start = s.start(&mark(c.start), skip);
    let end = match c.end {
        Some(e) => format!("m{e}"),
        None => s.packet_end(rw),
    };
    if c.exclude {
        // To the end, less the field (check-span:exclude-field).
        return (start, end, Some(pos));
    }
    let end = if let Some(stop) = c.stop {
        s.minus(&format!("m{stop}"), c.stop_back)
    } else if c.late.is_some() {
        // The field is before the bits, which run to the end.
        end
    } else if c.from_end {
        s.minus(&end, c.skip)
    } else if c.start == 0 && skip.is_none() {
        // The field always follows the packet's start.
        pos
    } else {
        s.pick(&pos, &start, &end)
    };
    (start, end, None)
}

/// Gives the mask of the bits of a check's field.
///
/// # Arguments
///
/// * `vt` - The field's type.
///
/// # Returns
///
/// The mask, in hexadecimal without a prefix.
pub fn checksum_mask(vt: &VType) -> String {
    mask_hex(vt.enc.bits())
}

/// Gives the mask of some low bits.
///
/// # Arguments
///
/// * `bits` - How many.
///
/// # Returns
///
/// The mask, in hexadecimal without a prefix.
pub fn mask_hex(bits: i64) -> String {
    let mask: BigInt = (BigInt::from(1) << bits as u32) - 1;
    format!("{mask:x}")
}

/// Chooses the runtime's call that moves to a Seek's place.
///
/// # Arguments
///
/// * `s`    - The Seek.
/// * `here` - The expression for the current position.
///
/// # Returns
///
/// The name of the reader's or writer's method, `skip`, `seek` or
/// `seek_ahead`, and its arguments before the offset: the position it
/// counts from and a comma, or nothing for `skip`, which counts from the
/// current one.
pub fn seek_call(s: &Seek, here: &str) -> (&'static str, String) {
    match s.from_start {
        None if s.ahead => ("seek_ahead", format!("{here}, ")),
        None => ("skip", String::new()),
        Some(m) if s.ahead => ("seek_ahead", format!("{}, ", mark(m))),
        Some(m) => ("seek", format!("{}, ", mark(m))),
    }
}

/// Tells whether a check's value is put into its field at a place: before
/// a transform when it has a `stop`, and otherwise where the packet or its
/// container ends; a late one is put in after its transform.
///
/// # Arguments
///
/// * `c`     - The check.
/// * `early` - Whether the place is before the transform of its field.
///
/// # Returns
///
/// Whether it is.
pub fn patched_at(c: &Check, early: bool) -> bool {
    c.late.is_none() && c.stop.is_some() == early
}

/// Quotes code in a language's doc comments.
///
/// # Arguments
///
/// * `lang` - Rust (Markdown), Python (reStructuredText) or C (plain).
/// * `code` - The code.
///
/// # Returns
///
/// The quoted code.
fn doc_code(lang: Lang, code: &str) -> String {
    match lang {
        Lang::Python => format!("``{code}``"),
        Lang::C => code.to_string(),
        _ => format!("`{code}`"),
    }
}

/// Gives the summary of a packet's `alarms` method.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `key`  - The packet's qualified name.
///
/// # Returns
///
/// The summary.
pub fn alarms_summary(lang: Lang, key: &str) -> String {
    format!(
        "Evaluates the alarms of this {} packet's values.{}Alarms that \
         depend on earlier samples count only this one (see {}).",
        doc_code(lang, key),
        sentence_gap(lang),
        doc_code(lang, "monitor")
    )
}

/// Gives the space between sentences in a language's doc comments.
///
/// # Arguments
///
/// * `lang` - The language.
///
/// # Returns
///
/// One space for Rust, two for the others.
fn sentence_gap(lang: Lang) -> &'static str {
    match lang {
        Lang::Rust => " ",
        _ => "  ",
    }
}

/// Gives the summary of a packet's `monitor` method.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `key`  - The packet's qualified name.
///
/// # Returns
///
/// The summary.
pub fn monitor_summary(lang: Lang, key: &str) -> String {
    format!(
        "Evaluates the alarms of this {} packet's values like {}, counting \
         the earlier samples for change ranges, minViolations and \
         minConformance.",
        doc_code(lang, key),
        doc_code(lang, "alarms()")
    )
}

/// Gives the summary of the method adding the alarm of one value with
/// an alarm to a list.
///
/// # Arguments
///
/// * `lang`    - The language.
/// * `pattern` - The value's name, with its indices as a pattern.
/// * `key`     - Its field's qualified name.
/// * `live`    - Whether the method counts earlier samples.
///
/// # Returns
///
/// The summary.
pub fn site_alarm_summary(
    lang: Lang,
    pattern: &str,
    key: &str,
    live: bool,
) -> String {
    format!(
        "Adds the alarm of {} ({}) to a list{}.",
        doc_code(lang, pattern),
        doc_code(lang, key),
        if live {
            format!(
                ", counting the earlier samples that {} keeps and \
                 recording this one there",
                doc_code(lang, "m")
            )
        } else {
            String::new()
        }
    )
}

/// Gives the summary of the method giving the level the alarm of one
/// value with an alarm gives a value.
///
/// # Arguments
///
/// * `lang`    - The language.
/// * `pattern` - The value's name, with its indices as a pattern.
/// * `live`    - Whether the method counts earlier samples.
///
/// # Returns
///
/// The summary.
pub fn site_level_summary(lang: Lang, pattern: &str, live: bool) -> String {
    format!(
        "Gives the level the alarm of {} gives a value{}.",
        doc_code(lang, pattern),
        if live {
            ", counting the earlier samples its state keeps and recording \
             this one there"
        } else {
            ", on this sample alone"
        }
    )
}

/// Gives the summary of a packet's `algorithms` method.
///
/// # Arguments
///
/// * `lang` - The language.
/// * `key`  - The packet's qualified name.
///
/// # Returns
///
/// The summary.
pub fn algorithms_summary(lang: Lang, key: &str) -> String {
    format!(
        "Evaluates the MathAlgorithms that a {} packet triggers, from this \
         one's values.",
        doc_code(lang, key)
    )
}

/// What a value with an integer encoding is, which decides how its raw
/// integer becomes the value, and back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntRole {
    /// An integer with a calibrator: calibrated, then rounded.
    Rounded,
    /// A signed integer.
    Signed,
    /// An unsigned integer.
    Unsigned,
    /// An enumeration.
    Enum,
    /// A boolean: zero or not.
    Flag,
    /// A float, through its calibrator if it has one.
    Real,
}

/// Says what a value with an integer encoding is.
///
/// # Arguments
///
/// * `vt` - The value's type.
///
/// # Returns
///
/// Its role.
pub fn int_role(vt: &VType) -> IntRole {
    match vt.kind.as_str() {
        "int" if vt.calibrator.is_some() => IntRole::Rounded,
        "int" if vt.signed() => IntRole::Signed,
        "int" => IntRole::Unsigned,
        "enum" => IntRole::Enum,
        "bool" => IntRole::Flag,
        _ => IntRole::Real,
    }
}

/// How the generated code holds a value with an integer encoding of more
/// than 64 bits, or a value wider than 64 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntWidth {
    /// In 64 bits.
    Narrow,
    /// An uncalibrated integer or an enumeration value of more than 64
    /// bits.
    Wide,
    /// A boolean in an encoding of more than 64 bits.
    WideFlag,
    /// A float, or a calibrated integer, in an encoding of more than 64
    /// bits.
    WideRaw,
}

/// Says how the generated code holds a value with an integer encoding.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `e`  - Its encoding.
///
/// # Returns
///
/// How.
pub fn int_width(vt: &VType, e: &IntEnc) -> IntWidth {
    // A calibrated integer, of any width, is read through a double
    // (`--resolve-open wide-calibration:double` for one of more than 64
    // bits).
    if vt.wide() && int_role(vt) != IntRole::Rounded {
        IntWidth::Wide
    } else if e.bits <= 64 {
        IntWidth::Narrow
    } else if vt.kind == "bool" {
        IntWidth::WideFlag
    } else {
        IntWidth::WideRaw
    }
}

/// Why a value its type doesn't allow is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// An enumerated value no label lists: InvalidValue.
    Unlisted,
    /// A value outside its type's valid ranges: OutOfRange.
    OutOfRange,
    /// A string with a character whose Unicode code point is outside the
    /// range its SizeRangeInCharacters gives (contradictory 8), or that
    /// doesn't match its restrictionPattern: OutOfRange.
    Text {
        /// The least and most code point of each character, `i64::MAX`
        /// for no most, if the type limits them.
        code_points: Option<(i64, i64)>,
        /// The place of the pattern's automaton in the mission's
        /// `patterns`, if the type has one.
        pattern: Option<usize>,
    },
}

/// Names the automaton of a string's restrictionPattern, as the generated
/// code holds each in a constant of its own.
///
/// # Arguments
///
/// * `prefix` - What the names start with in the language, such as
///              `PATTERN`.
/// * `i`      - The automaton's place in the mission's `patterns`.
///
/// # Returns
///
/// The constant's name.
pub fn pattern_name(prefix: &str, i: usize) -> String {
    format!("{prefix}{i}")
}

/// Says which values of a type the generated code refuses: an enumerated
/// value no label lists, unless `--resolve-open unlisted-enum:accept` was
/// given; an integer or float outside its valid ranges, which
/// encoding always refuses and decoding refuses unless `--resolve-open
/// valid-range:accept` was given; and a string with a character whose
/// code point its SizeRangeInCharacters doesn't allow, or that doesn't
/// match its restrictionPattern, which decoding and encoding both refuse.
///
/// # Arguments
///
/// * `vt`      - The value's type.
/// * `mission` - The compiled mission.
/// * `encode`  - Whether the value is being encoded, not decoded.
///
/// # Returns
///
/// What it refuses, or `None` if the value needs no check.
pub fn refusal(vt: &VType, mission: &Mission, encode: bool) -> Option<Refusal> {
    if vt.kind == "enum" {
        return checks_labels(mission).then_some(Refusal::Unlisted);
    }
    if vt.kind == "string" {
        let pattern = vt.pattern.as_ref().map(|p| {
            mission
                .patterns
                .iter()
                .position(|q| Arc::ptr_eq(q, p))
                .expect("a pattern the mission lists")
        });
        return (vt.code_points.is_some() || pattern.is_some()).then_some(
            Refusal::Text {
                code_points: vt.code_points,
                pattern,
            },
        );
    }
    let ranged =
        !vt.valid.is_empty() && matches!(vt.kind.as_str(), "int" | "float");
    (ranged && (encode || checks_range(mission))).then_some(Refusal::OutOfRange)
}

/// Gives the expression building a member of a copy of a repeated
/// container that holds an included container's values and may be absent,
/// in Rust or Python: there, as the run-time codec has it, when any of its
/// values was decoded, which is when the IncludeCondition holding them did.
///
/// # Arguments
///
/// * `vt`     - The member's aggregate type.
/// * `fields` - Where each of its members is among the values.
/// * `lang`   - The language.
/// * `value`  - Gives the expression for a value the entries decoded, a
///              Rust Option or a Python value or None, as the values are
///              in a condition; a Rust one is a variable's name.
///
/// # Returns
///
/// The expression: an Option in Rust, a value or None in Python.
fn optional_copy(
    vt: &VType,
    fields: &[CopyField],
    lang: Lang,
    value: &dyn Fn(&Shared<Local>) -> String,
) -> String {
    let (mut need, mut all) = (Vec::new(), Vec::new());
    copy_leaves(vt, fields, true, value, &mut need, &mut all);
    if all.is_empty() {
        return "None".to_string();
    }
    let x = copy_struct(vt, fields, lang, value);
    match lang {
        // The values every copy has are unwrapped under their own names.
        Lang::Rust if !need.is_empty() => {
            let some: Vec<_> =
                need.iter().map(|v| format!("Some({v}),")).collect();
            format!(
                "if let ({}) = ({},) {{ Some({x}) }} else {{ None }}",
                some.join(" "),
                need.join(", ")
            )
        }
        Lang::Rust => {
            let any: Vec<_> =
                all.iter().map(|v| format!("{v}.is_some()")).collect();
            format!("if {} {{ Some({x}) }} else {{ None }}", any.join(" || "))
        }
        Lang::Python => {
            let any: Vec<_> =
                all.iter().map(|v| format!("{v} is not None")).collect();
            format!("({x} if {} else None)", any.join(" or "))
        }
        Lang::C => unreachable!("C builds no copy as an expression"),
    }
}

/// Lists the expressions for the values of an aggregate's members, for
/// [`optional_copy`].
///
/// # Arguments
///
/// * `vt`     - The aggregate type.
/// * `fields` - Where each of its members is among the values.
/// * `held`   - Whether the aggregate is there whenever the member holding
///              it is.
/// * `value`  - Gives the expression for a value.
/// * `need`   - Gets those of members there whenever the member holding
///              them all is.
/// * `all`    - Gets those of every member.
fn copy_leaves(
    vt: &VType,
    fields: &[CopyField],
    held: bool,
    value: &dyn Fn(&Shared<Local>) -> String,
    need: &mut Vec<String>,
    all: &mut Vec<String>,
) {
    let Encoding::Aggregate(a) = &vt.enc else {
        unreachable!("a copy is an aggregate")
    };
    for (m, f) in a.members.iter().zip(fields) {
        if m.fixed.is_some() {
            continue;
        }
        let held = held && !m.optional;
        match f {
            CopyField::Value(lc) => {
                let v = value(lc);
                if held {
                    need.push(v.clone());
                }
                all.push(v);
            }
            CopyField::Members(fs) => {
                copy_leaves(&m.vtype, fs, held, value, need, all)
            }
        }
    }
}

/// Gives the expression building a copy of a repeated container from the
/// values its entries decoded, in Rust or Python.
///
/// # Arguments
///
/// * `vt`     - The copy's aggregate type.
/// * `fields` - Where each of its members is among the values.
/// * `lang`   - The language: Rust's struct expression or Python's
///              constructor call.
/// * `value`  - Gives the expression for a value the entries decoded.
///
/// # Returns
///
/// The expression; a member the copy is fixed at is no field.
///
/// # Panics
///
/// For C, which builds no copy as an expression, or a type that isn't an
/// aggregate.
pub fn copy_struct(
    vt: &VType,
    fields: &[CopyField],
    lang: Lang,
    value: &dyn Fn(&Shared<Local>) -> String,
) -> String {
    let Encoding::Aggregate(a) = &vt.enc else {
        unreachable!("a copy is an aggregate")
    };
    let mut parts = Vec::new();
    for (m, f) in a.members.iter().zip(fields) {
        if m.fixed.is_some() {
            continue;
        }
        let x = match f {
            CopyField::Value(lc) => value(lc),
            CopyField::Members(fs) if m.optional => {
                optional_copy(&m.vtype, fs, lang, value)
            }
            CopyField::Members(fs) => copy_struct(&m.vtype, fs, lang, value),
        };
        parts.push(match lang {
            Lang::Rust => format!("{}: {x}", m.ident),
            Lang::Python => format!("{}={x}", m.ident),
            Lang::C => unreachable!("C builds no copy as an expression"),
        });
    }
    match lang {
        Lang::Rust => format!("{} {{ {} }}", ident(vt), parts.join(", ")),
        Lang::Python => format!("{}({})", ident(vt), parts.join(", ")),
        Lang::C => unreachable!("C builds no copy as an expression"),
    }
}

/// Says whether a type is an array of a fixed, nonzero size whose
/// elements the document gives starting values, which a generated struct
/// or class starts full. One whose elements have none starts empty, so
/// that encoding it before the program fills it fails, as the run-time
/// codec refuses an element nothing has set.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is.
pub fn fixed_array(vt: &tcsxtce_parse::model::VType) -> bool {
    starts_full(vt, false)
}

/// Says whether a generated struct or class starts a value of a type
/// full: an array of a fixed, nonzero size whose elements the document
/// gives starting values (see [`fixed_array`]), or, in an argument that
/// `--resolve-open argument-no-value:zero` sends as zero where the program
/// sets nothing (see `Local::zero_fill`), any array of a fixed, nonzero
/// size, its elements zero or empty where they have no starting value.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `zero` - Whether the value is such an argument, or part of one.
///
/// # Returns
///
/// Whether it does.
pub fn starts_full(vt: &tcsxtce_parse::model::VType, zero: bool) -> bool {
    use tcsxtce_parse::model::{Count, Encoding};
    // The one value of copies that encoding writes one value into
    // (repeat-encode:same-value) is the program's to give, unless the
    // reading sends it as zero.
    matches!(&vt.enc, Encoding::Array(a)
        if matches!(a.count, Count::Int(n) if n > 0)
            && (zero || (!a.same && given(&a.elem))))
}

/// Says whether the document gives a type a starting value: its own
/// initialValue, a member's of an aggregate, or a fixed-size array's
/// elements'.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it does.
fn given(vt: &tcsxtce_parse::model::VType) -> bool {
    use tcsxtce_parse::model::Encoding;
    vt.initial.is_some()
        || match &vt.enc {
            Encoding::Aggregate(e) => e
                .members
                .iter()
                .any(|m| m.initial.is_some() || given(&m.vtype)),
            _ => fixed_array(vt),
        }
}

/// Gives the members of an aggregate that give sizes or counts of values
/// in it: of its array members, and under `--match-implementation
/// member-reference:yamcs` of arrays in aggregates inside them.
///
/// # Arguments
///
/// * `e` - The aggregate's encoding.
///
/// # Returns
///
/// The members' field names, each once.
pub fn member_sources(e: &AggregateEnc) -> Vec<&str> {
    let mut out = Vec::new();
    for m in &e.members {
        sources_in(&m.vtype, 0, &mut out);
    }
    out
}

/// Adds the members of an aggregate that give sizes or counts in a type
/// inside it, to those found.
///
/// # Arguments
///
/// * `vt`  - The type.
/// * `up`  - How many aggregates out from `vt` the aggregate is.
/// * `out` - The members' field names found.
fn sources_in<'a>(vt: &'a VType, up: i64, out: &mut Vec<&'a str>) {
    if let Some(d) = vt.dyn_size() {
        if let Some(m) = d.member.as_deref().filter(|_| d.up == up) {
            if !out.contains(&m) {
                out.push(m);
            }
        }
    }
    match &vt.enc {
        Encoding::Array(a) => sources_in(&a.elem, up, out),
        Encoding::Aggregate(a) => {
            for m in &a.members {
                sources_in(&m.vtype, up + 1, out);
            }
        }
        _ => {}
    }
}

/// Gives the DynSize of a size from a member of an aggregate enclosing
/// the one being read or written, as the next aggregate out sees it.
///
/// # Arguments
///
/// * `d` - The DynSize, its `up` above 0.
///
/// # Returns
///
/// The same, one aggregate nearer.
pub fn outward(d: &DynSize) -> DynSize {
    DynSize {
        up: d.up - 1,
        ..d.clone()
    }
}

/// Lists the RestrictionCriteria of a packet's included containers that
/// read a checksum field, which are checked once the packet's checks are
/// (`--resolve-open check-criteria:computed`).
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The criteria.
pub fn late_requires(n: &Shared<Node>, recs: &Records) -> Vec<Require> {
    tcsxtce_parse::model::walk(&n.all_items(recs), true, recs)
        .into_iter()
        .filter_map(|it| match it {
            Item::Require(r) if r.late => Some(r),
            _ => None,
        })
        .collect()
}

/// Lists the checksum fields that criteria read, each once.
///
/// # Arguments
///
/// * `terms` - The criteria.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The fields, in the order the criteria first read them.
pub fn check_fields<'t>(
    terms: impl IntoIterator<Item = &'t Term>,
    recs: &Records,
) -> Vec<Shared<Local>> {
    let mut out: Vec<Shared<Local>> = Vec::new();
    for t in terms {
        for l in t.locals(recs) {
            if l.get(recs).computed() && !out.iter().any(|x| x.same(&l)) {
                out.push(l);
            }
        }
    }
    out
}

/// The value of one attribute of a NumberFormat, as the generated code
/// writes it in each language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatValue<'a> {
    /// A value of one of the runtime's enumerations.
    Named {
        /// The Rust enumeration, in `tcsxtce::packet`.
        rust: &'static str,
        /// What the C constant's name starts with, in `tcsxtce.h`.
        c: &'static str,
        /// The Rust variant.
        variant: String,
        /// The name XTCE or `--resolve-open` gives it, which Python takes.
        name: &'static str,
    },
    /// A count of digits.
    Count(u64),
    /// A most number of digits, `None` for no upper bound.
    Most(Option<u64>),
    /// A prefix or suffix.
    Text(&'a str),
    /// A flag.
    Flag(bool),
    /// A size in bits.
    Bits(u32),
}

/// Lists a type's NumberFormat as the generated code writes it: each
/// field of the runtime's `NumberFormat`, in its order, with its value.
///
/// # Arguments
///
/// * `f` - The format.
///
/// # Returns
///
/// Each field's name and value.
pub fn format_fields(
    f: &tcsxtce_parse::model::NumberFormat,
) -> [(&'static str, FormatValue<'_>); 22] {
    use FormatValue as V;
    /// Gives a value of one of the runtime's enumerations.
    macro_rules! named {
        ($rust:literal, $c:literal, $v:expr) => {
            V::Named {
                rust: $rust,
                c: $c,
                variant: format!("{:?}", $v),
                name: $v.name(),
            }
        };
    }
    [
        (
            "number_base",
            named!("Radix", "XTCE_PK_RADIX_", f.number_base),
        ),
        (
            "minimum_fraction_digits",
            V::Count(f.minimum_fraction_digits),
        ),
        (
            "maximum_fraction_digits",
            V::Most(f.maximum_fraction_digits),
        ),
        ("minimum_integer_digits", V::Count(f.minimum_integer_digits)),
        ("maximum_integer_digits", V::Most(f.maximum_integer_digits)),
        ("negative_suffix", V::Text(&f.negative_suffix)),
        ("positive_suffix", V::Text(&f.positive_suffix)),
        ("negative_prefix", V::Text(&f.negative_prefix)),
        ("positive_prefix", V::Text(&f.positive_prefix)),
        (
            "show_thousands_grouping",
            V::Flag(f.show_thousands_grouping),
        ),
        (
            "notation",
            named!("Notation", "XTCE_PK_NOTATION_", f.notation),
        ),
        (
            "rounding",
            named!("FractionRounding", "XTCE_PK_FORMAT_", f.rounding),
        ),
        (
            "negative",
            named!("NegativeBase", "XTCE_PK_FORMAT_", f.negative),
        ),
        ("symbols", named!("Symbols", "XTCE_PK_FORMAT_", f.symbols)),
        (
            "exponent",
            named!("ExponentForm", "XTCE_PK_FORMAT_", f.exponent),
        ),
        (
            "unbounded",
            named!("UnboundedFraction", "XTCE_PK_FORMAT_", f.unbounded),
        ),
        ("zero", named!("ZeroSign", "XTCE_PK_FORMAT_", f.zero)),
        (
            "overflow",
            named!("IntegerOverflow", "XTCE_PK_FORMAT_", f.overflow),
        ),
        (
            "no_integer",
            named!("NoInteger", "XTCE_PK_FORMAT_", f.no_integer),
        ),
        (
            "twos_affixes",
            named!("TwosAffixes", "XTCE_PK_FORMAT_", f.twos_affixes),
        ),
        ("size_in_bits", V::Bits(f.size_in_bits)),
        ("float_bits", V::Bits(f.float_bits)),
    ]
}

/// Gives the C constant of a value of one of the runtime's enumerations.
///
/// # Arguments
///
/// * `c`    - What the constant's name starts with.
/// * `name` - The name XTCE or `--resolve-open` gives the value.
///
/// # Returns
///
/// The constant's name, such as `XTCE_PK_FORMAT_HALF_EVEN`.
pub fn format_c_name(c: &str, name: &str) -> String {
    format!("{c}{}", name.replace('-', "_").to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyphenated_words_are_kept_whole() {
        let got = wrap_words("aaa repeat-count-12:count-extra bbb", 20, "", "");
        assert_eq!(got, ["aaa", "repeat-count-12:count-extra", "bbb"]);
    }

    #[test]
    fn option_lists_break_only_after_commas() {
        let items: Vec<String> = [
            "partial-byte-order:padded-bytes-reversed",
            "repeat-count-12:count-extra",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let got = wrap_list("Read with --resolve-open=", &items, 70);
        let first = "Read with --resolve-open=\
                     partial-byte-order:padded-bytes-reversed,";
        assert_eq!(got, [first, "repeat-count-12:count-extra"]);
        assert_eq!(got.concat(), format!("{first}repeat-count-12:count-extra"));
    }

    #[test]
    fn floats_are_literals_in_every_language() {
        for lang in [Lang::Rust, Lang::C, Lang::Python] {
            assert_eq!(flt(lang, 1.0), "1.0");
            assert_eq!(flt(lang, 0.5), "0.5");
            assert_eq!(flt(lang, 1e16), "1e+16");
            assert_eq!(flt(lang, -2.0), "-2.0");
        }
    }

    #[test]
    fn non_finite_floats_are_named_in_each_language() {
        // A constant read as infinity (double-overflow:infinity) was a
        // panic, "non-finite constant inf", rather than code.
        let named = |x: f64| {
            [Lang::Rust, Lang::C, Lang::Python].map(|lang| flt(lang, x))
        };
        assert_eq!(
            named(f64::INFINITY),
            ["f64::INFINITY", "INFINITY", "float('inf')"]
        );
        assert_eq!(
            named(f64::NEG_INFINITY),
            ["f64::NEG_INFINITY", "-INFINITY", "float('-inf')"]
        );
        assert_eq!(named(f64::NAN), ["f64::NAN", "NAN", "float('nan')"]);
    }

    #[test]
    fn c_operators_are_named_in_upper_snake_case() {
        assert_eq!(c_op("y^x"), "XTCE_PK_OP_REV_POW");
        assert_eq!(c_op("log"), "XTCE_PK_OP_LOG10");
        assert_eq!(c_op("&"), "XTCE_PK_OP_BIT_AND");
        assert_eq!(c_op("atan2"), "XTCE_PK_OP_ATAN2");
    }

    #[test]
    fn rust_headers_align_their_parameters() {
        let doc = Doc {
            summary: "Does it.",
            params: &[("a", "The first."), ("long", "The second.")],
            returns: Some("Nothing much."),
            ..Doc::default()
        };
        // The placeholder textwrap keeps each paragraph on one line.
        assert_eq!(
            doc_header(Lang::Rust, &doc, 0),
            [
                "/// Does it.",
                "///",
                "/// # Arguments",
                "///",
                "/// * `a`    - The first.",
                "/// * `long` - The second.",
                "///",
                "/// # Returns",
                "///",
                "/// Nothing much.",
            ]
        );
    }

    #[test]
    fn c_and_python_headers_close_where_they_fit() {
        let doc = Doc {
            summary: "Does it.",
            params: &[("x", "The value.")],
            returns: Some("0, or an error code."),
            ..Doc::default()
        };
        assert_eq!(
            doc_header(Lang::C, &doc, 0),
            [
                "/** Does it.",
                " *",
                " * @param x  The value.",
                " * @return   0, or an error code. */",
            ]
        );
        let only = Doc {
            summary: "Does it.",
            ..Doc::default()
        };
        assert_eq!(
            doc_header(Lang::Python, &only, 4),
            ["\"\"\"Does it.\"\"\""]
        );
        assert_eq!(doc_header(Lang::C, &only, 0), ["/** Does it. */"]);
    }
}

/// Gives the values that decoding or encoding a packet reads from the
/// table the generated code keeps (`docs/cvt-design.rst`, "Values the
/// generated codecs keep, and the following packet"): those read as a
/// packet of the node, or of a node it derives from, is decoded by name;
/// with `below`, also those of the nodes derived from it, which
/// dispatching among them reads.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `n`     - The node.
/// * `below` - Whether the nodes derived from it count too.
///
/// # Returns
///
/// The values read, each once, in the order the model lists them.
pub fn table_reads<'m>(
    m: &'m Mission,
    n: &Shared<Node>,
    below: bool,
) -> Vec<&'m TableRead> {
    let recs = &m.recs;
    let mut nodes = n.chain(recs);
    if below {
        nodes.extend(n.descendants(recs));
    }
    let mut out: Vec<&TableRead> = Vec::new();
    for tr in &m.table_reads {
        let id = tr.local.get(recs).id;
        let seen = out.iter().any(|o| o.local.get(recs).id == id);
        if !seen && nodes.iter().any(|x| x.same(&tr.node)) {
            out.push(tr);
        }
    }
    out
}

/// Gives the kept value a value read from the table reads.
///
/// # Arguments
///
/// * `m`  - The mission.
/// * `lc` - The value read, one whose [`Local::table`] is set.
///
/// # Returns
///
/// The kept value, its field in the table.
pub fn kept_of<'m>(m: &'m Mission, lc: &Shared<Local>) -> &'m Kept {
    let key = &lc.get(&m.recs).key;
    m.kept
        .iter()
        .find(|k| &k.key == key)
        .expect("a value read from the table is kept")
}

/// Gives the fields of a packet whose values the table keeps, which its
/// `commit` records.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The packet.
///
/// # Returns
///
/// Each such field's name, its Local and the kept value.
pub fn committed<'m>(
    m: &'m Mission,
    n: &'m Node,
) -> Vec<(&'m str, &'m Shared<Local>, &'m Kept)> {
    n.fields
        .iter()
        .filter_map(|(name, lc)| {
            let key = &lc.get(&m.recs).key;
            m.kept
                .iter()
                .find(|k| &k.key == key)
                .map(|k| (name.as_str(), lc, k))
        })
        .collect()
}

/// Says whether a value is read from the table the generated code keeps
/// (see [`table_reads`]), rather than from its packet.
///
/// # Arguments
///
/// * `l` - The value.
///
/// # Returns
///
/// Whether it is.
pub fn from_table(l: &Local) -> bool {
    l.table.is_some()
}
