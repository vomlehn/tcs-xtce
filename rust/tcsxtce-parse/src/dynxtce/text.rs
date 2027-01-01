//! Values as text, and a packet's fields by name.
//!
//! A value's text is what a document's initialValue attribute holds for
//! its type: XTCE's own text for a scalar, such as `42`, `-1.5E0`, a
//! label, a string or hexBinary, and the JSON that XTCE 1.3 gives an
//! array's or an aggregate's initialValue in. Text is read by the same
//! reader that reads a document's initialValue (`compile::criteria` and
//! `compile::json`), with the readings of `--resolve-open` the mission
//! was read with, so that a value given as text at run time means what it
//! would mean in the document. Text is written in that form, and each
//! text written is read back before it is given, so that what is written
//! always reads back as the same value; a value that has no such text,
//! such as NaN in JSON, is refused.
//!
//! Reading and writing text allocate, as the reader does: they are for
//! tools and tests, such as a test script's values, not for a program
//! that mustn't allocate once it has started, which gives and takes
//! [`Datum`]s instead.

use std::fmt;
use std::sync::Arc;

use num_bigint::BigInt;
use num_traits::ToPrimitive;

use crate::compile::criteria::{self, BoolForm, ValueRules};
use crate::compile::json::column_order;
use crate::model::{Count, Encoding, Lit, Step, VType};
use crate::pyfmt::repr;

use crate::dynxtce::api::{value_kind_name, Datum, SetError, Store};
use crate::dynxtce::wide::{self, WideInt};
use crate::dynxtce::{LookupError, Mission, NodeId, SlotId, Slots, Type};

/// Which of a field's values is meant: the engineering value a program
/// works with, or the raw value the packet holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Form {
    /// The engineering value, after calibration, as [`Store::get`] gives
    /// it and [`Store::set`] takes it.
    Engineering,
    /// The raw value, before calibration, as [`Store::get_raw`] gives it
    /// and [`Store::set_raw`] takes it.
    Raw,
}

/// Why a field's value, or a value's text, couldn't be given or got.
/// Each names the field or type as the documents name it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ValueError {
    /// The container or meta-command has no such field.
    Lookup(LookupError),
    /// The text isn't a value of the field's type: what the reader of a
    /// document's initialValue says of it, naming the field.
    Read(String),
    /// The value has no text that reads back as the same value.
    Write {
        /// The field or type, as the documents name it.
        field: String,
        /// Why not, in words.
        why: String,
    },
    /// A value of another kind than the field's was given.
    Kind {
        /// The field or type, as the documents name it.
        field: String,
        /// The kind of value the field holds, one of [`SetError::WANTS`].
        want: &'static str,
        /// The kind of value given, such as `a float`.
        given: &'static str,
    },
    /// The value can't be given to the field, as setting a slot says.
    Set {
        /// The field or type, as the documents name it.
        field: String,
        /// Why not.
        error: SetError,
    },
    /// The field is an aggregate or an array, whose raw value can't be
    /// given or got whole, or whose type can't be found to read its text.
    Whole {
        /// The field, as the documents name it.
        field: String,
    },
    /// The field's raw value was asked for, and it has none yet: it holds
    /// an engineering value, given by the program or by its initialValue,
    /// whose raw value only encoding works out (see
    /// [`crate::dynxtce::RawValue::NotYetEncoded`]). Not a fault.
    NotYetEncoded {
        /// The field, as the documents name it.
        field: String,
    },
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueError::Lookup(e) => write!(f, "{e}"),
            ValueError::Read(m) => f.write_str(m),
            ValueError::Write { field, why } => {
                write!(f, "{field} can't be written as text: {why}")
            }
            ValueError::Kind { field, want, given } => write!(
                f,
                "{field} holds {want} values, and {given} was given: give a \
                 value of its kind"
            ),
            ValueError::Set { field, error } => write!(f, "{field}: {error}"),
            ValueError::Whole { field } => write!(
                f,
                "{field} is an aggregate or an array, which is given and got \
                 whole only as an engineering value, and only where its \
                 type is known; give or get each of its members or \
                 elements by name instead, such as {field}.member or \
                 {field}[0]"
            ),
            ValueError::NotYetEncoded { field } => write!(
                f,
                "{field} has no raw value yet: it holds an engineering value, \
                 calibrated or a time, whose raw value is what encoding \
                 works out from it; pack a packet holding it and unpack \
                 that, or give it a raw value, to have one"
            ),
        }
    }
}

impl std::error::Error for ValueError {}

/// Names the kind of a value, for error messages.
///
/// # Arguments
///
/// * `d` - The value.
///
/// # Returns
///
/// The kind, such as `an integer`.
fn datum_kind(d: Datum<'_>) -> &'static str {
    match d {
        Datum::Int(_) | Datum::Big(_) | Datum::UInt(_) => "an integer",
        Datum::Float(_) => "a float",
        Datum::Enum(_) => "an enumeration's value",
        Datum::Bool(_) => "a boolean",
        Datum::Str(_) => "a string",
        Datum::Binary(_) => "binary data",
        Datum::Time(_) => "a time",
    }
}

/// Converts a value of a type to the literal the reader of a document's
/// values gives for it, taking the kinds of value setting a slot of the
/// type takes.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `d`  - The value.
///
/// # Returns
///
/// The literal, or `None` if the value is of another kind than the
/// type's, or, under `--resolve-open boolean-value:string`, a boolean's
/// text that is neither of its type's strings.
fn datum_lit(vt: &VType, d: Datum<'_>) -> Option<Lit> {
    let time = crate::dynxtce::time_kind(vt).is_some();
    Some(match (vt.kind.as_str(), d) {
        ("int", Datum::Int(i)) => Lit::Int(i.into()),
        ("int", Datum::Big(b)) if vt.wide() => Lit::Int(wide::to_big(b)),
        ("int", Datum::UInt(u)) if vt.wide() => Lit::Int(u.into()),
        ("float", Datum::Float(x)) => Lit::Float(x),
        ("float", Datum::Time(x)) if time => Lit::Float(x),
        ("float", Datum::Int(i)) => Lit::Float(i as f64),
        ("enum", Datum::Enum(i)) => Lit::Int(i.into()),
        ("bool", Datum::Bool(b)) if !vt.bool_text => Lit::Bool(b),
        // Under boolean-value:string a boolean's value is one of its
        // type's two strings, as a slot of the type holds it.
        ("bool", Datum::Str(s)) if vt.bool_text && s == vt.one_string => {
            Lit::Bool(true)
        }
        ("bool", Datum::Str(s)) if vt.bool_text && s == vt.zero_string => {
            Lit::Bool(false)
        }
        ("string", Datum::Str(s)) => Lit::Str(s.to_string()),
        ("binary", Datum::Binary(b)) => Lit::Bytes(b.to_vec()),
        _ => return None,
    })
}

/// Converts a literal the reader of a document's values gives for a
/// scalar type to the value a slot of the type holds: an enumeration's as
/// its value, a time's as a time, an integer too wide for 128 bits as a
/// wide one, and a boolean, under `--resolve-open boolean-value:string`
/// (ambiguous 22), as the text of its oneStringValue or zeroStringValue,
/// as [`crate::dynxtce::api::typed_datum`] gives a slot's value.
///
/// # Arguments
///
/// * `vt`   - The scalar type.
/// * `lit`  - The literal.
/// * `wide` - Room for a wide integer, which the value borrows.
///
/// # Returns
///
/// The value, or `None` for an array's or aggregate's literal, or an
/// integer too wide for any slot.
pub(crate) fn lit_datum<'l>(
    vt: &'l VType,
    lit: &'l Lit,
    wide: &'l mut Option<WideInt>,
) -> Option<Datum<'l>> {
    Some(match lit {
        Lit::Int(b) if vt.kind == "enum" => Datum::Enum(b.to_i128()?),
        // Never reached from a mission: a float type's literals are
        // Lit::Float wherever tcs-xtce makes them. to_f64 never fails;
        // it gives the nearest double, as a float holds any number.
        Lit::Int(b) if vt.kind == "float" => Datum::Float(b.to_f64()?),
        Lit::Int(b) => match b.to_i128() {
            Some(v) if vt.width() <= 128 => Datum::Int(v),
            _ => {
                *wide = Some(wide::from_big(b)?);
                let held: &'l Option<WideInt> = wide;
                Datum::Big(held.as_ref()?)
            }
        },
        Lit::Float(x) if crate::dynxtce::time_kind(vt).is_some() => {
            Datum::Time(*x)
        }
        Lit::Float(x) => Datum::Float(*x),
        // The reader reads a boolean's literal, whichever of the type's
        // strings it is written as, as true or false; under
        // boolean-value:string a slot of the type holds the string.
        Lit::Bool(true) if vt.bool_text => Datum::Str(&vt.one_string),
        Lit::Bool(false) if vt.bool_text => Datum::Str(&vt.zero_string),
        Lit::Bool(b) => Datum::Bool(*b),
        Lit::Str(s) => Datum::Str(s),
        Lit::Bytes(b) => Datum::Binary(b),
        Lit::Array(_) | Lit::Aggregate(_) => return None,
    })
}

/// Says whether two literals of a type are the same value: floats bit for
/// bit, any NaN the same as any other, and an aggregate's members but
/// those a copy fixes, which have no slots.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `a`  - One literal.
/// * `b`  - The other.
///
/// # Returns
///
/// Whether they are the same.
fn same(vt: &VType, a: &Lit, b: &Lit) -> bool {
    match (&vt.enc, a, b) {
        (Encoding::Aggregate(e), Lit::Aggregate(x), Lit::Aggregate(y)) => {
            e.members.iter().enumerate().all(|(i, m)| {
                if m.fixed.is_some() {
                    return true;
                }
                match (x.get(i).and_then(Option::as_ref), y.get(i)) {
                    (None, None | Some(None)) => true,
                    (Some(p), Some(Some(q))) => same(&m.vtype, p, q),
                    _ => false,
                }
            })
        }
        (Encoding::Array(e), Lit::Array(x), Lit::Array(y)) => {
            x.len() == y.len()
                && x.iter().zip(y).all(|(p, q)| same(&e.elem, p, q))
        }
        (_, Lit::Float(x), Lit::Float(y)) => {
            x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
        }
        _ => a == b,
    }
}

/// Lists the scalars of a value of a type in the order its slots hold
/// them, as `expand` in `mod.rs` lays slots out: an aggregate's members
/// in order, but for those a copy fixes, and every element an array may
/// hold, by its place, each with its type and its value, if the value
/// gives one.
///
/// # Arguments
///
/// * `vt`  - The type.
/// * `lit` - The value, or `None` for none.
/// * `out` - Where each scalar's type and value go.
fn scatter<'a>(
    vt: &'a VType,
    lit: Option<&'a Lit>,
    out: &mut Vec<(&'a VType, Option<&'a Lit>)>,
) {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            for (i, m) in e.members.iter().enumerate() {
                if m.fixed.is_some() {
                    continue;
                }
                let ml = match lit {
                    Some(Lit::Aggregate(v)) => {
                        v.get(i).and_then(Option::as_ref)
                    }
                    _ => None,
                };
                scatter(&m.vtype, ml, out);
            }
        }
        Encoding::Array(a) => {
            for place in 0..a.max_count().max(0) as usize {
                let el = match lit {
                    Some(Lit::Array(v)) => v.get(place),
                    _ => None,
                };
                scatter(&a.elem, el, out);
            }
        }
        _ => out.push((vt, lit)),
    }
}

/// Names an element of an array by its indices, as a document names it.
///
/// # Arguments
///
/// * `a`     - The array's encoding.
/// * `place` - The element's place among its slots.
///
/// # Returns
///
/// The indices, such as `[1][2]`.
fn element_name(a: &crate::model::ArrayEnc, place: usize) -> String {
    a.doc_dims()
        .map(|k| format!("[{}]", a.xtce_index(place, k)))
        .collect()
}

/// Builds a value of a type from its scalars, given one at a time in the
/// order [`scatter`] lists them.
///
/// # Arguments
///
/// * `vt`    - The type.
/// * `field` - Names the value, for error messages.
/// * `next`  - Gives the next scalar, of the type given it, or `None` if
///             it has no value.
///
/// # Returns
///
/// The value; `None` if none of its scalars has one. An array whose count
/// varies holds its elements up to the first without a value.
///
/// # Errors
///
/// What `next` gives; Write, for an array of fixed size some of whose
/// elements have values and some don't, or one whose count varies with
/// an element that has a value after one that doesn't.
fn gather(
    vt: &VType,
    field: &str,
    next: &mut dyn FnMut(&VType) -> Result<Option<Lit>, ValueError>,
) -> Result<Option<Lit>, ValueError> {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            let mut out = Vec::with_capacity(e.members.len());
            for m in &e.members {
                out.push(if m.fixed.is_some() {
                    None
                } else {
                    gather(&m.vtype, &format!("{field}.{}", m.name), next)?
                });
            }
            Ok(out
                .iter()
                .any(Option::is_some)
                .then_some(Lit::Aggregate(out)))
        }
        Encoding::Array(a) => {
            let fixed = matches!(a.count, Count::Int(_));
            let mut out = Vec::new();
            let mut gap: Option<usize> = None;
            for place in 0..a.max_count().max(0) as usize {
                let name = format!("{field}{}", element_name(a, place));
                match gather(&a.elem, &name, next)? {
                    Some(v) if gap.is_none() => out.push(v),
                    Some(_) => {
                        let at = gap.expect("an element with no value");
                        return Err(ValueError::Write {
                            field: field.to_string(),
                            why: format!(
                                "element {} has a value, but element {} \
                                 before it has none, and an array's text \
                                 gives its elements in order with none left \
                                 out",
                                element_name(a, place),
                                element_name(a, at)
                            ),
                        });
                    }
                    None => {
                        gap.get_or_insert(place);
                    }
                }
            }
            match gap {
                Some(_) if out.is_empty() && fixed => Ok(None),
                Some(at) if fixed => Err(ValueError::Write {
                    field: field.to_string(),
                    why: format!(
                        "element {} has no value, and the text of an array \
                         of fixed size gives every element",
                        element_name(a, at)
                    ),
                }),
                _ => Ok(Some(Lit::Array(out))),
            }
        }
        _ => next(vt),
    }
}

/// Writes an integer as JSON, as the reader of an initialValue's JSON
/// reads one: in base 10, and within 64 bits, signed or not.
///
/// # Arguments
///
/// * `b`   - The integer.
/// * `out` - Where the text goes.
///
/// # Errors
///
/// Why it can't be: it is outside 64 bits.
fn json_int(b: &BigInt, out: &mut String) -> Result<(), String> {
    if b.to_i64().is_none() && b.to_u64().is_none() {
        return Err(format!(
            "its integer {b} is outside 64 bits, and the JSON of an \
             array's or aggregate's initialValue, as tcs-xtce reads it, \
             holds integers of at most 64 bits"
        ));
    }
    out.push_str(&b.to_string());
    Ok(())
}

/// Writes a string as a JSON string.
///
/// # Arguments
///
/// * `s`   - The string.
/// * `out` - Where the text goes.
fn json_str(s: &str, out: &mut String) {
    out.push_str(&serde_json::Value::from(s).to_string());
}

/// Writes a float in the canonical form of `xs:double`, as
/// [`tcsxtce::numtext::float_to_text`] does.
///
/// # Arguments
///
/// * `x` - The float.
///
/// # Returns
///
/// The text.
fn double_text(x: f64) -> String {
    let mut buf = [0u8; tcsxtce::numtext::NUMBER_TEXT_MAX];
    tcsxtce::numtext::float_to_text(x, &mut buf).to_string()
}

/// Writes binary data as hexBinary, two upper-case digits to a byte.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// The text.
fn hex_text(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02X}")).collect()
}

/// Gives the texts a scalar value may be written as, in the order to try
/// them: the reader of an initialValue reads each of them, but the
/// readings of `--resolve-open` may take some as another value, or
/// refuse them, which reading each back finds.
///
/// # Arguments
///
/// * `vt`  - The scalar type.
/// * `lit` - The value.
/// * `vx`  - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The texts.
///
/// # Errors
///
/// Why the value has no text: a time that none gives.
fn scalar_forms(
    vt: &VType,
    lit: &Lit,
    vx: ValueRules<'_>,
) -> Result<Vec<String>, String> {
    Ok(match (vt.kind.as_str(), lit) {
        ("enum", Lit::Int(x)) => {
            // A label of exactly that value, then the value itself, which
            // a value with no label of its own is written as, though it
            // reads back as no value, as XTCE gives a value as a label
            // (contradictory 10).
            let mut out: Vec<String> = vt
                .labels
                .iter()
                .filter(|l| BigInt::from(l.value) == *x)
                .map(|l| l.label.clone())
                .collect();
            out.push(x.to_string());
            out
        }
        (_, Lit::Int(x)) => vec![x.to_string()],
        (_, Lit::Float(x)) => match criteria::time_text(vt, *x, vx)? {
            Some(t) => vec![t],
            None => vec![double_text(*x)],
        },
        (_, Lit::Bool(b)) => {
            // The type's own string, which a type's initialValue must
            // match (ambiguous 8), then the xs:boolean.
            let own = if *b { &vt.one_string } else { &vt.zero_string };
            let xs = if *b { "true" } else { "false" };
            let mut out = vec![own.clone()];
            if own != xs {
                out.push(xs.to_string());
            }
            out
        }
        // The reader reads C's escapes, of which only a backslash needs
        // one: every other character stands for itself.
        (_, Lit::Str(s)) => vec![s.replace('\\', "\\\\")],
        (_, Lit::Bytes(b)) => vec![hex_text(b)],
        (_, Lit::Array(_) | Lit::Aggregate(_)) => {
            unreachable!("a scalar's value")
        }
    })
}

/// Writes a value as the JSON of an array's or aggregate's
/// initialValue, as `compile::json` reads it.
///
/// # Arguments
///
/// * `vt`  - The value's type.
/// * `lit` - The value.
/// * `vx`  - The leap seconds and resolutions a value is read with.
/// * `out` - Where the text goes.
///
/// # Errors
///
/// Why the value has no such text: a float that isn't finite, an
/// integer outside 64 bits, a time that has no text, or an array of
/// more than one dimension whose size varies, or that
/// `--resolve-open json-dimensions:reject` refuses.
fn json(
    vt: &VType,
    lit: &Lit,
    vx: ValueRules<'_>,
    out: &mut String,
) -> Result<(), String> {
    match (&vt.enc, lit) {
        (Encoding::Aggregate(e), Lit::Aggregate(v)) => {
            out.push('{');
            let mut first = true;
            for (i, m) in e.members.iter().enumerate() {
                let Some(Some(x)) = v.get(i) else { continue };
                if m.fixed.is_some() {
                    continue;
                }
                if !first {
                    out.push_str(", ");
                }
                first = false;
                json_str(&m.name, out);
                out.push_str(": ");
                json(&m.vtype, x, vx, out)?;
            }
            out.push('}');
            Ok(())
        }
        (Encoding::Array(a), Lit::Array(items)) => {
            // The error names a setting with a mark; `write_lit` words it
            // in the caller's terms.
            json_array(a, items, vx, out)
        }
        (_, Lit::Int(x)) if vt.kind == "enum" => {
            // Its label, as a string, where one is exactly its value;
            // else its value, as a string, which reads back as no value,
            // as XTCE gives a value as a label (contradictory 10).
            let label = vt.labels.iter().find(|l| BigInt::from(l.value) == *x);
            match label {
                Some(l) => json_str(&l.label, out),
                None => json_str(&x.to_string(), out),
            }
            Ok(())
        }
        (_, Lit::Int(x)) => json_int(x, out),
        (_, Lit::Float(x)) => {
            if let Some(t) = criteria::time_text(vt, *x, vx)? {
                json_str(&t, out);
            } else if x.is_finite() {
                out.push_str(&double_text(*x));
            } else {
                return Err(format!(
                    "it holds {}, and JSON, which XTCE gives an array's or \
                     aggregate's initialValue in, has no form for NaN or \
                     an infinity",
                    double_text(*x)
                ));
            }
            Ok(())
        }
        (_, Lit::Bool(b)) => {
            out.push_str(if *b { "true" } else { "false" });
            Ok(())
        }
        (_, Lit::Str(s)) => {
            json_str(s, out);
            Ok(())
        }
        (_, Lit::Bytes(b)) => {
            json_str(&hex_text(b), out);
            Ok(())
        }
        _ => Err(format!("its value doesn't match its type {}", vt.key)),
    }
}

/// Writes an array's elements as JSON, nested a level for each dimension
/// in the document's order, the last fastest, as `compile::json` reads
/// them.
///
/// # Arguments
///
/// * `a`     - The array's encoding.
/// * `items` - The elements, by their places among the slots.
/// * `vx`    - The leap seconds and resolutions a value is read with.
/// * `out`   - Where the text goes.
///
/// # Errors
///
/// As [`json`]'s.
fn json_array(
    a: &crate::model::ArrayEnc,
    items: &[Lit],
    vx: ValueRules<'_>,
    out: &mut String,
) -> Result<(), String> {
    let mut shape: Vec<usize> = match &a.count {
        Count::Int(_) if a.shape.len() > 1 => {
            a.shape.iter().map(|n| (*n).max(0) as usize).collect()
        }
        Count::Int(_) => vec![items.len()],
        Count::Dyn(_) if a.sizes.len() > 1 => {
            return Err(
                "it is an array of more than one dimension, one of whose \
                 sizes another value gives, which tcs-xtce doesn't write as \
                 text"
                    .into(),
            )
        }
        Count::Dyn(_) => vec![items.len()],
    };
    if a.column_major {
        shape.reverse();
    }
    if shape.len() > 1 && vx.resolve.is("json-dimensions", "reject") {
        return Err(format!(
            "it is an array of {} dimensions, which XTCE doesn't say whether \
             to write as arrays inside arrays or as one array of every \
             element (ambiguous 18); \x02--resolve-open json-dimensions:nested \
             writes arrays inside arrays",
            shape.len()
        ));
    }
    // The place of the element each JSON row, the last dimension fastest,
    // gives: its own, unless the first dimension varies fastest.
    let mut by_row: Vec<usize> = (0..items.len()).collect();
    if a.column_major {
        let rows = column_order((0..items.len()).collect(), &shape);
        for (place, row) in rows.into_iter().enumerate() {
            by_row[row] = place;
        }
    }
    let mut row = 0;
    json_rows(a, items, &by_row, &shape, &mut row, vx, out)
}

/// Writes one dimension of an array as a JSON array, and the dimensions
/// inside it.
///
/// # Arguments
///
/// * `a`      - The array's encoding.
/// * `items`  - The elements, by their places.
/// * `by_row` - The place of the element of each row.
/// * `shape`  - This dimension's size and those inside it.
/// * `row`    - The next row to write.
/// * `vx`     - The leap seconds and resolutions a value is read with.
/// * `out`    - Where the text goes.
///
/// # Errors
///
/// As [`json`]'s.
fn json_rows(
    a: &crate::model::ArrayEnc,
    items: &[Lit],
    by_row: &[usize],
    shape: &[usize],
    row: &mut usize,
    vx: ValueRules<'_>,
    out: &mut String,
) -> Result<(), String> {
    out.push('[');
    for i in 0..shape[0] {
        if i > 0 {
            out.push_str(", ");
        }
        if shape.len() > 1 {
            json_rows(a, items, by_row, &shape[1..], row, vx, out)?;
        } else {
            json(&a.elem, &items[by_row[*row]], vx, out)?;
            *row += 1;
        }
    }
    out.push(']');
    Ok(())
}

impl Mission {
    /// Gives the leap seconds and resolutions the mission's values are
    /// read with, as a type's own initialValue is read: a boolean one of
    /// its type's strings, which is how a boolean is written (ambiguous
    /// 8).
    ///
    /// # Returns
    ///
    /// The rules.
    fn value_rules(&self) -> ValueRules<'_> {
        ValueRules {
            leap: &self.leap,
            resolve: &self.resolve,
            bools: BoolForm::TypeStrings,
        }
    }

    /// Reads a value of a type from its text, as a document's
    /// initialValue is read.
    ///
    /// # Arguments
    ///
    /// * `vt`   - The type.
    /// * `text` - The text.
    /// * `here` - Names the value, for error messages.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Read, saying what is wrong with the text.
    fn read_lit(
        &self,
        vt: &VType,
        text: &str,
        here: &str,
    ) -> Result<Lit, ValueError> {
        criteria::value_text(vt, text, here, self.value_rules())
            .map_err(|e| ValueError::Read(e.message().to_string()))
    }

    /// Writes a value of a type as text that reads back as the same
    /// value.
    ///
    /// # Arguments
    ///
    /// * `vt`       - The type.
    /// * `lit`      - The value.
    /// * `here`     - Names the value, for error messages.
    /// * `spelling` - The terms an error names a setting in.
    ///
    /// # Returns
    ///
    /// The text.
    ///
    /// # Errors
    ///
    /// Write, if the value has no text in its form, or none that reads
    /// back as it under the mission's readings.
    fn write_lit(
        &self,
        vt: &VType,
        lit: &Lit,
        here: &str,
        spelling: crate::setting::Spelling,
    ) -> Result<String, ValueError> {
        let vx = self.value_rules();
        // The reasons name a setting with a mark; each is worded in the
        // caller's terms here, the one place they leave.
        let fail = |why: String| ValueError::Write {
            field: here.to_string(),
            why: crate::setting::render(&why, spelling),
        };
        let forms = if vt.kind == "array" || vt.kind == "aggregate" {
            let mut s = String::new();
            json(vt, lit, vx, &mut s).map_err(fail)?;
            vec![s]
        } else {
            scalar_forms(vt, lit, vx).map_err(fail)?
        };
        let mut why = String::new();
        for t in forms {
            match criteria::value_text(vt, &t, here, vx) {
                Ok(back) if same(vt, &back, lit) => return Ok(t),
                Ok(_) => {
                    why = format!(
                        "its text {} reads back as another value",
                        repr(&t)
                    )
                }
                Err(e) => {
                    why = format!(
                        "its text {} doesn't read back: {}",
                        repr(&t),
                        e.message()
                    )
                }
            }
        }
        Err(fail(why))
    }

    /// Writes a value of a type as text: what a document's initialValue
    /// attribute holds for a value of the type, XTCE's own text for a
    /// scalar and JSON for an array or an aggregate, which
    /// [`Mission::read_text`] reads back as the same value.
    ///
    /// For a scalar type, give its one value: a time as [`Datum::Time`]
    /// or [`Datum::Float`], and an enumeration's as [`Datum::Enum`]. A
    /// NaN is written as `NaN`, which reads back as a NaN, but not with
    /// its sign or payload. An aggregate member with no value is left out
    /// of the JSON, which reads back as having none only where its type
    /// gives it no initialValue.
    ///
    /// Writing allocates, and reads the text back to check it; it is for
    /// tools, not for programs that mustn't allocate.
    ///
    /// # Arguments
    ///
    /// * `ty`     - The type, which must be this mission's.
    /// * `values` - Its scalars, in the order its slots hold them, as
    ///              [`Mission::value_types`] lists them for a type of fixed
    ///              size; for an array whose count varies, as many as it
    ///              may hold, those past its count `None`. `None` for one
    ///              with no value.
    /// * `out`    - Where the text goes.
    ///
    /// # Errors
    ///
    /// Set with Count, for the wrong number of values; Kind, for a value
    /// of another kind than its type's; Write, if the value has no text,
    /// such as NaN or an infinity in JSON, an integer outside 64 bits in
    /// JSON, a time before 1972 of a type counted from TAI, or an array of
    /// fixed size some of whose elements have no value, or if writing to
    /// `out` failed.
    ///
    /// # Panics
    ///
    /// If the type is another mission's.
    pub fn value_text(
        &self,
        ty: &Type,
        values: &[Option<Datum<'_>>],
        out: &mut dyn fmt::Write,
    ) -> Result<(), ValueError> {
        self.value_text_as(ty, values, out, crate::setting::Spelling::Library)
    }

    /// Writes a value of a type as text, as [`Mission::value_text`]
    /// does, with an error naming any setting the way the caller's front
    /// end writes it.
    ///
    /// # Arguments
    ///
    /// * `ty`       - The type, which must be this mission's.
    /// * `values`   - Its scalars, as [`Mission::value_text`] takes them.
    /// * `out`      - Where the text goes.
    /// * `spelling` - The front end's terms.
    ///
    /// # Errors
    ///
    /// As [`Mission::value_text`]'s.
    ///
    /// # Panics
    ///
    /// If the type is another mission's.
    pub fn value_text_as(
        &self,
        ty: &Type,
        values: &[Option<Datum<'_>>],
        out: &mut dyn fmt::Write,
        spelling: crate::setting::Spelling,
    ) -> Result<(), ValueError> {
        assert_eq!(ty.id.mission, self.id, "a Type of another mission");
        let here = format!("a value of type {}", ty.vt.key);
        let mut leaves = Vec::new();
        scatter(&ty.vt, None, &mut leaves);
        if leaves.len() != values.len() {
            return Err(ValueError::Set {
                field: here,
                error: SetError::Count { want: leaves.len() },
            });
        }
        let mut at = 0;
        let mut next = |vt: &VType| {
            let d = values[at];
            at += 1;
            match d {
                None => Ok(None),
                Some(d) => match (datum_lit(vt, d), d) {
                    (Some(l), _) => Ok(Some(l)),
                    // A boolean's text that is neither of its strings.
                    (None, Datum::Str(_)) if vt.bool_text => {
                        Err(ValueError::Set {
                            field: here.clone(),
                            error: SetError::OutOfRange,
                        })
                    }
                    (None, _) => Err(ValueError::Kind {
                        field: here.clone(),
                        want: value_kind_name(vt),
                        given: datum_kind(d),
                    }),
                },
            }
        };
        let lit = gather(&ty.vt, &here, &mut next)?;
        let Some(lit) = lit else {
            return Err(ValueError::Write {
                field: here,
                why: "it has no value".into(),
            });
        };
        let text = self.write_lit(&ty.vt, &lit, &here, spelling)?;
        out.write_str(&text).map_err(|_| ValueError::Write {
            field: here,
            why: "writing its text where it was to go failed".into(),
        })
    }

    /// Reads a value of a type from its text, in the form
    /// [`Mission::value_text`] writes: what a document's initialValue
    /// attribute holds for a value of the type. It is read as the
    /// documents' initialValues are, with the readings of
    /// `--resolve-open` the mission was read with, such as
    /// `json-dimensions` for an array of more than one dimension and
    /// `json-initial` for JSON in a form Yamcs reads; an aggregate's
    /// members the JSON leaves out start with the type's initialValue.
    /// Binary data whose size, and an array whose count, another value
    /// gives are read whole, as `initial-binary-size:current` and
    /// `initial-array-count:current` read them, whatever the mission's
    /// readings: the text gives its own size.
    ///
    /// Reading allocates; it is for tools, not for programs that mustn't
    /// allocate.
    ///
    /// # Arguments
    ///
    /// * `ty`   - The type, which must be this mission's.
    /// * `text` - The text.
    /// * `each` - Given each scalar's place and value, in the order
    ///            [`Mission::value_text`] takes them, `None` where the text
    ///            gives none, such as an element past an array's count.
    ///
    /// # Returns
    ///
    /// How many scalars it gave.
    ///
    /// # Errors
    ///
    /// Read, saying what is wrong with the text and where.
    ///
    /// # Panics
    ///
    /// If the type is another mission's.
    pub fn read_text(
        &self,
        ty: &Type,
        text: &str,
        each: &mut dyn FnMut(usize, Option<Datum<'_>>),
    ) -> Result<usize, ValueError> {
        assert_eq!(ty.id.mission, self.id, "a Type of another mission");
        let here = format!("a value of type {}", ty.vt.key);
        let lit = self.read_lit(&ty.vt, text, &here)?;
        let mut leaves = Vec::new();
        scatter(&ty.vt, Some(&lit), &mut leaves);
        for (i, (vt, l)) in leaves.iter().enumerate() {
            let mut wide = None;
            let d = l.and_then(|l| lit_datum(vt, l, &mut wide));
            each(i, d);
        }
        Ok(leaves.len())
    }

    /// Names a field of a container or meta-command for error messages.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `name` - The field's name, as given.
    ///
    /// # Returns
    ///
    /// The name, such as `Voltage of /Demo/Housekeeping`.
    fn field_label(&self, node: NodeId, name: &str) -> String {
        if node.mission == self.id {
            format!("{name} of {}", self.nodes[node.index].path)
        } else {
            name.to_string()
        }
    }

    /// Finds the type of a field's whole value, as its slots lay it out.
    ///
    /// # Arguments
    ///
    /// * `node`  - The container or meta-command.
    /// * `name`  - The field's name, which may end in member and index
    ///             steps.
    /// * `slots` - The field's slots.
    ///
    /// # Returns
    ///
    /// The type, or `None` if it can't be found.
    fn field_type(
        &self,
        node: NodeId,
        name: &str,
        slots: Slots,
    ) -> Option<Arc<VType>> {
        let (owner, steps) = match self.entry_owner(node, name).ok()? {
            Some(found) => found,
            None => self.argument_owner(node, name).ok()?,
        };
        let mut vt = owner.vt.clone()?;
        let mut i = 0;
        while i < steps.len() {
            let inner = match (&vt.enc, &steps[i]) {
                (Encoding::Aggregate(a), Step::Name(n)) => {
                    let m = a
                        .members
                        .iter()
                        .find(|m| m.copy.is_empty() && m.name == *n)?;
                    i += 1;
                    m.vtype.clone()
                }
                (Encoding::Array(a), Step::Index(_)) => {
                    // An element is named by an index for each dimension.
                    let r = a.rank();
                    let all = steps
                        .get(i..i + r)?
                        .iter()
                        .all(|s| matches!(s, Step::Index(_)));
                    if !all {
                        return None;
                    }
                    i += r;
                    a.elem.clone()
                }
                _ => return None,
            };
            vt = inner;
        }
        // The type found must lay its value out in those slots.
        let mut leaves = Vec::new();
        scatter(&vt, None, &mut leaves);
        (leaves.len() == slots.len()).then_some(vt)
    }

    /// Finds the slots of a field of a container or meta-command, and the
    /// type its text is read and written as.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `name` - The field's name, which may end in member and index
    ///            steps.
    /// * `form` - Which of its values.
    ///
    /// # Returns
    ///
    /// The slots and the type.
    ///
    /// # Errors
    ///
    /// Lookup, if the node has no such field; Whole, for the raw value of
    /// an aggregate or array, or one whose type can't be found.
    fn field_slots(
        &self,
        node: NodeId,
        name: &str,
        form: Form,
    ) -> Result<(Slots, Arc<VType>), ValueError> {
        let slots = self.entry_slots(node, name).map_err(ValueError::Lookup)?;
        let whole = self.field_type(node, name, slots);
        let scalar = slots.len() == 1
            && whole
                .as_ref()
                .is_none_or(|vt| vt.kind != "array" && vt.kind != "aggregate");
        let first = slots.get(0).map(|s| s.index);
        match (form, first) {
            (Form::Raw, Some(i)) if scalar => {
                Ok((slots, self.slot_raw_types[i].clone()))
            }
            (Form::Engineering, _) if whole.is_some() => {
                Ok((slots, whole.expect("a type")))
            }
            (Form::Engineering, Some(i)) if scalar => {
                Ok((slots, self.slot_types[i].clone()))
            }
            _ => Err(ValueError::Whole {
                field: self.field_label(node, name),
            }),
        }
    }

    /// Turns a refusal of a value by a slot into one naming the field.
    ///
    /// # Arguments
    ///
    /// * `field` - The field, as the documents name it.
    /// * `value` - The value refused.
    /// * `e`     - Why.
    ///
    /// # Returns
    ///
    /// The error.
    fn set_error(field: String, value: Datum<'_>, e: SetError) -> ValueError {
        match e {
            SetError::Kind { want } => ValueError::Kind {
                field,
                want,
                given: datum_kind(value),
            },
            error => ValueError::Set { field, error },
        }
    }

    /// Gives a field of a container or meta-command a value, by its name,
    /// as [`Store::set`] or [`Store::set_raw`] does for its slot.
    ///
    /// # Arguments
    ///
    /// * `store` - The store.
    /// * `node`  - The container or meta-command.
    /// * `name`  - The field's name, as [`Mission::entry`] takes it, which
    ///             may end in member and index steps, such as `Att.q[2]`.
    /// * `form`  - Whether the value is an engineering or a raw value.
    /// * `value` - The value.
    ///
    /// # Errors
    ///
    /// Lookup, if the node has no such scalar field; Kind, if the value is
    /// of another kind than the field's, saying which it takes; Set, as
    /// setting the slot gives, naming the field.
    pub fn set_field(
        &self,
        store: &mut Store,
        node: NodeId,
        name: &str,
        form: Form,
        value: Datum<'_>,
    ) -> Result<(), ValueError> {
        let slot = self.entry(node, name).map_err(ValueError::Lookup)?;
        let got = match form {
            Form::Engineering => store.set(slot, value),
            Form::Raw => store.set_raw(slot, value),
        };
        got.map_err(|e| Self::set_error(self.field_label(node, name), value, e))
    }

    /// Gives a slot's type, or its raw type.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot, which must be this mission's.
    /// * `form` - Which.
    ///
    /// # Returns
    ///
    /// The type.
    fn slot_vt(&self, slot: SlotId, form: Form) -> &VType {
        match form {
            Form::Engineering => &self.slot_types[slot.index],
            Form::Raw => &self.slot_raw_types[slot.index],
        }
    }

    /// Gives a field's value in a store, as a packet of the container or
    /// meta-command has it.
    ///
    /// # Arguments
    ///
    /// * `store` - The store.
    /// * `node`  - The container or meta-command.
    /// * `slot`  - The field's slot.
    /// * `form`  - Which of its values.
    ///
    /// * `field` - The field, as the documents name it, for the error.
    ///
    /// # Returns
    ///
    /// The value, or `None` if it has none.
    ///
    /// # Errors
    ///
    /// NotYetEncoded, for a raw value that encoding hasn't worked out yet.
    fn slot_value<'a>(
        &'a self,
        store: &'a Store,
        node: NodeId,
        slot: SlotId,
        form: Form,
        field: &dyn Fn() -> String,
    ) -> Result<Option<Datum<'a>>, ValueError> {
        match form {
            Form::Engineering => {
                Ok(store.get(slot).or_else(|| self.required(node, slot)))
            }
            Form::Raw => match store.get_raw(slot) {
                crate::dynxtce::RawValue::NotYetEncoded => {
                    Err(ValueError::NotYetEncoded { field: field() })
                }
                r => Ok(r.value()),
            },
        }
    }

    /// Gives a field of a container or meta-command's value, by its name,
    /// as [`Store::get`] or [`Store::get_raw`] gives its slot's. An
    /// engineering value the store lacks, but that a restriction criterion
    /// of the node fixes, such as a base container's identifier, is given
    /// as [`Mission::required`] gives it.
    ///
    /// # Arguments
    ///
    /// * `store` - The store.
    /// * `node`  - The container or meta-command.
    /// * `name`  - The field's name, as [`Mission::entry`] takes it.
    /// * `form`  - Whether to give the engineering or the raw value.
    ///
    /// # Returns
    ///
    /// The value, or `None` if it has none.
    ///
    /// # Errors
    ///
    /// Lookup, if the node has no such scalar field; NotYetEncoded, for a
    /// raw value encoding hasn't worked out yet (see
    /// [`Store::get_raw`]).
    pub fn get_field<'a>(
        &'a self,
        store: &'a Store,
        node: NodeId,
        name: &str,
        form: Form,
    ) -> Result<Option<Datum<'a>>, ValueError> {
        let slot = self.entry(node, name).map_err(ValueError::Lookup)?;
        let field = || self.field_label(node, name);
        self.slot_value(store, node, slot, form, &field)
    }

    /// Gives a field of a container or meta-command a value from its text,
    /// by its name: a scalar's, or an aggregate's or array's whole, read
    /// as [`Mission::read_text`] reads it. Every slot of the field is
    /// checked before any changes, so a refusal leaves the store as it
    /// was; an element past an array's count, or a member with no value,
    /// is left with none.
    ///
    /// Reading allocates; it is for tools, not for programs that mustn't
    /// allocate.
    ///
    /// # Arguments
    ///
    /// * `store` - The store.
    /// * `node`  - The container or meta-command.
    /// * `name`  - The field's name, as [`Mission::entry_slots`] takes it.
    /// * `form`  - Whether the text is an engineering or a raw value; a
    ///             raw value is given for a scalar only.
    /// * `text`  - The text.
    ///
    /// # Errors
    ///
    /// Lookup, if the node has no such field; Whole, for the raw value of
    /// an aggregate or array; Read, saying what is wrong with the text;
    /// Kind or Set, as setting a slot gives, naming the field.
    pub fn set_field_text(
        &self,
        store: &mut Store,
        node: NodeId,
        name: &str,
        form: Form,
        text: &str,
    ) -> Result<(), ValueError> {
        let (slots, vt) = self.field_slots(node, name, form)?;
        let field = self.field_label(node, name);
        let lit = self.read_lit(&vt, text, &field)?;
        let mut leaves = Vec::new();
        scatter(&vt, Some(&lit), &mut leaves);
        let raw = form == Form::Raw;
        // Every slot is checked first, so that a refusal changes none. A
        // value read that no slot of its type holds is refused, never
        // taken as no value.
        let mut wides: Vec<Option<WideInt>> = vec![None; leaves.len()];
        let mut values = Vec::with_capacity(leaves.len());
        for ((slot, (_, l)), wide) in
            slots.iter().zip(&leaves).zip(wides.iter_mut())
        {
            let Some(l) = l else {
                values.push(None);
                continue;
            };
            let at = || self.slots[slot.index].path.clone();
            let d = lit_datum(self.slot_vt(slot, form), l, wide).ok_or_else(
                || ValueError::Set {
                    field: at(),
                    error: SetError::OutOfRange,
                },
            )?;
            store
                .check(slot, d, raw)
                .map_err(|e| Self::set_error(at(), d, e))?;
            values.push(Some(d));
        }
        for (slot, d) in slots.iter().zip(values) {
            match d {
                None => store.clear(slot),
                Some(d) => {
                    let set = if raw {
                        store.set_raw(slot, d)
                    } else {
                        store.set(slot, d)
                    };
                    set.map_err(|e| {
                        let at = self.slots[slot.index].path.clone();
                        Self::set_error(at, d, e)
                    })?;
                }
            }
        }
        Ok(())
    }

    /// Writes a field of a container or meta-command's value as text, by
    /// its name: a scalar's, or an aggregate's or array's whole, as
    /// [`Mission::value_text`] writes it, the values taken as
    /// [`Mission::get_field`] gives them.
    ///
    /// Writing allocates; it is for tools, not for programs that mustn't
    /// allocate.
    ///
    /// # Arguments
    ///
    /// * `store` - The store.
    /// * `node`  - The container or meta-command.
    /// * `name`  - The field's name, as [`Mission::entry_slots`] takes it.
    /// * `form`  - Whether to write the engineering or the raw value; a
    ///             raw value is written for a scalar only.
    /// * `out`   - Where the text goes.
    ///
    /// # Returns
    ///
    /// Whether the field has a value; nothing is written if it hasn't.
    ///
    /// # Errors
    ///
    /// Lookup, if the node has no such field; Whole, for the raw value of
    /// an aggregate or array; NotYetEncoded, for a raw value encoding hasn't
    /// worked out yet (see [`Store::get_raw`]); Write, as
    /// [`Mission::value_text`] gives it.
    pub fn get_field_text(
        &self,
        store: &Store,
        node: NodeId,
        name: &str,
        form: Form,
        out: &mut dyn fmt::Write,
    ) -> Result<bool, ValueError> {
        self.get_field_text_as(
            store,
            node,
            name,
            form,
            out,
            crate::setting::Spelling::Library,
        )
    }

    /// Gets a field's value as text, as [`Mission::get_field_text`]
    /// does, with an error naming any setting the way the caller's front
    /// end writes it.
    ///
    /// # Arguments
    ///
    /// * `store`    - The store.
    /// * `node`     - The container or meta-command.
    /// * `name`     - The field's name.
    /// * `form`     - Whether the value is an engineering or a raw one.
    /// * `out`      - Where the text goes.
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// Whether the field has a value; nothing is written if it hasn't.
    ///
    /// # Errors
    ///
    /// As [`Mission::get_field_text`]'s.
    pub fn get_field_text_as(
        &self,
        store: &Store,
        node: NodeId,
        name: &str,
        form: Form,
        out: &mut dyn fmt::Write,
        spelling: crate::setting::Spelling,
    ) -> Result<bool, ValueError> {
        let (slots, vt) = self.field_slots(node, name, form)?;
        let field = self.field_label(node, name);
        let mut at = 0;
        let mut next = |leaf: &VType| {
            let slot = slots.get(at).expect("a slot for each scalar");
            at += 1;
            let label = || field.clone();
            Ok(self
                .slot_value(store, node, slot, form, &label)?
                .and_then(|d| datum_lit(leaf, d)))
        };
        let Some(lit) = gather(&vt, &field, &mut next)? else {
            return Ok(false);
        };
        let text = self.write_lit(&vt, &lit, &field, spelling)?;
        out.write_str(&text).map_err(|_| ValueError::Write {
            field,
            why: "writing its text where it was to go failed".into(),
        })?;
        Ok(true)
    }
}
