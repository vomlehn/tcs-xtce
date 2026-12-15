//! The JSON that XTCE 1.3 gives an array's or an aggregate's initialValue
//! in: read strictly as RFC 8259 defines it, with serde_json, and turned
//! into a value of the type (undefined 53, ambiguous 18).

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess};

use super::criteria::{scalar_initial, string_initial, ValueRules};
use super::xtype::InitialValue;
use crate::model::{invalid, Count, Encoding, Lit, Result, VType};
use crate::pyfmt::repr;

/// A JSON value, as RFC 8259 defines one, with an object's members kept
/// in the order they are written.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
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
pub fn parse(text: &str) -> std::result::Result<Json, String> {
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
pub fn compound_initial(
    vt: &VType,
    text: &str,
    base: Option<&Lit>,
    where_: &str,
    vx: ValueRules<'_>,
) -> Result<Lit> {
    let here = format!("{where_}'s initialValue");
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
    value(vt, &v, base, &here, vx)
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
        ("bool", _) => wrong("true or false"),
        ("string", Json::Str(s)) => string_initial(vt, s, here),
        ("string", _) => wrong("a string"),
        ("enum", Json::Str(s)) => {
            scalar_initial(vt, InitialValue::Text(s), here, here, vx)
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
    };
    elements(&mut cx, v, &shape, &mut at, &mut out)?;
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
fn column_order(rows: Vec<Lit>, sizes: &[usize]) -> Vec<Lit> {
    let mut placed: Vec<(usize, Lit)> = rows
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
/// Invalid, if a dimension has another number of elements, or an element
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
            return invalid(format!(
                "{}: an array of {} element{} where the array's dimension \
                 has {n}: give one value for each element",
                place(at),
                items.len(),
                if items.len() == 1 { "" } else { "s" },
            ));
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
