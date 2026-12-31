//! Parameter and argument types: their encodings, calibrators, sizes,
//! arrays and aggregates, as the Python parser's `vtype` and what it
//! calls make them.

use super::criteria::ValueRules;
use std::sync::Arc;

use crate::generated as x;
use num_bigint::BigInt;
use num_traits::{FromPrimitive, ToPrimitive, Zero};
use x::ArgumentDynamicValueChoice as ADV;
use x::ArgumentIntegerValueChoice as AIV;
use x::ArgumentStringDataEncodingChoice as ASC;
use x::ArgumentVariableStringChoice1 as AV1;
use x::ArgumentVariableStringChoice2 as AV2;
use x::MathOperationCalibratorChoice as M;
use x::StringDataEncodingChoice as SC;
use x::VariableStringChoice1 as V1;
use x::VariableStringChoice2 as V2;

use super::xtype::InitialValue;
use super::xtype::{EncRef, XType};
use super::{
    qname, AlgorithmDef, Compiler, TypeTable, YAMCS_EXTENSION, YAMCS_IGNORE,
};
use crate::dump::{Elem, Shared};
use crate::dynxtce::RangeOf;
use crate::model::{
    invalid, unsupported, AggregateEnc, ArrayEnc, Band, BinaryEnc, CalCase,
    Calibrator, ContextCal, Count, Direct, DynSize, Encoding, EnumLabel, Expr,
    FloatEnc, InputSetDef, InputSetElem, IntEnc, Key, Lit, LookupList, MathOp,
    Member, MemberFill, Num, Order, OutForm, Polynomial, Result, Spline, Step,
    StringEnc, TagUnit, VType, ValueRef, XformEnc,
};
use crate::model::{MAX_FIELD_BITS, MAX_INT_BITS};
use crate::names::{snake, upper, Namer};
use crate::pyfmt::{g, repr};
use crate::resolve::{rejected, Resolutions};
use crate::text::{code_unit, encode_text, find_unit, whole_field, wire_cap};

/// Gives the seconds in one of XTCE's time units.
///
/// # Arguments
///
/// * `units` - The units, as the schema spells them.
///
/// # Returns
///
/// The seconds in one of them.
///
/// # Panics
///
/// For units the schema doesn't name.
pub(crate) fn time_unit(units: &str) -> f64 {
    match units {
        "seconds" => 1.0,
        "milliseconds" => 1e-3,
        "microseconds" => 1e-6,
        "nanoseconds" => 1e-9,
        "picoseconds" => 1e-12,
        "minutes" => 60.0,
        "hours" => 3600.0,
        "days" => 86400.0,
        "months" => 2629746.0,
        "years" => 31556952.0,
        _ => panic!("an XTCE time unit"),
    }
}

/// Refuses, under `--resolve-open calendar-units:reject`, days, months
/// or years, whose length XTCE leaves to "the system", warning of leap
/// seconds and leap days (incomplete 4): `mean` takes the Gregorian
/// calendar's day, mean month and mean year, as [`time_unit`] gives them.
///
/// # Arguments
///
/// * `resolve` - How what XTCE leaves open is resolved.
/// * `units`   - The units, as the schema spells them, or `"days"`,
///               `"months"` or `"years"` for those parts of an
///               `xs:duration`.
/// * `where_`  - What has them, for the message.
/// * `what`    - What gives the units, for the message.
///
/// # Errors
///
/// Unsupported, under `calendar-units:reject`, for days, months or years.
pub(crate) fn check_calendar_unit(
    resolve: &crate::resolve::Resolutions,
    units: &str,
    where_: &str,
    what: &str,
) -> Result<()> {
    if matches!(units, "days" | "months" | "years")
        && resolve.is("calendar-units", "reject")
    {
        let (may, mean) = if units == "days" {
            (
                "a day of a leap second, 86,401 seconds, or a fixed one",
                "a day of 86,400 seconds",
            )
        } else {
            (
                "a calendar month or year from some date, or a mean or \
                 fixed one",
                "the Gregorian calendar's mean month and year",
            )
        };
        return crate::resolve::rejected(
            "calendar-units",
            where_,
            &format!(
                "{what} in {units}, whose length in seconds XTCE leaves to \
                 the system, warning of leap seconds and leap days, which \
                 may take {may} (incomplete 4): give the time in hours or \
                 smaller units, or give calendar-units:mean to take {mean}"
            ),
        );
    }
    Ok(())
}

/// The operators of a MathOperationCalibrator that take one operand.
pub(crate) const MATH_UNARY: &[&str] = &[
    "ln", "log", "e^x", "1/x", "x!", "tan", "cos", "sin", "atan", "acos",
    "asin", "tanh", "cosh", "sinh", "atanh", "acosh", "asinh", "abs", "int",
    "!", "~",
];

/// Says whether a name can be a member's after `/`, as the Python's
/// `[A-Za-z_][\w-]*` says.
///
/// # Arguments
///
/// * `s` - The name.
///
/// # Returns
///
/// Whether it can.
pub(crate) fn is_member_name(s: &str) -> bool {
    let mut cs = s.chars();
    match cs.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    cs.all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

/// Splits a reference to an aggregate member or array element (`P.a.b`,
/// `P[2]`, `P[1].a`) into the reference to its parameter or argument and
/// the steps. Only the last path segment can have steps, and `.` and `..`
/// are path segments, not members.
///
/// # Arguments
///
/// * `ref_` - The reference, as written.
///
/// # Returns
///
/// The reference without its steps, and the steps.
///
/// # Errors
///
/// Unsupported, if the steps are malformed.
pub fn member_path(ref_: &str) -> Result<(String, Vec<Step>)> {
    let r = ref_.trim();
    let (head, sep, last) = match r.rfind('/') {
        Some(i) => (&r[..i], "/", &r[i + 1..]),
        None => ("", "", r),
    };
    let name_len = last.find(['.', '[', ']']).unwrap_or(last.len());
    let name = &last[..name_len];
    if last == "." || last == ".." || name.is_empty() || name == last {
        return Ok((r.to_string(), Vec::new()));
    }
    let rest = &last[name_len..];
    let mut steps = Vec::new();
    let mut s = rest;
    while !s.is_empty() {
        if let Some(t) = s.strip_prefix('.') {
            let n = t
                .find(|c: char| {
                    matches!(c, '.' | '[' | ']' | ':' | '/' | ' ' | '\t')
                })
                .unwrap_or(t.len());
            if n == 0 {
                break;
            }
            steps.push(Step::Name(t[..n].to_string()));
            s = &t[n..];
        } else if let Some(t) = s.strip_prefix('[') {
            let n = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
            if n == 0 || !t[n..].starts_with(']') {
                break;
            }
            match t[..n].parse::<i64>() {
                Ok(i) => steps.push(Step::Index(i)),
                Err(_) => break,
            }
            s = &t[n + 1..];
        } else {
            break;
        }
    }
    if !s.is_empty() {
        return invalid(format!("malformed reference {}", repr(r)));
    }
    Ok((format!("{head}{sep}{name}"), steps))
}

/// Gives the smallest value, and one more than the largest, that a
/// calibrated integer type, or one held as text, holds by its own
/// `sizeInBits` and `signed`, which a calibrated value is rounded into and
/// decoding refuses a value outside of; any other integer's generated
/// field's.
///
/// # Arguments
///
/// * `vt` - The integer's type.
///
/// # Returns
///
/// The limits.
pub fn eng_limits(vt: &VType) -> (BigInt, BigInt) {
    let (lo, hi) =
        RangeOf::own_limits(vt).unwrap_or_else(|| RangeOf::field_limits(vt));
    (BigInt::from(lo), BigInt::from(hi) + 1)
}

/// Gives the smallest and largest value of an integer's generated field,
/// by its width (8, 16, 32, 64 or 128) and signedness.
///
/// # Arguments
///
/// * `vt` - The integer's type.
///
/// # Returns
///
/// The range of its width and signedness.
pub fn field_range(vt: &VType) -> (BigInt, BigInt) {
    let (lo, hi) = RangeOf::field_limits(vt);
    (BigInt::from(lo), BigInt::from(hi))
}

/// Finds the inclusive range of an integer type's ValidRange, or of the
/// union of an argument type's ValidRangeSet.
///
/// # Arguments
///
/// * `t`          - The XTCE type.
/// * `calibrated` - Whether the type has a calibrator; the range must then
///                  apply to the calibrated value.
///
/// # Returns
///
/// (min, max), or `None` unless every bound is given inclusively.
pub(crate) fn integer_range(t: &XType, calibrated: bool) -> Option<(i64, i64)> {
    let ranges = t.valid_ranges()?.ranges();
    if ranges.is_empty()
        || ranges.iter().any(|r| {
            r.min_inclusive_int.is_none() || r.max_inclusive_int.is_none()
        })
    {
        return None;
    }
    if calibrated
        && ranges
            .iter()
            .any(|r| r.applies_to_calibrated == Some(false))
    {
        return None;
    }
    Some((
        ranges.iter().map(|r| r.min_inclusive_int.unwrap()).min()?,
        ranges.iter().map(|r| r.max_inclusive_int.unwrap()).max()?,
    ))
}

/// Converts a type's ValidRange, or an argument type's ValidRangeSet, to
/// bands a value must lie in (any of them).
///
/// # Arguments
///
/// * `t`          - The XTCE type.
/// * `vt`         - Its compiled type; integer bands are narrowed to whole
///                  numbers.
/// * `calibrated` - Whether the type has a calibrator.
///
/// # Returns
///
/// The bands; empty when there is no valid range, or when a calibrated
/// type's range applies to the raw value.
pub(crate) fn valid_bands(
    t: &XType,
    vt: &VType,
    calibrated: bool,
) -> Vec<Band> {
    let Some(vr) = t.valid_ranges() else {
        return Vec::new();
    };
    if calibrated
        && vr
            .ranges()
            .iter()
            .any(|r| r.applies_to_calibrated == Some(false))
    {
        return Vec::new();
    }
    bands(t, (vt.kind == "int").then_some(vt))
}

/// Converts a type's ValidRange, or an argument type's ValidRangeSet, to
/// bands a value must lie in (any of them), whatever value they apply to.
///
/// # Arguments
///
/// * `t`   - The XTCE type.
/// * `int` - The compiled integer type whose bands are narrowed to whole
///           numbers, or `None` to leave them as written.
///
/// # Returns
///
/// The bands; empty when there is no valid range.
pub(crate) fn bands(t: &XType, int: Option<&VType>) -> Vec<Band> {
    let Some(vr) = t.valid_ranges() else {
        return Vec::new();
    };
    let ranges = vr.ranges();
    let num = |i: Option<i64>, f: Option<f64>| -> Option<Num> {
        if vr.integer() {
            i.map(|v| Num::Int(BigInt::from(v)))
        } else {
            f.map(Num::Float)
        }
    };
    let mut out = Vec::new();
    for r in ranges {
        let lo_in = num(r.min_inclusive_int, r.min_inclusive);
        let hi_in = num(r.max_inclusive_int, r.max_inclusive);
        let lo_ex = r.min_exclusive.map(Num::Float);
        let hi_ex = r.max_exclusive.map(Num::Float);
        let b = Band {
            level: 0,
            lo_incl: lo_in.is_some() || lo_ex.is_none(),
            lo: lo_in.or(lo_ex),
            hi_incl: hi_in.is_some() || hi_ex.is_none(),
            hi: hi_in.or(hi_ex),
            inside: true,
        };
        out.push(match int {
            Some(vt) => int_band(&b, vt),
            None => b,
        });
    }
    out
}

/// Rounds a number up, as Python's `math.ceil` does.
///
/// # Arguments
///
/// * `n` - The number, finite.
///
/// # Returns
///
/// The least integer at least `n`.
fn ceil(n: &Num) -> BigInt {
    match n {
        Num::Int(i) => i.clone(),
        Num::Float(x) => BigInt::from_f64(x.ceil()).expect("a finite float"),
    }
}

/// Rounds a number down, as Python's `math.floor` does.
///
/// # Arguments
///
/// * `n` - The number, finite.
///
/// # Returns
///
/// The greatest integer at most `n`.
fn floor(n: &Num) -> BigInt {
    match n {
        Num::Int(i) => i.clone(),
        Num::Float(x) => BigInt::from_f64(x.floor()).expect("a finite float"),
    }
}

/// Says whether a number is finite.
///
/// # Arguments
///
/// * `n` - The number.
///
/// # Returns
///
/// True for every int, and for floats that are neither infinite nor NaN.
fn finite(n: &Num) -> bool {
    match n {
        Num::Int(_) => true,
        Num::Float(x) => x.is_finite(),
    }
}

/// Makes a band for integer values: whole, inclusive bounds within the
/// range of the field's type (`None` when the type's own limit is as
/// far), so that every language compares integers exactly. An empty range
/// is 1 to 0.
///
/// # Arguments
///
/// * `b`  - The band.
/// * `vt` - The integer field's type.
///
/// # Returns
///
/// The integer band.
pub fn int_band(b: &Band, vt: &VType) -> Band {
    let (lo_lim, hi_lim) = field_range(vt);
    let mut lo: Option<BigInt> = None;
    let mut hi: Option<BigInt> = None;
    if let Some(l) = &b.lo {
        if !finite(l) {
            lo = if l.as_f64() < 0.0 {
                None
            } else {
                Some(&hi_lim + 1)
            };
        } else {
            lo = Some(if b.lo_incl { ceil(l) } else { floor(l) + 1 });
        }
    }
    if let Some(h) = &b.hi {
        if !finite(h) {
            hi = if h.as_f64() > 0.0 {
                None
            } else {
                Some(&lo_lim - 1)
            };
        } else {
            hi = Some(if b.hi_incl { floor(h) } else { ceil(h) - 1 });
        }
    }
    let empty = lo.as_ref().is_some_and(|l| *l > hi_lim)
        || hi.as_ref().is_some_and(|h| *h < lo_lim)
        || matches!((&lo, &hi), (Some(l), Some(h)) if l > h);
    if empty {
        return Band {
            level: b.level,
            lo: Some(Num::Int(1.into())),
            lo_incl: true,
            hi: Some(Num::Int(0.into())),
            hi_incl: true,
            inside: b.inside,
        };
    }
    let lo = lo.filter(|l| *l > lo_lim);
    let hi = hi.filter(|h| *h < hi_lim);
    Band {
        level: b.level,
        lo: lo.map(Num::Int),
        lo_incl: true,
        hi: hi.map(Num::Int),
        hi_incl: true,
        inside: b.inside,
    }
}

/// Says whether integer ranges cover every integer from one to another.
///
/// # Arguments
///
/// * `ranges` - The ranges, each its first and last value, `None` where
///              it is unbounded.
/// * `lo`     - The first value to cover.
/// * `hi`     - The last value to cover.
///
/// # Returns
///
/// Whether every value from `lo` to `hi` is in a range.
fn int_ranges_cover(
    ranges: &[(Option<BigInt>, Option<BigInt>)],
    lo: &BigInt,
    hi: &BigInt,
) -> bool {
    // The first value not yet known to be covered.
    let mut at = lo.clone();
    while &at <= hi {
        let mut reach: Option<Option<&BigInt>> = None;
        for (l, h) in ranges {
            let holds = l.as_ref().is_none_or(|l| *l <= at)
                && h.as_ref().is_none_or(|h| *h >= at);
            if !holds {
                continue;
            }
            reach = match (reach, h.as_ref()) {
                (_, None) | (Some(None), _) => Some(None),
                (Some(Some(r)), Some(h)) => Some(Some(r.max(h))),
                (None, Some(h)) => Some(Some(h)),
            };
        }
        match reach {
            None => return false,
            Some(None) => return true,
            Some(Some(h)) => at = h + 1,
        }
    }
    true
}

/// Converts a band to the integers it holds.
///
/// # Arguments
///
/// * `b` - The band, a value inside it in the band.
///
/// # Returns
///
/// Its first and last integer, `None` where it is unbounded.
fn band_ints(b: &Band) -> (Option<BigInt>, Option<BigInt>) {
    let lo = b.lo.as_ref().map(|n| match n {
        Num::Int(v) if b.lo_incl => v.clone(),
        Num::Int(v) => v + 1,
        Num::Float(f) => {
            let c = f.ceil();
            let c = if !b.lo_incl && c == *f { c + 1.0 } else { c };
            BigInt::from_f64(c).unwrap_or_default()
        }
    });
    let hi = b.hi.as_ref().map(|n| match n {
        Num::Int(v) if b.hi_incl => v.clone(),
        Num::Int(v) => v - 1,
        Num::Float(f) => {
            let c = f.floor();
            let c = if !b.hi_incl && c == *f { c - 1.0 } else { c };
            BigInt::from_f64(c).unwrap_or_default()
        }
    });
    (lo, hi)
}

/// Rejects, as `calibrated-rounding:reject` asks, a type that may have to
/// make a value that isn't whole into an integer, which the readings of
/// undefined 14 round apart (2.5 is 3 half up and half away from zero, and
/// 2 half to even and towards zero): an integer type with a calibrator,
/// whose calibrated value decoding rounds, and whose raw value encoding
/// rounds through the inverse where the encoding is an integer one; and
/// a float type held as an integer, with
/// a calibrator or without one, whose raw value encoding rounds, a time
/// type held as an integer among them, its value being seconds that need
/// not be whole.
///
/// # Arguments
///
/// * `vt`     - The compiled type.
/// * `where_` - What it is, for the message.
///
/// # Errors
///
/// Invalid, if it is rejected.
fn reject_rounding(vt: &VType, where_: &str) -> Result<()> {
    let int_enc = matches!(vt.enc, Encoding::Int(_));
    let time = vt.absolute_time || vt.relative_time;
    let why = match (vt.kind.as_str(), &vt.calibrator) {
        // A time's units, scale and offset are its calibrator.
        ("float", Some(_)) if int_enc && time => {
            "a time held as an integer through its units, scale, offset or \
             calibrator rounds the count they give for its seconds to an \
             integer"
        }
        ("float", None) if int_enc && time => {
            "a time held as an integer count of seconds rounds a time that \
             isn't a whole number of seconds to an integer"
        }
        ("int", Some(_)) if int_enc => {
            "an integer type with a calibrator rounds its calibrated value, \
             and the raw value its inverse gives, to integers"
        }
        ("int", Some(_)) => {
            "an integer type held as a float through a calibrator rounds \
             its calibrated value to an integer"
        }
        ("float", Some(_)) if int_enc => {
            "a float held as an integer through a calibrator rounds the raw \
             value the calibrator's inverse gives to an integer"
        }
        ("float", None) if int_enc => {
            "a float held as an integer rounds its value to an integer"
        }
        _ => return Ok(()),
    };
    // half-up rounds half up only through a calibrator, and towards zero
    // without one.
    let apart = if vt.calibrator.is_some() {
        "2.5 is 3 half up (half-up) and half away from zero (half-away), \
         and 2 half to even (half-even) and towards zero (toward-zero)"
    } else {
        "2.5 is 3 half away from zero (half-away), and 2 half to even \
         (half-even), towards zero (toward-zero) and under half-up, which \
         rounds towards zero where no calibrator gives the value"
    };
    rejected(
        "calibrated-rounding",
        where_,
        &format!(
            "{why}, which the readings round apart where it isn't whole: \
             {apart} (undefined 14)"
        ),
    )
}

/// Rejects, as `valid-range:reject`, `unlisted-enum:reject` and
/// `calibrated-rounding:reject` ask, a type whose encoding can hold a value
/// that decoding would refuse under one reading and take under another: one
/// outside its ValidRange (contradictory 34), or that no label of an
/// enumeration lists, or a boolean's raw value other than 0 and 1
/// (undefined 13).
///
/// # Arguments
///
/// * `vt`     - The compiled type.
/// * `res`    - The resolutions of what XTCE leaves open.
/// * `where_` - What it is, for the message.
///
/// # Errors
///
/// Invalid, if either issue's `reject` rejects it.
fn reject_runtime_checks(
    vt: &VType,
    res: &Resolutions,
    where_: &str,
) -> Result<()> {
    if res.is("calibrated-rounding", "reject") {
        reject_rounding(vt, where_)?;
    }
    if !vt.valid_raw.is_empty() && res.is("valid-range", "reject") {
        // A raw value is the encoding's own: an integer's are counted.
        let domain = match &vt.enc {
            Encoding::Int(e) => Some(int_range(e)),
            _ => None,
        };
        let ranges: Vec<_> = vt.valid_raw.iter().map(band_ints).collect();
        let inside =
            domain.is_some_and(|(lo, hi)| int_ranges_cover(&ranges, &lo, &hi));
        if !inside {
            return rejected(
                "valid-range",
                where_,
                "its encoding can hold a raw value outside its ValidRange, \
                 which decoding may refuse or take (contradictory 34)",
            );
        }
    }
    if !vt.valid.is_empty() && res.is("valid-range", "reject") {
        // An integer's, or an uncalibrated integer-encoded float's,
        // values are counted; a float encoding holds NaN, in no range,
        // and a calibrated float may be anything.
        let domain = match (&vt.enc, vt.kind.as_str()) {
            (Encoding::Int(_), "int") => Some(value_range(vt)),
            (Encoding::Int(e), "float") if vt.calibrator.is_none() => {
                Some(int_range(e))
            }
            _ => None,
        };
        let ranges: Vec<_> = vt.valid.iter().map(band_ints).collect();
        let inside =
            domain.is_some_and(|(lo, hi)| int_ranges_cover(&ranges, &lo, &hi));
        if !inside {
            return rejected(
                "valid-range",
                where_,
                "its encoding can hold a value outside its ValidRange, \
                 which decoding may refuse or take (contradictory 34)",
            );
        }
    }
    if vt.kind == "bool" && res.is("unlisted-enum", "reject") {
        if let Encoding::Int(e) = &vt.enc {
            if e.bits > 1 {
                return rejected(
                    "unlisted-enum",
                    where_,
                    &format!(
                        "it is a boolean held in an integer of {} bits, \
                         which can hold raw values other than 0 and 1, and \
                         XTCE doesn't say what to make of one (undefined 13)",
                        e.bits
                    ),
                );
            }
        }
    }
    if vt.kind == "enum"
        && res.is("unlisted-enum", "reject")
        && labels_cover(vt) == Some(false)
    {
        return rejected(
            "unlisted-enum",
            where_,
            "its encoding can hold a value that no label lists, which \
             XTCE doesn't say what to make of (undefined 13)",
        );
    }
    Ok(())
}

/// Tells whether an enumerated type's labels list every raw value its
/// integer encoding can hold.
///
/// # Arguments
///
/// * `vt` - The compiled enumerated type.
///
/// # Returns
///
/// Whether they do, or `None` if its encoding isn't an integer's.
pub(crate) fn labels_cover(vt: &VType) -> Option<bool> {
    let Encoding::Int(e) = &vt.enc else {
        return None;
    };
    let (lo, hi) = int_range(e);
    let ranges: Vec<_> = vt
        .labels
        .iter()
        .map(|l| {
            let last = l.value.max(l.max_value);
            (Some(BigInt::from(l.value)), Some(BigInt::from(last)))
        })
        .collect();
    Some(int_ranges_cover(&ranges, &lo, &hi))
}

/// Finds the smallest and largest value an integer encoding holds.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// (smallest, largest).
pub fn int_range(e: &IntEnc) -> (BigInt, BigInt) {
    let b = e.bits as u32;
    let one = BigInt::from(1);
    match e.encoding.as_str() {
        "unsigned" => (BigInt::zero(), (&one << b) - 1),
        // A BCD field of whole bytes and 4 bits more (bcd-size:nibbles)
        // has a digit in the 4 bits too.
        "BCD" => (BigInt::zero(), BigInt::from(10).pow(b.div_ceil(8)) - 1),
        "packedBCD" => (BigInt::zero(), BigInt::from(10).pow(b / 4) - 1),
        "twosComplement" => (-(&one << (b - 1)), (&one << (b - 1)) - 1),
        _ => {
            let h: BigInt = &one << (b - 1);
            let lo: BigInt = -(&h - BigInt::from(1));
            (lo, h - 1)
        }
    }
}

/// Finds the smallest and largest value of an integer type, from its
/// encoding and calibrator.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// (smallest, largest); for a calibrator whose range isn't known, a
/// number held as text, or a calibrated integer held as a float, those of
/// the type's own size.
pub fn value_range(vt: &VType) -> (BigInt, BigInt) {
    if let Encoding::String(_) | Encoding::Float(_) = &vt.enc {
        // A number held as text (number-text:decimal-text), or a
        // calibrated integer held as a float (undefined 65), holds what
        // its type's own size does.
        let (lo, lim) = eng_limits(vt);
        return (lo, lim - 1);
    }
    let Encoding::Int(e) = &vt.enc else {
        panic!("value_range of a type that is not an integer");
    };
    let (lo, hi) = int_range(e);
    let Some(cal) = &vt.calibrator else {
        return (lo, hi);
    };
    let (elo, elim) = eng_limits(vt);
    let top = &elim - 1;
    // The encoding's ends are at most 128 bits, far inside a double's
    // range; to_f64 never fails, and an end that came out infinite would
    // only fall back to the type's own range below, which holds every
    // value.
    let ends: Vec<f64> = match cal {
        Calibrator::Poly(p) if p.invertible() => [&lo, &hi]
            .iter()
            .map(|x| {
                p.slope() * x.to_f64().unwrap_or(f64::INFINITY) + p.intercept()
            })
            .collect(),
        Calibrator::Spline(s) if !s.extrapolate && s.orders.is_empty() => {
            s.points.iter().map(|p| p.1).collect()
        }
        // A curve read from the engineering value to the raw value: its
        // inverse gives the engineering value.
        Calibrator::Direct(d) => match &*d.curve {
            Calibrator::Poly(p) if p.invertible() => [&lo, &hi]
                .iter()
                .map(|x| {
                    let x = x.to_f64().unwrap_or(f64::INFINITY);
                    (x - p.intercept()) / p.slope()
                })
                .collect(),
            Calibrator::Spline(s) if !s.extrapolate && s.invertible() => {
                s.points.iter().map(|p| p.0).collect()
            }
            _ => return (elo, top),
        },
        _ => return (elo, top),
    };
    if !ends.iter().all(|x| x.is_finite()) {
        return (elo, top);
    }
    let mn = ends.iter().cloned().fold(f64::INFINITY, f64::min);
    let mx = ends.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let a = BigInt::from_f64(mn.floor()).expect("finite");
    let b = BigInt::from_f64(mx.ceil()).expect("finite");
    (a.max(elo), b.min(top))
}

/// Gives the smallest and largest value of an integer type.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Its valid range, or else its value range.
pub(crate) fn int_bounds(vt: &VType) -> (BigInt, BigInt) {
    match vt.valid_range {
        Some((a, b)) => (a.into(), b.into()),
        None => value_range(vt),
    }
}

/// Finds the largest size or count a DynSize gives.
///
/// # Arguments
///
/// * `b`   - The DynSize.
/// * `rng` - The range (lo, hi) of the value it adjusts.
/// * `cap` - The most it may be.
///
/// # Returns
///
/// The largest `(slope * x + intercept) / unit` for x in `rng`, at least
/// 0 and at most `cap`.
pub(crate) fn dyn_units(b: &DynSize, rng: &(BigInt, BigInt), cap: i64) -> i64 {
    // The range's ends are of an integer of at most 128 bits, far inside a
    // double's range, and to_f64 never fails; were one infinite, the
    // answer would be `cap`, the most it may be, which is safe.
    let f = |v: &BigInt| v.to_f64().unwrap_or(f64::INFINITY);
    let top = (b.slope * f(&rng.0)).max(b.slope * f(&rng.1)) + b.intercept
        - b.minus.as_ref().map_or(0.0, |m| m.low);
    if !top.is_finite() {
        return cap;
    }
    let fl = top.floor().max(0.0);
    // floor(top) // unit, at most cap.
    if fl >= 9.0e18 {
        return cap;
    }
    ((fl as i64) / b.unit).min(cap)
}

/// Finds the least size or count a DynSize gives, the counterpart of
/// [`dyn_units`].
///
/// # Arguments
///
/// * `b`   - The DynSize.
/// * `rng` - The range (lo, hi) of the value it adjusts.
///
/// # Returns
///
/// The least whole `(slope * x + intercept) / unit` for x in `rng`, at
/// least 0; 0 where it subtracts another value (`minus`) or the range
/// isn't finite, the least it can be.
pub(crate) fn dyn_least(b: &DynSize, rng: &(BigInt, BigInt)) -> i64 {
    if b.minus.is_some() {
        return 0;
    }
    // As in dyn_units, the range's ends are far inside a double's.
    let f = |v: &BigInt| v.to_f64().unwrap_or(f64::INFINITY);
    let bot = (b.slope * f(&rng.0)).min(b.slope * f(&rng.1)) + b.intercept;
    if !bot.is_finite() || bot <= 0.0 {
        return 0;
    }
    // A size that isn't a whole number of units fails, so the least
    // that succeeds is the next whole one.
    let units = (bot / b.unit as f64).ceil();
    if units >= 9.0e18 {
        return i64::MAX;
    }
    units as i64
}

/// Finds the most bits a value of a type occupies.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The bits.
pub fn item_bits(vt: &VType) -> i64 {
    match &vt.enc {
        Encoding::Array(e) => {
            let n = e.count.max_total();
            n * item_bits(&e.elem) + (n - 1).max(0) * e.gap.max_total()
        }
        Encoding::Aggregate(e) if e.body.is_some() => {
            e.body.as_ref().map_or(0, |b| b.most)
        }
        Encoding::Aggregate(e) => {
            e.members.iter().map(|m| item_bits(&m.vtype)).sum::<i64>()
        }
        Encoding::String(e) => e.max_bits,
        e => e.bits(),
    }
}

/// Makes a type's size or count a bound DynSize, and sets the most it may
/// be.
///
/// # Arguments
///
/// * `vt`  - The type: an array, string or binary data.
/// * `b`   - The bound DynSize; its `max` is set.
/// * `rng` - The range (lo, hi) of the value it adjusts.
/// * `cap` - The most bits the field may take.
///
/// # Returns
///
/// A copy of `vt` whose size or count is `b`.
pub(crate) fn bounded(
    vt: &VType,
    mut b: DynSize,
    rng: &(BigInt, BigInt),
    cap: i64,
) -> VType {
    let units = dyn_units(&b, rng, cap);
    let enc = match &vt.enc {
        Encoding::Array(e) => {
            let gap = e.gap.max_total();
            let step = (item_bits(&e.elem) + gap).max(1);
            // The other dimensions' sizes divide the room among them.
            let others = b
                .times
                .iter()
                .fold(b.factor, |n, t| n * t.max_total().max(1));
            b.max = units.min((cap + gap).div_euclid(step).div_euclid(others));
            Encoding::Array(Box::new(ArrayEnc {
                count: Count::Dyn(Box::new(b)),
                ..*e.clone()
            }))
        }
        Encoding::String(e) => {
            b.max = units.min(e.max_bits.div_euclid(8)).min(cap.div_euclid(8));
            Encoding::String(StringEnc {
                max_bits: b.max * 8,
                dyn_: Some(b),
                ..e.clone()
            })
        }
        Encoding::Binary(e)
            if e.dyn_bits && !super::layout::whole_bytes(&b) =>
        {
            // The bytes that hold the most bits the size gives.
            let bits = dyn_units(&b.in_bits(), rng, cap);
            b.max = (bits + 7).div_euclid(8).min(cap.div_euclid(8));
            Encoding::Binary(BinaryEnc {
                bits: b.max * 8,
                dyn_: Some(b),
                ..e.clone()
            })
        }
        // A size always whole bytes is used so, as under
        // binary-partial:reject, and the encoder may work it out from the
        // data's bytes (the user's decision Q-bs-1, 2026-12-31).
        Encoding::Binary(e) => {
            b.max = units.min(cap.div_euclid(8));
            Encoding::Binary(BinaryEnc {
                bits: b.max * 8,
                dyn_: Some(b),
                dyn_bits: false,
                dyn_span: 0,
                ..e.clone()
            })
        }
        Encoding::Xform(e) => {
            b.max = units.min(cap.div_euclid(8));
            Encoding::Xform(XformEnc {
                raw: b.max,
                dyn_: Some(b),
                ..e.clone()
            })
        }
        _ => panic!("bounded of a type without a size"),
    };
    VType { enc, ..vt.clone() }
}

/// Rejects, as `spline-order:reject` asks, a spline whose curve the
/// readings of ambiguous 6 draw differently: one with a segment of order
/// above 1, which may be interpolated through neighbouring points, a
/// spline with continuity or a least-squares fit; and one whose points'
/// orders differ, as nothing says which segments a point's own order
/// covers.
///
/// # Arguments
///
/// * `orders` - Each point's order, its own or the spline's, by
///              increasing raw value.
/// * `where_` - What the spline belongs to, for the message.
///
/// # Errors
///
/// Unsupported, if it is rejected.
fn reject_spline_orders(orders: &[i64], where_: &str) -> Result<()> {
    let what = if let Some(o) = orders.iter().find(|o| **o > 1) {
        format!(
            "a spline calibrator of order {o}, which XTCE describes both as \
             a fit and as a spline, and which may be drawn through \
             neighbouring points, as one spline or by least squares, \
             giving different values between the points (ambiguous 6)"
        )
    } else if orders.iter().any(|o| *o != orders[0]) {
        "a spline calibrator whose points' orders differ, and XTCE doesn't \
         say whether a point's order covers the segment after it or the \
         one before (ambiguous 6)"
            .to_string()
    } else {
        return Ok(());
    };
    rejected("spline-order", where_, &what)
}

/// Reads a polynomial calibrator's terms by their exponents, as
/// `polynomial-terms` says for two or more of one exponent (contradictory
/// 86). Each term's power is its exponent, whatever its place in the
/// list: terms may be missing, and come in any order.
///
/// # Arguments
///
/// * `terms`   - Each term's (coefficient, exponent), in the order the
///               document gives them.
/// * `reading` - The `polynomial-terms` reading, or `override` where
///               `--match-implementation polynomial-terms:yamcs` copies
///               Yamcs.
/// * `where_`  - What the calibrator belongs to, for the message.
///
/// # Returns
///
/// The terms: as given, under `accumulate`, where every term counts and
/// so the coefficients of one exponent add; under `override`, only
/// the last of those of one exponent, in its place.
///
/// # Errors
///
/// Unsupported, under `reject`, if two terms have one exponent.
fn polynomial_terms(
    terms: Vec<(f64, i64)>,
    reading: &str,
    where_: &str,
) -> Result<Vec<(f64, i64)>> {
    // The index of the last term of each exponent.
    let mut last: std::collections::HashMap<i64, usize> =
        std::collections::HashMap::new();
    let mut repeat = None;
    for (i, &(_, e)) in terms.iter().enumerate() {
        if let Some(j) = last.insert(e, i) {
            repeat.get_or_insert((j, i, e));
        }
    }
    let Some((first, second, e)) = repeat else {
        return Ok(terms);
    };
    match reading {
        "accumulate" => Ok(terms),
        "override" => Ok(terms
            .iter()
            .enumerate()
            .filter(|&(i, t)| last[&t.1] == i)
            .map(|(_, &t)| t)
            .collect()),
        _ => rejected(
            "polynomial-terms",
            where_,
            &format!(
                "a PolynomialCalibrator whose Terms {} and {} both have \
                 exponent {e}, and XTCE doesn't say whether their \
                 coefficients add or the later replaces the earlier \
                 (contradictory 86); Yamcs keeps the later, which \
                 \x01--match-implementation polynomial-terms:yamcs \
                 copies",
                first + 1,
                second + 1
            ),
        ),
    }
}

/// Rejects, as `spline-point-order:reject` asks, a spline whose points
/// aren't in increasing order of raw value as the document gives them:
/// one out of order, or two at one raw value, where the readings of
/// undefined 118 may differ.
///
/// # Arguments
///
/// * `pts`    - Each point's raw value, calibrated value and order, in
///              the order the document gives them.
/// * `where_` - What the spline belongs to, for the message.
///
/// # Errors
///
/// Unsupported, if it is rejected.
fn reject_spline_points(pts: &[(f64, f64, i64)], where_: &str) -> Result<()> {
    let Some(i) = pts.windows(2).position(|w| w[0].0 >= w[1].0) else {
        return Ok(());
    };
    let (a, b) = (pts[i].0, pts[i + 1].0);
    let mut what = if a == b {
        format!(
            "a SplineCalibrator whose SplinePoints {} and {} are both at \
             raw value {}, and XTCE doesn't say which applies there \
             (undefined 118)",
            i + 1,
            i + 2,
            g(a)
        )
    } else {
        format!(
            "a SplineCalibrator whose SplinePoint {} (raw value {}) comes \
             after SplinePoint {} (raw value {}), out of increasing raw \
             order, and XTCE doesn't say whether the points are sorted or \
             which segments their orders then cover (undefined 118)",
            i + 2,
            g(b),
            i + 1,
            g(a)
        )
    };
    what.push_str(
        "; \x01--match-implementation spline-point-order:yamcs reads it as \
         Yamcs does, as step-above does",
    );
    rejected("spline-point-order", where_, &what)
}

/// Checks that a spline with two points at one raw value, read under
/// `spline-point-order:step` or `step-above`, is one whose curve that
/// reading fully gives: of order 0 or 1 throughout, as interpolating
/// through several points across a step has no meaning, and with no value
/// outside its points taken from an end where two points share a raw
/// value, as nothing says which of them that end is.
///
/// # Arguments
///
/// * `pts`     - The points, sorted stably by raw value.
/// * `uniform` - Whether every segment has order 0, or every one order 1.
/// * `outside` - Whether a raw value outside the points has a value,
///               by extrapolation or clamping.
/// * `reading` - The reading, `step` or `step-above`, for the message.
///
/// # Errors
///
/// Why the spline isn't read, for the message.
fn step_limits(
    pts: &[(f64, f64, i64)],
    uniform: bool,
    outside: bool,
    reading: &str,
) -> std::result::Result<(), String> {
    if !uniform {
        return Err(format!(
            "read under spline-point-order:{reading} only in a spline \
             whose segments are all of order 0 or all of order 1, as a \
             curve through several points across the step has no meaning"
        ));
    }
    let n = pts.len();
    if outside && (pts[0].0 == pts[1].0 || pts[n - 2].0 == pts[n - 1].0) {
        return Err(format!(
            "one of them at an end of the spline, which \
             spline-point-order:{reading} doesn't read with a value outside \
             the points (extrapolate, or clamp), as nothing says which of \
             the two that end is"
        ));
    }
    Ok(())
}

/// Says why `spline-point-order:step-above` doesn't read a spline whose
/// two lowest points share a raw value: the reading copies Yamcs's, which
/// draws a line between those two points for that raw value and every one
/// below it, and so gives no number there (NaN, or an infinity), a value
/// lost without an error that tcs-xtce doesn't copy.
///
/// # Arguments
///
/// * `where_`  - What the spline belongs to, for the message.
/// * `raw`     - The raw value the two points share.
/// * `matched` - Whether `--match-implementation spline-point-order:yamcs`
///               chose the reading, rather than `--resolve-open`.
///
/// # Returns
///
/// The message.
fn step_above_low_end(where_: &str, raw: f64, matched: bool) -> String {
    let given = if matched {
        "\x02--match-implementation spline-point-order:yamcs"
    } else {
        "\x02--resolve-open spline-point-order:step-above"
    };
    format!(
        "{where_}: a SplineCalibrator whose two lowest SplinePoints are \
         both at raw value {}, which {given} doesn't read: it reads the \
         points as Yamcs does, and Yamcs gives no number (NaN) at that raw \
         value or below it, as it draws a line between two points at one \
         raw value there (undefined 118): change the document, or give \
         \x01--resolve-open spline-point-order:step, under which the later \
         point applies from that raw value on",
        g(raw)
    )
}

/// Composes a calibrator with an affine function.
///
/// # Arguments
///
/// * `cal` - The calibrator, or `None` for the identity.
/// * `a`   - The factor.
/// * `b`   - The term added.
///
/// # Returns
///
/// A calibrator giving `a * cal(x) + b`, or `cal` itself when `a` is 1 and
/// `b` 0.
pub(crate) fn affine(
    cal: Option<Calibrator>,
    a: f64,
    b: f64,
) -> Option<Calibrator> {
    if a == 1.0 && b == 0.0 {
        return cal;
    }
    Some(match cal {
        None => Calibrator::Poly(Polynomial {
            terms: vec![(b, 0), (a, 1)],
        }),
        Some(Calibrator::Poly(p)) => {
            let mut terms: Vec<(f64, i64)> =
                p.terms.iter().map(|&(c, e)| (a * c, e)).collect();
            if b != 0.0 {
                terms.push((b, 0));
            }
            Calibrator::Poly(Polynomial { terms })
        }
        Some(Calibrator::Spline(s)) => Calibrator::Spline(Spline {
            points: s.points.iter().map(|&(r, c)| (r, a * c + b)).collect(),
            ..s
        }),
        Some(Calibrator::Math(m)) => Calibrator::Math(MathOp {
            expr: Expr::Op(
                "+".into(),
                vec![
                    Expr::Op("*".into(), vec![m.expr, Expr::Const(a)]),
                    Expr::Const(b),
                ],
            ),
        }),
        Some(Calibrator::Context(c)) => Calibrator::Context(ContextCal {
            cases: c
                .cases
                .into_iter()
                .map(|case| match case {
                    CalCase::Unbound(p, m, k) => {
                        CalCase::Unbound(p, m, affine(Some(k), a, b).unwrap())
                    }
                    CalCase::Bound(t, k) => {
                        CalCase::Bound(t, affine(Some(k), a, b).unwrap())
                    }
                })
                .collect(),
            // Under context-no-match:runtime-error no default is made: a
            // value no case holds for fails.
            default: if c.refuse_unmatched {
                None
            } else {
                affine(c.default.map(|d| *d), a, b).map(Box::new)
            },
            bound: c.bound,
            refuse_unmatched: c.refuse_unmatched,
            no_default: c.no_default,
            held: c.held,
        }),
        Some(Calibrator::Direct(_)) => unreachable!(
            "a time's direct calibrator, which command_calibrator refuses"
        ),
    })
}

/// Says whether a calibrator is its own inverse, so that encoding gives
/// the same raw value whether it inverts the calibrator or evaluates it,
/// and decoding the same value: a polynomial `x`, or `a - x` when the
/// engineering value is an integer too, so that a zero's sign is lost in
/// rounding; a context calibrator whose every calibrator is. The raw value
/// must be an integer, for the same reason.
///
/// # Arguments
///
/// * `cal` - The calibrator.
/// * `int` - Whether the engineering value is an integer.
///
/// # Returns
///
/// Whether it is.
fn own_inverse(cal: &Calibrator, int: bool) -> bool {
    match cal {
        Calibrator::Poly(p) => {
            // A term of each exponent at most once, so that both ways sum
            // the same numbers.
            let mut seen = [false; 2];
            for (_, e) in &p.terms {
                let Some(k) = usize::try_from(*e).ok().filter(|k| *k < 2)
                else {
                    return false;
                };
                if seen[k] {
                    return false;
                }
                seen[k] = true;
            }
            let (a, b) = (p.intercept(), p.slope());
            (b == 1.0 && a == 0.0) || (b == -1.0 && int)
        }
        Calibrator::Context(c) => {
            c.cases.iter().all(|case| match case {
                CalCase::Unbound(_, _, k) | CalCase::Bound(_, k) => {
                    own_inverse(k, int)
                }
            }) && c.default.as_deref().is_none_or(|d| own_inverse(d, int))
        }
        _ => false,
    }
}

/// Makes a command calibrator one that gives the raw value from the
/// engineering value, as `--resolve-open command-calibrator:direct` reads
/// it: each polynomial, spline or math operation, a context calibrator's
/// each, becomes [`Calibrator::Direct`].
///
/// # Arguments
///
/// * `cal` - The calibrator, as the document writes it.
///
/// # Returns
///
/// The calibrator read directly.
fn direct_curve(cal: Calibrator) -> Calibrator {
    match cal {
        Calibrator::Context(c) => Calibrator::Context(ContextCal {
            cases: c
                .cases
                .into_iter()
                .map(|case| match case {
                    CalCase::Unbound(p, m, k) => {
                        CalCase::Unbound(p, m, direct_curve(k))
                    }
                    CalCase::Bound(t, k) => CalCase::Bound(t, direct_curve(k)),
                })
                .collect(),
            default: c.default.map(|d| Box::new(direct_curve(*d))),
            bound: c.bound,
            refuse_unmatched: c.refuse_unmatched,
            no_default: c.no_default,
            held: c.held,
        }),
        d @ Calibrator::Direct(_) => d,
        curve => Calibrator::Direct(Direct {
            curve: Box::new(curve),
        }),
    }
}

/// The bytes of an `xs:hexBinary` value; an odd number of digits is read
/// as if it had a leading 0.
///
/// # Arguments
///
/// * `text`   - The digits.
/// * `where_` - Where they are, for error messages.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// Unsupported, if the text isn't hexadecimal.
pub(crate) fn hex_bytes(text: &str, where_: &str) -> Result<Vec<u8>> {
    if !text.chars().all(|c| c.is_ascii_hexdigit()) {
        return invalid(format!("{where_}: {} is not hexBinary", repr(text)));
    }
    let padded = if text.len() % 2 == 1 {
        format!("0{text}")
    } else {
        text.to_string()
    };
    Ok((0..padded.len() / 2)
        .map(|i| u8::from_str_radix(&padded[2 * i..2 * i + 2], 16).unwrap())
        .collect())
}

/// An IntegerValueType, of a parameter or an argument.
#[derive(Debug, Clone, Copy)]
pub(crate) enum IntValueRef<'b> {
    /// A parameter's.
    P(&'b x::IntegerValueType),
    /// An argument's.
    A(&'b x::ArgumentIntegerValueType),
}

/// A DynamicValue, of a parameter or an argument.
#[derive(Debug, Clone, Copy)]
pub(crate) enum DynRef<'b> {
    /// A parameter's.
    P(&'b x::DynamicValueType),
    /// An argument's.
    A(&'b x::ArgumentDynamicValueType),
}

/// What an IntegerValueType gives: a number, or an unbound DynSize.
#[derive(Debug, Clone)]
pub(crate) enum IntValue {
    /// A FixedValue.
    Int(i64),
    /// A DynamicValue or DiscreteLookupList.
    Dyn(Box<DynSize>),
}

impl Compiler<'_> {
    /// Compiles a parameter or argument type, once.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    ///
    /// # Returns
    ///
    /// The compiled type, with a parameter type's alarm.
    ///
    /// # Errors
    ///
    /// Unsupported, if the type uses something not supported; Cycle, for a
    /// loop of base types or an aggregate that contains itself.
    pub fn vtype(&mut self, key: &Key, table: TypeTable) -> Result<Arc<VType>> {
        self.reach(super::Checked::Type(table), key);
        let cache = (table, key.clone());
        if let Some(vt) = self.vtypes.get(&cache) {
            return Ok(vt.clone());
        }
        let vt = Arc::new(self.vtype_built(key, table)?);
        self.vtypes.insert(cache, vt.clone());
        Ok(vt)
    }

    /// Compiles a parameter or argument type, as [`Self::vtype`] does,
    /// without looking for it among those compiled already or keeping
    /// it.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    ///
    /// # Returns
    ///
    /// The compiled type, with a parameter type's alarm.
    ///
    /// # Errors
    ///
    /// As [`Self::vtype`]'s.
    fn vtype_built(&mut self, key: &Key, table: TypeTable) -> Result<VType> {
        let mut vt = self.vtype_inner(key, table)?;
        if table == TypeTable::Param && vt.alarm.is_none() {
            let path = self.ptypes.get(key).expect("a type's key").0.clone();
            let t = self.inherited(key, table, &[])?;
            vt.alarm = self.alarm(
                key,
                &t,
                &vt,
                &path,
                &format!("type {}", qname(key)),
            );
        }
        let t = self.inherited(key, table, &[])?;
        // Under --match-implementation unit-inheritance:yamcs, a type has
        // only the Units it gives itself, as Yamcs never inherits them.
        let own = self.types(table).get(key).map(|(_, x)| x);
        let units_of = match self.resolve.departs("unit-inheritance") {
            Some(_) => own.and_then(|o| o.unit_set()),
            None => t.unit_set(),
        };
        let trim = self.resolve.is("unit-text-space", "trim");
        vt.units = units_of
            .map(|s| {
                s.unit
                    .iter()
                    .map(|u| crate::model::Unit::from_xtce(u, trim))
                    .collect()
            })
            .unwrap_or_default();
        vt.size_in_bits = t.integer_size_in_bits().map(|b| b.unwrap_or(32));
        vt.character_width = t.character_width();
        if let Some(v) = t.initial_value() {
            // A type's own JSON gives the members it leaves out nothing:
            // they start with their own.
            vt.initial = None;
            let mut lit = super::criteria::initial(
                &vt,
                v,
                &format!("type {}", qname(key)),
                ValueRules {
                    leap: &self.leap,
                    resolve: &self.resolve,
                },
            )?;
            // A Member's own initialValue takes precedence over its
            // aggregate type's JSON, as the schema says.
            if let (Lit::Aggregate(vals), Some(ml), Encoding::Aggregate(e)) =
                (&mut lit, t.member_list(), &vt.enc)
            {
                for ((v, xm), m) in
                    vals.iter_mut().zip(&ml.member).zip(&e.members)
                {
                    if xm.initial_value.is_some() {
                        v.clone_from(&m.initial);
                    }
                }
            }
            // An aggregate's members whose size an earlier member gives
            // are fitted to it now; any other value whose size varies is
            // fitted in each packet that holds it (see super::fit).
            if vt.kind == "aggregate" {
                lit = super::fit::fit(
                    &vt,
                    &lit,
                    false,
                    &crate::model::InitialFill::Element,
                    &super::fit::InType {
                        pad: self.resolve.is(super::fit::SHORT_ISSUE, "pad"),
                    },
                    &format!("type {}'s initialValue", qname(key)),
                )?;
            }
            vt.initial = Some(lit);
        }
        Ok(vt)
    }

    /// Refuses a type without a data encoding where a packet lays it out
    /// (incomplete 3), through [`Self::unlaid`].
    ///
    /// # Arguments
    ///
    /// * `where_` - What the type is, for the message.
    ///
    /// # Returns
    ///
    /// Never.
    ///
    /// # Errors
    ///
    /// Always Unsupported, naming `no-encoding`.
    fn no_encoding<T>(&mut self, where_: &str) -> Result<T> {
        self.unlaid(
            "no-encoding",
            where_,
            "a type without a data encoding, laid out in a packet; XTCE \
             needs an encoding only for a value that is telemetered in \
             some form, but doesn't say what bits one without it takes \
             (incomplete 3): give the type a data encoding",
        )
    }

    /// Compiles a parameter type as [`Self::vtype`] does, for a value that
    /// is only read or set, never laid out in a packet: the value of a
    /// ParameterToSet, or of a condition's or a verifier's parameter.
    /// Such a value needs no data encoding (BaseDataType's annotation:
    /// local values typically need none), and so a type without one, or
    /// an array or aggregate type with a part without one, is compiled
    /// with an encoding that holds just the values the type's own
    /// attributes give (see `value_encoding`), kept apart from the
    /// types packets lay out, which still refuse it (see `no_encoding`).
    /// A type of whose parts every one has an encoding is compiled as
    /// [`Self::vtype`] compiles it.
    ///
    /// A string or binary value in it that nothing else bounds has the
    /// room `room` states, for the run-time codec's session variables
    /// (`docs/cvt-design.rst`, D5): see `value_encoding`.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    /// * `room`  - The room in bytes stated for the parameter the value
    ///             is of, if any.
    ///
    /// # Returns
    ///
    /// The compiled type.
    ///
    /// # Errors
    ///
    /// As [`Self::vtype`]'s; Unsupported, for a type without an encoding
    /// whose own attributes don't bound its values, saying what to add.
    pub(crate) fn value_vtype(
        &mut self,
        key: &Key,
        table: TypeTable,
        room: Option<usize>,
    ) -> Result<Arc<VType>> {
        if !self.unencoded_part(key, table, &mut Vec::new())? {
            return self.vtype(key, table);
        }
        let cache = (table, key.clone(), room);
        if let Some(vt) = self.unencoded.get(&cache) {
            if self.room_types.contains(&cache) {
                self.room_used = true;
            }
            return Ok(vt.clone());
        }
        self.reach(super::Checked::Type(table), key);
        self.value_only = true;
        let outer = std::mem::replace(&mut self.value_room, room);
        let used = std::mem::take(&mut self.room_used);
        let r = self.vtype_built(key, table);
        self.value_room = outer;
        // Cleared again, should compiling fail before it is taken.
        self.value_only = false;
        let vt = Arc::new(r?);
        if self.room_used {
            self.room_types.insert(cache.clone());
        }
        self.room_used |= used;
        self.unencoded.insert(cache, vt.clone());
        Ok(vt)
    }

    /// Says whether a type, or any type an array or aggregate type is made
    /// of, has no data encoding, so that a value only read or set is
    /// compiled by [`Self::value_vtype`] rather than [`Self::vtype`].
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    /// * `seen`  - The array and aggregate types it is inside, so that one
    ///             that contains itself ends the search, left for
    ///             compiling it to refuse.
    ///
    /// # Returns
    ///
    /// Whether it, or a part of it, has no encoding.
    ///
    /// # Errors
    ///
    /// As [`Self::inherited`]'s, or resolving an element's or a member's
    /// type gives.
    fn unencoded_part(
        &mut self,
        key: &Key,
        table: TypeTable,
        seen: &mut Vec<Key>,
    ) -> Result<bool> {
        if seen.contains(key) {
            return Ok(false);
        }
        let t = self.inherited(key, table, &[])?;
        let base = t
            .kind()
            .replace("ParameterType", "")
            .replace("ArgumentType", "");
        let parts: Vec<String> = match base.as_str() {
            "AbsoluteTime" | "RelativeTime" => return Ok(t.time().0.is_none()),
            "Array" => match t.array().expect("an array type") {
                super::xtype::ArrayRef::P(a) => vec![a.array_type_ref.clone()],
                super::xtype::ArrayRef::A(a) => vec![a.array_type_ref.clone()],
            },
            "Aggregate" => t
                .member_list()
                .expect("an aggregate type")
                .member
                .iter()
                .map(|m| m.type_ref.clone())
                .collect(),
            _ => return Ok(t.data_encoding().is_none()),
        };
        let path = self.types(table).get(key).expect("a type's key").0.clone();
        seen.push(key.clone());
        for r in parts {
            let part = self.resolve_type(&r, &path, table, "part type")?;
            if self.unencoded_part(&part, table, seen)? {
                seen.pop();
                return Ok(true);
            }
        }
        seen.pop();
        Ok(false)
    }

    /// Says whether a compiled parameter type was compiled without a data
    /// encoding of its own, or with a part without one, for a value only
    /// read or set (see [`Self::value_vtype`]).
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// Whether it was.
    pub(crate) fn unencoded_value(&self, vt: &VType) -> bool {
        self.unencoded.iter().any(|((table, ..), u)| {
            *table == TypeTable::Param && u.key == vt.key
        })
    }

    /// Compiles a part of an array or aggregate type, its element type or
    /// a member's type, as the whole is compiled.
    ///
    /// # Arguments
    ///
    /// * `key`        - The part's type's key.
    /// * `table`      - The table it is in.
    /// * `value_only` - Whether the whole is compiled for a value only
    ///                  read or set (see [`Self::value_vtype`]).
    ///
    /// # Returns
    ///
    /// The compiled type.
    ///
    /// # Errors
    ///
    /// As [`Self::vtype`]'s or [`Self::value_vtype`]'s.
    fn part_vtype(
        &mut self,
        key: &Key,
        table: TypeTable,
        value_only: bool,
    ) -> Result<Arc<VType>> {
        if value_only {
            self.value_vtype(key, table, self.value_room)
        } else {
            self.vtype(key, table)
        }
    }

    /// Refuses a type without an encoding, as `--resolve-open` says,
    /// where a packet lays it out: while every type is checked, used or
    /// not, the refusal is marked as one that only laying it out makes,
    /// for `check_all` to leave to where a packet does.
    ///
    /// # Arguments
    ///
    /// * `tag`    - The issue's tag, one of [`crate::resolve::ISSUES`].
    /// * `where_` - What the type is, for the message.
    /// * `what`   - What it lacks, and why the readings differ.
    ///
    /// # Returns
    ///
    /// Never.
    ///
    /// # Errors
    ///
    /// Always Unsupported, naming the issue.
    fn unlaid<T>(&mut self, tag: &str, where_: &str, what: &str) -> Result<T> {
        if self.checking {
            self.unlaid = true;
        }
        rejected(tag, where_, what)
    }

    /// Settles, as `--resolve-open signed-encoding` says (contradictory
    /// 54), what an uncalibrated integer type's `signed` does where it
    /// disagrees with its raw encoding: `signed="false"` with a signed
    /// encoding, or `signed="true"` (the schema's default) with an
    /// unsigned or BCD one. `keep-raw`, the default, leaves the value the
    /// encoding's; `wrap` reads the encoding's bits as the type's sign
    /// says, as unsigned for an unsigned type and as two's complement for
    /// a signed one, by making its encoding `unsigned` or
    /// `twosComplement`; `reject` refuses the type. A calibrated type's
    /// raw value is the encoding's under every reading, as its `signed` is
    /// that of the value its calibrator gives.
    ///
    /// # Arguments
    ///
    /// * `t`      - The XTCE type.
    /// * `vt`     - Its compiled type, on an integer encoding.
    /// * `where_` - What the type is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, under `signed-encoding:reject`, for a type whose
    /// `signed` disagrees with its encoding; under `signed-encoding:wrap`,
    /// for a signed type on a BCD encoding, which has no two's complement
    /// form, and for a 1-bit signed one where `--resolve-open
    /// signed-one-bit:reject` refuses a 1-bit two's complement value.
    fn signed_encoding(
        &self,
        t: &XType,
        vt: &mut VType,
        where_: &str,
    ) -> Result<()> {
        let Encoding::Int(e) = &mut vt.enc else {
            return Ok(());
        };
        let signed = t.int_size().1 != Some(false);
        let keep = self.resolve.is("signed-encoding", "keep-raw");
        if signed == e.signed() || keep {
            return Ok(());
        }
        let (enc, bits) = (e.encoding.clone(), e.bits);
        let attr = if signed {
            "signed=\"true\", the default,"
        } else {
            "signed=\"false\""
        };
        if self.resolve.is("signed-encoding", "reject") {
            return crate::resolve::rejected(
                "signed-encoding",
                where_,
                &format!(
                    "an integer type with {attr} on a {enc} encoding: the \
                     Element Description ties signed to the raw encoding, \
                     and the schema to the value (contradictory 54), and so \
                     XTCE doesn't say whether a value is read as the \
                     encoding or as the type's sign says; make signed agree \
                     with the encoding"
                ),
            );
        }
        if signed && e.bcd() {
            return unsupported(format!(
                "{where_}: an integer type with {attr} on a {enc} \
                 encoding, whose digits have no two's complement form for \
                 \x02--resolve-open signed-encoding:wrap to read them in: \
                 give signed=\"false\", or \x01--resolve-open \
                 signed-encoding:keep-raw to read the digits as they are"
            ));
        }
        if signed && bits < 2 && self.resolve.is("signed-one-bit", "reject") {
            return crate::resolve::rejected(
                "signed-one-bit",
                where_,
                &format!(
                    "an integer type with {attr} on a 1-bit {enc} encoding, \
                     which \x02--resolve-open signed-encoding:wrap reads as \
                     a 1-bit twosComplement integer, which XTCE doesn't \
                     define (undefined 21): give signed=\"false\", or \
                     \x01--resolve-open signed-one-bit:twos or \
                     signed-one-bit:arithmetic to hold 0 and -1"
                ),
            );
        }
        e.encoding = if signed { "twosComplement" } else { "unsigned" }.into();
        Ok(())
    }

    /// Settles which value a calibrated type's ValidRange (or an argument
    /// type's ValidRangeSet) applies to, as `--resolve-open
    /// valid-range-domain` says (contradictory 35): the calibrated value,
    /// as the schema says, leaves the type as it is; the raw value, as
    /// the Element Description says, moves its ranges to `valid_raw`,
    /// whatever its validRangeAppliesToCalibrated says. The calibrated
    /// value refuses a range marked validRangeAppliesToCalibrated="false",
    /// which it would leave unchecked, unless a `tcsxtce-0` pin chose it,
    /// as tcs-xtce 0 left it so.
    ///
    /// # Arguments
    ///
    /// * `t`      - The XTCE type.
    /// * `vt`     - Its compiled type, with its calibrator and its bands.
    /// * `where_` - What the type is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, under `valid-range-domain:reject`, the default, for a
    /// type with both a calibrator and a ValidRange; and under
    /// `valid-range-domain:calibrated`, for one whose range is marked
    /// validRangeAppliesToCalibrated="false".
    fn valid_domain(
        &self,
        t: &XType,
        vt: &mut VType,
        where_: &str,
    ) -> Result<()> {
        let ranged = t.valid_ranges().is_some_and(|v| !v.ranges().is_empty());
        if vt.calibrator.is_none() || !ranged {
            return Ok(());
        }
        match self.resolve.get("valid-range-domain") {
            "reject" => rejected(
                "valid-range-domain",
                where_,
                "it has a calibrator and a ValidRange, which applies to the \
                 calibrated value as the schema says, and to the raw value \
                 as the Element Description says in places (contradictory \
                 35)",
            ),
            "raw" => {
                vt.valid = Vec::new();
                vt.valid_range = None;
                vt.valid_raw = bands(t, None);
                Ok(())
            }
            _ => {
                let raw_only = t.valid_ranges().is_some_and(|v| {
                    v.ranges()
                        .iter()
                        .any(|r| r.applies_to_calibrated == Some(false))
                });
                let pinned = self.resolve.pinned("valid-range-domain");
                if raw_only && pinned != Some(0) {
                    return unsupported(format!(
                        "{where_}: its ValidRange (or ValidRangeSet) has \
                         validRangeAppliesToCalibrated=\"false\", so it \
                         applies to the raw value, but \x02--resolve-open \
                         valid-range-domain:calibrated checks ranges only \
                         against the calibrated value and would never \
                         check this one; give valid-range-domain:raw, \
                         which checks it against the raw value, or remove \
                         validRangeAppliesToCalibrated=\"false\""
                    ));
                }
                Ok(())
            }
        }
    }

    /// Checks that a number held as text is read, as `--resolve-open
    /// number-text` says: XTCE gives no form for the text (undefined 19).
    ///
    /// # Arguments
    ///
    /// * `kind`   - `integer` or `float`, for the message.
    /// * `where_` - What the type is, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, under `number-text:reject`, the default, naming the
    /// reading that reads it.
    fn number_text(&self, kind: &str, where_: &str) -> Result<()> {
        if self.resolve.is("number-text", "reject") {
            return crate::resolve::rejected(
                "number-text",
                where_,
                &format!(
                    "an {kind} type held as text, in a StringDataEncoding, \
                 but XTCE doesn't say what form the text takes \
                 (undefined 19)"
                ),
            );
        }
        Ok(())
    }

    /// Reads a float type's sizeInBits (ambiguous 25), which the schema
    /// calls a hint and the Element Description says should be at least
    /// the encoding's size. One the document doesn't write counts as its
    /// schema default, 32, written (the user, 2026-12-23, suite Q339).
    /// Under `--resolve-open float-type-size:reject`, the default, the
    /// size is refused where the readings differ: narrower than a float
    /// encoding; with an uncalibrated integer encoding whose largest
    /// magnitude is beyond the integers the float holds exactly (2 to the
    /// 24th for 32 bits, the 53rd for 64); or below 64 with a calibrator
    /// or held as text, which can give a value beyond any narrower float.
    /// A type with no encoding, such as a local parameter's, is never
    /// refused (suite Q362). Under `type-size` a size of 32 holds the
    /// value at single precision; under `encoding-size`, tcs-xtce 0's
    /// reading, the size is ignored.
    ///
    /// # Arguments
    ///
    /// * `t`      - The XTCE type, a float.
    /// * `vt`     - The compiled type, with its encoding and calibrator;
    ///              it gets [`VType::single`].
    /// * `where_` - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `float-type-size:reject`, where the readings
    /// differ, naming the readings that read it.
    fn float_type_size(
        &self,
        t: &XType,
        vt: &mut VType,
        where_: &str,
    ) -> Result<()> {
        // A size left out is the schema's default, 32, as though written.
        let written = t.float_size();
        let size = written.unwrap_or(32);
        match self.resolve.get("float-type-size") {
            // A type with no encoding, such as a local parameter's, is
            // taken as the size were a hint, refusing nothing (the user,
            // 2026-12-23, suite Q362).
            "reject" if t.data_encoding().is_none() => return Ok(()),
            "reject" => {}
            "type-size" => {
                vt.single = size == 32;
                return Ok(());
            }
            _ => return Ok(()),
        }
        // The significand's bits of a float of the size, which holds every
        // integer of up to 2 to that power exactly.
        let exact: u32 = match size {
            32 => 24,
            64 => 53,
            _ => u32::MAX,
        };
        // Whether an integer encoding holds a value of larger magnitude.
        let inexact = |e: &IntEnc| {
            let (lo, hi) = int_range(e);
            let most = lo.magnitude().max(hi.magnitude()).clone();
            exact != u32::MAX && most > num_bigint::BigUint::from(1u8) << exact
        };
        // How the message names the size: as written, or as the default.
        let sized = match written {
            Some(_) => format!("a float type with sizeInBits=\"{size}\""),
            None => "a float type that leaves sizeInBits to its default, 32,"
                .to_string(),
        };
        let what = match (&vt.enc, vt.calibrator.is_some()) {
            (_, true) if size < 64 => format!(
                "{sized} and a calibrator, which can give a value beyond \
                 a {size}-bit float's range or precision"
            ),
            (Encoding::String(_), _) if size < 64 => format!(
                "{sized} held as text, which can give a value beyond a \
                 {size}-bit float's range or precision"
            ),
            (Encoding::Float(e), _) if e.bits > size => format!(
                "{sized} and a {}-bit float encoding, whose values a \
                 {size}-bit float can't all hold",
                e.bits
            ),
            (Encoding::Int(e), false) if inexact(e) => format!(
                "{sized} and a {}-bit {} integer encoding, whose values \
                 a {size}-bit float can't all hold exactly (it holds every \
                 integer up to 2 to the {exact}th)",
                e.bits, e.encoding
            ),
            _ => return Ok(()),
        };
        rejected(
            "float-type-size",
            where_,
            &format!(
                "{what}. The XTCE schema calls a float type's sizeInBits a \
                 hint, so that the encoding decides, and the Element \
                 Description says it should be at least the encoding's \
                 size (ambiguous 25), and a sizeInBits left out is 32: \
                 give the type a sizeInBits large enough"
            ),
        )
    }

    /// Lists an enumeration's labels, each with the values it names: under
    /// `--resolve-open enum-overlap:first` each keeps only what no earlier
    /// label has (undefined 20).
    ///
    /// # Arguments
    ///
    /// * `t`      - The XTCE type, an enumeration.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The labels, in the order listed.
    ///
    /// # Errors
    ///
    /// Invalid, if two labels share a value, or under `enum-overlap:first`
    /// a label has no value of its own.
    fn enum_labels(&self, t: &XType, where_: &str) -> Result<Vec<EnumLabel>> {
        let mut labels = Vec::new();
        let mut names = Namer::default();
        // Nothing says which label a raw value in two ranges has
        // (undefined 20): refused, or the first listed, each later
        // range keeping only what no earlier one has.
        let first = self.resolve.is("enum-overlap", "first");
        let mut taken: Vec<(i64, i64)> = Vec::new();
        // Each value attribute so far, and its label.
        let mut values: Vec<(i64, &str)> = Vec::new();
        for ev in &t.enumeration_list().expect("an enumeration").enumeration {
            let hi = ev.max_value.unwrap_or(ev.value);
            let pieces = if first {
                if let Some((_, l)) =
                    values.iter().find(|(v, _)| *v == ev.value)
                {
                    return invalid(format!(
                        "{where_}: labels {} and {} both have value {}, \
                         but XTCE says that values cannot be duplicated",
                        repr(l),
                        repr(&ev.label),
                        ev.value
                    ));
                }
                let pieces = uncovered((ev.value, hi), &taken);
                if pieces.is_empty() {
                    return invalid(format!(
                        "{where_}: every value of label {}, {} to {}, is \
                         an earlier label's, so with \x02--resolve-open \
                         enum-overlap:first it has none; remove it or \
                         change its range",
                        repr(&ev.label),
                        ev.value,
                        hi
                    ));
                }
                taken.push((ev.value.min(hi), ev.value.max(hi)));
                values.push((ev.value, &ev.label));
                pieces
            } else {
                vec![(ev.value, hi)]
            };
            for (lo, hi) in pieces {
                labels.push(EnumLabel {
                    label: ev.label.clone(),
                    ident: names.take(&[&upper(&ev.label)]),
                    value: lo,
                    max_value: hi,
                });
            }
        }
        check_label_overlap(&labels, where_)?;
        Ok(labels)
    }

    /// Says what an algorithm's output becomes of the double the algorithm
    /// computes: the double itself, or a value of its parameter's type, as
    /// `--resolve-open algorithm-output` says (undefined 48); and whether
    /// that double is first calibrated, as the raw value of the
    /// parameter, as `--resolve-open algorithm-output-value` says
    /// (undefined 100).
    ///
    /// # Arguments
    ///
    /// * `pkey`   - The output parameter's key.
    /// * `where_` - What the algorithm is, for messages.
    ///
    /// # Returns
    ///
    /// What the output becomes, and the calibrator, not yet bound to the
    /// packet's values, that the double goes through first, if any, with
    /// the name of the type that has it.
    ///
    /// # Errors
    ///
    /// Unsupported, under `algorithm-output:reject` for a parameter that
    /// isn't of a float type; under `typed` for one of a type no number
    /// becomes, for an integer or enumeration under
    /// `calibrated-rounding:reject`, and for an integer whose range a 128-bit
    /// integer doesn't hold; under `algorithm-output-value:reject` for one
    /// whose raw and engineering values differ, and under its
    /// `engineering` for an enumeration. Invalid or Unsupported, for a type
    /// that doesn't compile.
    pub(crate) fn output_form(
        &mut self,
        pkey: &Key,
        where_: &str,
    ) -> Result<(OutForm, Option<(Calibrator, String)>)> {
        let reading = self.resolve.get("algorithm-output");
        let (ppath, p) = self.params.get(pkey).expect("a parameter").clone();
        let tkey = self.resolve_type(
            &p.parameter_type_ref,
            &ppath,
            TypeTable::Param,
            "parameter type",
        )?;
        let t = self.inherited(&tkey, TypeTable::Param, &[])?;
        let kind = t.kind();
        // Only an integer or float type has a calibrator an output's
        // double goes through.
        let calibrated =
            match t.data_encoding() {
                Some(EncRef::Int(e)) => {
                    e.default_calibrator.is_some()
                        || e.context_calibrator_list.is_some()
                }
                Some(EncRef::Float(e)) => {
                    e.default_calibrator.is_some()
                        || e.context_calibrator_list.is_some()
                }
                _ => false,
            } && matches!(kind, "IntegerParameterType" | "FloatParameterType");
        if reading == "double" || kind == "FloatParameterType" {
            let cal =
                self.output_value(calibrated, false, &tkey, pkey, where_)?;
            return Ok((OutForm::Double, cal));
        }
        let what = match kind {
            "IntegerParameterType" => "an integer",
            "EnumeratedParameterType" => "an enumerated",
            "BooleanParameterType" => "a boolean",
            "StringParameterType" => "a string",
            "BinaryParameterType" => "a binary",
            "AbsoluteTimeParameterType" => "an absolute time",
            "RelativeTimeParameterType" => "a relative time",
            "ArrayParameterType" => "an array",
            _ => "an aggregate",
        };
        let out = format!(
            "its output parameter {} is of {what} type, {}",
            qname(pkey),
            qname(&tkey)
        );
        if reading == "reject" {
            return rejected(
                "algorithm-output",
                where_,
                &format!(
                    "{out}, and XTCE doesn't say how the double an algorithm \
                     computes becomes a value of any but a float type \
                     (undefined 48)"
                ),
            );
        }
        match kind {
            "BooleanParameterType" => return Ok((OutForm::Bool, None)),
            "IntegerParameterType" | "EnumeratedParameterType" => {}
            _ => {
                return unsupported(format!(
                    "{where_}: {out}; \x02--resolve-open \
                     algorithm-output:typed makes the double an algorithm \
                     computes a value of a float, integer, enumerated or \
                     boolean type only, as nothing makes a number a value of \
                     this one: give the parameter one of those types, or \
                     take the double as it is with algorithm-output:double"
                ))
            }
        }
        let is_enum = kind == "EnumeratedParameterType";
        let cal = self.output_value(
            calibrated || is_enum,
            is_enum,
            &tkey,
            pkey,
            where_,
        )?;
        if self.resolve.is("calibrated-rounding", "reject") {
            return rejected(
                "calibrated-rounding",
                where_,
                &format!(
                    "{out}, so \x02--resolve-open algorithm-output:typed \
                     rounds the double the algorithm computes, which the \
                     readings round apart: 2.5 is 2 towards zero or half to \
                     even, and 3 half away from zero (undefined 14)"
                ),
            );
        }
        // An algorithm's double is no calibrator's.
        let rounding = crate::resolve::rounding(
            crate::resolve::round_all(self.resolve.get("calibrated-rounding")),
            false,
        );
        if kind == "EnumeratedParameterType" {
            let tw = format!("type {}", qname(&tkey));
            let labels = self.enum_labels(&t, &tw)?;
            return Ok((OutForm::Enum { labels, rounding }, None));
        }
        let (lo, hi) = self.output_range(&t, &tkey)?;
        if lo.to_i128().is_none() || hi.to_i128().is_none() {
            return unsupported(format!(
                "{where_}: {out}, whose values reach beyond what a 128-bit \
                 signed integer holds, in which tcs-xtce gives an \
                 algorithm's integer output, a limitation of its own: give \
                 the type a range of its own (a ValidRange) inside -2^127 \
                 to 2^127 - 1, or take the double as it is with \
                 \x01--resolve-open algorithm-output:double"
            ));
        }
        Ok((
            OutForm::Int {
                lo: f64_at_least(&lo),
                hi: f64_at_most(&hi),
                rounding,
            },
            cal,
        ))
    }

    /// Says whether the double an algorithm computes is its output
    /// parameter's raw or its engineering value, as `--resolve-open
    /// algorithm-output-value` says (undefined 100), where the two differ:
    /// under `engineering` it is the output's value as it is, and under
    /// `raw` the parameter type's calibrator gives that value of it.
    ///
    /// # Arguments
    ///
    /// * `differs` - Whether the parameter's raw and engineering values
    ///               differ: its type has a calibrator, or is an
    ///               enumeration made a value of its type.
    /// * `is_enum` - Whether it is such an enumeration, whose engineering
    ///               value is a label, which no number is.
    /// * `tkey`    - The parameter type's key.
    /// * `pkey`    - The parameter's key.
    /// * `where_`  - What the algorithm is, for messages.
    ///
    /// # Returns
    ///
    /// The type's calibrator, not yet bound to the packet's values, and
    /// the type's name, under `raw` where the type has one; `None`
    /// otherwise.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject` where the values differ, and under
    /// `engineering` for an enumeration; what compiling the type gives.
    fn output_value(
        &mut self,
        differs: bool,
        is_enum: bool,
        tkey: &Key,
        pkey: &Key,
        where_: &str,
    ) -> Result<Option<(Calibrator, String)>> {
        if !differs {
            return Ok(None);
        }
        let out = format!(
            "its output parameter {} is of type {}, {}",
            qname(pkey),
            qname(tkey),
            if is_enum {
                "an enumeration, whose raw value is an integer and whose \
                 engineering value is a label"
            } else {
                "whose calibrator makes its raw value an engineering value \
                 that differs from it"
            }
        );
        match self.resolve.get("algorithm-output-value") {
            "reject" => rejected(
                "algorithm-output-value",
                where_,
                &format!(
                    "{out}, and XTCE doesn't say whether the value an \
                     algorithm computes is the raw or the engineering value \
                     of its output parameter (undefined 100)"
                ),
            ),
            "engineering" if is_enum => unsupported(format!(
                "{where_}: {out}; \u{2}--resolve-open \
                 algorithm-output-value:engineering takes the value an \
                 algorithm computes as the engineering value, and no number \
                 is a label: take it as the raw value, which a label lists, \
                 with \u{1}--resolve-open algorithm-output-value:raw"
            )),
            "raw" if !is_enum => {
                let vt = self.vtype(tkey, TypeTable::Param)?;
                Ok(vt.calibrator.clone().map(|c| (c, qname(tkey))))
            }
            _ => Ok(None),
        }
    }

    /// Gives the integers an algorithm's output of an integer type may be,
    /// under `--resolve-open algorithm-output:typed`: those its integer
    /// encoding holds, or, where it is calibrated, held as text or has no
    /// encoding, those of its own size (default 32 bits) and signedness
    /// (default signed), as a calibrated value is; within its ValidRange
    /// where that applies to the value it has once calibrated.
    ///
    /// # Arguments
    ///
    /// * `t`    - The XTCE type, with what it inherits.
    /// * `tkey` - Its key.
    ///
    /// # Returns
    ///
    /// The least and the greatest.
    ///
    /// # Errors
    ///
    /// What compiling the type, where it has an encoding, gives.
    fn output_range(
        &mut self,
        t: &XType,
        tkey: &Key,
    ) -> Result<(BigInt, BigInt)> {
        let own = |size: Option<i64>, signed: Option<bool>| {
            let one = BigInt::from(1);
            let bits = size.unwrap_or(32).max(1) as u32;
            if signed == Some(false) {
                (BigInt::zero(), (&one << bits) - 1)
            } else {
                (-(&one << (bits - 1)), (&one << (bits - 1)) - 1)
            }
        };
        let (size, signed) = t.int_size();
        let ((mut lo, mut hi), valid) = if t.data_encoding().is_some() {
            // The type's checks, and its ValidRange as the readings of
            // contradictory 35 apply it, are those of the type compiled.
            let vt = self.vtype(tkey, TypeTable::Param)?;
            let range = match (&vt.enc, &vt.calibrator) {
                (Encoding::Int(e), None) => int_range(e),
                _ => own(size, signed),
            };
            (range, vt.valid.clone())
        } else {
            (own(size, signed), bands(t, None))
        };
        // A parameter type has one ValidRange.
        for b in &valid {
            let (blo, bhi) = band_ints(b);
            if let Some(v) = blo {
                lo = lo.max(v);
            }
            if let Some(v) = bhi {
                hi = hi.min(v);
            }
        }
        Ok((lo, hi))
    }

    /// Compiles a parameter or argument type, without its alarm.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    ///
    /// # Returns
    ///
    /// The compiled type.
    ///
    /// # Errors
    ///
    /// Unsupported, if the type uses something not supported, such as
    /// AncillaryData of a removed tcs-xtce extension; Cycle, for a loop.
    fn vtype_inner(&mut self, key: &Key, table: TypeTable) -> Result<VType> {
        // Taken at once, so that a type compiled on the way, such as one a
        // context alarm's condition reads, is compiled as one laid out.
        let value_only = std::mem::take(&mut self.value_only);
        let (path, kind) = {
            let (p, t) = self.types(table).get(key).expect("a type's key");
            (p.clone(), t.kind())
        };
        let where_ = format!("type {}", qname(key));
        let t = self.inherited(key, table, &[])?;
        let xdefs = self.transform_definitions(key, table, &where_)?;
        super::refuse_own_ancillary(&|w| t.write_xml(w), &where_)?;
        super::alarms::check_bounds(&t, &where_)?;
        let (pattern, size_range) = t.string_constraints();
        let pattern = match pattern {
            Some(p) => {
                Some(Arc::new(restriction_pattern(p, &self.resolve, &where_)?))
            }
            None => None,
        };
        let chars = match size_range {
            Some(r) => {
                Some(size_range_in_characters(r, &self.resolve, &where_)?)
            }
            None => None,
        };
        let base = kind
            .replace("ParameterType", "")
            .replace("ArgumentType", "");
        match base.as_str() {
            "AbsoluteTime" | "RelativeTime" => {
                return self.time_type(
                    key, table, &base, &t, &path, xdefs, value_only, &where_,
                )
            }
            "Array" => {
                return self
                    .array_type(key, table, &path, &t, value_only, &where_)
            }
            "Aggregate" => {
                return self
                    .aggregate_type(key, table, &path, &t, value_only, &where_)
            }
            "Integer" | "Float" | "Enumerated" | "Boolean" | "String"
            | "Binary" => {}
            _ => {
                return unsupported(format!(
                    "{where_}: {kind} is not supported"
                ))
            }
        }
        let (enc_name, mut enc, cal) = match t.data_encoding() {
            Some(e) => {
                let (enc, cal) = self.encoding(e, &path, &where_)?;
                (e.name(), enc, cal)
            }
            // A value only read or set, never laid out, such as a local
            // parameter a ParameterToSet sets, needs no encoding: its
            // type's own attributes say what values it holds.
            None if value_only => {
                let room = Room {
                    stated: self.value_room,
                    dynamic: self.value_dynamic,
                    runtime: self.table,
                };
                let enc = value_encoding(&t, &base, chars, room, &where_);
                if enc.is_err() && room.unbounded(&base, chars) {
                    self.unbounded_value = true;
                }
                if room.takes_stated(&base, chars) {
                    self.room_used = true;
                }
                ("no encoding", enc?, None)
            }
            // BaseDataType: "Encoding is only necessary when the type is
            // telemetered in some form" (XTCE 1.3 schema, line 3205), without
            // saying what a type without one is when it is (incomplete 3). One
            // no packet lays out isn't refused.
            None => return self.no_encoding(&where_),
        };
        let refuse_inverse = self.refuses_inverse(key, table, cal.as_ref());
        let cal = if self.commanded(key, table) {
            let int = base == "Integer";
            self.command_calibrator(cal, &enc, int, false, &where_)?
        } else {
            cal
        };
        let (xnames, xsets) = xdefs;
        name_transforms(&mut enc, xnames);
        if let Encoding::Binary(b) = &enc {
            let embedded = t.ancillary_data_set().is_some_and(|a| {
                a.ancillary_data
                    .iter()
                    .any(|d| d.name == "Yamcs:EmbeddedTc")
            });
            if b.rest && embedded {
                // Its size is the embedded packet's own length field, not
                // the rest of the packet.
                return unsupported(format!(
                    "{where_}: binary data of size -1 with AncillaryData \
                     Yamcs:EmbeddedTc, an embedded command whose own \
                     packet length gives its size, {YAMCS_EXTENSION}"
                ));
            }
            if b.transform.is_some() {
                if base != "Binary" {
                    return unsupported(format!(
                        "{where_}: {} with transform algorithms",
                        base.to_lowercase()
                    ));
                }
                let mut xf = self.xform(b, false, &where_)?;
                xf.sets = xsets;
                enc = Encoding::Xform(xf);
            }
        }
        let mut vt = VType::new(&qname(key), t.name(), "", enc);
        vt.calibrator = cal;
        vt.refuse_inverse = refuse_inverse;
        let calibrated = vt.calibrator.is_some();
        match base.as_str() {
            "Float" => {
                if matches!(vt.enc, Encoding::String(_)) {
                    self.number_text("float", &where_)?;
                } else if !matches!(
                    vt.enc,
                    Encoding::Int(_) | Encoding::Float(_)
                ) {
                    return unconverted("float", enc_name, &where_);
                }
                vt.kind = "float".into();
                self.float_type_size(&t, &mut vt, &where_)?;
                vt.valid = valid_bands(&t, &vt, calibrated);
                self.valid_domain(&t, &mut vt, &where_)?;
            }
            "Integer" | "Enumerated" | "Boolean" => {
                let text = matches!(vt.enc, Encoding::String(_));
                if text && base == "Integer" {
                    self.number_text("integer", &where_)?;
                }
                // An integer type in a float encoding is read through its
                // calibrator, which gives a float to round, as one in an
                // integer encoding is (undefined 65; Q-65-1, the user,
                // 2026-12-29); without one, nothing says how the float
                // becomes the integer.
                let float_cal = base == "Integer"
                    && calibrated
                    && matches!(vt.enc, Encoding::Float(_));
                let ok = matches!(vt.enc, Encoding::Int(_))
                    || (text && base != "Enumerated")
                    || float_cal;
                if !ok {
                    let kind = if base == "Enumerated" {
                        "enumeration"
                    } else {
                        &base.to_lowercase()
                    };
                    return unconverted(kind, enc_name, &where_);
                }
                if calibrated && base != "Integer" {
                    // Nothing says whether the calibrator gives the raw
                    // value the labels or the truth are looked up with, or
                    // what a value between them is (undefined 16).
                    let kind = if base == "Enumerated" {
                        "an enumeration"
                    } else {
                        "a boolean"
                    };
                    return crate::resolve::rejected(
                        "enum-calibrator",
                        &where_,
                        &format!(
                            "a calibrator on {kind} type, which XTCE \
                             allows but doesn't say what it does: whether the \
                             calibrated value or the raw one picks the {}, and \
                             what a value that isn't a whole number picks \
                             (undefined 16); remove the calibrator, or use an \
                             integer type",
                            if base == "Enumerated" {
                                "label"
                            } else {
                                "truth"
                            }
                        ),
                    );
                }
                vt.kind = match base.as_str() {
                    "Integer" => "int",
                    "Enumerated" => "enum",
                    _ => "bool",
                }
                .into();
                if base == "Integer" {
                    if let (Some(bits), _) = t.int_size() {
                        if bits > MAX_INT_BITS {
                            return unsupported(format!(
                                "{where_}: an integer type of {bits} bits; \
                                 tcs-xtce holds integers of at most \
                                 {MAX_INT_BITS} bits, a limitation of its \
                                 own (see Limitations in the manual): make \
                                 it {MAX_INT_BITS} bits or fewer"
                            ));
                        }
                    }
                    if text {
                        // Text holds the value, whose size and
                        // signedness are the type's own.
                        let (size, signed) = t.int_size();
                        let bits = size.unwrap_or(32);
                        if !(1..=64).contains(&bits) {
                            return unsupported(format!(
                                "{where_}: a {bits}-bit integer type held as \
                                 text; tcs-xtce holds such integers in 1 to \
                                 64 bits, a limitation of its own (see \
                                 Limitations in the manual): make the type \
                                 64 bits or fewer"
                            ));
                        }
                        vt.eng = Some((bits, signed != Some(false)));
                    }
                    if calibrated {
                        // The calibrated value is rounded to an integer of
                        // the type's own size, not the encoding's.
                        let (size, signed) = t.int_size();
                        let bits = size.unwrap_or(32);
                        if bits < 1 {
                            return invalid(format!(
                                "{where_}: {bits}-bit integers"
                            ));
                        }
                        // XTCE doesn't say at what precision a value is
                        // calibrated (undefined 22), which decides the low
                        // digits of one wider than a double holds exactly.
                        if bits > 64
                            && self.resolve.is("wide-calibration", "reject")
                        {
                            return crate::resolve::rejected(
                                "wide-calibration",
                                &where_,
                                &format!(
                                    "a calibrated integer type of {bits} \
                                 bits, wider than a double holds \
                                 exactly, and XTCE doesn't say at what \
                                 precision a value is calibrated \
                                 (undefined 22); make the type 64 bits \
                                 or fewer"
                                ),
                            );
                        }
                        vt.eng = Some((bits, signed != Some(false)));
                    }
                    if !calibrated && !text {
                        self.signed_encoding(&t, &mut vt, &where_)?;
                    }
                    vt.valid_range = integer_range(&t, calibrated);
                    vt.valid = valid_bands(&t, &vt, calibrated);
                    self.valid_domain(&t, &mut vt, &where_)?;
                }
            }
            "String" => {
                // A string encoded as binary is its UTF-8 bytes.
                match &vt.enc {
                    Encoding::Binary(b) if b.partial() => {
                        // binary-partial:reject has refused it already;
                        // right-aligned holds it in whole bytes, the first
                        // with zeros above its bits, a start no text has.
                        return unsupported(format!(
                            "{where_}: a string held as binary data of {} \
                             bits, not whole bytes; \x02--resolve-open \
                             binary-partial:right-aligned holds such data \
                             in whole bytes, the first with zeros above \
                             its bits, but tcs-xtce reads a string only \
                             from whole bytes, a limitation of its own \
                             (see Limitations in the manual): make the \
                             size whole bytes",
                            b.bits
                        ));
                    }
                    Encoding::Binary(b) if b.rest => {
                        return unsupported(format!(
                            "{where_}: a string held as binary data of size \
                             -1, the rest of the packet, is not implemented"
                        ))
                    }
                    Encoding::String(_) | Encoding::Binary(_) => {}
                    _ => return unconverted("string", enc_name, &where_),
                }
                if let Encoding::Binary(b) = &mut vt.enc {
                    // A size another value gives is used in whole bytes,
                    // as a string is read only from whole bytes; one that
                    // isn't fails with BadSize.
                    b.dyn_bits = false;
                    b.dyn_span = 0;
                }
                vt.kind = "string".into();
                vt.chars = chars;
                vt.pattern = pattern;
            }
            _ => {
                if !matches!(vt.enc, Encoding::Binary(_) | Encoding::Xform(_)) {
                    return unconverted("binary", enc_name, &where_);
                }
                vt.kind = "binary".into();
            }
        }
        if vt.kind == "enum" {
            vt.labels = self.enum_labels(&t, &where_)?;
            check_wide_labels(&vt, &where_)?;
            super::alarms::check_alarm_labels(&t, &vt, &where_)?;
        }
        if vt.kind == "bool" {
            match self.resolve.get("boolean-value") {
                "reject" => {
                    return rejected(
                        "boolean-value",
                        &where_,
                        "it is a boolean type, whose engineering value the \
                         Element Description gives as an xs:boolean, true or \
                         false, and the schema as the text of its \
                         oneStringValue or zeroStringValue (ambiguous 22)",
                    );
                }
                "string" => vt.bool_text = true,
                _ => {}
            }
            // Raw values other than 0 and 1 are kept (undefined 13).
            vt.bool_raw = matches!(&vt.enc, Encoding::Int(e) if e.bits > 1)
                && self.resolve.is("unlisted-enum", "accept");
            let (one, zero) = t.bool_strings();
            // The schema's defaults are True and False; the Element
            // Description's true and false (contradictory 39).
            let (d1, d0) = match self.resolve.get("boolean-strings") {
                // Under reject a value written True or False, where the
                // readings differ, is rejected where it is read.
                "lowercase" | "reject" => ("true", "false"),
                _ => ("True", "False"),
            };
            let held = matches!(vt.enc, Encoding::String(_));
            if held
                && (one.is_none() || zero.is_none())
                && self.resolve.is("boolean-strings", "reject")
            {
                return rejected(
                    "boolean-strings",
                    &where_,
                    "a boolean held as a string lacks a oneStringValue or \
                     zeroStringValue, which the schema makes True and False \
                     and the Element Description true and false \
                     (contradictory 39)",
                );
            }
            vt.one_string = one.unwrap_or(d1).into();
            vt.zero_string = zero.unwrap_or(d0).into();
            if matches!(vt.enc, Encoding::String(_)) {
                check_bool_strings(&vt, &where_)?;
            }
        }
        if matches!(vt.kind.as_str(), "int" | "float") {
            vt.format = self.number_format(&t, &vt, &where_)?;
        }
        // A value no packet holds is never decoded, and so never meets
        // what these checks are about: a raw value an encoding holds.
        if !value_only {
            reject_runtime_checks(&vt, &self.resolve, &where_)?;
        }
        Ok(vt)
    }

    /// Fills in what a type inherits from its baseType, if it has one,
    /// which must be the same kind of type, as `--resolve-open base-type-merge`
    /// chooses (see the `inherit` module), noting its warnings.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    /// * `seen`  - The keys of the types that inherit from it, to find cycles.
    ///
    /// # Returns
    ///
    /// The XTCE type, with what it inherits, and no baseType.
    ///
    /// # Errors
    ///
    /// Unsupported, if a base type is another kind of type, or, with the
    /// Element Description's rules, a type gives a data encoding where its
    /// base type has none; Cycle, if the chain of base types is a loop.
    pub(crate) fn inherited(
        &mut self,
        key: &Key,
        table: TypeTable,
        seen: &[Key],
    ) -> Result<XType> {
        let (path, t) =
            self.types(table).get(key).cloned().expect("a type's key");
        let Some(bt) = t.base_type().filter(|b| !b.is_empty()) else {
            return Ok(t);
        };
        let where_ = format!("type {}", qname(key));
        if seen.contains(key) {
            return Err(self.cycle(
                key,
                t.at(),
                &format!("{where_}: its baseType chain is a loop"),
            ));
        }
        let bkey = self.resolve_type(bt, &path, table, "base type")?;
        let bkind = self.types(table).get(&bkey).unwrap().1.kind();
        if bkind != t.kind() {
            return invalid(format!(
                "{where_}: its baseType {} is another kind of type, {bkind}",
                qname(&bkey)
            ));
        }
        let mut seen2 = seen.to_vec();
        seen2.push(key.clone());
        let base = self.inherited(&bkey, table, &seen2)?;
        let reject = self.resolve.is("base-type-merge", "reject");
        use super::inherit::Derived;
        // Under base-type-merge:reject the two readings are compared as
        // tcs-xtce 0 read them, and refused where they differ.
        let derived = match self.resolve.get("derived-encoding") {
            _ if reject => Derived::Version0,
            "keep-base"
                if self.resolve.pinned("derived-encoding").is_some() =>
            {
                Derived::Version0
            }
            "keep-base" => Derived::KeepBase,
            _ => Derived::Reject,
        };
        let mut notes = super::inherit::Notes {
            where_: &where_,
            green_book: reject
                || self.resolve.is("base-type-merge", "table-rules"),
            warnings: Vec::new(),
            no_base_encoding: false,
            derived,
            differs: false,
        };
        let out = super::inherit::inherit(&t, &base, &mut notes);
        if reject {
            // Both readings, compared: rejected where they differ.
            let mut yamcs = super::inherit::Notes {
                where_: &where_,
                green_book: false,
                warnings: Vec::new(),
                no_base_encoding: false,
                derived,
                differs: false,
            };
            let other = super::inherit::inherit(&t, &base, &mut yamcs);
            let same = match (&out, &other) {
                (Ok(a), Ok(b)) => a == b,
                (Err(_), Err(_)) => true,
                _ => false,
            };
            if !same {
                return rejected(
                    "base-type-merge",
                    &where_,
                    &format!(
                        "it inherits from its baseType {} differently as \
                         the Element Description's tables and as the \
                         schema have it (contradictory 9)",
                        qname(&bkey)
                    ),
                );
            }
        }
        let mut out = out?;
        // Contradictory 81: an argument type's ValidRanges override its
        // base type's, come before them, or are bounded by them.
        let ranges = self.resolve.get("valid-range-inheritance");
        if ranges != "override" {
            let mut merged = out.clone();
            if super::inherit::prepend_valid_ranges(&t, &base, &mut merged) {
                if ranges == "reject" {
                    return rejected(
                        "valid-range-inheritance",
                        &where_,
                        &format!(
                            "both it and its baseType {} have a \
                             ValidRangeSet, whose ranges replace the base \
                             type's by one reading, come before them by \
                             another and are bounded by them by a third \
                             (contradictory 81)",
                            qname(&bkey)
                        ),
                    );
                }
                // Contradictory 81 with 9: prepending ranges on raw values
                // to ranges on calibrated ones, or bounding one by the
                // other, means nothing, whichever base-type-merge reading
                // gives the type's validRangeAppliesToCalibrated: the
                // merged set applies to one kind of value only.
                let domain = |x: &XType| {
                    x.valid_ranges().and_then(|v| v.applies_to_calibrated())
                };
                let base_cal = domain(&base).unwrap_or(true);
                let own_cal = domain(&t).or(domain(&out)).unwrap_or(true);
                if own_cal != base_cal {
                    let kind = |cal: bool| {
                        if cal {
                            "calibrated"
                        } else {
                            "raw"
                        }
                    };
                    let what = if ranges == "intersect" {
                        "bounds its ranges by its base type's"
                    } else {
                        "puts its ranges before its base type's in one set"
                    };
                    return unsupported(format!(
                        "{where_}: its ValidRangeSet applies to {} values \
                         and its baseType {}'s to {} values, so \
                         --resolve-open valid-range-inheritance:{ranges}, \
                         which {what}, would check ranges of one kind of \
                         value against the other kind; give both \
                         ValidRangeSets the same \
                         validRangeAppliesToCalibrated, or give \
                         valid-range-inheritance another resolution, such \
                         as override",
                        kind(own_cal),
                        qname(&bkey),
                        kind(base_cal)
                    ));
                }
                if ranges == "intersect" {
                    merged = out.clone();
                    let left = super::inherit::intersect_valid_ranges(
                        &t,
                        &base,
                        &mut merged,
                    );
                    if !left {
                        return invalid(format!(
                            "{where_}: none of its ValidRangeSet's ranges \
                             overlaps any of its baseType {}'s, so under \
                             \x02--resolve-open \
                             valid-range-inheritance:intersect, which bounds \
                             its ranges by its base type's, no value would be \
                             valid; widen a range so that the two overlap",
                            qname(&bkey)
                        ));
                    }
                }
                out = merged;
            }
        }
        for w in notes.warnings {
            self.warn(w);
        }
        Ok(out)
    }

    /// Compiles an absolute or relative time type: seconds from the
    /// reference time, the encoding's raw value, calibrated, then
    /// `scale * value + offset` in its units. A time encoded as a string
    /// or as binary data keeps that text or those bytes.
    ///
    /// # Arguments
    ///
    /// * `key`        - The type's key.
    /// * `table`      - The table it is in: an argument type's calibrator, or
    ///                  a CommandMetaData parameter type's, is read as
    ///                  `--resolve-open command-calibrator` says.
    /// * `base`       - `AbsoluteTime` or `RelativeTime`.
    /// * `t`          - The XTCE type, with what it inherits.
    /// * `path`       - The key of the SpaceSystem it is defined in.
    /// * `xdefs`      - The names of its transform algorithms' functions and
    ///                  their InputSets, as
    ///                  [`Compiler::transform_definitions`] gives them.
    /// * `value_only` - Whether it is compiled for a value only read or
    ///                  set, never laid out (see [`Compiler::value_vtype`]),
    ///                  which needs no Encoding.
    /// * `where_`     - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The compiled type: a float, or the string or binary data.
    ///
    /// # Errors
    ///
    /// Unsupported, if it has no encoding, its reference time is invalid,
    /// a string or binary time has units, scale or offset, or an argument
    /// type's calibrator is refused as `command-calibrator` says.
    #[allow(clippy::type_complexity)] // the pair BinEnc::transform holds
    #[allow(clippy::too_many_arguments)] // a time type's parts and context
    fn time_type(
        &mut self,
        key: &Key,
        table: TypeTable,
        base: &str,
        t: &XType,
        path: &Key,
        xdefs: (
            Option<(Option<String>, Option<String>)>,
            (Option<InputSetDef>, Option<InputSetDef>),
        ),
        value_only: bool,
        where_: &str,
    ) -> Result<VType> {
        let (xnames, xsets) = xdefs;
        let (enc, rt) = t.time();
        let what = if base == "AbsoluteTime" {
            "absolute"
        } else {
            "relative"
        };
        let Some(enc) = enc else {
            // The schema says a time type "must have a data encoding set"
            // (contradictory 12): under time-no-encoding:invalid an issue
            // in the document wherever the type is, used or not; else
            // refused where a packet lays it out, and left for there while
            // every type is checked.
            if self.resolve.is("time-no-encoding", "invalid") {
                return invalid(format!(
                    "{where_}: a time type without an Encoding, which the \
                     schema's annotation says a time type must have even \
                     when it \"is not telemetered\", as \x02--resolve-open \
                     time-no-encoding:invalid reads it (contradictory \
                     12): give the type an Encoding, or give \
                     time-no-encoding:reject to take it where no packet \
                     lays it out"
                ));
            }
            if value_only {
                // A value only read or set holds its seconds, which a
                // double holds whatever they are: with no Encoding there
                // are no units, scale or offset to apply.
                let ref_ = reference_time(rt, where_)?;
                let enc = float_encoding(64);
                let mut vt = VType::new(&qname(key), t.name(), "float", enc);
                vt.doc = format!("{what} time, seconds {ref_}");
                vt.absolute_time = base == "AbsoluteTime";
                vt.relative_time = base == "RelativeTime";
                return Ok(vt);
            }
            return self.unlaid(
                "time-no-encoding",
                where_,
                "a time type without an Encoding, laid out in a packet, \
                 which the schema says a time type must have and the \
                 specification lets it leave out (contradictory 12): give \
                 the type an Encoding",
            );
        };
        let units = enc.units.map(|u| u.as_str()).unwrap_or("seconds");
        check_calendar_unit(&self.resolve, units, where_, "a time encoded")?;
        let scale = enc.scale.unwrap_or(1.0);
        let offset = enc.offset.unwrap_or(0.0);
        let ref_ = reference_time(rt, where_)?;
        let e = match &enc.choice {
            x::EncodingChoice::BinaryDataEncoding(e) => EncRef::Bin(e),
            x::EncodingChoice::FloatDataEncoding(e) => EncRef::Float(e),
            x::EncodingChoice::IntegerDataEncoding(e) => EncRef::Int(e),
            x::EncodingChoice::StringDataEncoding(e) => EncRef::Str(e),
        };
        let (mut enc_v, cal) = self.encoding(e, path, where_)?;
        let refuse_inverse = self.refuses_inverse(key, table, cal.as_ref());
        let cal = if self.commanded(key, table) {
            self.command_calibrator(cal, &enc_v, false, true, where_)?
        } else {
            cal
        };
        name_transforms(&mut enc_v, xnames);
        let name = t.name();
        match &enc_v {
            Encoding::String(_) | Encoding::Binary(_) => {
                let adjusted = (units, scale, offset) != ("seconds", 1.0, 0.0);
                let transformed = matches!(
                    &enc_v,
                    Encoding::Binary(b) if b.transform.is_some()
                );
                if adjusted && !transformed {
                    return crate::resolve::rejected(
                        "time-text-scale",
                        where_,
                        &format!(
                            "a time held as {} with units, a scale or \
                             an offset, but XTCE doesn't say what number the \
                             text or bytes are before they are scaled \
                             (undefined 15 and undefined 19): remove the \
                             units, scale and offset, or give the time a \
                             numeric encoding",
                            e.name()
                        ),
                    );
                }
                if adjusted && scale == 0.0 {
                    return unsupported(format!(
                        "{where_}: a time held as transformed binary data \
                         with a scale of 0, which makes every time the \
                         same and can't be encoded: give a scale other \
                         than 0"
                    ));
                }
                if adjusted && self.resolve.is("time-scale-order", "reject") {
                    return crate::resolve::rejected(
                        "time-scale-order",
                        where_,
                        "a time held as transformed binary data with \
                         units, a scale or an offset, but XTCE doesn't say \
                         whether they apply to what the transform \
                         algorithm gives or to the bytes before it \
                         (undefined 15); after-transform scales and offsets \
                         the algorithm's number",
                    );
                }
                if let Encoding::Binary(b) = &enc_v {
                    if b.transform.is_some() {
                        // The transform algorithms give the time in its
                        // units, which its scale and offset then adjust.
                        let mut xf = self.xform(b, true, where_)?;
                        xf.sets = xsets;
                        xf.scale = scale * time_unit(units);
                        xf.offset = offset * time_unit(units);
                        let mut vt = VType::new(
                            &qname(key),
                            name,
                            "float",
                            Encoding::Xform(xf),
                        );
                        vt.doc = format!("{what} time, seconds {ref_}");
                        vt.absolute_time = base == "AbsoluteTime";
                        vt.relative_time = base == "RelativeTime";
                        return Ok(vt);
                    }
                }
                let kind = if matches!(enc_v, Encoding::String(_)) {
                    "string"
                } else {
                    "binary"
                };
                let mut vt = VType::new(&qname(key), name, kind, enc_v);
                vt.doc = format!("{what} time as encoded, {ref_}");
                Ok(vt)
            }
            _ => {
                let a = scale * time_unit(units);
                let cal = affine(cal, a, offset * time_unit(units));
                let mut vt = VType::new(&qname(key), name, "float", enc_v);
                vt.calibrator = cal;
                vt.refuse_inverse = refuse_inverse;
                vt.doc = format!("{what} time, seconds {ref_}");
                vt.absolute_time = base == "AbsoluteTime";
                vt.relative_time = base == "RelativeTime";
                // Its seconds go through the rounding an integer
                // encoding takes, as a float's do.
                reject_runtime_checks(&vt, &self.resolve, where_)?;
                Ok(vt)
            }
        }
    }

    /// Compiles an array type: its elements in the order they are
    /// encoded.
    ///
    /// # Arguments
    ///
    /// * `key`        - The type's key.
    /// * `table`      - The table it is in.
    /// * `path`       - The key of the SpaceSystem it is defined in.
    /// * `t`          - The XTCE type.
    /// * `value_only` - Whether it is compiled for a value only read or
    ///                  set, never laid out (see [`Compiler::value_vtype`]),
    ///                  whose element type needs no encoding.
    /// * `where_`     - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The compiled type, with an ArrayEnc.
    ///
    /// # Errors
    ///
    /// Unsupported, if its dimensions are invalid.
    fn array_type(
        &mut self,
        key: &Key,
        table: TypeTable,
        path: &Key,
        t: &XType,
        value_only: bool,
        where_: &str,
    ) -> Result<VType> {
        let a = t.array().expect("an array type");
        let elem_ref = match a {
            super::xtype::ArrayRef::P(p) => &p.array_type_ref,
            super::xtype::ArrayRef::A(p) => &p.array_type_ref,
        };
        let ekey =
            self.resolve_type(elem_ref, path, table, "array element type")?;
        // An element may itself be an array, and its size may come from
        // another value: each packet entry binds it.
        let elem = self.part_vtype(&ekey, table, value_only)?;
        if elem.enc.takes_rest() {
            return unsupported(format!(
                "{where_}: elements of type {}, binary data of size -1 that \
                 takes the rest of the packet, which an array element \
                 can't: only a packet's last entry can",
                qname(&ekey)
            ));
        }
        let dims: Vec<(IntValueRef<'_>, IntValueRef<'_>)> = match a {
            super::xtype::ArrayRef::P(p) => p
                .dimension_list
                .dimension
                .iter()
                .map(|d| {
                    (
                        IntValueRef::P(&d.starting_index),
                        IntValueRef::P(&d.ending_index),
                    )
                })
                .collect(),
            super::xtype::ArrayRef::A(p) => p
                .dimension_list
                .dimension
                .iter()
                .map(|d| {
                    (
                        IntValueRef::A(&d.starting_index),
                        IntValueRef::A(&d.ending_index),
                    )
                })
                .collect(),
        };
        let from_zero = |s: &IntValueRef<'_>| match s {
            IntValueRef::P(v) => {
                matches!(v.choice, x::IntegerValueChoice::FixedValue(0))
            }
            IntValueRef::A(v) => matches!(v.choice, AIV::FixedValue(0)),
        };
        let enc = self.dimensions(elem, &dims, path, where_)?;
        if self.resolve.is("starting-index", "reject")
            && !dims.iter().all(|(s, _)| from_zero(s))
        {
            return crate::resolve::rejected(
                "starting-index",
                where_,
                "a Dimension whose StartingIndex isn't a FixedValue of 0, \
                 and XTCE doesn't say whether the dimension then holds \
                 EndingIndex - StartingIndex + 1 elements, indexed from \
                 StartingIndex, or EndingIndex + 1, the first ones absent \
                 (ambiguous 7)",
            );
        }
        Ok(VType::new(
            &qname(key),
            t.name(),
            "array",
            Encoding::Array(Box::new(enc)),
        ))
    }

    /// Compiles a DimensionList, flattened with the last dimension varying
    /// fastest. A dimension's size is `EndingIndex - StartingIndex + 1`
    /// (ambiguous 7), either of which other values may give.
    ///
    /// # Arguments
    ///
    /// * `elem`   - The compiled type of the elements.
    /// * `dims`   - Each dimension's StartingIndex and EndingIndex.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The ArrayEnc of the elements: its count the product of the
    /// dimensions' sizes, the first that another value gives holding the
    /// others that do in its `times`.
    ///
    /// # Errors
    ///
    /// Invalid, if there are no dimensions or a fixed EndingIndex is
    /// before its fixed StartingIndex.
    pub(crate) fn dimensions(
        &mut self,
        elem: Arc<VType>,
        dims: &[(IntValueRef<'_>, IntValueRef<'_>)],
        path: &Key,
        where_: &str,
    ) -> Result<ArrayEnc> {
        if dims.is_empty() {
            return invalid(format!("{where_}: array without dimensions"));
        }
        // Which dimension varies fastest (contradictory 50): the last, as
        // the schema says, or the first, by agreement, as the Element
        // Description allows; listed last first then (see ArrayEnc).
        let column_major = dims.len() > 1
            && match self.resolve.get("array-order") {
                "reject" => {
                    return rejected(
                        "array-order",
                        where_,
                        &format!(
                            "an array of {} dimensions, whose elements are \
                             in row-major order (the last dimension's index \
                             changing fastest) as the schema says, or in \
                             column-major order as the Element Description \
                             allows by agreement (contradictory 50)",
                            dims.len()
                        ),
                    );
                }
                res => res == "column-major",
            };
        let order: Vec<&(IntValueRef<'_>, IntValueRef<'_>)> = if column_major {
            dims.iter().rev().collect()
        } else {
            dims.iter().collect()
        };
        let mut fixed: i64 = 1;
        let mut dyns: Vec<DynSize> = Vec::new();
        let mut starts = Vec::new();
        let mut sizes = Vec::new();
        let mut all_sizes = Vec::new();
        let mut dyn_start = false;
        for (s, e) in order {
            let start =
                self.int_value(*s, path, "array StartingIndex", where_)?;
            let end = self.int_value(*e, path, "array EndingIndex", where_)?;
            let d = match (start, end) {
                (IntValue::Int(start), IntValue::Int(end)) => {
                    starts.push(start);
                    if end < start - 1 {
                        return invalid(format!(
                            "{where_}: EndingIndex {end} is before \
                             StartingIndex {start}"
                        ));
                    }
                    fixed *= end - start + 1;
                    sizes.push(end - start + 1);
                    all_sizes.push(Some(end - start + 1));
                    continue;
                }
                // The size is end - start + 1.
                (IntValue::Int(start), IntValue::Dyn(mut d)) => {
                    starts.push(start);
                    d.intercept += (1 - start) as f64;
                    *d
                }
                (IntValue::Dyn(s), IntValue::Int(end)) => {
                    starts.push(0);
                    dyn_start = true;
                    DynSize {
                        slope: -s.slope,
                        intercept: (end + 1) as f64 - s.intercept,
                        ..*s
                    }
                }
                (IntValue::Dyn(s), IntValue::Dyn(mut d)) => {
                    starts.push(0);
                    dyn_start = true;
                    d.intercept += 1.0;
                    d.minus = Some(s);
                    *d
                }
            };
            dyns.push(d);
            all_sizes.push(None);
        }
        let shape = if dyns.is_empty() { sizes } else { Vec::new() };
        let irregular = dyn_start || dyns.len() > 1;
        let count = if dyns.is_empty() {
            Count::Int(fixed)
        } else {
            let mut d = dyns.remove(0);
            d.factor = fixed;
            d.times = dyns;
            Count::Dyn(Box::new(d))
        };
        Ok(ArrayEnc {
            elem,
            count,
            gap: Count::Int(0),
            dims: dims.len() as i64,
            starts,
            shape,
            sizes: all_sizes,
            irregular,
            column_major,
            same: false,
        })
    }

    /// Compiles an aggregate type: its members, encoded one after
    /// another.
    ///
    /// # Arguments
    ///
    /// * `key`        - The type's key.
    /// * `table`      - The table it is in.
    /// * `path`       - The key of the SpaceSystem it is defined in.
    /// * `t`          - The XTCE type.
    /// * `value_only` - Whether it is compiled for a value only read or
    ///                  set, never laid out (see [`Compiler::value_vtype`]),
    ///                  whose members' types need no encoding.
    /// * `where_`     - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The compiled type, with an AggregateEnc.
    ///
    /// # Errors
    ///
    /// Unsupported, if it has no members, or a member is an array or has a
    /// size from an earlier member that isn't an integer; Cycle, if it
    /// contains itself.
    fn aggregate_type(
        &mut self,
        key: &Key,
        table: TypeTable,
        path: &Key,
        t: &XType,
        value_only: bool,
        where_: &str,
    ) -> Result<VType> {
        let cache = (table, key.clone());
        if self.aggregating.contains(&cache) {
            return Err(self.cycle(
                key,
                t.at(),
                &format!("{where_}: aggregate contains itself, a loop"),
            ));
        }
        let ml = t.member_list().expect("an aggregate type");
        if ml.member.is_empty() {
            return invalid(format!("{where_}: aggregate without members"));
        }
        self.aggregating.insert(cache.clone());
        let r = self.members(ml, table, path, key, value_only, where_);
        self.aggregating.remove(&cache);
        let members = r?;
        Ok(VType::new(
            &qname(key),
            t.name(),
            "aggregate",
            Encoding::Aggregate(AggregateEnc {
                members,
                checks: Vec::new(),
                this: None,
                body: None,
            }),
        ))
    }

    /// Binds a type whose size or count another value gives to an earlier
    /// member of the same aggregate value, or of the same copy of a
    /// repeated container.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The type.
    /// * `d`      - Where its size or count comes from.
    /// * `sib`    - The earlier member that gives it.
    /// * `role`   - What `sib` is, "member" or "entry", for error messages.
    /// * `where_` - What the type is in, for error messages.
    ///
    /// # Returns
    ///
    /// A bounded copy of `vt`.
    ///
    /// # Errors
    ///
    /// Unsupported, if `sib` isn't an integer.
    pub(crate) fn member_sized(
        &mut self,
        vt: &Arc<VType>,
        d: DynSize,
        sib: &Member,
        role: &str,
        where_: &str,
    ) -> Result<Arc<VType>> {
        if d.compound() {
            return unsupported(format!(
                "{where_}: an array whose size comes from {role} {} and \
                 another value, as a StartingIndex or a second dimension; \
                 only one dimension's EndingIndex may come from a {role}",
                sib.name
            ));
        }
        let (rng, wide) = self.size_value(
            &sib.vtype,
            &format!("{role} {}", sib.name),
            where_,
        )?;
        let b = DynSize {
            member: Some(sib.ident.clone()),
            wide_type: wide,
            ..d
        };
        Ok(Arc::new(self.bound(vt, b, &rng, where_)))
    }

    /// Binds the counts of arrays in a member's type that a command's
    /// ArgumentInstanceRef gives by the name of a member of the aggregate
    /// being compiled, as Yamcs does (`--match-implementation
    /// member-reference:yamcs`): an array member's own, and those of
    /// arrays in aggregates inside it whose own members have no such name,
    /// as Yamcs searches the aggregates that enclose an array, innermost
    /// first. Without the departure, such a count is marked as naming a
    /// member, so that the argument it names, if the command has none,
    /// is refused naming the departure.
    ///
    /// # Arguments
    ///
    /// * `vt`      - The type: a member's, or one inside it.
    /// * `members` - The members of the aggregate being compiled.
    /// * `at`      - The place of the member whose type `vt` is in.
    /// * `up`      - How many aggregates `vt` is inside of, within that
    ///               member's type.
    /// * `agg`     - The aggregate type's qualified name.
    /// * `where_`  - What the aggregate is, for error messages.
    ///
    /// # Returns
    ///
    /// `vt`, or a copy with the counts bound (or marked).
    ///
    /// # Errors
    ///
    /// Unsupported, where Yamcs refuses the count, or tcs-xtce can't
    /// decode it: as [`Compiler::member_count`] says.
    fn member_refs(
        &mut self,
        vt: &Arc<VType>,
        members: &[Member],
        at: usize,
        up: i64,
        agg: &str,
        where_: &str,
    ) -> Result<Arc<VType>> {
        if matches!(vt.enc, Encoding::Aggregate(_)) {
            return self.map_members(vt, |c, t| {
                c.member_refs(t, members, at, up + 1, agg, where_)
            });
        }
        let Encoding::Array(e) = &vt.enc else {
            return Ok(vt.clone());
        };
        let mut vt = vt.clone();
        let elem = self.member_refs(&e.elem, members, at, up, agg, where_)?;
        if !Arc::ptr_eq(&elem, &e.elem) {
            vt = Arc::new(VType {
                enc: Encoding::Array(Box::new(ArrayEnc { elem, ..*e.clone() })),
                ..(*vt).clone()
            });
        }
        let Some(d) = vt.dyn_size().cloned() else {
            return Ok(vt);
        };
        // The member, if any, each part of the count names.
        let named = |p: &DynSize| {
            p.arg
                .as_ref()
                .filter(|_| {
                    crate::compile::bind::unbound(p) && p.members.is_empty()
                })
                .and_then(|a| members.iter().position(|m| &m.name == a))
        };
        let Some(j) = d.parts().into_iter().find_map(named) else {
            return Ok(vt);
        };
        if self.resolve.departs("member-reference").is_none() {
            let Encoding::Array(e) = &vt.enc else {
                unreachable!("an array")
            };
            // The innermost aggregate with such a member is named.
            let names_member = match d.names_member.is_empty() {
                true => agg.to_string(),
                false => d.names_member.clone(),
            };
            let count = Count::Dyn(Box::new(DynSize { names_member, ..d }));
            return Ok(Arc::new(VType {
                enc: Encoding::Array(Box::new(ArrayEnc {
                    count,
                    ..*e.clone()
                })),
                ..(*vt).clone()
            }));
        }
        self.member_count(&vt, d, members, j, at, up, where_)
    }

    /// Binds an array's count to the member of an enclosing aggregate its
    /// ArgumentInstanceRef names, as Yamcs does
    /// (`--match-implementation member-reference:yamcs`).
    ///
    /// # Arguments
    ///
    /// * `vt`      - The array's type.
    /// * `d`       - Its count.
    /// * `members` - The members of the aggregate the named member is in.
    /// * `j`       - The named member's place among them.
    /// * `at`      - The place of the member the array is, or is in.
    /// * `up`      - How many aggregates out from the array's own the named
    ///               member's is: 0 for the same.
    /// * `where_`  - What the aggregate is, for error messages.
    ///
    /// # Returns
    ///
    /// The array's type, its count bound to the member.
    ///
    /// # Errors
    ///
    /// Unsupported, if the reference asks for the raw value, or the array
    /// has more than one dimension, which Yamcs refuses; or the member is
    /// the array's own, or after it, which Yamcs reads but decoding can't
    /// know before it reads the array (see Limitations in the manual).
    #[allow(clippy::too_many_arguments)] // each says where the count is
    fn member_count(
        &mut self,
        vt: &Arc<VType>,
        d: DynSize,
        members: &[Member],
        j: usize,
        at: usize,
        up: i64,
        where_: &str,
    ) -> Result<Arc<VType>> {
        let named = &members[j].name;
        let name = &members[at].name;
        if d.parts().iter().any(|p| !p.calibrated) {
            return unsupported(format!(
                "{where_}: member {name} holds an array counted by the raw \
                 value of member {named} (useCalibratedValue=\"false\"), \
                 which Yamcs refuses, and member-reference:yamcs reads only \
                 as Yamcs does: use the calibrated value"
            ));
        }
        if matches!(&vt.enc, Encoding::Array(e) if e.dims > 1) {
            return unsupported(format!(
                "{where_}: member {name} holds an array of more than one \
                 dimension counted by member {named}, which Yamcs refuses, \
                 and member-reference:yamcs reads only as Yamcs does: give \
                 the array one dimension"
            ));
        }
        if j >= at {
            return unsupported(format!(
                "{where_}: member {name} holds an array counted by member \
                 {named}, which isn't before it. Yamcs reads that when it \
                 encodes, but decoding can't know the count before it reads \
                 the array, so member-reference:yamcs doesn't (see \
                 Limitations in the manual): put {named} first"
            ));
        }
        let mut b =
            (*self.member_sized(vt, d, &members[j], "member", where_)?).clone();
        if let Encoding::Array(e) = &mut b.enc {
            if let Count::Dyn(c) = &mut e.count {
                c.up = up;
            }
        }
        Ok(Arc::new(b))
    }

    /// Compiles the members of an aggregate type.
    ///
    /// # Arguments
    ///
    /// * `ml`         - Its MemberList.
    /// * `table`      - The table it is in.
    /// * `path`       - The key of the SpaceSystem it is defined in.
    /// * `key`        - The aggregate type's key.
    /// * `value_only` - Whether it is compiled for a value only read or
    ///                  set, never laid out (see [`Compiler::value_vtype`]).
    /// * `where_`     - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The members.
    ///
    /// # Errors
    ///
    /// As [`Compiler::aggregate_type`]'s.
    fn members(
        &mut self,
        ml: &x::MemberListType,
        table: TypeTable,
        path: &Key,
        key: &Key,
        value_only: bool,
        where_: &str,
    ) -> Result<Vec<Member>> {
        let mut names = Namer::default();
        let mut members: Vec<Member> = Vec::new();
        for m in &ml.member {
            super::check_name(&m.name, where_)?;
            super::check_name_characters(&self.resolve, &m.name, where_)?;
            let mkey =
                self.resolve_type(&m.type_ref, path, table, "member type")?;
            let mt = self.part_vtype(&mkey, table, value_only)?;
            if mt.enc.takes_rest() {
                return unsupported(format!(
                    "{where_}: member {} of type {}, binary data of size -1 \
                     that takes the rest of the packet, which a member \
                     can't: only a packet's last entry can",
                    m.name,
                    qname(&mkey)
                ));
            }
            if matches!(mt.enc, Encoding::Array(_))
                && self.resolve.is("aggregate-array", "reject")
                && self.resolve.departs("aggregate-array").is_none()
            {
                // XTCE's MemberType: "References to an array data type is
                // currently not supported" (XTCE 1.3 schema, line 3672), though
                // the schema allows one (contradictory 77).
                return crate::resolve::rejected(
                    "aggregate-array",
                    where_,
                    &format!(
                        "member {} is of array type {}, which the schema \
                         allows but MemberType's documentation says is \
                         \"not supported\" (contradictory 77): make the \
                         member not an array, or give \x01--resolve-open \
                         aggregate-array:allow or \x01--match-implementation \
                         aggregate-array:yamcs to lay it out packed, as \
                         Yamcs does",
                        m.name,
                        qname(&mkey)
                    ),
                );
            }
            // The member's initialValue takes precedence over its type's,
            // as a parameter's does.
            let initial = match &m.initial_value {
                Some(v) => Some(super::criteria::initial(
                    &mt,
                    InitialValue::Text(v),
                    &format!("{where_}: member {}", m.name),
                    ValueRules {
                        leap: &self.leap,
                        resolve: &self.resolve,
                    },
                )?),
                None => mt.initial.clone(),
            };
            members.push(Member {
                name: m.name.clone(),
                ident: names.take(&[&snake(&m.name)]),
                vtype: mt,
                initial,
                copy: Vec::new(),
                fixed: None,
                key: String::new(),
                optional: false,
                fill: None,
            });
        }
        if table == TypeTable::Arg {
            // XTCE's reference names an argument, bound where the
            // aggregate is used, to the values decoded before it. Yamcs
            // reads one in a command's aggregate that names a member of an
            // aggregate enclosing the array it counts as that member
            // (member-reference:yamcs).
            let agg = qname(key);
            for at in 0..members.len() {
                let t = members[at].vtype.clone();
                let t = self.member_refs(&t, &members, at, 0, &agg, where_)?;
                members[at].vtype = t;
            }
            fill_members(&mut members);
        }
        // A member's initialValue whose count another member gives, which
        // only member-reference:yamcs reads, is fitted to that member's.
        let vals: Vec<Option<Lit>> =
            members.iter().map(|m| m.initial.clone()).collect();
        let fitted = super::fit::fit_members(
            &members,
            &vals,
            &super::fit::InType {
                pad: self.resolve.is(super::fit::SHORT_ISSUE, "pad"),
            },
            where_,
        )?;
        for (m, v) in members.iter_mut().zip(fitted) {
            m.initial = v;
        }
        Ok(members)
    }

    /// Compiles an IntegerValueType.
    ///
    /// # Arguments
    ///
    /// * `iv`     - The XTCE IntegerValueType.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `what`   - What it gives, for error messages.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// A number for a FixedValue, or an unbound DynSize for a
    /// DynamicValue or DiscreteLookupList.
    ///
    /// # Errors
    ///
    /// As [`Compiler::dyn_size`]'s.
    pub(crate) fn int_value(
        &mut self,
        iv: IntValueRef<'_>,
        path: &Key,
        what: &str,
        where_: &str,
    ) -> Result<IntValue> {
        match iv {
            IntValueRef::P(v) => match &v.choice {
                x::IntegerValueChoice::FixedValue(n) => Ok(IntValue::Int(*n)),
                x::IntegerValueChoice::DynamicValue(d) => {
                    Ok(IntValue::Dyn(Box::new(self.dyn_size(
                        DynRef::P(d),
                        path,
                        what,
                        where_,
                    )?)))
                }
                x::IntegerValueChoice::DiscreteLookupList(l) => {
                    Ok(IntValue::Dyn(Box::new(lookup_size(
                        path,
                        LookupList::Param(Elem {
                            value: l.clone(),
                            class: "DiscreteLookupListType",
                        }),
                    ))))
                }
            },
            IntValueRef::A(v) => match &v.choice {
                AIV::FixedValue(n) => Ok(IntValue::Int(*n)),
                AIV::DynamicValue(d) => Ok(IntValue::Dyn(Box::new(
                    self.dyn_size(DynRef::A(d), path, what, where_)?,
                ))),
                AIV::DiscreteLookupList(l) => {
                    Ok(IntValue::Dyn(Box::new(lookup_size(
                        path,
                        LookupList::Arg(Elem {
                            value: l.clone(),
                            class: "ArgumentDiscreteLookupListType",
                        }),
                    ))))
                }
            },
        }
    }

    /// Compiles a DynamicValue (or argument DynamicValue), unbound.
    ///
    /// # Arguments
    ///
    /// * `dv`     - The XTCE DynamicValue.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `what`   - What it gives, for error messages.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The DynSize, naming the parameter (or argument) and member steps
    /// and holding the LinearAdjustment.
    ///
    /// # Errors
    ///
    /// Unsupported, if it refers to a later instance of a parameter, its
    /// LinearAdjustment isn't finite, or its reference is malformed.
    pub(crate) fn dyn_size(
        &mut self,
        dv: DynRef<'_>,
        path: &Key,
        what: &str,
        where_: &str,
    ) -> Result<DynSize> {
        /// The reference a DynamicValue makes.
        enum R<'c> {
            /// A ParameterInstanceRef.
            P(&'c x::ParameterInstanceRefType),
            /// An ArgumentInstanceRef.
            A(&'c x::ArgumentInstanceRefType),
        }
        let (r, adj) = match dv {
            DynRef::P(d) => {
                (R::P(&d.parameter_instance_ref), &d.linear_adjustment)
            }
            DynRef::A(d) => (
                match &d.choice {
                    ADV::ArgumentInstanceRef(a) => R::A(a),
                    ADV::ParameterInstanceRef(p) => R::P(p),
                },
                &d.linear_adjustment,
            ),
        };
        let instance = match &r {
            R::P(p) => p.instance.unwrap_or(0),
            R::A(_) => 0,
        };
        let calibrated = match &r {
            R::P(p) => p.use_calibrated_value,
            R::A(a) => a.use_calibrated_value,
        }
        .unwrap_or(true);
        if instance > 0 {
            return unsupported(format!(
                "{where_}: {what} from instance {instance} of a parameter, a \
                 value yet to come"
            ));
        }
        // A negative instance is checked when the size is bound to a
        // value of the packet, where instance-past's readings can be told
        // apart (see criteria::instance_of).
        let slope = adj.as_ref().and_then(|a| a.slope).unwrap_or(1.0);
        let intercept = adj.as_ref().and_then(|a| a.intercept).unwrap_or(0.0);
        if !(slope.is_finite() && intercept.is_finite()) {
            return invalid(format!(
                "{where_}: {what} with a non-finite LinearAdjustment"
            ));
        }
        match r {
            R::P(p) => {
                // XTCE's reference names a parameter (no member of the
                // aggregate the type may be in), and one that names none
                // is an issue.
                let name = p.parameter_ref.trim().to_string();
                let (k, members) = match self.param_ref(&name, path) {
                    Ok(km) => km,
                    // Left for the string size to refuse, naming Yamcs.
                    Err(_) if name == YAMCS_IGNORE => {
                        return Ok(DynSize {
                            name,
                            ..DynSize::default()
                        });
                    }
                    Err(e) => return Err(e),
                };
                Ok(DynSize {
                    key: Some(qname(&k)),
                    name,
                    members,
                    slope,
                    intercept,
                    instance,
                    calibrated,
                    ..DynSize::default()
                })
            }
            R::A(a) => {
                let name = a.argument_ref.trim().to_string();
                let (base, members) = member_path(&name)?;
                Ok(DynSize {
                    arg: Some(base),
                    name,
                    members,
                    slope,
                    intercept,
                    calibrated,
                    ..DynSize::default()
                })
            }
        }
    }

    /// Compiles a data encoding.
    ///
    /// # Arguments
    ///
    /// * `e`      - The XTCE encoding.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The encoding and its calibrator.
    ///
    /// # Errors
    ///
    /// Unsupported, if the encoding uses something not supported.
    pub(crate) fn encoding(
        &mut self,
        e: EncRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<(Encoding, Option<Calibrator>)> {
        let (mut enc, cal) = self.encoding_inner(e, path, where_)?;
        let lsb = e.bit_order()
            == Some(x::BitOrderType::LeastSignificantBitFirst)
            && self.resolve.departs("bit-order").is_none();
        // Whether a string's size tag of more than a byte has its bytes
        // least significant first, as size-tag-byte-order reads its
        // byteOrder (undefined 4).
        let tag_le = match &enc {
            Encoding::String(s) => self.size_tag_le(e, s, lsb, where_)?,
            _ => false,
        };
        if let (Encoding::String(s), false, true) = (&mut enc, lsb, tag_le) {
            s.tag_little = true;
        }
        if lsb {
            let bytes = match &enc {
                Encoding::String(_) => Some("a string encoding"),
                Encoding::Binary(_) => Some("a binary encoding"),
                _ => None,
            };
            if let Some(kind) = bytes {
                if self.resolve.is("string-bit-order", "reject") {
                    // XTCE describes bitOrder only for numbers (undefined
                    // 4).
                    return rejected(
                        "string-bit-order",
                        where_,
                        &format!(
                            "{kind} with bitOrder leastSignificantBitFirst, \
                             but XTCE describes bitOrder only for numbers, \
                             and doesn't say what it means for a string's \
                             or binary data's bytes (undefined 4)"
                        ),
                    );
                }
            }
            // Each byte is a group of 8 bits read in that order.
            match &mut enc {
                Encoding::String(s) => {
                    s.lsb = true;
                    if let Some(tag) = s.size_tag_bits.filter(|t| *t > 8) {
                        // The size tag is an integer in the string's bit
                        // order, its bytes most significant first:
                        // bit-order-scope reads it (ambiguous 2), or, not
                        // whole bytes, partial-bit-order (undefined 3).
                        let partial = tag % 8 != 0;
                        if !partial {
                            let what = format!("{where_}'s size tag");
                            let declared =
                                if tag_le { Order::Le } else { Order::Be };
                            let (_, order) = bit_order_scope(
                                true,
                                tag,
                                declared,
                                &self.resolve,
                                &what,
                            )?;
                            s.tag_little = order == Order::Le;
                        } else {
                            match self.resolve.get("partial-bit-order") {
                                "whole-value" => s.tag_little = true,
                                "octet-groups" => s.tag_little = tag_le,
                                _ => {
                                    return crate::resolve::rejected(
                                        "partial-bit-order",
                                        where_,
                                        &format!(
                                            "a {tag}-bit size tag with \
                                             bitOrder \
                                             leastSignificantBitFirst, \
                                             more than a byte but not \
                                             whole bytes, which XTCE gives \
                                             no layout for (undefined 3)"
                                        ),
                                    );
                                }
                            }
                        }
                        // Such a tag is read as an integer of up to 128
                        // bits, unless it is whole bytes, each its own.
                        if (partial || s.tag_little) && tag > 128 {
                            return unsupported(format!(
                                "{where_}: a {tag}-bit size tag with \
                                 bitOrder leastSignificantBitFirst, not \
                                 whole bytes or read as one value \
                                 (\x02--resolve-open bit-order-scope:\
                                 whole-value); tcs-xtce reads such a tag in \
                                 at most 128 bits, a limitation of its own \
                                 (see Limitations in the manual): make it \
                                 128 bits or fewer"
                            ));
                        }
                    }
                }
                Encoding::Binary(b) => {
                    b.lsb = true;
                    if b.partial() && b.bits > 8 {
                        // Not even partial-bit-order's readings, which are of
                        // integers, say which of its bits come first.
                        return crate::resolve::rejected(
                            "partial-bit-order-binary",
                            where_,
                            &format!(
                                "binary data of {} bits, more than a \
                                 byte but not whole bytes, with bitOrder \
                                 leastSignificantBitFirst, which XTCE gives \
                                 no layout for (undefined 3), whatever \
                                 partial-bit-order says: make it whole \
                                 bytes, or mostSignificantBitFirst",
                                b.bits
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
        Ok((enc, cal))
    }

    /// Says whether a string's size tag of more than a byte has its bytes
    /// least significant first, as `--resolve-open size-tag-byte-order`
    /// reads the string encoding's byteOrder, which XTCE doesn't say
    /// applies to the tag (undefined 4): under `most-significant-first`
    /// it never does, and under `as-declared`, where byteOrder is
    /// leastSignificantByteFirst.
    ///
    /// # Arguments
    ///
    /// * `e`      - The XTCE string encoding.
    /// * `s`      - The string encoding, compiled.
    /// * `lsb`    - Whether its bits are least significant first.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// Whether it does.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject` for a tag with leastSignificantByteFirst,
    /// and under `as-declared` for such a tag of more than 128 bits, or
    /// most significant bit first and not whole bytes, which tcs-xtce
    /// doesn't lay out (see Limitations in the manual).
    fn size_tag_le(
        &self,
        e: EncRef<'_>,
        s: &StringEnc,
        lsb: bool,
        where_: &str,
    ) -> Result<bool> {
        let Some(tag) = s.size_tag_bits.filter(|t| *t > 8) else {
            return Ok(false);
        };
        if e.byte_order().map(str::trim) != Some("leastSignificantByteFirst") {
            return Ok(false);
        }
        match self.resolve.get("size-tag-byte-order") {
            "most-significant-first" => Ok(false),
            "as-declared" if tag > 128 => unsupported(format!(
                "{where_}: a {tag}-bit size tag laid out least significant \
                 byte first, under \x02--resolve-open \
                 size-tag-byte-order:as-declared; tcs-xtce reads such a \
                 tag in at most 128 bits, a limitation of its own (see \
                 Limitations in the manual): make it 128 bits or fewer"
            )),
            "as-declared" if !lsb && tag % 8 != 0 => unsupported(format!(
                "{where_}: a {tag}-bit size tag, more than a byte but not \
                 whole bytes, laid out least significant byte first, under \
                 \x02--resolve-open size-tag-byte-order:as-declared; tcs-xtce \
                 doesn't yet lay out such a tag, which XTCE gives no layout \
                 for as an integer either (undefined 3), a limitation of its \
                 own (see Limitations in the manual): make the tag whole \
                 bytes"
            )),
            "as-declared" => Ok(true),
            _ => rejected(
                "size-tag-byte-order",
                where_,
                &format!(
                    "a string with byteOrder leastSignificantByteFirst and a \
                     {tag}-bit size tag, and XTCE doesn't say whether a \
                     string's byteOrder lays out its size tag, which is \
                     then least significant byte first, or only its \
                     characters, the tag being most significant byte first \
                     (undefined 4)"
                ),
            ),
        }
    }

    /// Takes the transform algorithms a type has, its own or inherited,
    /// each as [`Compiler::algorithm`] takes a definition. Types are
    /// copied as they inherit, so each is the definition of the type, up
    /// the chain of base types, whose own XML writes it.
    ///
    /// # Arguments
    ///
    /// * `key`    - The type's key.
    /// * `table`  - Its table.
    /// * `where_` - What the type is, for messages.
    ///
    /// # Returns
    ///
    /// The names of its from-binary and to-binary algorithms' functions,
    /// or `None` if it has neither; and their InputSets, which each value
    /// of the type binds.
    ///
    /// # Errors
    ///
    /// As [`Compiler::algorithm`].
    #[allow(clippy::type_complexity)] // the pair BinEnc::transform holds
    fn transform_definitions(
        &mut self,
        key: &Key,
        table: TypeTable,
        where_: &str,
    ) -> Result<(
        Option<(Option<String>, Option<String>)>,
        (Option<InputSetDef>, Option<InputSetDef>),
    )> {
        let mut names = [None, None];
        let mut sets = [None, None];
        for (to, (slot, set)) in [false, true]
            .into_iter()
            .zip(names.iter_mut().zip(sets.iter_mut()))
        {
            let mut k = key.clone();
            let mut seen: Vec<Key> = Vec::new();
            // The first type, up the chain of base types, whose own XML
            // has the transform: its name, external algorithms, key and
            // SpaceSystem.
            let found = loop {
                if seen.contains(&k) {
                    break None;
                }
                let Some((path, t)) = self.types(table).get(&k) else {
                    break None;
                };
                if let Some((name, ext, given)) = own_transform(t, to) {
                    break Some((name, ext, k, path.clone(), given));
                }
                let Some(bt) = t.base_type().filter(|b| !b.is_empty()) else {
                    break None;
                };
                let Ok(b) = self.resolve_type(bt, path, table, "base type")
                else {
                    break None;
                };
                seen.push(k);
                k = b;
            };
            if let Some((name, ext, origin, path, given)) = found {
                *set = given.map(|set| InputSetDef {
                    path: path.clone(),
                    set,
                });
                let side = if to { "to" } else { "from" };
                let time = self
                    .types(table)
                    .get(&origin)
                    .is_some_and(|(_, t)| t.data_encoding().is_none());
                let kind = match (time, to) {
                    (false, false) => "binary_from",
                    (false, true) => "binary_to",
                    (true, false) => "time_from",
                    (true, true) => "time_to",
                };
                *slot = Some(self.algorithm(AlgorithmDef {
                    kind,
                    name: &name,
                    path: &path,
                    def: format!("type {} {side}", qname(&origin)),
                    external: ext.as_ref(),
                    where_,
                })?);
            }
        }
        let [fa, ta] = names;
        let [fs, ts] = sets;
        Ok(((fa.is_some() || ta.is_some()).then_some((fa, ta)), (fs, ts)))
    }

    /// Compiles a data encoding, without the bit order of strings and
    /// binary data.
    ///
    /// # Arguments
    ///
    /// * `e`      - The XTCE encoding.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The encoding and its calibrator.
    ///
    /// # Errors
    ///
    /// Unsupported, if the encoding uses something not supported or its
    /// sizes are invalid.
    fn encoding_inner(
        &mut self,
        e: EncRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<(Encoding, Option<Calibrator>)> {
        if let Some(edc) = e.edc() {
            // XTCE 1.3 deprecates it here. Where a parity's bits are XTCE's
            // documents contradict (contradictory 14); where a CRC's,
            // checksum's or XOR's value goes and what it covers, nothing
            // says (undefined 63).
            let parity = edc
                .items
                .iter()
                .any(|i| matches!(i, x::ErrorDetectCorrectChoice::Parity(_)));
            let (tag, why) = if parity {
                (
                    "encoding-parity",
                    "a Parity, whose bits XTCE's documents number \
                     differently, and which XTCE 1.3 deprecates here \
                     (contradictory 14)",
                )
            } else {
                (
                    "encoding-check",
                    "a CRC, checksum or XOR, for which XTCE gives no place \
                     for the value nor what it covers, and which XTCE 1.3 \
                     deprecates here (undefined 63)",
                )
            };
            return crate::resolve::rejected(
                tag,
                where_,
                &format!(
                    "ErrorDetectCorrect in a data encoding, with {why}; give \
                 it in the container's BinaryEncoding instead, as XTCE \
                 1.3 says"
                ),
            );
        }
        match e {
            EncRef::Int(ie) => {
                let bits = ie.size_in_bits.unwrap_or(8);
                let kind =
                    ie.encoding.map(|k| k.as_str()).unwrap_or("unsigned");
                if bits < 1 {
                    return invalid(format!("{where_}: {bits}-bit integers"));
                }
                if bits > MAX_INT_BITS {
                    return unsupported(format!(
                        "{where_}: an integer encoding of {bits} bits; \
                         tcs-xtce holds integers of at most {MAX_INT_BITS} \
                         bits, a limitation of its own (see Limitations in \
                         the manual): make it {MAX_INT_BITS} bits or fewer"
                    ));
                }
                if matches!(kind, "BCD" | "packedBCD") {
                    // XTCE names BCD and packedBCD without a layout
                    // (undefined 11): bcd-size:nibbles reads a digit in
                    // each 4 bits for packedBCD and one in each byte for
                    // BCD, but nothing gives a digit a place in a size
                    // that isn't whole 4-bit groups.
                    if bits % 4 != 0 {
                        return crate::resolve::rejected(
                            "bcd-bits",
                            where_,
                            &format!(
                                "{kind} in {bits} bits, which aren't whole \
                                 4-bit groups, so XTCE gives no digit a \
                                 place in {} of its bits (undefined 11); \
                                 make it a multiple of 8 bits, or of 4 with \
                                 \x01--resolve-open bcd-size:nibbles",
                                bits % 4
                            ),
                        );
                    }
                    if self.resolve.is("bcd-size", "reject") {
                        return crate::resolve::rejected(
                            "bcd-size",
                            where_,
                            &format!(
                                "{kind} in {bits} bits, which XTCE names \
                                 without saying how its digits are laid \
                                 out: in 8 bits, two 4-bit digits of \
                                 packedBCD, or one BCD digit in the low 4 \
                                 bits (undefined 11)"
                            ),
                        );
                    }
                    // tcs-xtce 0 read whole bytes as nibbles does, and
                    // refused any other size, as its pin still does.
                    if bits % 8 != 0
                        && self.resolve.pinned("bcd-size") == Some(0)
                    {
                        return crate::resolve::rejected_as(
                            "bcd-size",
                            where_,
                            &format!(
                                "{kind} in {bits} bits, not whole bytes, \
                                 which XTCE gives no layout for \
                                 (undefined 11)"
                            ),
                            true,
                        );
                    }
                }
                // Nothing says what a 1-bit signed value is (undefined
                // 21): in two's complement it is 0 or -1; by each
                // encoding's own arithmetic, a sign-magnitude or ones'
                // complement one is 0 either way (+0 and -0).
                let one_bit = if kind == "twosComplement" {
                    !self.resolve.is("signed-one-bit", "reject")
                } else {
                    self.resolve.is("signed-one-bit", "arithmetic")
                };
                if matches!(
                    kind,
                    "twosComplement" | "signMagnitude" | "onesComplement"
                ) && bits < 2
                    && !one_bit
                {
                    let how = if kind == "twosComplement" {
                        "give \x01--resolve-open signed-one-bit:twos or \
                         signed-one-bit:arithmetic to hold 0 and -1"
                    } else {
                        "give \x01--resolve-open signed-one-bit:arithmetic to \
                         hold 0, as both of its bit patterns are (+0 and -0)"
                    };
                    let what = format!(
                        "a 1-bit {kind} integer, which XTCE doesn't define \
                         (undefined 21): make it 2 bits or more, or {how}"
                    );
                    if self.resolve.is("signed-one-bit", "reject") {
                        return crate::resolve::rejected(
                            "signed-one-bit",
                            where_,
                            &what,
                        );
                    }
                    return unsupported(format!("{where_}: {what}"));
                }
                let (lsb, order) = byte_order(e, bits, &self.resolve, where_)?;
                let cal = self.calibrator(
                    ie.default_calibrator.as_ref(),
                    ie.context_calibrator_list.as_ref(),
                    path,
                    where_,
                )?;
                if let Some(c) = &cal {
                    self.reject_open_operators_cal(
                        c,
                        raw_sign(Some(e)),
                        where_,
                    )?;
                }
                Ok((
                    Encoding::Int(IntEnc {
                        bits,
                        encoding: kind.into(),
                        order,
                        lsb,
                    }),
                    cal,
                ))
            }
            EncRef::Float(fe) => {
                let named =
                    fe.encoding.map(|k| k.as_str()).unwrap_or("IEEE754_1985");
                let kind = if named == "IEEE754_1985" {
                    "IEEE754"
                } else {
                    named
                };
                let bits: i64 = fe
                    .size_in_bits
                    .map(|s| s.as_str().parse().expect("a size"))
                    .unwrap_or(32);
                let sizes: &[i64] = match kind {
                    "IEEE754" => &[16, 32, 64, 80, 128],
                    "MILSTD_1750A" => &[32, 48],
                    "DEC" => &[32, 64],
                    "IBM" => &[32, 64, 128],
                    _ => &[16, 32, 40],
                };
                // The Element Description (4.3.2.2.5.7.1) lists every size
                // for every format, and the schema's per-size notes differ
                // (contradictory 6); a format's size that no document lays
                // out, such as a 16-bit MILSTD_1750A, has no reading.
                if !sizes.contains(&bits) {
                    let has: Vec<String> =
                        sizes.iter().map(|s| s.to_string()).collect();
                    return crate::resolve::rejected(
                        "float-format-size",
                        where_,
                        &format!(
                            "{named} has no {bits}-bit format that \
                             XTCE's documents lay out (contradictory 6), so \
                             tcs-xtce can't read one: give one of its sizes \
                             tcs-xtce lays out ({})",
                            has.join(", ")
                        ),
                    );
                }
                if !schema_float_size(named, bits)
                    && self.resolve.is("float-size", "reject")
                {
                    return crate::resolve::rejected(
                        "float-size",
                        where_,
                        &format!(
                            "a {bits}-bit {named} float, a size the XTCE \
                         1.3 schema says is only valid for other \
                         formats, though the Green Book lists every \
                         size for every format (contradictory 6)"
                        ),
                    );
                }
                let (lsb, order) = byte_order(e, bits, &self.resolve, where_)?;
                let cal = self.calibrator(
                    fe.default_calibrator.as_ref(),
                    fe.context_calibrator_list.as_ref(),
                    path,
                    where_,
                )?;
                if let Some(c) = &cal {
                    self.reject_open_operators_cal(
                        c,
                        raw_sign(Some(e)),
                        where_,
                    )?;
                }
                Ok((
                    Encoding::Float(FloatEnc {
                        bits,
                        fmt: kind.into(),
                        order,
                        lsb,
                    }),
                    cal,
                ))
            }
            EncRef::Str(_) | EncRef::ArgStr(_) => Ok((
                Encoding::String(self.string_encoding(e, path, where_)?),
                None,
            )),
            EncRef::Bin(_) | EncRef::ArgBin(_) => {
                // Binary data is bytes, which have no byte order.
                let mut enc = self.binary_encoding(e, path, where_)?;
                enc.transform = transform_names(e);
                Ok((Encoding::Binary(enc), None))
            }
        }
    }

    /// Works out a string encoding's character set, as the runtimes name
    /// it, from XTCE's and the encoding's byte order. A string is bytes, so
    /// byte order matters only to the code units of UTF-16 and UTF-32.
    ///
    /// # Arguments
    ///
    /// * `cs`     - The XTCE character set, such as `UTF-16LE`.
    /// * `bo`     - The encoding's byteOrder, or "".
    /// * `where_` - What it belongs to, for messages.
    ///
    /// # Returns
    ///
    /// The character set: XTCE's, or for UTF-16 and UTF-32 without a byte
    /// order of their own and a little-endian byteOrder, `UTF-16/LE` and
    /// `UTF-32/LE` (little endian after the byte order mark), unless
    /// `--resolve-open utf-byte-order:always-big-endian` writes them big
    /// endian; or, as `--match-implementation utf-byte-order` copies,
    /// `UTF-16/J` (as Java reads and writes `UTF-16`) or `UTF-16BE` and the
    /// like (with no mark).
    ///
    /// # Errors
    ///
    /// Unsupported, if the character set's byte order contradicts
    /// byteOrder, or its default, mostSignificantByteFirst, where it is
    /// absent, with `--resolve-open charset-byte-order:reject`.
    fn charset(&mut self, cs: &str, bo: &str, where_: &str) -> Result<String> {
        // Without a byteOrder, an encoding has the schema's default,
        // mostSignificantByteFirst (XTCE 1.2 and 1.3), which UTF-16LE and
        // UTF-32LE contradict too (contradictory 1).
        let written = !bo.is_empty();
        let order = if written {
            bo
        } else {
            "mostSignificantByteFirst"
        };
        let le = order == "leastSignificantByteFirst";
        if (cs.ends_with("LE") && order == "mostSignificantByteFirst")
            || (cs.ends_with("BE") && le)
        {
            let given = if written {
                format!("byteOrder {bo}")
            } else {
                "no byteOrder, whose schema default is \
                 mostSignificantByteFirst"
                    .to_string()
            };
            // The Green Book (CCSDS 660.1-G-2): such a conflict "should
            // elicit at least a warning".
            let byte_order_wins = match self.resolve.get("charset-byte-order") {
                "reject" => {
                    return crate::resolve::rejected(
                        "charset-byte-order",
                        where_,
                        &format!(
                            "encoding {cs} with {given}, whose byte orders \
                             contradict each other, and XTCE doesn't say \
                             which wins (contradictory 1)"
                        ),
                    );
                }
                "attribute-wins" => true,
                "written-wins" => written,
                _ => false,
            };
            if byte_order_wins {
                let which = if written { "the" } else { "the default" };
                self.warn(format!(
                    "{where_}: encoding {cs} with {given}: {which} \
                     byteOrder is used"
                ));
                let base = &cs[..cs.len() - 2];
                return Ok(format!("{base}{}", if le { "LE" } else { "BE" }));
            }
            // tcs-xtce 0 gave no warning where byteOrder is absent, and
            // its pin gives none still.
            let pinned = self.resolve.pinned("charset-byte-order") == Some(0);
            if written || !pinned {
                self.warn(format!(
                    "{where_}: encoding {cs} with {given}: {cs}'s own byte \
                     order is used"
                ));
            }
            return Ok(cs.to_string());
        }
        if cs != "UTF-16" && cs != "UTF-32" {
            return Ok(cs.to_string());
        }
        // `--match-implementation utf-byte-order` copies Java's UTF-16
        // and UTF-32 (Yamcs's), or no mark at all (space_packet_parser's).
        match self.resolve.departs("utf-byte-order") {
            Some("java") => return Ok(format!("{cs}/J")),
            Some(_) => {
                return Ok(format!("{cs}{}", if le { "LE" } else { "BE" }))
            }
            None => {}
        }
        // Which of byteOrder and the mark wins is open (contradictory 1):
        // `--resolve-open utf-byte-order:always-big-endian` writes big endian
        // after the mark, as Java does UTF-16, whatever byteOrder says.
        // Big endian, both write it so; decoding follows the mark either
        // way.
        if le && self.resolve.is("utf-byte-order", "reject") {
            return rejected(
                "utf-byte-order",
                where_,
                &format!(
                    "encoding {cs} with byteOrder {bo} is written in that \
                 order by one reading and big endian by another, each \
                 after a byte order mark that says so (contradictory 1)"
                ),
            );
        }
        Ok(
            if le && self.resolve.is("utf-byte-order", "follow-byte-order") {
                format!("{cs}/LE")
            } else {
                cs.to_string()
            },
        )
    }

    /// Compiles a StringDataEncoding.
    ///
    /// # Arguments
    ///
    /// * `e`      - The XTCE encoding, a parameter's or an argument's.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The StringEnc.
    ///
    /// # Errors
    ///
    /// Unsupported, if its sizes, size tag or terminator are invalid.
    fn string_encoding(
        &mut self,
        e: EncRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<StringEnc> {
        let (enc, byte_order) = match e {
            EncRef::Str(s) => (s.encoding, s.byte_order.as_deref()),
            EncRef::ArgStr(s) => (s.encoding, s.byte_order.as_deref()),
            _ => unreachable!("a string encoding"),
        };
        let cs = self.charset(
            enc.map(|c| c.as_str()).unwrap_or("UTF-8"),
            byte_order.unwrap_or("").trim(),
            where_,
        )?;
        let unit = code_unit(&cs) as i64;
        let fixed = match e {
            EncRef::Str(s) => match &s.choice {
                SC::SizeInBits(f) => Some(f),
                _ => None,
            },
            EncRef::ArgStr(s) => match &s.choice {
                ASC::SizeInBits(f) => Some(f),
                _ => None,
            },
            _ => None,
        };
        // What a size tag counts (undefined 12); bytes where there is none.
        let tag_unit = match self.resolve.get("size-tag-unit") {
            "bits" => TagUnit::Bits,
            "characters" => TagUnit::Characters,
            _ => TagUnit::Bytes,
        };
        let new =
            |fixed_bits, max_bits, terminator, size_tag_bits, dyn_| StringEnc {
                fixed_bits,
                max_bits,
                terminator,
                size_tag_bits,
                dyn_,
                charset: cs.clone(),
                lsb: false,
                tag_little: false,
                tag_unit: if size_tag_bits.is_some() {
                    tag_unit
                } else {
                    TagUnit::Bytes
                },
                must_fill: false,
                always_terminated: false,
            };
        // Under string-size-includes:counted-apart the sizes count the
        // characters alone, the size tag and the terminator taking bits of
        // their own beyond them (undefined 12).
        let apart = self.resolve.is("string-size-includes", "counted-apart");
        if let Some(f) = fixed {
            let bits = size(f.fixed.fixed_value, "string", where_)?;
            if bits % (8 * unit) != 0 {
                return invalid(format!(
                    "{where_}: string size {bits} is not whole {cs} code units"
                ));
            }
            let refuse = self.resolve.is("string-sizes", "reject");
            if refuse
                && f.leading_size.is_some()
                && f.termination_char.is_some()
            {
                // The schema lets the size tag win; the Element
                // Description calls the two together an error
                // (contradictory 7).
                return crate::resolve::rejected(
                    "string-sizes",
                    where_,
                    "a fixed string has both a LeadingSize and a \
                     TerminationChar, which the XTCE Element Description \
                     (4.3.2.2.5.5.6) calls an error and the schema lets the \
                     size tag win (contradictory 7); give only one",
                );
            }
            let sized = format!("a fixed size of {bits} bits");
            let ends = if f.leading_size.is_some() {
                Some("LeadingSize")
            } else {
                f.termination_char.as_ref().map(|_| "TerminationChar")
            };
            self.string_sizes_count(&cs, &sized, ends, where_)?;
            if let Some(ls) = &f.leading_size {
                let tag = ls
                    .size_in_bits_of_size_tag
                    .filter(|t| *t != 0)
                    .unwrap_or(16);
                let tag =
                    size_tag(tag, if apart { tag } else { bits }, where_)?;
                let whole = if apart { bits + tag } else { bits };
                return Ok(new(Some(whole), whole, None, Some(tag), None));
            }
            // Without a TerminationChar the string is the whole field, as
            // the Element Description says (4.3.2.2.5.5.4), or ends at a
            // zero byte, as the schema's default TerminationChar, 00,
            // would (contradictory 73).
            let Some(tc) = f.termination_char.as_deref() else {
                return match self.resolve.get("string-fixed-padding") {
                    "keep-padding" => Ok(StringEnc {
                        must_fill: true,
                        ..new(Some(bits), bits, None, None, None)
                    }),
                    "strip-nul" => {
                        // In UTF-16 and UTF-32 the NUL the schema's
                        // one-byte default stands for may be a zero byte
                        // or a whole zero character (ambiguous 108).
                        if code_unit(&cs) > 1
                            && !self.resolve.is("nul-width", "whole-character")
                        {
                            return rejected(
                                "nul-width",
                                where_,
                                &format!(
                                    "a fixed-size {cs} string ends at its \
                                     first NUL character under \
                                     string-fixed-padding:strip-nul, and \
                                     XTCE's NUL is the one byte 00, which in \
                                     {cs} may be a single zero byte or a \
                                     whole zero character of {} bytes \
                                     (ambiguous 108)",
                                    code_unit(&cs)
                                ),
                            );
                        }
                        let t = term(None, &cs, where_)?;
                        Ok(new(Some(bits), bits, Some(t), None, None))
                    }
                    _ => rejected(
                        "string-fixed-padding",
                        where_,
                        "a fixed-size string has neither a TerminationChar \
                         nor a LeadingSize, so one reading makes it its \
                         whole field, zero bytes too, and another ends it at \
                         its first NUL character (contradictory 73)",
                    ),
                };
            };
            let t = term(Some(tc), &cs, where_)?;
            if apart {
                let whole = bits + 8 * t.len() as i64;
                return Ok(StringEnc {
                    always_terminated: true,
                    ..new(Some(whole), whole, Some(t), None, None)
                });
            }
            return Ok(new(Some(bits), bits, Some(t), None, None));
        }
        // A Variable size.
        let (max_size, dyn_choice, leading, term_char): (
            i64,
            Option<StrSize<'_>>,
            Option<&x::LeadingSizeType>,
            Option<&str>,
        ) = match e {
            EncRef::Str(s) => match &s.choice {
                SC::Variable(v) => (
                    v.max_size_in_bits,
                    v.choice1.as_ref().map(|c| match c {
                        V1::DynamicValue(d) => StrSize::Dyn(DynRef::P(d)),
                        V1::DiscreteLookupList(l) => {
                            StrSize::Lookup(LookupList::Param(Elem {
                                value: l.clone(),
                                class: "DiscreteLookupListType",
                            }))
                        }
                    }),
                    match &v.choice2 {
                        V2::LeadingSize(l) => Some(l),
                        _ => None,
                    },
                    match &v.choice2 {
                        V2::TerminationChar(t) => Some(t.as_str()),
                        _ => None,
                    },
                ),
                _ => unreachable!("a Variable size"),
            },
            EncRef::ArgStr(s) => match &s.choice {
                ASC::Variable(v) => (
                    v.max_size_in_bits,
                    v.choice1.as_ref().map(|c| match c {
                        AV1::DynamicValue(d) => StrSize::Dyn(DynRef::A(d)),
                        AV1::DiscreteLookupList(l) => {
                            StrSize::Lookup(LookupList::Arg(Elem {
                                value: l.clone(),
                                class: "ArgumentDiscreteLookupListType",
                            }))
                        }
                    }),
                    match &v.choice2 {
                        AV2::LeadingSize(l) => Some(l),
                        _ => None,
                    },
                    match &v.choice2 {
                        AV2::TerminationChar(t) => Some(t.as_str()),
                        _ => None,
                    },
                ),
                _ => unreachable!("a Variable size"),
            },
            _ => unreachable!("a string encoding"),
        };
        if dyn_choice.is_some() && self.resolve.is("string-sizes", "reject") {
            // The schema lets a DynamicValue or lookup bound a tagged or
            // terminated string; the Element Description calls more than
            // one size an error (contradictory 7).
            let other = if leading.is_some() {
                "LeadingSize"
            } else {
                "TerminationChar"
            };
            return crate::resolve::rejected(
                "string-sizes",
                where_,
                &format!(
                    "a Variable string has both a size from a DynamicValue \
                 or DiscreteLookupList and a {other}, which the XTCE \
                 Element Description (4.3.2.2.5.5.7) calls an error and \
                 the schema lets the {other} end the string within the \
                 allocation that the value gives (contradictory 7); give \
                 only one"
                ),
            );
        }
        let mut dyn_ = match dyn_choice {
            None => None,
            Some(StrSize::Dyn(d)) => {
                let d = self.dyn_size(d, path, "string size", where_)?;
                if d.name == YAMCS_IGNORE
                    && d.key.is_none()
                    && d.table.is_none()
                {
                    // Yamcs reads it as no size at all.
                    return unsupported(format!(
                        "{where_}: a string size from {YAMCS_IGNORE}, which \
                         names no parameter, {YAMCS_EXTENSION}; leave the \
                         DynamicValue out"
                    ));
                }
                Some(d)
            }
            Some(StrSize::Lookup(l)) => Some(lookup_size(path, l)),
        };
        if let Some(d) = &mut dyn_ {
            d.unit = 8;
        }
        let mx = size(max_size, "string", where_)?;
        let sized = match &dyn_ {
            Some(_) => format!(
                "a maxSizeInBits of {mx} and a size from a DynamicValue or \
                 DiscreteLookupList"
            ),
            None => format!("a maxSizeInBits of {mx}"),
        };
        let ends = if leading.is_some() {
            "LeadingSize"
        } else {
            "TerminationChar"
        };
        self.string_sizes_count(&cs, &sized, Some(ends), where_)?;
        if apart && dyn_.is_some() {
            // The size is the entry's whole allocation, which leaves no
            // room outside it for what counted-apart puts there.
            let what = if leading.is_some() {
                "size tag"
            } else {
                "terminator"
            };
            return unsupported(format!(
                "{where_}: a Variable string whose size a DynamicValue or \
                 DiscreteLookupList gives, ended by a {ends}, under \
                 \x02--resolve-open string-size-includes:counted-apart; \
                 that value gives the entry's whole allocation in bits, as \
                 the XTCE 1.3 schema's VariableStringType says, while \
                 counted-apart puts the {what} outside the size, so the two \
                 conflict and no reading fits both: give \x01--resolve-open \
                 string-size-includes:counted-in, the reading that agrees \
                 with an allocation"
            ));
        }
        if let Some(ls) = leading {
            let tag = ls
                .size_in_bits_of_size_tag
                .filter(|t| *t != 0)
                .unwrap_or(16);
            let tag = size_tag(tag, if apart { tag } else { mx }, where_)?;
            if !apart {
                return Ok(new(None, mx, None, Some(tag), dyn_));
            }
            return Ok(new(None, mx + tag, None, Some(tag), None));
        }
        let t = term(term_char, &cs, where_)?;
        if !apart {
            // Under missing-terminator:runtime-error the terminator must
            // lie within a size a DynamicValue or DiscreteLookupList
            // gives, so the string never fills it (undefined 102); with
            // maxSizeInBits alone, reading stops at the bound anyway.
            let within = dyn_.is_some()
                && self.resolve.is("missing-terminator", "runtime-error");
            return Ok(StringEnc {
                always_terminated: within,
                ..new(None, mx, Some(t), None, dyn_)
            });
        }
        let bits = 8 * t.len() as i64;
        Ok(StringEnc {
            always_terminated: true,
            ..new(None, mx + bits, Some(t), None, None)
        })
    }

    /// Refuses a string whose sizes the readings of undefined 12 take
    /// differently, as `--resolve-open size-tag-unit:reject` and
    /// `string-size-includes:reject` ask: a size tag in a character set
    /// whose characters may take more than one byte, which may count bytes
    /// or characters; and a size given with a size tag or terminator,
    /// which may count them or not.
    ///
    /// # Arguments
    ///
    /// * `cs`     - The string's character set.
    /// * `sized`  - Its sizes, for the message: "a fixed size of 32 bits".
    /// * `ends`   - What ends it, `LeadingSize` or `TerminationChar`, or
    ///              None for a string that fills its fixed size.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if one of the two refuses it.
    fn string_sizes_count(
        &self,
        cs: &str,
        sized: &str,
        ends: Option<&str>,
        where_: &str,
    ) -> Result<()> {
        // A tag counting bytes and one counting bits differ in every
        // character set, US-ASCII's too.
        let base = cs.split('/').next().unwrap_or(cs);
        if ends == Some("LeadingSize")
            && self.resolve.is("size-tag-unit", "reject")
        {
            return rejected(
                "size-tag-unit",
                where_,
                &format!(
                    "a LeadingSize string of {base}, and XTCE doesn't say \
                     whether its size tag counts the string's bytes, its \
                     bits or its characters (undefined 12)"
                ),
            );
        }
        if let (Some(e), true) =
            (ends, self.resolve.is("string-size-includes", "reject"))
        {
            let what = if e == "LeadingSize" {
                "size tag"
            } else {
                "terminator"
            };
            return rejected(
                "string-size-includes",
                where_,
                &format!(
                    "a string with {sized} and a {e}, and XTCE doesn't say \
                     whether a string's size counts its {what} too \
                     (undefined 12)"
                ),
            );
        }
        Ok(())
    }

    /// Compiles the encoding of binary data with transform algorithms,
    /// which make bytes of it, or with `time`, a time in seconds.
    ///
    /// # Arguments
    ///
    /// * `e`      - The binary encoding, with the names of its algorithms.
    /// * `time`   - Whether the algorithms give a time in seconds.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The XformEnc, with the hooks for its algorithms.
    ///
    /// # Errors
    ///
    /// Unsupported, if its bits are least significant first, or aren't
    /// whole bytes.
    pub(crate) fn xform(
        &mut self,
        e: &BinaryEnc,
        time: bool,
        where_: &str,
    ) -> Result<XformEnc> {
        if e.lsb {
            return crate::resolve::rejected(
                "transform-bit-order",
                where_,
                "transformed binary data with bitOrder \
                 leastSignificantBitFirst, but XTCE doesn't say whether a \
                 transform algorithm takes each byte as sent or with its \
                 bits reversed (undefined 30); make the data \
                 mostSignificantBitFirst",
            );
        }
        if e.partial() {
            return crate::resolve::rejected(
                "transform-bits",
                where_,
                &format!(
                    "transformed binary data of {} bits, not whole \
                     bytes, but a transform algorithm works on bytes, and XTCE \
                     doesn't say how it takes bits that don't fill them \
                     (undefined 30); make the size whole bytes",
                    e.bits
                ),
            );
        }
        let (fa, ta) = e.transform.clone().expect("transform algorithms");
        let k = if time { "time" } else { "binary" };
        let decode = fa.map(|n| self.hook(&format!("{k}_from"), &n, 0));
        let encode = ta.map(|n| self.hook(&format!("{k}_to"), &n, 0));
        // Its size on the wire may come from another value: binding it
        // sets the most bytes, `raw`.
        Ok(XformEnc {
            raw: e.bits / 8,
            dyn_: e.dyn_.clone(),
            decode,
            encode,
            cap: MAX_FIELD_BITS / 8,
            time,
            rest: e.rest,
            scale: 1.0,
            offset: 0.0,
            sets: (None, None),
            decode_inputs: Vec::new(),
            encode_inputs: Vec::new(),
        })
    }

    /// Compiles a BinaryDataEncoding.
    ///
    /// # Arguments
    ///
    /// * `e`      - The XTCE encoding.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// Its BinaryEnc: of a fixed size, or of a size another value gives.
    ///
    /// # Errors
    ///
    /// Unsupported, if its size is -1, which XTCE gives no meaning
    /// (undefined 52), unless `negative-size:rest-of-packet` reads it as Yamcs
    /// does, or isn't whole bytes, unless `binary-partial:right-aligned`
    /// reads it (undefined 5); invalid if it is otherwise negative.
    fn binary_encoding(
        &mut self,
        e: EncRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<BinaryEnc> {
        let iv = match e {
            EncRef::Bin(b) => IntValueRef::P(&b.size_in_bits),
            EncRef::ArgBin(b) => IntValueRef::A(&b.size_in_bits),
            _ => unreachable!("a binary encoding"),
        };
        match self.int_value(iv, path, "binary size", where_)? {
            IntValue::Dyn(mut d) => {
                d.unit = 8;
                let mut b = BinaryEnc::new(MAX_FIELD_BITS);
                // Under binary-partial:reject a size that isn't whole
                // bytes fails with BadSize, as that reading refuses such
                // data when the packet is read (the user's decision
                // Q-175-F, 2026-12-27). Otherwise the data is read by its
                // bits, held right-aligned as binary-partial:right-aligned
                // says (undefined 5), and laid out as binary-span says
                // (incomplete 6; the user's decision Q-175-F2,
                // 2026-12-30).
                if !self.resolve.is("binary-partial", "reject") {
                    b.dyn_bits = true;
                    b.dyn_span = i64::from(self.span_mode());
                }
                b.dyn_ = Some(*d);
                Ok(b)
            }
            IntValue::Int(-1)
                if self.resolve.is("negative-size", "rest-of-packet") =>
            {
                // The rest of the packet, or what a decoding algorithm
                // takes of it.
                let mut b = BinaryEnc::new(MAX_FIELD_BITS);
                b.rest = true;
                Ok(b)
            }
            IntValue::Int(-1) => crate::resolve::rejected(
                "negative-size",
                where_,
                "a binary SizeInBits of -1, which XTCE gives no meaning \
                 (undefined 52): give it a size, or give \x01--resolve-open \
                 negative-size:rest-of-packet to read it as Yamcs does, as \
                 the rest of the packet, or what a decoding algorithm takes \
                 of it",
            ),
            IntValue::Int(n) => {
                let bits = size(n, "binary", where_)?;
                if bits % 8 != 0 && self.resolve.is("binary-partial", "reject")
                {
                    return crate::resolve::rejected(
                        "binary-partial",
                        where_,
                        &format!(
                            "binary data of {bits} bits, not whole bytes, \
                             and XTCE doesn't say how bits that don't fill \
                             a byte map to the bytes of its value \
                             (undefined 5)"
                        ),
                    );
                }
                // Otherwise held right-aligned, as binary-partial:
                // right-aligned says (undefined 5). It occupies its bits
                // alone, the next entry following at once, under
                // binary-span:exact-bits, and under reject, which
                // refuses where the readings differ when the packet is
                // laid out; under whole-bytes, the rest of its last byte
                // too (incomplete 6).
                let mut b = BinaryEnc::new(bits);
                if self.resolve.is("binary-span", "whole-bytes") {
                    b.pad = (8 - bits % 8) % 8;
                }
                Ok(b)
            }
        }
    }

    /// Gives how binary data whose size another value gives in bits is
    /// laid out where that size isn't whole bytes, as `--resolve-open
    /// binary-span` says (incomplete 6).
    ///
    /// # Returns
    ///
    /// The runtime's `SPAN_EXACT`, `SPAN_WHOLE` or `SPAN_REJECT`.
    fn span_mode(&self) -> u8 {
        if self.resolve.is("binary-span", "whole-bytes") {
            tcsxtce::packet::SPAN_WHOLE
        } else if self.resolve.is("binary-span", "reject") {
            tcsxtce::packet::SPAN_REJECT
        } else {
            tcsxtce::packet::SPAN_EXACT
        }
    }

    /// Compiles the calibrator of an integer or float encoding: its
    /// default calibrator, and its context calibrators if it has any.
    ///
    /// # Arguments
    ///
    /// * `default` - The DefaultCalibrator.
    /// * `ccl`     - The ContextCalibratorList.
    /// * `path`    - The key of the SpaceSystem it is written in.
    /// * `where_`  - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The default calibrator, a ContextCal if there are context
    /// calibrators, or `None` if there are neither.
    ///
    /// # Errors
    ///
    /// As [`Compiler::one_calibrator`]'s.
    fn calibrator(
        &mut self,
        default: Option<&x::CalibratorType>,
        ccl: Option<&x::ContextCalibratorListType>,
        path: &Key,
        where_: &str,
    ) -> Result<Option<Calibrator>> {
        let default = match default {
            Some(c) => Some(self.one_calibrator(c, path, where_)?),
            None => None,
        };
        let Some(ccl) = ccl.filter(|l| !l.context_calibrator.is_empty()) else {
            return Ok(default);
        };
        let mut cases = Vec::new();
        for cc in &ccl.context_calibrator {
            cases.push(CalCase::Unbound(
                path.clone(),
                Box::new(Elem {
                    value: cc.context_match.clone(),
                    class: "ContextMatchType",
                }),
                self.one_calibrator(&cc.calibrator, path, where_)?,
            ));
        }
        // With no default, a value no context matches is the raw value
        // under context-no-match:raw and refused under runtime-error
        // (undefined 94); reject refuses the encoding once its criteria
        // are bound, unless they always match.
        let no_default = default.is_none();
        let refuse_unmatched =
            no_default && self.resolve.is("context-no-match", "runtime-error");
        Ok(Some(Calibrator::Context(ContextCal {
            cases,
            default: default.map(Box::new),
            bound: false,
            refuse_unmatched,
            no_default,
            held: Vec::new(),
        })))
    }

    /// Says whether a type is a command's, whose calibrator
    /// `--resolve-open command-calibrator` reads (contradictory 57): an
    /// argument type, or a parameter type a CommandMetaData defines, as
    /// the Element Description's text on command calibrators covers
    /// both.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn commanded(&self, key: &Key, table: TypeTable) -> bool {
        match table {
            TypeTable::Arg => true,
            TypeTable::Param => self.command_ptypes.contains(key),
        }
    }

    /// Says whether encoding a type's engineering value refuses to take
    /// it back through the calibrator the document gives it, as
    /// `--resolve-open calibrator-inverse:reject` asks of a telemetry
    /// type's (undefined 158). A command's type, whose calibrator
    /// `command-calibrator` reads, never does.
    ///
    /// # Arguments
    ///
    /// * `key`   - The type's key.
    /// * `table` - The table it is in.
    /// * `cal`   - Its calibrator, as the document gives it, if any.
    ///
    /// # Returns
    ///
    /// Whether it refuses.
    fn refuses_inverse(
        &self,
        key: &Key,
        table: TypeTable,
        cal: Option<&Calibrator>,
    ) -> bool {
        cal.is_some()
            && !self.commanded(key, table)
            && self.resolve.is("calibrator-inverse", "reject")
    }

    /// Reads a command's type's calibrator, an argument type's or a
    /// CommandMetaData parameter type's, as `--resolve-open
    /// command-calibrator` says (contradictory 57): the schema maps the
    /// raw value to the engineering value, so that encoding inverts the
    /// curve (`invert`); the Element Description maps the engineering
    /// value to the raw value, so that encoding evaluates it (`direct`).
    /// A calibrator that is its own inverse is kept as it is, as the two
    /// give it the same values.
    ///
    /// # Arguments
    ///
    /// * `cal`    - The calibrator, if any, as the document writes it.
    /// * `enc`    - The type's encoding.
    /// * `int`    - Whether its engineering value is an integer.
    /// * `time`   - Whether it is a time, whose units, scale and offset
    ///              follow the calibrator.
    /// * `where_` - What it is, for the message.
    ///
    /// # Returns
    ///
    /// The calibrator as read.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, if the readings give it different
    /// values, and under `direct`, for a time's, which tcs-xtce can't
    /// combine with the time's scale and offset.
    fn command_calibrator(
        &self,
        cal: Option<Calibrator>,
        enc: &Encoding,
        int: bool,
        time: bool,
        where_: &str,
    ) -> Result<Option<Calibrator>> {
        let Some(cal) = cal else {
            return Ok(None);
        };
        let how = self.resolve.get("command-calibrator");
        let same = matches!(enc, Encoding::Int(_)) && own_inverse(&cal, int);
        if how == "invert" || same {
            return Ok(Some(cal));
        }
        if how == "reject" {
            return rejected(
                "command-calibrator",
                where_,
                "a command's type, an argument type or a parameter type \
                 in a CommandMetaData, has a calibrator, which the schema \
                 reads from the raw value to the engineering value, so that \
                 encoding inverts it, and the Element Description from the \
                 engineering value to the raw value, so that encoding \
                 evaluates it, which gives other bits unless it is its own \
                 inverse (contradictory 57)",
            );
        }
        if time {
            return unsupported(format!(
                "{where_}: a command's time type with a calibrator, under \
                 \x02--resolve-open command-calibrator:direct: tcs-xtce can't \
                 yet apply a time's units, scale and offset to a calibrator \
                 read from the engineering value to the raw value; give \
                 command-calibrator:invert, or remove the calibrator"
            ));
        }
        Ok(Some(direct_curve(cal)))
    }

    /// Compiles one polynomial, spline or math operation calibrator.
    ///
    /// # Arguments
    ///
    /// * `c`      - The XTCE calibrator.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The Polynomial, Spline or MathOp.
    ///
    /// # Errors
    ///
    /// Invalid, if a spline has fewer than two points, or a math operation
    /// is invalid; Cycle, under `calibrator-this:calibrated`, if a math
    /// operation uses a ThisParameterOperand, the value it computes;
    /// unsupported, under `polynomial-terms:reject`, if two of
    /// a polynomial's terms have one exponent, under
    /// `calibrator-this:reject`, if a math
    /// operation uses a ThisParameterOperand, under `spline-order:reject`,
    /// if a spline's order is above 1 or its points' orders differ, under
    /// `spline-point-order:reject`, if its points aren't in increasing
    /// order of raw value, under `spline-point-order:sort`, if two are at
    /// one raw value, and under `spline-point-order:step` or `step-above`,
    /// if two at one raw value are in a spline that reading doesn't read.
    fn one_calibrator(
        &mut self,
        c: &x::CalibratorType,
        path: &Key,
        where_: &str,
    ) -> Result<Calibrator> {
        match &c.choice {
            x::CalibratorChoice::PolynomialCalibrator(p) => {
                if let Some(t) = p
                    .term
                    .iter()
                    .find(|t| tcsxtce::packet::term_is_elementary(t.exponent))
                {
                    self.reject_elementary(
                        where_,
                        &format!(
                            "PolynomialCalibrator term of exponent {}, \
                             which needs a power,",
                            t.exponent
                        ),
                    )?;
                }
                let terms = p.term.iter().map(|t| (t.coefficient, t.exponent));
                // --match-implementation polynomial-terms:yamcs reads
                // them as override does; --resolve-open can't give the
                // issue another resolution with it.
                let reading = self
                    .resolve
                    .departs("polynomial-terms")
                    .unwrap_or_else(|| self.resolve.get("polynomial-terms"));
                let terms = polynomial_terms(terms.collect(), reading, where_)?;
                Ok(Calibrator::Poly(Polynomial { terms }))
            }
            x::CalibratorChoice::SplineCalibrator(s) => {
                let order = s.order.unwrap_or(1);
                let mut pts: Vec<(f64, f64, i64)> = s
                    .spline_point
                    .iter()
                    .map(|p| (p.raw, p.calibrated, p.order.unwrap_or(order)))
                    .collect();
                if pts.len() < 2 {
                    return invalid(format!(
                        "{where_}: spline with fewer than two points"
                    ));
                }
                // --match-implementation spline-point-order:yamcs reads
                // the points as step-above does.
                let matched = self.resolve.departs("spline-point-order");
                let reading = matched
                    .unwrap_or_else(|| self.resolve.get("spline-point-order"));
                if reading == "reject" {
                    reject_spline_points(&pts, where_)?;
                }
                // Sorted stably, so that of two points at one raw value the
                // later in the document stays the later (undefined 118).
                pts.sort_by(|a, b| {
                    a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)
                });
                let repeated = pts.windows(2).find(|w| w[0].0 == w[1].0);
                if let (Some(w), "sort") = (repeated, reading) {
                    return unsupported(format!(
                        "{where_}: a SplineCalibrator with two SplinePoints \
                         at raw value {}, which \x02--resolve-open \
                         spline-point-order:sort doesn't read, as XTCE \
                         doesn't say which applies there (undefined 118): \
                         change the document, or give \x01--resolve-open \
                         spline-point-order:step, under which the later \
                         point applies from that raw value on",
                        g(w[0].0)
                    ));
                }
                let orders: Vec<i64> = pts.iter().map(|p| p.2).collect();
                if self.resolve.is("spline-order", "reject") {
                    reject_spline_orders(&orders, where_)?;
                }
                let head = &orders[..orders.len() - 1];
                let uniform = head.iter().all(|o| *o == head[0])
                    && (orders[0] == 0 || orders[0] == 1);
                let written = s.extrapolate.unwrap_or(false);
                let (extrapolate, clamp) =
                    self.spline_extrapolate(written, head, where_)?;
                // A raw value outside the points of a spline that doesn't
                // extrapolate is undefined (undefined 96): refused at run
                // time, or the nearer end point's value under
                // spline-outside:clamp.
                let clamp = clamp
                    || (!written && self.resolve.is("spline-outside", "clamp"));
                let above = reading == "step-above";
                if let (Some(w), true) = (repeated, above) {
                    if pts[0].0 == pts[1].0 {
                        return unsupported(step_above_low_end(
                            where_,
                            w[0].0,
                            matched.is_some(),
                        ));
                    }
                }
                if let Some(w) = repeated {
                    if let Err(why) = step_limits(
                        &pts,
                        uniform,
                        extrapolate || clamp,
                        reading,
                    ) {
                        return unsupported(format!(
                            "{where_}: a SplineCalibrator with two \
                             SplinePoints at raw value {}, {why} (undefined \
                             118): change the document",
                            g(w[0].0)
                        ));
                    }
                }
                Ok(Calibrator::Spline(Spline {
                    points: pts.iter().map(|p| (p.0, p.1)).collect(),
                    earlier_at_shared: above && repeated.is_some(),
                    order: orders[0],
                    extrapolate,
                    clamp,
                    orders: if uniform { Vec::new() } else { orders },
                }))
            }
            x::CalibratorChoice::MathOperationCalibrator(m) => {
                let items = calibrator_items(m);
                let this = items.iter().any(|i| matches!(i, MItem::This));
                if this && self.resolve.is("calibrator-this", "calibrated") {
                    return Err(crate::model::Error::Cycle(
                        format!(
                            "{where_}: a loop: a MathOperationCalibrator \
                             uses a ThisParameterOperand, which \
                             \u{2}--resolve-open calibrator-this:calibrated \
                             reads as the calibrated value, and that is the \
                             value the calibrator computes, so it would \
                             depend on itself (ambiguous 5): give \
                             \u{1}--resolve-open calibrator-this:raw to read \
                             the operand as the raw value being calibrated, \
                             or change the document"
                        )
                        .into(),
                    ));
                }
                if this && self.resolve.is("calibrator-this", "reject") {
                    return rejected(
                        "calibrator-this",
                        where_,
                        "a MathOperationCalibrator uses a \
                         ThisParameterOperand, which the schema calls \
                         \"the calibrator's value only\" while saying the \
                         raw value needs a ParameterInstanceRefOperand; \
                         the calibrated value can't be meant, as the \
                         calibrator computes it, so the only reading is the \
                         raw value (ambiguous 5)",
                    );
                }
                Ok(Calibrator::Math(self.math_operation(&items, path, where_)?))
            }
        }
    }

    /// Reads a spline's `extrapolate`, as `--resolve-open
    /// spline-extrapolate` says (incomplete 8): whether a raw value
    /// outside the points extends the end segment's interpolation or takes
    /// the end point's calibrated value. The two agree where the segment
    /// at each end is of order 0, flat, which keeps its point's value.
    ///
    /// # Arguments
    ///
    /// * `extrapolate` - The spline's `extrapolate`.
    /// * `orders`      - The order of the segment from each point but the
    ///                   last.
    /// * `where_`      - What it belongs to, for the message.
    ///
    /// # Returns
    ///
    /// The spline's `extrapolate` and `clamp`.
    ///
    /// # Errors
    ///
    /// Unsupported, under `spline-extrapolate:reject`, if `extrapolate`
    /// is true and a segment at an end isn't flat.
    fn spline_extrapolate(
        &self,
        extrapolate: bool,
        orders: &[i64],
        where_: &str,
    ) -> Result<(bool, bool)> {
        let flat = orders.first() == Some(&0) && orders.last() == Some(&0);
        if !extrapolate || flat {
            return Ok((extrapolate, false));
        }
        match self.resolve.get("spline-extrapolate") {
            "reject" => rejected(
                "spline-extrapolate",
                where_,
                "a SplineCalibrator with extrapolate=\"true\" and a \
                 segment at an end that isn't flat (order 0): XTCE doesn't \
                 say whether a raw value outside its points extends that \
                 segment's line or takes the end point's value, nor \
                 whether values below the first point extrapolate at all \
                 (incomplete 8)",
            ),
            "clamp" => Ok((false, true)),
            _ => Ok((true, false)),
        }
    }

    /// Rejects an elementary function -- a power, a logarithm, a
    /// trigonometric or hyperbolic function -- under `--resolve-open
    /// calibration-precision:reject`, whose generated code builds without
    /// CORE-MATH's C and so cannot compute one; see "Undefined 22" in the
    /// manual.
    ///
    /// # Arguments
    ///
    /// * `where_` - What it belongs to, for the message.
    /// * `what`   - What needs the function.
    ///
    /// # Errors
    ///
    /// Unsupported, under calibration-precision:reject.
    fn reject_elementary(&self, where_: &str, what: &str) -> Result<()> {
        if self.resolve.is("calibration-precision", "reject") {
            return crate::resolve::rejected(
                "calibration-precision",
                where_,
                &format!(
                    "{what} is an elementary function, which libraries may \
                 round differently in the last bit, and XTCE doesn't \
                 say how precisely it is computed (undefined 22); \
                 correctly-rounded needs the runtime built with its \
                 coremath-c feature"
                ),
            );
        }
        Ok(())
    }

    /// Compiles a MathOperationCalibrator's postfix expression into a
    /// tree.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items of the XTCE MathOperationCalibrator, or of a
    ///              MathAlgorithm's MathOperation.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What it belongs to, for error messages.
    ///
    /// # Returns
    ///
    /// The MathOp.
    ///
    /// # Errors
    ///
    /// Invalid, if an operand isn't a number, an operator has too few
    /// operands, or no value is left; Unsupported, under `--resolve-open
    /// stack-result:reject`, the default, if more than one is left (under
    /// `stack-result:top` the top one is the result), and, under
    /// `--resolve-open double-overflow:reject`, the default, if a
    /// ValueOperand is a number too large for a double.
    pub(crate) fn math_operation(
        &mut self,
        items: &[MItem<'_>],
        path: &Key,
        where_: &str,
    ) -> Result<MathOp> {
        let mut stack: Vec<Expr> = Vec::new();
        let pop =
            |stack: &mut Vec<Expr>, n: usize, op: &str| -> Result<Vec<Expr>> {
                if stack.len() < n {
                    return invalid(format!(
                    "{where_}: MathOperationCalibrator operator {} has too few \
                     operands",
                    repr(op)
                ));
                }
                Ok(stack.split_off(stack.len() - n))
            };
        for item in items {
            match *item {
                MItem::Value(v) => match super::xs_double(
                    v,
                    &self.resolve,
                    &format!("{where_}: ValueOperand"),
                )? {
                    Some(f) => stack.push(Expr::Const(f)),
                    None => {
                        return invalid(format!(
                            "{where_}: ValueOperand {} is not a number in \
                             {} (XTCE 1.1's form, a double, which 1.2 and \
                             1.3 leave unsaid); write it in that form",
                            repr(v),
                            tcsxtce::numtext::DOUBLE_FORM
                        ))
                    }
                },
                MItem::This => stack.push(Expr::Raw),
                // Only the shape of a reported expression is checked.
                MItem::Operand => stack.push(Expr::Const(0.0)),
                MItem::Ref(v) => stack.push(Expr::Value(Shared::new(
                    &mut self.recs,
                    ValueRef {
                        ref_: Elem {
                            value: v.clone(),
                            class: "ParameterInstanceRefType",
                        },
                        path: path.clone(),
                        local: None,
                        member: Vec::new(),
                        vtype: None,
                        raw: false,
                    },
                ))),
                MItem::Op(op) => {
                    if tcsxtce::packet::MathOperator::from_name(op)
                        .is_some_and(|o| o.is_elementary())
                    {
                        self.reject_elementary(
                            where_,
                            &format!("MathOperation operator {}", repr(op)),
                        )?;
                    }
                    match op {
                        "swap" => {
                            let mut ab = pop(&mut stack, 2, op)?;
                            let b = ab.pop().unwrap();
                            let a = ab.pop().unwrap();
                            stack.push(b);
                            stack.push(a);
                        }
                        "drop" => {
                            pop(&mut stack, 1, op)?;
                        }
                        "dup" => {
                            let a = pop(&mut stack, 1, op)?.pop().unwrap();
                            stack.push(a.clone());
                            stack.push(a);
                        }
                        "over" => {
                            let mut ab = pop(&mut stack, 2, op)?;
                            let b = ab.pop().unwrap();
                            let a = ab.pop().unwrap();
                            stack.push(a.clone());
                            stack.push(b);
                            stack.push(a);
                        }
                        _ if MATH_UNARY.contains(&op) => {
                            let args = pop(&mut stack, 1, op)?;
                            // ~ read as a logical not is ! (contradictory
                            // 30).
                            let op = if op == "~"
                                && self.resolve.is("complement", "logical")
                            {
                                "!"
                            } else {
                                op
                            };
                            stack.push(Expr::Op(op.into(), args));
                        }
                        _ => {
                            let args = pop(&mut stack, 2, op)?;
                            // % read as truncated goes by its own name
                            // (contradictory 30).
                            let op = if op == "%"
                                && self.resolve.is("modulo-sign", "truncated")
                            {
                                "rem"
                            } else {
                                op
                            };
                            stack.push(Expr::Op(op.into(), args));
                        }
                    }
                }
            }
        }
        // None left is no result at all, which no reading gives one; more
        // than one (undefined 131) may be read as giving the top.
        if stack.is_empty() {
            return invalid(format!(
                "{where_}: MathOperationCalibrator leaves no value on its \
                 stack, where it must leave one, its result"
            ));
        }
        if stack.len() > 1 && self.resolve.is("stack-result", "reject") {
            return crate::resolve::rejected(
                "stack-result",
                where_,
                &format!(
                    "its MathOperation leaves {} values on its stack, and \
                     XTCE doesn't say whether that is wrong or the value on \
                     top is the result (undefined 131)",
                    stack.len()
                ),
            );
        }
        Ok(MathOp {
            expr: stack.pop().unwrap(),
        })
    }

    /// Makes a type's size or count a bound DynSize, as [`bounded`] does,
    /// at most the maximum field size, and warns where the document gives
    /// binary data no maximum size of its own.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The type: an array, string or binary data.
    /// * `b`      - The bound DynSize.
    /// * `rng`    - The range (lo, hi) of the value it adjusts.
    /// * `where_` - What it is in, for the warning.
    ///
    /// # Returns
    ///
    /// A copy of `vt` whose size or count is `b`.
    pub(crate) fn bound(
        &mut self,
        vt: &VType,
        b: DynSize,
        rng: &(BigInt, BigInt),
        where_: &str,
    ) -> VType {
        let cap = MAX_FIELD_BITS;
        if matches!(vt.enc, Encoding::Binary(_))
            && dyn_units(&b, rng, cap) >= cap / 8
        {
            let given = if b.table.is_none() {
                format!("the value of {}", b.name)
            } else {
                "a DiscreteLookupList".into()
            };
            self.warn(format!(
                "{where_}: {} is binary data with no maximum size: its size, \
                 {given}, allows more than the maximum field size, {} bytes, \
                 which the generated code's buffer is instead; give the size a \
                 ValidRange",
                vt.name,
                cap / 8
            ));
        }
        bounded(vt, b, rng, cap)
    }
}

/// What tcs-xtce knows of the sign of a value a MathOperation computes,
/// for `--resolve-open modulo-sign:reject` and `bitwise-signed:reject`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    /// Zero.
    Zero,
    /// Zero or more.
    NonNeg,
    /// Zero or less.
    NonPos,
    /// Not known: of either sign.
    Unknown,
}

impl Sign {
    /// Gives the sign of a value negated.
    ///
    /// # Returns
    ///
    /// The sign.
    fn neg(self) -> Sign {
        match self {
            Sign::NonNeg => Sign::NonPos,
            Sign::NonPos => Sign::NonNeg,
            s => s,
        }
    }

    /// Gives the sign of a sum.
    ///
    /// # Arguments
    ///
    /// * `b` - The other term's sign.
    ///
    /// # Returns
    ///
    /// The sign.
    fn add(self, b: Sign) -> Sign {
        match (self, b) {
            (Sign::Zero, s) | (s, Sign::Zero) => s,
            (a, b) if a == b => a,
            _ => Sign::Unknown,
        }
    }

    /// Gives the sign of a product or a quotient.
    ///
    /// # Arguments
    ///
    /// * `b` - The other operand's sign.
    ///
    /// # Returns
    ///
    /// The sign.
    fn mul(self, b: Sign) -> Sign {
        match (self, b) {
            (Sign::Zero, _) | (_, Sign::Zero) => Sign::Zero,
            (Sign::Unknown, _) | (_, Sign::Unknown) => Sign::Unknown,
            (a, b) if a == b => Sign::NonNeg,
            _ => Sign::NonPos,
        }
    }

    /// Says whether a value of this sign is at most zero.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn at_most_zero(self) -> bool {
        matches!(self, Sign::Zero | Sign::NonPos)
    }

    /// Says whether a value of this sign is at least zero.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn at_least_zero(self) -> bool {
        matches!(self, Sign::Zero | Sign::NonNeg)
    }

    /// Says whether `%` read as floored and as truncated agree on a
    /// dividend of this sign and a divisor of another: where they are of
    /// one sign, or the dividend is zero.
    ///
    /// # Arguments
    ///
    /// * `b` - The divisor's sign.
    ///
    /// # Returns
    ///
    /// Whether they agree.
    fn modulo_agrees(self, b: Sign) -> bool {
        self == Sign::Zero
            || (self.at_least_zero() && b.at_least_zero())
            || (self.at_most_zero() && b.at_most_zero())
    }
}

/// Gives what a data encoding says of the sign of the raw values it
/// decodes: an IntegerDataEncoding that is unsigned, BCD or packedBCD
/// gives none below zero; any other encoding may give either sign.
///
/// # Arguments
///
/// * `e` - The encoding; `None` for a type that has none.
///
/// # Returns
///
/// [`Sign::NonNeg`] for such an integer encoding, else
/// [`Sign::Unknown`].
pub(crate) fn raw_sign(e: Option<EncRef<'_>>) -> Sign {
    let Some(EncRef::Int(ie)) = e else {
        return Sign::Unknown;
    };
    match ie.encoding.map(|k| k.as_str()).unwrap_or("unsigned") {
        "unsigned" | "BCD" | "packedBCD" => Sign::NonNeg,
        _ => Sign::Unknown,
    }
}

/// Works out what can be known, before any packet is read, of the sign
/// of a MathOperation's value: a constant's, the raw value's where its
/// encoding is unsigned, a ParameterInstanceRefOperand's as `value`
/// gives it, and what the operators keep of their operands'.
///
/// # Arguments
///
/// * `e`     - The expression tree.
/// * `raw`   - The sign of the raw value, which `Raw` stands for.
/// * `value` - Gives the sign of a ParameterInstanceRefOperand's value
///             (see [`Compiler::operand_sign`]).
///
/// # Returns
///
/// The sign.
pub(crate) fn sign_of(
    e: &Expr,
    raw: Sign,
    value: &mut dyn FnMut(&Shared<ValueRef>) -> Sign,
) -> Sign {
    match e {
        Expr::Const(c) if *c == 0.0 => Sign::Zero,
        Expr::Const(c) if *c > 0.0 => Sign::NonNeg,
        Expr::Const(c) if *c < 0.0 => Sign::NonPos,
        Expr::Const(_) => Sign::Unknown,
        Expr::Value(r) => value(r),
        Expr::Raw => raw,
        Expr::Op(op, a) => {
            let x = a.first().map_or(Sign::Unknown, |x| sign_of(x, raw, value));
            let y = a.get(1).map_or(Sign::Unknown, |y| sign_of(y, raw, value));
            match op.as_str() {
                "+" => x.add(y),
                "-" => x.add(y.neg()),
                "*" | "/" | "div" => x.mul(y),
                // Floored takes the divisor's sign, truncated the
                // dividend's.
                "%" if x == Sign::Zero => Sign::Zero,
                "%" => y,
                "rem" | "1/x" | "int" | "asin" | "atan" | "sinh" | "tanh"
                | "asinh" | "atanh" => x,
                "abs" | "x!" | "e^x" | "cosh" | "acos" | ">" | ">=" | "<"
                | "<=" | "==" | "!=" | "&&" | "||" | "!" => Sign::NonNeg,
                "^" if x.at_least_zero() => Sign::NonNeg,
                "y^x" if y.at_least_zero() => Sign::NonNeg,
                "min" if x.at_most_zero() && x != Sign::Zero => x,
                "min" if y.at_most_zero() && y != Sign::Zero => y,
                "max" if x.at_least_zero() && x != Sign::Zero => x,
                "max" if y.at_least_zero() && y != Sign::Zero => y,
                "min" | "max" if x == Sign::Zero && y == Sign::Zero => x,
                "min" if x.at_least_zero() && y.at_least_zero() => Sign::NonNeg,
                // Bits of operands at least zero have the sign bit clear,
                // and so does what &, |, xor and >> make of them; << may
                // shift a bit into it.
                "&" | "|" | "xor" | ">>"
                    if x.at_least_zero() && y.at_least_zero() =>
                {
                    Sign::NonNeg
                }
                "max" if x.at_most_zero() && y.at_most_zero() => Sign::NonPos,
                _ => Sign::Unknown,
            }
        }
    }
}

/// Refuses, under `--resolve-open modulo-sign:reject`, a `%` whose
/// operands may be of different signs, where reading it as floored and as
/// truncated differ (contradictory 30).
///
/// # Arguments
///
/// * `e`      - The expression tree.
/// * `raw`    - The sign of the raw value, which `Raw` stands for.
/// * `value`  - Gives the sign of a ParameterInstanceRefOperand's value,
///              as for [`sign_of`].
/// * `where_` - What the expression is in, for the message.
///
/// # Errors
///
/// Unsupported, naming `modulo-sign`, for such a `%`.
pub(crate) fn reject_modulo(
    e: &Expr,
    raw: Sign,
    value: &mut dyn FnMut(&Shared<ValueRef>) -> Sign,
    where_: &str,
) -> Result<()> {
    let Expr::Op(op, a) = e else {
        return Ok(());
    };
    for x in a {
        reject_modulo(x, raw, value, where_)?;
    }
    if op != "%" || a.len() != 2 {
        return Ok(());
    }
    let (x, y) = (sign_of(&a[0], raw, value), sign_of(&a[1], raw, value));
    if x.modulo_agrees(y) {
        return Ok(());
    }
    rejected(
        "modulo-sign",
        where_,
        &format!(
            "MathOperation operator % whose operands may be of different \
             signs, where the result takes the divisor's sign if % is \
             floored and the dividend's if it is truncated, and the schema \
             says only \"Implementations should verify modulo versus \
             remainder behavior\" (contradictory 30). tcs-xtce knows an \
             operand's sign before any packet is read only for {KNOWN_SIGN}"
        ),
    )
}

/// The operands whose signs tcs-xtce knows before any packet is read, as
/// [`sign_of`] and [`Compiler::operand_sign`] find them, for the messages
/// of [`reject_modulo`] and [`reject_bitwise`].
const KNOWN_SIGN: &str = "a constant; the raw value being calibrated, \
     where its IntegerDataEncoding is unsigned, BCD or packedBCD; a \
     ParameterInstanceRefOperand with useCalibratedValue=\"false\" that \
     names a whole parameter whose IntegerDataEncoding is unsigned, BCD or \
     packedBCD and which no algorithm gives values to; and what operators \
     such as abs keep of their operands' signs. A calibrated value, a raw \
     value of any other encoding and an algorithm's output may be of either \
     sign";

/// The bitwise operators, which the XTCE schema says to use "only on
/// unsigned operands" (undefined 47).
const BITWISE: [&str; 6] = ["<<", ">>", "&", "|", "xor", "~"];

/// Refuses, under `--resolve-open bitwise-signed:reject`, a bitwise
/// operator an operand of which may be negative, where the schema says to
/// use them only on unsigned operands and doesn't say what one gives
/// otherwise (undefined 47).
///
/// # Arguments
///
/// * `e`      - The expression tree.
/// * `raw`    - The sign of the raw value, which `Raw` stands for.
/// * `value`  - Gives the sign of a ParameterInstanceRefOperand's value,
///              as for [`sign_of`].
/// * `where_` - What the expression is in, for the message.
///
/// # Errors
///
/// Unsupported, naming `bitwise-signed`, for such an operator.
pub(crate) fn reject_bitwise(
    e: &Expr,
    raw: Sign,
    value: &mut dyn FnMut(&Shared<ValueRef>) -> Sign,
    where_: &str,
) -> Result<()> {
    let Expr::Op(op, a) = e else {
        return Ok(());
    };
    for x in a {
        reject_bitwise(x, raw, value, where_)?;
    }
    if !BITWISE.contains(&op.as_str())
        || a.iter().all(|x| sign_of(x, raw, value).at_least_zero())
    {
        return Ok(());
    }
    rejected(
        "bitwise-signed",
        where_,
        &format!(
            "MathOperation operator {op} with an operand that may be \
             negative, where the XTCE schema says \"Use bitwise operators \
             only on unsigned operands\" and doesn't say what one gives on \
             a negative number (undefined 47). tcs-xtce knows an operand is \
             at least zero before any packet is read only for {KNOWN_SIGN}"
        ),
    )
}

/// Refuses a `~`, under `--resolve-open complement:reject`: the schema
/// calls it a "Bitwise not operation" whose result "can only be 0 or 1"
/// (contradictory 30), and the bitwise complement and a logical not
/// differ on every operand but -1.
///
/// # Arguments
///
/// * `e`      - The expression tree.
/// * `where_` - What the expression is in, for the message.
///
/// # Errors
///
/// Unsupported, naming `complement`, for a `~`.
pub(crate) fn reject_complement(e: &Expr, where_: &str) -> Result<()> {
    let Expr::Op(op, a) = e else {
        return Ok(());
    };
    for x in a {
        reject_complement(x, where_)?;
    }
    if op != "~" {
        return Ok(());
    }
    rejected(
        "complement",
        where_,
        "MathOperation operator ~, which the schema calls a \"Bitwise not \
         operation\" and says \"The result of this can only be 0 or 1\" \
         (contradictory 30): a bitwise complement gives -1 for 0, and a \
         result of only 0 or 1 is a logical not",
    )
}

impl Compiler<'_> {
    /// Gives what can be known, before any packet is read, of the sign of
    /// the value a MathOperation's ParameterInstanceRefOperand reads: at
    /// least zero for the raw value (`useCalibratedValue="false"`) of a
    /// whole parameter whose data encoding [`raw_sign`] says is, unless an
    /// algorithm gives the parameter its values; of either sign otherwise.
    ///
    /// # Arguments
    ///
    /// * `r` - The operand, bound or not.
    ///
    /// # Returns
    ///
    /// The sign. A reference this can't follow, which compiling refuses
    /// or reads elsewhere, is of either sign.
    pub(crate) fn operand_sign(&mut self, r: &Shared<ValueRef>) -> Sign {
        let (pref, path) = {
            let v = r.get(&self.recs);
            if v.ref_.value.use_calibrated_value != Some(false) {
                return Sign::Unknown;
            }
            (v.ref_.value.parameter_ref.clone(), v.path.clone())
        };
        let Ok(pkey) = self.resolve_param(&pref, &path) else {
            return Sign::Unknown;
        };
        if self.is_algorithm_output(&pkey) {
            return Sign::Unknown;
        }
        let Some((ppath, p)) = self.params.get(&pkey).cloned() else {
            return Sign::Unknown;
        };
        let Ok(tkey) = self.resolve_type(
            &p.parameter_type_ref,
            &ppath,
            TypeTable::Param,
            "parameter type",
        ) else {
            return Sign::Unknown;
        };
        match self.inherited(&tkey, TypeTable::Param, &[]) {
            Ok(t) => raw_sign(t.data_encoding()),
            Err(_) => Sign::Unknown,
        }
    }

    /// Refuses, as [`reject_modulo`], [`reject_complement`] and
    /// [`reject_bitwise`] do under `--resolve-open modulo-sign:reject`,
    /// `complement:reject` and `bitwise-signed:reject`, the operators of
    /// a MathOperation whose readings differ.
    ///
    /// # Arguments
    ///
    /// * `e`      - The expression tree.
    /// * `raw`    - The sign of the raw value, which `Raw` stands for.
    /// * `where_` - What the expression is in, for the message.
    ///
    /// # Errors
    ///
    /// As [`reject_modulo`]'s, [`reject_complement`]'s and
    /// [`reject_bitwise`]'s.
    pub(crate) fn reject_open_operators(
        &mut self,
        e: &Expr,
        raw: Sign,
        where_: &str,
    ) -> Result<()> {
        let modulo = self.resolve.is("modulo-sign", "reject");
        let complement = self.resolve.is("complement", "reject");
        let bitwise = self.resolve.is("bitwise-signed", "reject");
        let mut value = |r: &Shared<ValueRef>| self.operand_sign(r);
        if modulo {
            reject_modulo(e, raw, &mut value, where_)?;
        }
        if complement {
            reject_complement(e, where_)?;
        }
        if bitwise {
            reject_bitwise(e, raw, &mut value, where_)?;
        }
        Ok(())
    }

    /// Refuses, as [`Compiler::reject_open_operators`] does, the
    /// operators in any MathOperation of a calibrator, a context
    /// calibrator's cases and default among them.
    ///
    /// # Arguments
    ///
    /// * `cal`    - The calibrator.
    /// * `raw`    - The sign of the raw value it calibrates.
    /// * `where_` - What it belongs to, for the message.
    ///
    /// # Errors
    ///
    /// As [`Compiler::reject_open_operators`]'s.
    pub(crate) fn reject_open_operators_cal(
        &mut self,
        cal: &Calibrator,
        raw: Sign,
        where_: &str,
    ) -> Result<()> {
        match cal {
            Calibrator::Math(m) => {
                self.reject_open_operators(&m.expr, raw, where_)
            }
            Calibrator::Context(c) => {
                for case in &c.cases {
                    let (CalCase::Unbound(_, _, k) | CalCase::Bound(_, k)) =
                        case;
                    self.reject_open_operators_cal(k, raw, where_)?;
                }
                match &c.default {
                    Some(d) => self.reject_open_operators_cal(d, raw, where_),
                    None => Ok(()),
                }
            }
            Calibrator::Direct(d) => {
                self.reject_open_operators_cal(&d.curve, raw, where_)
            }
            _ => Ok(()),
        }
    }
}

/// Where a Variable string's size comes from.
enum StrSize<'b> {
    /// A DynamicValue.
    Dyn(DynRef<'b>),
    /// A DiscreteLookupList.
    Lookup(LookupList),
}

/// Makes the unbound DynSize of a DiscreteLookupList.
///
/// # Arguments
///
/// * `path` - The SpaceSystem it is in.
/// * `l`    - The list.
///
/// # Returns
///
/// The DynSize, holding the list to bind.
fn lookup_size(path: &Key, l: LookupList) -> DynSize {
    DynSize {
        table: Some((path.clone(), l)),
        ..DynSize::default()
    }
}

/// Gives the encoding a type without a data encoding is compiled with
/// where its value is only read or set, never laid out (see
/// [`Compiler::value_vtype`]): one that holds just the values the type's
/// own attributes give. An integer type's are its `sizeInBits` and
/// `signed`, 32 and true by default; a float type's its `sizeInBits`,
/// where given, else a 64-bit float, which holds every value of a
/// smaller one; an enumeration's its labels' values, which a 64-bit
/// integer holds; a boolean's 0 and 1; and a string type's the strings
/// of at most its SizeRangeInCharacters' `maxInclusive` characters, held
/// as UTF-8, up to 4 bytes each. A binary type has no attribute that
/// bounds its size. No packet holds the encoding: the types packets lay
/// out refuse a type without one.
///
/// For the run-time codec, a string with no `maxInclusive` and a binary
/// value take their room, in order, from the room the program states for
/// the parameter, and else from dynamic allocations, under which they
/// start empty and grow (`docs/cvt-design.rst`, D5); without either, they
/// are refused.
///
/// # Arguments
///
/// * `t`      - The type.
/// * `base`   - Its kind without `ParameterType` or `ArgumentType`, such
///              as `Integer`.
/// * `chars`  - A string type's least and most characters, as its
///              SizeRangeInCharacters gives them, if it has one.
/// * `room`   - The other sources of room for a string or binary value.
/// * `where_` - What the type is, for messages.
///
/// # Returns
///
/// The encoding.
///
/// # Errors
///
/// Unsupported, for a string type without a `maxInclusive` and for a
/// binary type, whose values nothing but an encoding bounds, where
/// `room` gives no room either, saying what to give; for any other kind,
/// which [`Compiler::vtype_inner`] doesn't compile here.
fn value_encoding(
    t: &XType,
    base: &str,
    chars: Option<(i64, i64)>,
    room: Room,
    where_: &str,
) -> Result<Encoding> {
    let int = |bits: i64, signed: bool| {
        Encoding::Int(IntEnc {
            bits,
            encoding: if signed { "twosComplement" } else { "unsigned" }.into(),
            order: Order::Be,
            lsb: false,
        })
    };
    // tcs-xtce gives every value its room before it runs, and so needs
    // the most a value may hold.
    let unbounded = |what: &str, add: &str| {
        let ways = if room.runtime {
            format!(
                "{add}, state the parameter's room in bytes in \
                 \u{1}--session-room, or read the mission with \
                 \u{1}--dynamic-allocations"
            )
        } else {
            add.to_string()
        };
        unsupported(format!(
            "{where_}: a {what} type without a data encoding, whose values \
             nothing bounds: a value that is only set or compared needs no \
             encoding, but tcs-xtce gives every value its room before it \
             runs, and so needs the most a value may hold; give the type \
             {ways}"
        ))
    };
    // The room stated, or, with dynamic allocations, the most a field may
    // be, which makes the value start empty and grow.
    let other = room.bits();
    match base {
        "Integer" => {
            let (size, signed) = t.int_size();
            Ok(int(size.unwrap_or(32), signed != Some(false)))
        }
        "Float" => Ok(float_encoding(t.float_size().unwrap_or(64))),
        "Enumerated" => Ok(int(64, true)),
        "Boolean" => Ok(int(1, false)),
        "String" => {
            // At most 4 bytes of UTF-8 a character.
            let most = chars
                .map(|(_, hi)| hi)
                .filter(|&hi| hi != i64::MAX)
                .and_then(|hi| hi.checked_mul(32))
                .or(other);
            let Some(max_bits) = most else {
                return unbounded(
                    "string",
                    "a SizeRangeInCharacters with a maxInclusive, or a data \
                     encoding",
                );
            };
            Ok(Encoding::String(StringEnc {
                fixed_bits: None,
                max_bits,
                terminator: None,
                size_tag_bits: None,
                dyn_: None,
                charset: "UTF-8".into(),
                lsb: false,
                tag_little: false,
                tag_unit: TagUnit::Bytes,
                must_fill: false,
                always_terminated: false,
            }))
        }
        "Binary" => match other {
            Some(bits) => Ok(Encoding::Binary(BinaryEnc::new(bits))),
            None => unbounded(
                "binary",
                "a BinaryDataEncoding with a SizeInBits, as BinaryDataType \
                 has no size of its own",
            ),
        },
        _ => unsupported(format!("{where_}: {base} is not supported")),
    }
}

/// Where a string or binary value with no data encoding, that nothing in
/// its type bounds, may take its room from: a session variable's, in the
/// run-time codec (`docs/cvt-design.rst`, D5).
#[derive(Debug, Clone, Copy)]
struct Room {
    /// The room in bytes the program states for its parameter, if any.
    stated: Option<usize>,
    /// Whether the mission is read with dynamic allocations.
    dynamic: bool,
    /// Whether the mission is read for the run-time codec, whose refusal
    /// names the room and dynamic allocations as ways to give room.
    runtime: bool,
}

impl Room {
    /// Gives the room in bits, from the room stated, else, with dynamic
    /// allocations, the most a field may be.
    ///
    /// # Returns
    ///
    /// The bits, or `None` where neither gives any.
    fn bits(self) -> Option<i64> {
        match self.stated {
            Some(n) => i64::try_from(n).ok().and_then(|n| n.checked_mul(8)),
            None if self.dynamic => Some(MAX_FIELD_BITS),
            None => None,
        }
    }

    /// Says whether a type of a kind, with what its SizeRangeInCharacters
    /// gives, has a value that no source of room bounds.
    ///
    /// # Arguments
    ///
    /// * `base`  - The kind, such as `String`.
    /// * `chars` - A string type's least and most characters, if given.
    ///
    /// # Returns
    ///
    /// Whether it has.
    fn unbounded(self, base: &str, chars: Option<(i64, i64)>) -> bool {
        let bounded = chars.is_some_and(|(_, hi)| hi != i64::MAX);
        match base {
            "String" => !bounded && self.bits().is_none(),
            "Binary" => self.bits().is_none(),
            _ => false,
        }
    }

    /// Says whether a type of a kind, with what its SizeRangeInCharacters
    /// gives, takes its room from the room stated.
    ///
    /// # Arguments
    ///
    /// * `base`  - The kind, such as `String`.
    /// * `chars` - A string type's least and most characters, if given.
    ///
    /// # Returns
    ///
    /// Whether it does.
    fn takes_stated(self, base: &str, chars: Option<(i64, i64)>) -> bool {
        let bounded = chars.is_some_and(|(_, hi)| hi != i64::MAX);
        self.stated.is_some()
            && match base {
                "String" => !bounded,
                "Binary" => true,
                _ => false,
            }
    }
}

/// Gives an IEEE 754 float encoding, most significant byte first, which
/// no packet holds: a value only read or set keeps its value in one.
///
/// # Arguments
///
/// * `bits` - Its size, 32 or 64 (or another size XTCE allows).
///
/// # Returns
///
/// The encoding.
fn float_encoding(bits: i64) -> Encoding {
    Encoding::Float(FloatEnc {
        bits,
        fmt: "IEEE754".into(),
        order: Order::Be,
        lsb: false,
    })
}

/// Refuses a type held in an encoding that XTCE's BaseDataType allows it
/// but says nothing of converting it to and from (undefined 65), such as
/// a string held as an integer, an enumeration held as a float, or an
/// integer held as a float without a calibrator.
///
/// # Arguments
///
/// * `kind`     - The type's kind, `integer`, `enumeration` and so on.
/// * `enc_name` - The encoding's element name.
/// * `where_`   - What the type is, for the message.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported.
fn unconverted<T>(kind: &str, enc_name: &str, where_: &str) -> Result<T> {
    let article = if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    // An integer type held as a float is read through a calibrator.
    let or = if kind == "integer" && enc_name == "FloatDataEncoding" {
        ", or give the encoding a calibrator, which converts the float"
    } else {
        ""
    };
    crate::resolve::rejected(
        "encoding-kind",
        where_,
        &format!(
            "{article} {kind} type with a {enc_name}, which XTCE \
         allows but doesn't say how the value converts to and from \
         (undefined 65); give the type an encoding of its own kind{or}"
        ),
    )
}

/// Says whether the XTCE 1.3 schema's notes on FloatEncodingSizeInBitsType
/// call a size valid for a float format: 16 bits for IEEE754 (and the
/// MILSTD_1750A variation no document lays out), 32 for every format, 40
/// for TI, 48 for MILSTD_1750A, 64 for IEEE754, IEEE754_1985, DEC and IBM,
/// 80 for IEEE754_1985 and 128 for IEEE754 and IEEE754_1985.
///
/// # Arguments
///
/// * `format` - The encoding attribute, as written.
/// * `bits`   - The size in bits.
///
/// # Returns
///
/// Whether the schema's note for the size names the format.
fn schema_float_size(format: &str, bits: i64) -> bool {
    match bits {
        16 => matches!(format, "IEEE754" | "MILSTD_1750A"),
        32 => true,
        40 => format == "TI",
        48 => format == "MILSTD_1750A",
        64 => matches!(format, "IEEE754" | "IEEE754_1985" | "DEC" | "IBM"),
        80 => format == "IEEE754_1985",
        128 => matches!(format, "IEEE754" | "IEEE754_1985"),
        _ => false,
    }
}

/// Lays out a little-endian value of more than a byte that isn't whole
/// bytes as `--resolve-open partial-byte-order:lsb-first-fill` reads
/// undefined 3: each octet's bits numbered from its least significant end,
/// and the value's bits filling them from its least significant bit up,
/// as C bit fields are on a little-endian machine. That numbers bits
/// within an octet, the reading of bitOrder (ambiguous 1) tcs-xtce
/// otherwise doesn't take, so it reads only a value whose bitOrder is
/// absent: taken as agreeing with it, though the schema's default is
/// mostSignificantBitFirst. A leastSignificantBitFirst value never comes
/// here, as `partial-bit-order` alone lays one out (see [`byte_order`]).
///
/// # Arguments
///
/// * `e`       - The XTCE data encoding.
/// * `bits`    - The size of the value in bits.
/// * `resolve` - How what XTCE leaves open is resolved.
/// * `where_`  - What it belongs to, for error messages.
///
/// # Returns
///
/// The bit and byte order: not least significant bit first, as the layout
/// numbers its own bits, and [`Order::LeYamcs`], the layout Yamcs gives
/// with `--match-implementation partial-byte-order:yamcs`.
///
/// # Errors
///
/// Unsupported, if bitOrder is mostSignificantBitFirst, which the layout
/// contradicts, or if the value is more than 64 bits.
fn lsb_first_fill(
    e: EncRef<'_>,
    bits: i64,
    resolve: &crate::resolve::Resolutions,
    where_: &str,
) -> Result<(bool, Order)> {
    // Under --match-implementation bit-order, bitOrder isn't read, and so
    // can't contradict the layout.
    let msb = e.bit_order() == Some(x::BitOrderType::MostSignificantBitFirst)
        && resolve.departs("bit-order").is_none();
    if msb {
        return unsupported(format!(
            "{where_}: a {bits}-bit little-endian value with bitOrder \
             mostSignificantBitFirst under \x02--resolve-open \
             partial-byte-order:lsb-first-fill, which numbers the bits of \
             each octet from its least significant end, as C bit fields \
             are on a little-endian machine; an explicit \
             mostSignificantBitFirst contradicts that: remove the bitOrder, \
             or give partial-byte-order its reading padded-bytes-reversed, \
             which reads a mostSignificantBitFirst value, or its reading \
             reject"
        ));
    }
    if bits > 64 {
        return unsupported(format!(
            "{where_}: a {bits}-bit little-endian value under \
             \x02--resolve-open partial-byte-order:lsb-first-fill, which takes \
             at most 64 bits: make the value 64 bits or fewer, or give \
             partial-byte-order another of its readings, reject or \
             padded-bytes-reversed"
        ));
    }
    Ok((false, Order::LeYamcs))
}

/// Reads the bit order and byte order of an encoding. A byte order list
/// must give the significance of each of a whole number of bytes once; a
/// list that amounts to big or little endian is that.
///
/// # Arguments
///
/// * `e`       - The XTCE data encoding.
/// * `bits`    - The size of the value in bits.
/// * `resolve` - How what XTCE leaves open is resolved.
/// * `where_`  - What it belongs to, for error messages.
///
/// # Returns
///
/// Whether the least significant bit is first, and the byte order.
///
/// # Errors
///
/// Invalid, if the byte order is neither keyword nor a list of decimal
/// places separated by commas alone, or a list doesn't give each byte
/// once. Unsupported, if the value is more than a byte but not whole
/// bytes, and little endian or least significant bit first, which XTCE
/// leaves undefined, unless `--resolve-open
/// partial-byte-order:padded-bytes-reversed` (for most significant bit
/// first), `partial-byte-order:lsb-first-fill` (for little endian with no
/// bitOrder), `partial-byte-order:octet-groups` (for little endian, most
/// significant bit first) or `partial-bit-order` (for least significant
/// bit first, which it alone reads, in either byte order) reads it; also
/// where `partial-byte-order:lsb-first-fill` meets a value it can't read:
/// one whose bitOrder is mostSignificantBitFirst, which the layout
/// contradicts, or one of more than 64 bits.
pub(crate) fn byte_order(
    e: EncRef<'_>,
    bits: i64,
    resolve: &crate::resolve::Resolutions,
    where_: &str,
) -> Result<(bool, Order)> {
    let lsb = e.bit_order() == Some(x::BitOrderType::LeastSignificantBitFirst)
        && resolve.departs("bit-order").is_none();
    // As written: the schema's ByteOrderType is a string, whose space is
    // kept, not removed.
    let bo = e.byte_order().unwrap_or("mostSignificantByteFirst");
    if bo == "leastSignificantByteFirst"
        && resolve.departs("partial-byte-order").is_some()
    {
        // Yamcs's layout, as C bit fields are on a little-endian machine,
        // which ignores bitOrder.
        if bits > 64 {
            return unsupported(format!(
                "{where_}: a {bits}-bit little-endian value with \
                 \x02--match-implementation partial-byte-order:yamcs, which \
                 takes at most 64 bits"
            ));
        }
        return Ok((false, Order::LeYamcs));
    }
    let open = bits > 8 && bits % 8 != 0;
    let le = bo == "leastSignificantByteFirst";
    if open && lsb && (le || bo == "mostSignificantByteFirst") {
        // XTCE says how bit and byte order lay out whole bytes, but not
        // where the shorter group of such a value goes (undefined 3).
        // Both readings put bit i of a little-endian value i-th. Such a
        // value is partial-bit-order's alone, in either byte order:
        // partial-byte-order's readings, written for a value most
        // significant bit first, don't reach it (the user's decision of
        // 2026-12-27, Q-175-A).
        match resolve.get("partial-bit-order") {
            "whole-value" => return Ok((true, Order::Le)),
            "octet-groups" => {
                return Ok((true, if le { Order::Le } else { Order::Be }));
            }
            _ => {
                // A reading of partial-byte-order other than reject might
                // be taken to read it: say that it doesn't.
                let unread = match resolve.get("partial-byte-order") {
                    r if le && r != "reject" => format!(
                        "; \x02--resolve-open partial-byte-order:{r} \
                         doesn't read it, as partial-bit-order alone lays \
                         out a leastSignificantBitFirst value"
                    ),
                    _ => String::new(),
                };
                return crate::resolve::rejected(
                    "partial-bit-order",
                    where_,
                    &format!(
                        "a {bits}-bit value with bitOrder \
                     leastSignificantBitFirst, more than a byte but not \
                     whole bytes, which XTCE gives no layout for \
                     (undefined 3){unread}"
                    ),
                );
            }
        }
    }
    if open && le && resolve.is("partial-byte-order", "lsb-first-fill") {
        return lsb_first_fill(e, bits, resolve, where_);
    }
    if open && le && resolve.is("partial-byte-order", "padded-bytes-reversed") {
        // space_packet_parser's reading of undefined 3, which takes the
        // field's own bits, padded at the most significant end. It
        // ignores bitOrder, which XTCE defines: a value of
        // leastSignificantBitFirst, which partial-bit-order reads above,
        // is read so only when --match-implementation bit-order:spp
        // copies that too, which leaves `lsb` false.
        return Ok((false, Order::LeSpp));
    }
    // (A byte order list must be whole bytes, which is checked below.)
    if open && le && resolve.is("partial-byte-order", "octet-groups") {
        // Groups of 8 bits from the value's start, the last shorter, each
        // most significant bit first, the least significant group first,
        // as partial-bit-order:octet-groups lays out a value least
        // significant bit first.
        return Ok((false, Order::Le));
    }
    if open && le {
        // XTCE says how byte order lays out whole bytes, but not where
        // the shorter group of such a value goes (undefined 3).
        return crate::resolve::rejected(
            "partial-byte-order",
            where_,
            &format!(
                "a {bits}-bit value with byteOrder \
             leastSignificantByteFirst, more than a byte but not whole \
             bytes, which XTCE gives no layout for (undefined 3)"
            ),
        );
    }
    if bo == "mostSignificantByteFirst" {
        return bit_order_scope(lsb, bits, Order::Be, resolve, where_);
    }
    if bo == "leastSignificantByteFirst" {
        return Ok((lsb, Order::Le));
    }
    let refuse = || {
        invalid(format!(
            "{where_}: byteOrder {} does not give each of the {} bytes of the \
             value once",
            repr(bo),
            g(bits as f64 / 8.0)
        ))
    };
    // The schema's ByteOrderArbitraryType: decimal places 0 to 15, with
    // no leading zeros, separated by commas alone.
    let mut sig = Vec::new();
    for place in bo.split(',') {
        let v = super::plain_digits(place, 10)
            .filter(|_| place == "0" || !place.starts_with('0'))
            .and_then(|v| i64::try_from(v).ok());
        let Some(v) = v else {
            return invalid(format!(
                "{where_}: byteOrder {} has {}, which is not a byte's \
                 place: write mostSignificantByteFirst, \
                 leastSignificantByteFirst, or each place as a decimal \
                 number counting from 0, with no sign, space, `_` or leading \
                 zero, separated by commas alone, such as 0,1,2,3",
                repr(bo),
                repr(place)
            ));
        };
        sig.push(v);
    }
    let n = bits / 8;
    let mut sorted = sig.clone();
    sorted.sort();
    if bits % 8 != 0 || sorted != (0..n).collect::<Vec<_>>() {
        return refuse();
    }
    if sig == (0..n).rev().collect::<Vec<_>>() {
        return bit_order_scope(lsb, bits, Order::Be, resolve, where_);
    }
    if sig == (0..n).collect::<Vec<_>>() {
        return Ok((lsb, Order::Le));
    }
    bit_order_scope(lsb, bits, Order::List(sig), resolve, where_)
}

/// Lays out a value of whole bytes as `--resolve-open bit-order-scope`
/// says (ambiguous 2): whether `leastSignificantBitFirst` reverses the
/// bits within each byte, the bytes ordered as `byteOrder` says
/// (`per-byte`), or the whole value's bits (`whole-value`), which puts
/// its least significant bit first whatever `byteOrder` says, as
/// `partial-bit-order:whole-value` does for a value that isn't whole bytes.
/// The two differ only for a value of more than a byte, least
/// significant bit first, whose bytes aren't least significant first.
///
/// # Arguments
///
/// * `lsb`     - Whether the value is least significant bit first.
/// * `bits`    - The size of the value in bits.
/// * `order`   - The byte order `byteOrder` gives it.
/// * `resolve` - How what XTCE leaves open is resolved.
/// * `where_`  - What it belongs to, for error messages.
///
/// # Returns
///
/// Whether the least significant bit is first, and the byte order.
///
/// # Errors
///
/// Unsupported, where the readings differ, under `bit-order-scope:reject`.
fn bit_order_scope(
    lsb: bool,
    bits: i64,
    order: Order,
    resolve: &crate::resolve::Resolutions,
    where_: &str,
) -> Result<(bool, Order)> {
    if !lsb || bits <= 8 || order == Order::Le {
        return Ok((lsb, order));
    }
    match resolve.get("bit-order-scope") {
        "per-byte" => Ok((lsb, order)),
        "whole-value" => Ok((true, Order::Le)),
        _ => rejected(
            "bit-order-scope",
            where_,
            &format!(
                "a {bits}-bit value with bitOrder leastSignificantBitFirst, \
                 its bytes not least significant first, and XTCE's Element \
                 Description can be read as reversing the bits within each \
                 byte or the whole value's bits (ambiguous 2)"
            ),
        ),
    }
}

/// Reads a string type's SizeRangeInCharacters, as `--resolve-open
/// size-range` says: XTCE's documents give it three meanings, a length in
/// characters, a length in bits and a range of code points
/// (contradictory 8).
///
/// # Arguments
///
/// * `r`       - The SizeRangeInCharacters.
/// * `resolve` - The resolutions.
/// * `where_`  - What the type is, for messages.
///
/// # Returns
///
/// The least and most characters, `i64::MAX` for no most.
///
/// # Errors
///
/// Invalid, under `size-range:reject`, the default; and if the least is
/// negative or more than the most.
fn size_range_in_characters(
    r: &x::IntegerRangeType,
    resolve: &Resolutions,
    where_: &str,
) -> Result<(i64, i64)> {
    if resolve.is("size-range", "reject") {
        return rejected(
            "size-range",
            where_,
            "a SizeRangeInCharacters, which XTCE's documents read as a \
             length in characters, a length in bits or a range of \
             character codes (contradictory 8)",
        );
    }
    let lo = r.min_inclusive.unwrap_or(0);
    let hi = r.max_inclusive.unwrap_or(i64::MAX);
    if lo < 0 {
        return invalid(format!(
            "{where_}: SizeRangeInCharacters has minInclusive {lo}, but a \
             string can't have fewer than 0 characters: give 0 or more"
        ));
    }
    if lo > hi {
        return invalid(format!(
            "{where_}: SizeRangeInCharacters has minInclusive {lo} above \
             maxInclusive {hi}, so no string fits: give a minInclusive no \
             more than the maxInclusive"
        ));
    }
    Ok((lo, hi))
}

/// Compiles a string type's restrictionPattern, as `--resolve-open
/// restriction-pattern` says: XTCE gives neither its syntax nor whether
/// it matches the whole string (undefined 18).
///
/// # Arguments
///
/// * `p`       - The restrictionPattern.
/// * `resolve` - The resolutions.
/// * `where_`  - What the type is, for messages.
///
/// # Returns
///
/// The automaton a value must match, as a whole.
///
/// # Errors
///
/// Invalid, under `restriction-pattern:reject`, the default, and for a
/// pattern whose syntax is wrong; Unsupported, for one that uses what a
/// string alarm's matchPattern may not, or is too large to compile.
fn restriction_pattern(
    p: &str,
    resolve: &Resolutions,
    where_: &str,
) -> Result<crate::model::Dfa> {
    if resolve.is("restriction-pattern", "reject") {
        // Unsupported, as the restrictionPattern was before it had
        // readings, so that --skip-unsupported still skips its uses.
        return crate::resolve::rejected(
            "restriction-pattern",
            where_,
            &format!(
                "a restrictionPattern, {}, which XTCE gives no syntax for, \
                 nor says whether it matches the whole string or a part of \
                 it (undefined 18)",
                repr(p)
            ),
        );
    }
    let search = resolve.is("restriction-pattern", "search");
    crate::regex::compile_restriction(p, search).map_err(|e| e.prefixed(where_))
}

/// Gives a binary encoding's transform algorithms the names their
/// functions are known by, as [`Compiler::algorithm`] gave them.
///
/// # Arguments
///
/// * `enc`    - The encoding; one that isn't transformed binary data is
///              left as it is.
/// * `xnames` - The names, as [`Compiler::transform_definitions`] gives.
#[allow(clippy::type_complexity)] // the pair BinEnc::transform holds
fn name_transforms(
    enc: &mut Encoding,
    xnames: Option<(Option<String>, Option<String>)>,
) {
    if let Encoding::Binary(b) = enc {
        if b.transform.is_some() {
            b.transform = xnames;
        }
    }
}

/// Gives the name of a transform algorithm a type's own XML has, in its
/// binary data encoding or its time's.
///
/// # Arguments
///
/// * `t`  - The type, as written, without what it inherits.
/// * `to` - Whether the ToBinaryTransformAlgorithm is wanted, not the
///          FromBinaryTransformAlgorithm.
///
/// # Returns
///
/// The algorithm's name, its ExternalAlgorithmSet and its InputSet, if
/// the type has it.
fn own_transform(
    t: &XType,
    to: bool,
) -> Option<(
    String,
    Option<x::ExternalAlgorithmSetType>,
    Option<InputSetElem>,
)> {
    macro_rules! pick {
        ($b:expr, $wrap:expr) => {
            if to {
                $b.to_binary_transform_algorithm.as_ref()
            } else {
                $b.from_binary_transform_algorithm.as_ref()
            }
            .map(|a| {
                (
                    a.name.clone(),
                    a.external_algorithm_set.clone(),
                    a.input_set.clone().map($wrap),
                )
            })
        };
    }
    let param = |value| {
        InputSetElem::Param(Elem {
            value,
            class: "InputSetType",
        })
    };
    let arg = |value| {
        InputSetElem::Arg(Elem {
            value,
            class: "ArgumentInputSetType",
        })
    };
    match t.data_encoding() {
        Some(EncRef::Bin(b)) => pick!(b, param),
        Some(EncRef::ArgBin(b)) => pick!(b, arg),
        Some(_) => None,
        None => match t.time().0.map(|e| &e.choice) {
            Some(x::EncodingChoice::BinaryDataEncoding(b)) => pick!(b, param),
            _ => None,
        },
    }
}

/// Reads the names of the algorithms that transform the bits of a binary
/// encoding.
///
/// # Arguments
///
/// * `e` - A BinaryDataEncoding.
///
/// # Returns
///
/// The names of the from-binary and to-binary algorithms, either `None`
/// if missing, or `None` if it has neither.
pub(crate) fn transform_names(
    e: EncRef<'_>,
) -> Option<(Option<String>, Option<String>)> {
    let (fa, ta) = match e {
        EncRef::Bin(b) => (
            b.from_binary_transform_algorithm
                .as_ref()
                .map(|a| a.name.clone()),
            b.to_binary_transform_algorithm
                .as_ref()
                .map(|a| a.name.clone()),
        ),
        EncRef::ArgBin(b) => (
            b.from_binary_transform_algorithm
                .as_ref()
                .map(|a| a.name.clone()),
            b.to_binary_transform_algorithm
                .as_ref()
                .map(|a| a.name.clone()),
        ),
        _ => (None, None),
    };
    if fa.is_none() && ta.is_none() {
        None
    } else {
        Some((fa, ta))
    }
}

/// Checks a size in bits from the document; the schema allows negative
/// ones.
///
/// # Arguments
///
/// * `bits`   - The size.
/// * `what`   - What it is the size of.
/// * `where_` - What it belongs to, for error messages.
///
/// # Returns
///
/// The size.
///
/// # Errors
///
/// Unsupported, if it is negative.
fn size(bits: i64, what: &str, where_: &str) -> Result<i64> {
    if bits < 0 {
        return invalid(format!("{where_}: {what} size {bits} is negative"));
    }
    Ok(bits)
}

/// Checks the size of a string's size tag, which is inside the
/// string's size (tcs-xtce's reading of undefined 12).
///
/// # Arguments
///
/// * `bits`   - The tag's size.
/// * `room`   - The string's size, or its largest size, in bits.
/// * `where_` - What it belongs to, for error messages.
///
/// # Returns
///
/// The tag's size.
///
/// # Errors
///
/// Invalid, unless it is at least 1 bit and no more than `room`.
fn size_tag(bits: i64, room: i64, where_: &str) -> Result<i64> {
    if bits < 1 {
        return invalid(format!(
            "{where_}: a {bits}-bit string size tag; sizeInBitsOfSizeTag \
             must be at least 1"
        ));
    }
    if bits > room {
        return invalid(format!(
            "{where_}: a {bits}-bit string size tag doesn't fit in the \
             string's {room} bits, which hold the tag as well as the text"
        ));
    }
    Ok(bits)
}

/// Compiles the bytes that end a string in a charset: a whole number of
/// its code units, and a zero byte stands for a zero code unit.
///
/// # Arguments
///
/// * `hexchar` - The TerminationChar in hexadecimal, or `None` for the default,
///               zero.
/// * `cs`      - The string's character set.
/// * `where_`  - What the string belongs to, for error messages.
///
/// # Returns
///
/// The terminating bytes.
///
/// # Errors
///
/// Unsupported, unless they are 1 to 16 bytes of whole code units.
fn term(hexchar: Option<&str>, cs: &str, where_: &str) -> Result<Vec<u8>> {
    let h = hexchar.unwrap_or("").trim();
    let h = if h.is_empty() { "00" } else { h };
    let mut b = hex_bytes(h, where_)?;
    let unit = code_unit(cs);
    if b.len() < unit && b.iter().all(|x| *x == 0) {
        b = vec![0; unit];
    }
    if b.is_empty() || b.len() % unit != 0 || b.len() > 16 {
        return invalid(format!(
            "{where_}: termination character {h} is not 1 to {} {cs} code \
             units",
            16 / unit
        ));
    }
    Ok(b)
}

/// Describes what a time is reckoned from, for documentation.
///
/// # Arguments
///
/// * `ref_`   - The XTCE ReferenceTime, or `None`.
/// * `where_` - What the time type is, for error messages.
///
/// # Returns
///
/// The description, such as `since epoch TAI`.
///
/// # Errors
///
/// Invalid, if the epoch is not a date, a date and time, or TAI,
/// J2000, UNIX or GPS.
fn reference_time(
    ref_: Option<&x::ReferenceTimeType>,
    where_: &str,
) -> Result<String> {
    let Some(r) = ref_ else {
        return Ok("from an unstated time".into());
    };
    match &r.choice {
        x::ReferenceTimeChoice::OffsetFrom(p) => {
            Ok(format!("after {}", p.parameter_ref))
        }
        x::ReferenceTimeChoice::Epoch(e) => {
            let epoch = e.trim();
            if !matches!(epoch, "TAI" | "J2000" | "UNIX" | "GPS")
                && !is_date(epoch)
            {
                return invalid(format!(
                    "{where_}: epoch {} is not a date, a date and time, or \
                     TAI, J2000, UNIX or GPS",
                    repr(epoch)
                ));
            }
            Ok(format!("since epoch {epoch}"))
        }
    }
}

/// Says whether an epoch is a date, or a date and time, as the Python's
/// `-?\d{4,}-\d\d-\d\d(T\d\d:\d\d:\d\d(\.\d+)?)?(Z|[+-]\d\d:\d\d)?` says.
///
/// # Arguments
///
/// * `s` - The epoch.
///
/// # Returns
///
/// Whether it is.
fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize, n: usize| -> bool {
        let start = *i;
        while *i < b.len() && b[*i].is_ascii_digit() && *i - start < n {
            *i += 1;
        }
        *i - start == n
    };
    if b.first() == Some(&b'-') {
        i += 1;
    }
    let y0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i - y0 < 4 {
        return false;
    }
    let lit = |i: &mut usize, c: u8| -> bool {
        if b.get(*i) == Some(&c) {
            *i += 1;
            true
        } else {
            false
        }
    };
    if !(lit(&mut i, b'-')
        && digits(&mut i, 2)
        && lit(&mut i, b'-')
        && digits(&mut i, 2))
    {
        return false;
    }
    if b.get(i) == Some(&b'T') {
        i += 1;
        if !(digits(&mut i, 2)
            && lit(&mut i, b':')
            && digits(&mut i, 2)
            && lit(&mut i, b':')
            && digits(&mut i, 2))
        {
            return false;
        }
        if b.get(i) == Some(&b'.') {
            i += 1;
            let f0 = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i == f0 {
                return false;
            }
        }
    }
    match b.get(i) {
        None => true,
        Some(b'Z') => i + 1 == b.len(),
        Some(b'+') | Some(b'-') => {
            i += 1;
            digits(&mut i, 2)
                && lit(&mut i, b':')
                && digits(&mut i, 2)
                && i == b.len()
        }
        _ => false,
    }
}

/// Gives what of a range of raw values no earlier range covers.
///
/// # Arguments
///
/// * `range` - The range, from its lowest value to its highest; a
///             highest below the lowest is the lowest alone.
/// * `taken` - The earlier ranges, each lowest to highest.
///
/// # Returns
///
/// The ranges left, in order.
fn uncovered(range: (i64, i64), taken: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut left = vec![(range.0, range.1.max(range.0))];
    for &(a, b) in taken {
        let mut next = Vec::new();
        for (lo, hi) in left {
            if b < lo || a > hi {
                next.push((lo, hi));
                continue;
            }
            if a > lo {
                next.push((lo, a - 1));
            }
            if b < hi {
                next.push((b + 1, hi));
            }
        }
        left = next;
    }
    left
}

/// Gives the least double not below an integer, which a whole double is at
/// least exactly when it is at least the integer.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// The double.
fn f64_at_least(v: &BigInt) -> f64 {
    // Right for any integer: one past a double's range gives an infinity
    // of its sign, which every finite double compares with as it does
    // with the integer. to_f64 never fails. (Its one caller gives
    // integers of 128 bits.)
    let f = v.to_f64().unwrap_or(f64::INFINITY);
    match BigInt::from_f64(f) {
        Some(b) if &b < v => f.next_up(),
        _ => f,
    }
}

/// Gives the greatest double not above an integer, which a whole double is
/// at most exactly when it is at most the integer.
///
/// # Arguments
///
/// * `v` - The integer.
///
/// # Returns
///
/// The double.
fn f64_at_most(v: &BigInt) -> f64 {
    // Right for any integer, as in f64_at_least.
    let f = v.to_f64().unwrap_or(f64::NEG_INFINITY);
    match BigInt::from_f64(f) {
        Some(b) if &b > v => f.next_down(),
        _ => f,
    }
}

/// Checks an enumeration's labels' values: XTCE says that "values cannot
/// be duplicated", so no two labels' values (or ranges, with a maxValue)
/// may overlap.
///
/// # Arguments
///
/// * `labels` - The labels.
/// * `where_` - What the enumeration is, for error messages.
///
/// # Errors
///
/// Invalid, if two labels share a value.
fn check_label_overlap(labels: &[EnumLabel], where_: &str) -> Result<()> {
    let mut labels: Vec<_> = labels.iter().collect();
    // Stable, so labels of one value keep their order, as in Python.
    labels.sort_by_key(|lab| lab.value);
    // The label with the highest value so far, which any later one that
    // overlaps another overlaps.
    let mut top: Option<(&str, i64)> = None;
    for lab in labels {
        let hi = lab.value.max(lab.max_value);
        if let Some((name, top_hi)) = top {
            if lab.value <= top_hi {
                return invalid(format!(
                    "{where_}: labels {} and {} both have value {}, but XTCE \
                     says that values cannot be duplicated",
                    repr(name),
                    repr(&lab.label),
                    lab.value
                ));
            }
        }
        if top.is_none_or(|(_, top_hi)| hi > top_hi) {
            top = Some((&lab.label, hi));
        }
    }
    Ok(())
}

/// Checks that, on an integer encoding of more than 64 bits, an
/// enumeration's values are in the type a wide integer of that encoding
/// has: for an unsigned encoding, none may be negative.
///
/// # Arguments
///
/// * `vt`     - The enumeration's compiled type, with its labels.
/// * `where_` - What it is, for error messages.
///
/// # Errors
///
/// Invalid, if a label's value is negative and the encoding unsigned.
fn check_wide_labels(vt: &VType, where_: &str) -> Result<()> {
    if !vt.wide() || vt.signed() {
        return Ok(());
    }
    for lab in &vt.labels {
        if lab.value < 0 {
            return invalid(format!(
                "{where_}: label {} has value {}, which its unsigned encoding \
                 can't hold",
                repr(&lab.label),
                lab.value
            ));
        }
    }
    Ok(())
}

/// Checks a boolean encoded as a string: its two strings must differ and
/// fit the encoding.
///
/// # Arguments
///
/// * `vt`     - The boolean's compiled type.
/// * `where_` - What it is, for error messages.
///
/// # Errors
///
/// Unsupported, if the strings are the same, aren't in the character set,
/// contain the termination character or don't fit.
fn check_bool_strings(vt: &VType, where_: &str) -> Result<()> {
    if vt.one_string == vt.zero_string {
        return invalid(format!(
            "{where_}: oneStringValue and zeroStringValue are both {}",
            repr(&vt.one_string)
        ));
    }
    let Encoding::String(e) = &vt.enc else {
        unreachable!("a boolean encoded as a string");
    };
    for s in [&vt.one_string, &vt.zero_string] {
        let Some(b) = encode_text(s, &e.charset) else {
            return invalid(format!(
                "{where_}: {} is not {}",
                repr(s),
                e.charset
            ));
        };
        if let Some(t) = &e.terminator {
            if find_unit(&b, t, code_unit(&e.charset)).is_some() {
                return invalid(format!(
                    "{where_}: {} contains the termination character",
                    repr(s)
                ));
            }
        }
        if e.dyn_.is_none() && b.len() as i64 > wire_cap(vt) {
            return invalid(format!(
                "{where_}: {} does not fit its encoding",
                repr(s)
            ));
        }
        if whole_field(e) && b.len() as i64 != wire_cap(vt) {
            return invalid(format!(
                "{where_}: {} does not fill its fixed size, which has no \
                 TerminationChar",
                repr(s)
            ));
        }
    }
    Ok(())
}

/// One item of a MathOperation's postfix expression, of a calibrator or
/// of a MathAlgorithm.
#[derive(Debug, Clone, Copy)]
pub(crate) enum MItem<'b> {
    /// A ValueOperand.
    Value(&'b str),
    /// A ThisParameterOperand.
    This,
    /// An Operator.
    Op(&'static str),
    /// A ParameterInstanceRefOperand.
    Ref(&'b x::ParameterInstanceRefType),
    /// An operand whose value is checked elsewhere, of an expression that
    /// is only reported as data, whose shape alone is checked here.
    Operand,
}

/// Lists the items of a MathOperationCalibrator.
///
/// # Arguments
///
/// * `mc` - The calibrator.
///
/// # Returns
///
/// Its items, in order.
pub(crate) fn calibrator_items(
    mc: &x::MathOperationCalibratorType,
) -> Vec<MItem<'_>> {
    mc.items
        .iter()
        .map(|i| match i {
            M::ValueOperand(v) => MItem::Value(v),
            M::ThisParameterOperand(_) => MItem::This,
            M::Operator(o) => MItem::Op(o.as_str()),
            M::ParameterInstanceRefOperand(r) => MItem::Ref(r),
        })
        .collect()
}

/// Lists the items of a MathAlgorithm's MathOperation.
///
/// # Arguments
///
/// * `mo` - The MathOperation.
///
/// # Returns
///
/// Its items, in order.
pub(crate) fn triggered_items(
    mo: &x::TriggeredMathOperationType,
) -> Vec<MItem<'_>> {
    use x::TriggeredMathOperationChoice as T;
    mo.items
        .iter()
        .map(|i| match i {
            T::ValueOperand(v) => MItem::Value(v),
            T::ThisParameterOperand(_) => MItem::This,
            T::Operator(o) => MItem::Op(o.as_str()),
            T::ParameterInstanceRefOperand(r) => MItem::Ref(r),
        })
        .collect()
}

/// Lets the application leave out a member that counts an array member of
/// the same aggregate, as Yamcs does (`--match-implementation
/// member-reference:yamcs`): encoding then fills it in from the array's
/// length. Only a plain integer is filled in, from the first array it
/// counts; one that isn't, or counts only arrays further in, must be given.
///
/// # Arguments
///
/// * `members` - The aggregate's members, their counts bound.
fn fill_members(members: &mut [Member]) {
    for at in 0..members.len() {
        let Some(d) = members[at].vtype.dyn_size().cloned() else {
            continue;
        };
        if d.up != 0 || !matches!(members[at].vtype.enc, Encoding::Array(_)) {
            continue;
        }
        let Some(m) = d.member.clone() else { continue };
        let array = members[at].ident.clone();
        let Some(c) = members.iter_mut().find(|x| x.ident == m) else {
            continue;
        };
        let vt = &c.vtype;
        let plain = vt.kind == "int"
            && vt.calibrator.is_none()
            && !vt.wide()
            && matches!(vt.enc, Encoding::Int(_));
        if plain && c.fill.is_none() {
            c.fill = Some(MemberFill { array, size: d });
            c.optional = true;
        }
    }
}
