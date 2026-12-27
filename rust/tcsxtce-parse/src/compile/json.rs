//! The JSON that XTCE 1.3 gives an array's or an aggregate's initialValue
//! in: read strictly as RFC 8259 defines it, with serde_json, and turned
//! into a value of the type (undefined 53, ambiguous 18). Where Yamcs
//! takes a form the strict reading refuses, `--resolve-open
//! json-initial` says whether it is refused as unsupported or as invalid,
//! and `--match-implementation json-initial:yamcs` reads it as Yamcs does.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess};

use super::criteria::{scalar_initial, string_initial, ValueRules};
use super::xtype::InitialValue;
use crate::model::{invalid, Count, Encoding, Lit, Result, VType};
use crate::pyfmt::repr;

/// A JSON value, as RFC 8259 defines one, with an object's members kept
/// in the order they are written.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number written without a fraction or an exponent, which fits in
    /// 64 bits, signed or not.
    Int(i128),
    /// Any other number.
    Float(f64),
    /// A string, its escapes read.
    Str(String),
    /// An array.
    List(Vec<Json>),
    /// An object: each member's name and value, no name twice.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// Names the kind of JSON value it is, for error messages.
    ///
    /// # Returns
    ///
    /// The name, as RFC 8259 calls it.
    fn kind(&self) -> &'static str {
        match self {
            Json::Null => "null",
            Json::Bool(_) => "true or false",
            Json::Int(_) | Json::Float(_) => "a number",
            Json::Str(_) => "a string",
            Json::List(_) => "an array",
            Json::Object(_) => "an object",
        }
    }
}

/// Builds a [`Json`] from serde's events, refusing an object that names a
/// member twice, which RFC 8259 leaves to the reader.
struct JsonVisitor;

impl<'de> de::Visitor<'de> for JsonVisitor {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> std::result::Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E: de::Error>(self, b: bool) -> std::result::Result<Json, E> {
        Ok(Json::Bool(b))
    }

    fn visit_i64<E: de::Error>(self, i: i64) -> std::result::Result<Json, E> {
        Ok(Json::Int(i.into()))
    }

    fn visit_u64<E: de::Error>(self, i: u64) -> std::result::Result<Json, E> {
        Ok(Json::Int(i.into()))
    }

    fn visit_f64<E: de::Error>(self, x: f64) -> std::result::Result<Json, E> {
        Ok(Json::Float(x))
    }

    fn visit_str<E: de::Error>(self, s: &str) -> std::result::Result<Json, E> {
        Ok(Json::Str(s.to_string()))
    }

    fn visit_string<E: de::Error>(
        self,
        s: String,
    ) -> std::result::Result<Json, E> {
        Ok(Json::Str(s))
    }

    fn visit_seq<A: SeqAccess<'de>>(
        self,
        mut seq: A,
    ) -> std::result::Result<Json, A::Error> {
        let mut out = Vec::new();
        while let Some(v) = seq.next_element::<Json>()? {
            out.push(v);
        }
        Ok(Json::List(out))
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> std::result::Result<Json, A::Error> {
        let mut out: Vec<(String, Json)> = Vec::new();
        while let Some(k) = map.next_key::<String>()? {
            if out.iter().any(|(n, _)| *n == k) {
                return Err(de::Error::custom(format!(
                    "member {} is given twice",
                    repr(&k)
                )));
            }
            let v = map.next_value::<Json>()?;
            out.push((k, v));
        }
        Ok(Json::Object(out))
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Json, D::Error> {
        d.deserialize_any(JsonVisitor)
    }
}

/// Reads a JSON text, strictly: RFC 8259's grammar, with nothing after
/// the value but white space, and no object member named twice.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// What is wrong with it and where, as serde_json says.
pub(crate) fn parse(text: &str) -> std::result::Result<Json, String> {
    let mut d = serde_json::Deserializer::from_str(text);
    let v = Json::deserialize(&mut d).map_err(|e| e.to_string())?;
    d.end().map_err(|e| e.to_string())?;
    Ok(v)
}

/// Reads the initialValue of an array or an aggregate, which XTCE gives
/// in JSON, as a value of its type.
///
/// # Arguments
///
/// * `vt`     - The array's or aggregate's type.
/// * `text`   - The initialValue.
/// * `base`   - The value a member the JSON doesn't give starts with
///              otherwise: the type's own initialValue, read, for a
///              parameter's, argument's or member's, or `None` for the
///              type's, whose members then start with their own.
/// * `where_` - What has it, for error messages.
/// * `vx`     - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value: a [`Lit::Array`] or a [`Lit::Aggregate`].
///
/// # Errors
///
/// Invalid, if it isn't JSON, or isn't a value of the type; and as
/// `--resolve-open initial-array-count` says for an array whose count
/// another value gives, and `--resolve-open json-dimensions` for an array
/// of more than one dimension.
pub(crate) fn compound_initial(
    vt: &VType,
    text: &str,
    base: Option<&Lit>,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    compound_value(vt, text, base, &format!("{where_}'s initialValue"), vx)
}

/// Reads an array's or an aggregate's value from the JSON XTCE gives its
/// initialValue in, as [`compound_initial`] does, naming it as the
/// caller does: for a value a program gives as text while it runs.
///
/// # Arguments
///
/// * `vt`   - The array's or aggregate's type.
/// * `text` - The JSON.
/// * `base` - The value a member the JSON doesn't give starts with
///            otherwise, as [`compound_initial`]'s.
/// * `here` - Names the value, for error messages.
/// * `vx`   - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value, as [`compound_initial`] gives it.
///
/// # Errors
///
/// As [`compound_initial`]'s.
pub(crate) fn compound_value(
    vt: &VType,
    text: &str,
    base: Option<&Lit>,
    here: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let v = match parse(text) {
        Ok(v) => v,
        Err(e) => {
            return invalid(format!(
                "{here}: value {} is not JSON as RFC 8259 defines it: {e}. \
                 XTCE gives an {}'s initialValue in JSON, such as {}",
                repr(text),
                vt.kind,
                if vt.kind == "array" {
                    "[1, 2, 3]"
                } else {
                    "{\"member1\": 2, \"member2\": \"foo\"}"
                }
            ))
        }
    };
    value(vt, &v, base, here, vx)
}

/// Reads the whole value of an array or an aggregate that an
/// ArgumentAssignment's argumentValue gives, as `--resolve-open
/// assignment-whole-value:json` reads it (undefined 179): in the JSON XTCE
/// gives an initialValue in, read as [`compound_initial`] reads one, but
/// with every member of each aggregate given, as an assignment fixes the
/// whole value and nothing else may give a member's.
///
/// # Arguments
///
/// * `vt`   - The argument's type, an array or an aggregate.
/// * `text` - The argumentValue.
/// * `here` - Names the assignment, for error messages.
/// * `vx`   - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value: a [`Lit::Array`] or a [`Lit::Aggregate`].
///
/// # Errors
///
/// Invalid, if it isn't JSON, leaves out a member of an aggregate, or
/// isn't a value of the type; and as [`compound_initial`] says for an
/// array of more than one dimension.
pub fn whole_argument_value(
    vt: &VType,
    text: &str,
    here: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let v = match parse(text) {
        Ok(v) => v,
        Err(e) => {
            return invalid(format!(
                "{here}: argumentValue {} is not JSON as RFC 8259 defines \
                 it: {e}. Under \u{2}--resolve-open \
                 assignment-whole-value:json the whole value of {} type {} \
                 is written in JSON, as an initialValue is, such as {}",
                repr(text),
                super::commands::a_kind(&vt.kind),
                vt.key,
                if vt.kind == "array" {
                    "[1, 2, 3]"
                } else {
                    "{\"member1\": 2, \"member2\": \"foo\"}"
                }
            ))
        }
    };
    every_member(vt, &v, here)?;
    value(vt, &v, None, here, vx)
}

/// Checks that a JSON value names every member of each aggregate in it,
/// for a value that must give the whole of its type (see
/// [`whole_argument_value`]). A JSON value not of the type's form is left
/// for [`value`] to refuse.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `v`    - The JSON value.
/// * `here` - Names the value, for error messages.
///
/// # Errors
///
/// Invalid, naming the member left out and where.
fn every_member(vt: &VType, v: &Json, here: &str) -> Result<()> {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Json::Object(o)) => {
            for m in &e.members {
                let Some((_, mv)) = o.iter().find(|(n, _)| *n == m.name) else {
                    return invalid(format!(
                        "{here}: the value of aggregate type {} leaves out \
                         member {}, and an argumentValue gives every \
                         member of the whole value it assigns: add {}",
                        vt.key,
                        repr(&m.name),
                        repr(&m.name)
                    ));
                };
                every_member(
                    &m.vtype,
                    mv,
                    &format!("{here}, member {}", m.name),
                )?;
            }
            Ok(())
        }
        (Encoding::Array(a), Json::List(_)) => {
            every_element(&a.elem, v, a.dims.max(1) as usize, here)
        }
        _ => Ok(()),
    }
}

/// Checks each element of a JSON array, and of the arrays inside it that
/// hold an array type's further dimensions, as [`every_member`] does.
///
/// # Arguments
///
/// * `elem` - The array type's element type.
/// * `v`    - The JSON array, or an element.
/// * `dims` - The dimensions `v` holds, 0 for an element.
/// * `here` - Names the value, for error messages.
///
/// # Errors
///
/// As [`every_member`]'s.
fn every_element(
    elem: &VType,
    v: &Json,
    dims: usize,
    here: &str,
) -> Result<()> {
    match v {
        Json::List(items) if dims > 0 => {
            for (i, item) in items.iter().enumerate() {
                every_element(elem, item, dims - 1, &format!("{here}[{i}]"))?;
            }
            Ok(())
        }
        _ if dims == 0 => every_member(elem, v, here),
        // One array where a dimension's arrays are nested is left for
        // reading the value, under json-dimensions, to say.
        _ => Ok(()),
    }
}

/// The issue, and the departure, of what Yamcs reads in an initialValue's
/// JSON that the strict reading refuses (undefined 53).
const ISSUE: &str = "json-initial";

/// Says what becomes of a form of a JSON initialValue that Yamcs reads and
/// the strict reading refuses: Yamcs's reading, under
/// `--match-implementation json-initial:yamcs`; else a refusal, as
/// unsupported under `--resolve-open json-initial:reject` and as invalid
/// under `json-initial:strict`.
///
/// # Arguments
///
/// * `vx`     - The resolutions a value is read with.
/// * `here`   - Names the value, for error messages.
/// * `what`   - The form found, for the unsupported refusal.
/// * `strict` - The invalid refusal's text.
///
/// # Returns
///
/// `Ok(())` if Yamcs's reading is to be taken.
///
/// # Errors
///
/// Unsupported or Invalid, as above.
fn yamcs_form(
    vx: ValueRules<'_>,
    here: &str,
    what: &str,
    strict: String,
) -> Result<()> {
    if vx.resolve.departs(ISSUE).is_some() {
        return Ok(());
    }
    if vx.resolve.is(ISSUE, "reject") {
        return crate::resolve::rejected(
            ISSUE,
            here,
            &format!(
                "{what}, which Yamcs reads and a strict reading of XTCE's \
                 \"JSON syntax\" refuses (undefined 53); \
                 \x02--match-implementation json-initial:yamcs reads it as \
                 Yamcs does"
            ),
        );
    }
    invalid(strict)
}

/// Reads a string as a boolean type's oneStringValue or zeroStringValue,
/// as Yamcs does: either exactly, the first first, or else ignoring case,
/// character by character, as Java's `equalsIgnoreCase` does.
///
/// # Arguments
///
/// * `vt` - The boolean type.
/// * `s`  - The string.
///
/// # Returns
///
/// The value it names, if it names one.
fn bool_string(vt: &VType, s: &str) -> Option<bool> {
    let fold = |a: &str, b: &str| {
        // One character's case mapping, where it is one character.
        let one = |m: &mut dyn Iterator<Item = char>| {
            let c = m.next();
            c.filter(|_| m.next().is_none())
        };
        a.chars().count() == b.chars().count()
            && a.chars().zip(b.chars()).all(|(x, y)| {
                x == y
                    || one(&mut x.to_uppercase()) == one(&mut y.to_uppercase())
                    || one(&mut x.to_lowercase()) == one(&mut y.to_lowercase())
            })
    };
    if s == vt.one_string {
        Some(true)
    } else if s == vt.zero_string {
        Some(false)
    } else if fold(s, &vt.one_string) {
        Some(true)
    } else if fold(s, &vt.zero_string) {
        Some(false)
    } else {
        None
    }
}

/// Turns a JSON value into a value of a type.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `v`    - The JSON value.
/// * `base` - For an aggregate, the value a member the JSON doesn't give
///            starts with otherwise, as [`compound_initial`]'s.
/// * `here` - Names the value, for error messages.
/// * `vx`   - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// As [`compound_initial`]'s.
fn value(
    vt: &VType,
    v: &Json,
    base: Option<&Lit>,
    here: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let wrong = |want: &str| -> Result<Lit> {
        invalid(format!(
            "{here}: found {} where {} type {} takes {want}",
            v.kind(),
            vt.kind,
            vt.key
        ))
    };
    match (vt.kind.as_str(), v) {
        ("array", Json::List(_)) => array(vt, v, here, vx),
        ("array", _) => wrong("an array, such as [1, 2, 3]"),
        ("aggregate", Json::Object(o)) => aggregate(vt, o, base, here, vx),
        ("aggregate", _) => wrong("an object, such as {\"member1\": 2}"),
        ("int", Json::Int(i)) => scalar_initial(
            vt,
            InitialValue::Text(&i.to_string()),
            here,
            here,
            vx,
        ),
        ("int", _) => wrong("a number without a fraction or exponent"),
        ("float", _) if crate::dynxtce::time_kind(vt).is_some() => match v {
            Json::Str(s) => {
                scalar_initial(vt, InitialValue::Text(s), here, here, vx)
            }
            _ => wrong("a string, in XTCE's form for a time"),
        },
        ("float", Json::Int(i)) => {
            scalar_initial(vt, InitialValue::Float(*i as f64), here, here, vx)
        }
        ("float", Json::Float(x)) => {
            scalar_initial(vt, InitialValue::Float(*x), here, here, vx)
        }
        ("float", _) => wrong("a number"),
        ("bool", Json::Bool(b)) => Ok(Lit::Bool(*b)),
        // Yamcs reads a boolean as one of its type's strings, ignoring
        // case.
        ("bool", Json::Str(s)) if bool_string(vt, s).is_some() => {
            yamcs_form(
                vx,
                here,
                &format!(
                    "found the string {}, one of boolean type {}'s strings \
                     {} and {} ignoring case, where JSON has true or false",
                    repr(s),
                    vt.key,
                    repr(&vt.one_string),
                    repr(&vt.zero_string)
                ),
                format!(
                    "{here}: found a string where bool type {} takes true \
                     or false",
                    vt.key
                ),
            )?;
            Ok(Lit::Bool(bool_string(vt, s).expect("a string of the type")))
        }
        ("bool", _) => wrong("true or false"),
        ("string", Json::Str(s)) => string_initial(vt, s, here),
        ("string", _) => wrong("a string"),
        ("enum", Json::Str(s)) => {
            scalar_initial(vt, InitialValue::Text(s), here, here, vx)
        }
        // Yamcs reads a number as the label its digits spell.
        ("enum", Json::Int(i))
            if vt.labels.iter().any(|l| l.label == i.to_string()) =>
        {
            let label = i.to_string();
            yamcs_form(
                vx,
                here,
                &format!(
                    "found the number {label}, which spells a label of \
                     enumerated type {}, where JSON has a string",
                    vt.key
                ),
                format!(
                    "{here}: found a number where enum type {} takes a \
                     string, one of its labels",
                    vt.key
                ),
            )?;
            let l = vt.labels.iter().find(|l| l.label == label);
            Ok(Lit::Int(l.expect("a label").value.into()))
        }
        ("enum", _) => wrong("a string, one of its labels"),
        (_, Json::Str(s)) => {
            scalar_initial(vt, InitialValue::Text(s), here, here, vx)
        }
        _ => wrong("a string of hexadecimal digits"),
    }
}

/// Turns a JSON array into a value of an array type: one element for
/// each the type has, the last index fastest, as XTCE lays arrays out.
/// Where another value gives the size of a dimension, under
/// `--resolve-open initial-array-count:current`, that dimension takes as
/// many as the JSON gives, the same in each of its arrays, for
/// [`super::fit`] to fit where that value is known.
///
/// # Arguments
///
/// * `vt`   - The array type.
/// * `v`    - The JSON array.
/// * `here` - Names the value, for error messages.
/// * `vx`   - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// A [`Lit::Array`].
///
/// # Errors
///
/// As [`compound_initial`]'s.
fn array(vt: &VType, v: &Json, here: &str, vx: ValueRules<'_>) -> Result<Lit> {
    let Encoding::Array(a) = &vt.enc else {
        unreachable!("an array type's encoding is an array's")
    };
    let mut shape: Vec<Option<i64>> = match &a.count {
        Count::Int(_) if a.shape.len() > 1 => {
            a.shape.iter().map(|n| Some(*n)).collect()
        }
        Count::Int(count) => vec![Some(*count)],
        Count::Dyn(d) => {
            if vx.resolve.is(super::fit::ARRAY_ISSUE, "reject") {
                return crate::resolve::rejected(
                    super::fit::ARRAY_ISSUE,
                    here,
                    &format!(
                        "an initialValue of array type {}, whose count {} \
                         gives, where XTCE doesn't say what count to fit it \
                         to (undefined 62)",
                        vt.key,
                        repr(&d.name)
                    ),
                );
            }
            if a.sizes.len() > 1 {
                a.sizes.clone()
            } else {
                vec![None]
            }
        }
    };
    if a.column_major {
        // Its dimensions are listed last first; the JSON nests them in
        // the document's order.
        shape.reverse();
    }
    if shape.len() > 1 && vx.resolve.is("json-dimensions", "reject") {
        return crate::resolve::rejected(
            "json-dimensions",
            here,
            &format!(
                "a value of array type {} of {} dimensions, which XTCE \
                 doesn't say whether to write as arrays inside arrays or as \
                 one array of every element (ambiguous 18)",
                vt.key,
                shape.len()
            ),
        );
    }
    let mut out = Vec::new();
    let mut at = Vec::with_capacity(shape.len());
    let mut seen = None;
    let mut cx = Dims {
        elem: a.elem.as_ref(),
        here,
        vx,
        seen: &mut seen,
        sized: true,
    };
    elements(&mut cx, v, &shape, &mut at, &mut out)?;
    if !cx.sized {
        // Yamcs keeps such an array, and refuses to send it; it starts
        // empty, so that encoding it before the program sets it fails
        // with BadSize.
        return Ok(Lit::Array(Vec::new()));
    }
    if a.column_major {
        let sizes: Vec<usize> = shape
            .iter()
            .map(|s| s.map_or(seen.unwrap_or(0), |n| n as usize))
            .collect();
        out = column_order(out, &sizes);
    }
    Ok(Lit::Array(out))
}

/// Puts the elements of an array, read with the document's last
/// dimension varying fastest, in the order an array laid out with its
/// first dimension fastest holds them.
///
/// # Arguments
///
/// * `rows`  - The elements, the last dimension fastest.
/// * `sizes` - Each dimension's size, in the document's order.
///
/// # Returns
///
/// The elements, the first dimension fastest.
pub(crate) fn column_order<T>(rows: Vec<T>, sizes: &[usize]) -> Vec<T> {
    let mut placed: Vec<(usize, T)> = rows
        .into_iter()
        .enumerate()
        .map(|(row, x)| {
            // The row-major place's indices, last first, give the
            // column-major place.
            let (mut rest, mut at, mut stride) = (row, 0, 1);
            let mut strides = vec![0; sizes.len()];
            for (k, s) in sizes.iter().enumerate() {
                strides[k] = stride;
                stride *= s;
            }
            for k in (0..sizes.len()).rev() {
                let s = sizes[k].max(1);
                at += (rest % s) * strides[k];
                rest /= s;
            }
            (at, x)
        })
        .collect();
    placed.sort_by_key(|(at, _)| *at);
    placed.into_iter().map(|(_, x)| x).collect()
}

/// What reading the elements of an array's dimensions keeps.
struct Dims<'a, 'v> {
    /// The elements' type.
    elem: &'a VType,
    /// Names the value, for error messages.
    here: &'a str,
    /// The leap seconds and resolutions a value is read with.
    vx: ValueRules<'v>,
    /// The size of the dimension another value gives, once one of its
    /// arrays has given it.
    seen: &'a mut Option<usize>,
    /// False once a fixed dimension was given another number of elements,
    /// which `--match-implementation json-initial:yamcs` reads.
    sized: bool,
}

/// Reads the elements of one dimension of a JSON array, and those of the
/// dimensions inside it, in order.
///
/// # Arguments
///
/// * `cx`    - The elements' type, and what reading keeps.
/// * `v`     - The JSON array of this dimension.
/// * `shape` - The size of this dimension and of each inside it, `None`
///             for the one another value gives.
/// * `at`    - The indices of the dimensions outside this one, from 0.
/// * `out`   - Receives the elements.
///
/// # Errors
///
/// Invalid, if a dimension has another number of elements, unless
/// `--resolve-open json-initial:reject` refuses that as unsupported or
/// `--match-implementation json-initial:yamcs` reads it; or if an element
/// isn't a value of the type.
fn elements(
    cx: &mut Dims<'_, '_>,
    v: &Json,
    shape: &[Option<i64>],
    at: &mut Vec<usize>,
    out: &mut Vec<Lit>,
) -> Result<()> {
    let here = cx.here;
    let place = |at: &[usize]| -> String {
        let idx: String = at.iter().map(|i| format!("[{i}]")).collect();
        if idx.is_empty() {
            here.to_string()
        } else {
            format!("{here}, element {idx}")
        }
    };
    let Json::List(items) = v else {
        let n = match shape[0] {
            Some(n) => format!("{n} elements"),
            None => "elements".into(),
        };
        return invalid(format!(
            "{}: found {} where an array of {n}, one dimension of the \
             array, belongs",
            place(at),
            v.kind(),
        ));
    };
    let want = match shape[0] {
        Some(n) => Some(n),
        // The dimension another value gives: as many as its first array.
        None => cx.seen.map(|n| n as i64),
    };
    match want {
        Some(n) if items.len() as i64 != n => {
            let found = format!(
                "an array of {} element{}",
                items.len(),
                if items.len() == 1 { "" } else { "s" },
            );
            let strict = format!(
                "{}: {found} where the array's dimension has {n}: give one \
                 value for each element",
                place(at),
            );
            if shape[0].is_none() {
                return invalid(strict);
            }
            // Yamcs reads an array of any length, and then refuses to
            // send one of another size than its type's.
            yamcs_form(
                cx.vx,
                &place(at),
                &format!(
                    "found {found} where the array's dimension has {n}, \
                     and an array of another size can't be encoded"
                ),
                strict,
            )?;
            // Its elements are still read, as Yamcs reads them.
            cx.sized = false;
        }
        None => *cx.seen = Some(items.len()),
        _ => {}
    }
    for (i, item) in items.iter().enumerate() {
        at.push(i);
        if shape.len() > 1 {
            elements(cx, item, &shape[1..], at, out)?;
        } else {
            // An array's initialValue makes its element type's ignored,
            // as the schema says, so a member of an aggregate element the
            // JSON doesn't give starts with the member's own.
            out.push(value(cx.elem, item, None, &place(at), cx.vx)?);
        }
        at.pop();
    }
    Ok(())
}

/// Turns a JSON object into a value of an aggregate type.
///
/// # Arguments
///
/// * `vt`   - The aggregate type.
/// * `o`    - The JSON object's members.
/// * `base` - The value a member the JSON doesn't give starts with
///            otherwise, as [`compound_initial`]'s.
/// * `here` - Names the value, for error messages.
/// * `vx`   - The leap seconds and resolutions a value is read with.
///
/// # Returns
///
/// A [`Lit::Aggregate`].
///
/// # Errors
///
/// Invalid, if it names a member the type doesn't have, or a member's
/// value isn't one of its type.
fn aggregate(
    vt: &VType,
    o: &[(String, Json)],
    base: Option<&Lit>,
    here: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let Encoding::Aggregate(e) = &vt.enc else {
        unreachable!("an aggregate type's encoding is an aggregate's")
    };
    for (name, _) in o {
        if !e.members.iter().any(|m| m.name == *name) {
            let names: Vec<&str> =
                e.members.iter().map(|m| m.name.as_str()).collect();
            return invalid(format!(
                "{here}: aggregate type {} has no member {}; its members \
                 are {}",
                vt.key,
                repr(name),
                names.join(", ")
            ));
        }
    }
    let mut out = Vec::with_capacity(e.members.len());
    for (i, m) in e.members.iter().enumerate() {
        let below = match base {
            Some(Lit::Aggregate(b)) => b.get(i).cloned().flatten(),
            _ => m.initial.clone(),
        };
        out.push(match o.iter().find(|(n, _)| *n == m.name) {
            Some((_, v)) => Some(value(
                &m.vtype,
                v,
                below.as_ref(),
                &format!("{here}, member {}", m.name),
                vx,
            )?),
            None => below,
        });
    }
    Ok(Lit::Aggregate(out))
}
