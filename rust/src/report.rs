//! The size report: the bits each packet field uses on the wire, and the
//! bits it needs. Ported from the Python parser's `report.py`, which it
//! replaced, giving the same text.
//!
//! The report reads only the mission's XTCE document. A field's need comes
//! from what the document says about its values:
//!
//! - an integer needs the fewest bits that hold its `ValidRange` (for an
//!   argument, the union of its `ValidRangeSet`) in the same encoding, or
//!   as unsigned when the range has no negative values;
//! - an enumeration needs the bits for its smallest and largest listed
//!   values;
//! - a boolean needs one bit;
//! - an array or repeated entry needs its most elements times the need of
//!   one element;
//! - an aggregate needs the sum of its members' needs.
//!
//! Little-endian encodings must be whole bytes, so their need is rounded
//! up. Integers without a `ValidRange`, floats, and binary fields have no
//! stated need. Fixed-size strings are flagged because shorter strings are
//! padded, and bits skipped by `LocationInContainerInBits` are counted
//! separately. The `sizeInBits` and `signed` attributes of engineering
//! types are only hints in XTCE, so they are not used.

use std::collections::{BTreeSet, HashMap};

use tcsxtce_parse::compile::layout::{max_bits, own_bits};
use tcsxtce_parse::compile::types::item_bits;
use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    walk, Count, Encoding, Item, Mission, Node, Order, Records, VType,
};
use tcsxtce_parse::pyfmt;

/// Writes a number of bytes.
///
/// # Arguments
///
/// * `n` - The number.
///
/// # Returns
///
/// `1 byte`, or `n bytes`.
fn nbytes(n: i64) -> String {
    if n == 1 {
        format!("{n} byte")
    } else {
        format!("{n} bytes")
    }
}

/// Gives the bits of a number's binary digits, as Python's
/// `int.bit_length` does.
///
/// # Arguments
///
/// * `n` - The number.
///
/// # Returns
///
/// The bits of its magnitude, 0 for 0.
fn bit_length(n: i128) -> i64 {
    i64::from(128 - n.unsigned_abs().leading_zeros())
}

/// Finds the bits that hold every value in a range in an integer
/// encoding.
///
/// # Arguments
///
/// * `lo`       - The smallest value.
/// * `hi`       - The largest value.
/// * `encoding` - The XTCE integer encoding: `unsigned`, `BCD`, `packedBCD`,
///                `twosComplement`, or a sign-magnitude or ones' complement
///                one.
///
/// # Returns
///
/// The bits, at least 2 for a signed encoding, or `None` if the encoding
/// cannot hold `lo` (an unsigned or BCD one, below 0).
pub fn bits_for(lo: i64, hi: i64, encoding: &str) -> Option<i64> {
    let (lo, hi) = (i128::from(lo), i128::from(hi));
    match encoding {
        "unsigned" => (lo >= 0).then(|| bit_length(hi).max(1)),
        "BCD" | "packedBCD" => {
            // A decimal digit in a byte, or in a nibble, two to a byte:
            // whole bytes either way.
            let digits = (hi.to_string().len() as i64).max(1);
            let bytes = if encoding == "BCD" {
                digits
            } else {
                (digits + 1) / 2
            };
            (lo >= 0).then(|| 8 * bytes)
        }
        "twosComplement" => {
            let pos = if hi >= 0 { bit_length(hi) } else { 0 };
            let neg = if lo < 0 { bit_length(-lo - 1) } else { 0 };
            // The parser does not support 1-bit signed integers.
            Some((pos.max(neg) + 1).max(2))
        }
        // Sign-magnitude and ones' complement: the same range either way.
        _ => Some((bit_length(lo.abs().max(hi.abs())) + 1).max(2)),
    }
}

/// One row of a packet's table: a field, or a FixedValueEntry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The field's name.
    pub name: String,
    /// The qualified name of its type.
    pub vtype: String,
    /// The bits it uses on the wire.
    pub bits: i64,
    /// The bits the document says it needs, if it says.
    pub need: Option<i64>,
    /// Why it needs what it does.
    pub note: String,
    /// Whether it is a constant: fixed by a criterion, or a
    /// FixedValueEntry.
    pub fixed: bool,
}

impl Row {
    /// Gives the bits right-sizing the field would save.
    ///
    /// # Returns
    ///
    /// Its bits less its need, or 0 when it has no stated need.
    pub fn saving(&self) -> i64 {
        self.need.map_or(0, |n| self.bits - n)
    }
}

/// Works out the bits a field needs from what the document says about its
/// values (see the module documentation).
///
/// # Arguments
///
/// * `vt`   - The field's value type.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The bits it needs, or `None` if the document doesn't say, and why, for
/// the report's note (possibly empty).
pub fn need(vt: &VType, recs: &Records) -> (Option<i64>, String) {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            let needs: Vec<Option<i64>> =
                e.members.iter().map(|m| need(&m.vtype, recs).0).collect();
            let what = format!("aggregate of {} members", needs.len());
            if needs.contains(&None) {
                let unknown: Vec<&str> = e
                    .members
                    .iter()
                    .zip(&needs)
                    .filter(|(_, n)| n.is_none())
                    .map(|(m, _)| m.name.as_str())
                    .collect();
                return (
                    None,
                    format!(
                        "{what}; no stated need for {}",
                        unknown.join(", ")
                    ),
                );
            }
            return (Some(needs.iter().flatten().sum()), what);
        }
        Encoding::Array(e) => {
            let (n, why) = need(&e.elem, recs);
            let count = e.max_count();
            let what = match &e.count {
                Count::Int(_) => format!("{count} values"),
                Count::Dyn(d) => format!(
                    "up to {count} values (count from {})",
                    d.source(recs)
                ),
            };
            return match n {
                None => {
                    let parts: Vec<&str> = [what.as_str(), why.as_str()]
                        .into_iter()
                        .filter(|x| !x.is_empty())
                        .collect();
                    (None, parts.join("; "))
                }
                Some(n) => (
                    Some(n * count + e.max_gap() * (count - 1).max(0)),
                    format!("{what}, each {why}"),
                ),
            };
        }
        _ => {}
    }
    if let Some(d) = vt.dyn_size() {
        return (
            None,
            format!("size from {}, at most {}", d.source(recs), nbytes(d.max)),
        );
    }
    let e = &vt.enc;
    match e {
        Encoding::Xform(_) => {
            return (None, "made by transform algorithms".into());
        }
        _ => {}
    }
    if vt.kind == "int" && vt.calibrator.is_some() {
        return (
            None,
            "calibrated, so its range does not bound the encoding".into(),
        );
    }
    if vt.kind == "bool" && matches!(e, Encoding::String(_)) {
        return (Some(1), "boolean, encoded as a string".into());
    }
    let (mut n, mut why) = if vt.kind == "bool" {
        (1, "boolean".to_string())
    } else if vt.kind == "int" || vt.kind == "enum" {
        let (lo, hi, why) = if vt.kind == "int" {
            let Some((lo, hi)) = vt.valid_range else {
                return (None, "no ValidRange".into());
            };
            (lo, hi, format!("ValidRange {lo}..{hi}"))
        } else {
            if vt.labels.is_empty() {
                return (None, "no enumeration values".into());
            }
            let lo = vt.labels.iter().map(|l| l.value).min().unwrap_or(0);
            let hi = vt.labels.iter().map(|l| l.max_value).max().unwrap_or(0);
            (lo, hi, format!("values {lo}..{hi}"))
        };
        let Encoding::Int(ie) = e else {
            panic!("an integer or enumeration not encoded as an integer")
        };
        let n = match bits_for(lo, hi, &ie.encoding) {
            Some(n) if n <= ie.bits => n,
            _ => return (None, format!("{why} does not fit the encoding")),
        };
        if !matches!(ie.encoding.as_str(), "unsigned" | "BCD" | "packedBCD")
            && lo >= 0
        {
            let u = bits_for(lo, hi, "unsigned").expect("a range from 0");
            if u < n {
                (u, format!("{why}, as unsigned"))
            } else {
                (n, why)
            }
        } else {
            (n, why)
        }
    } else if let Encoding::String(s) = e {
        let Some(fixed) = s.fixed_bits else {
            return (None, String::new());
        };
        return (
            None,
            format!(
                "fixed size: strings shorter than {} bytes are padded",
                fixed / 8
            ),
        );
    } else {
        return (None, String::new());
    };
    if let Encoding::Int(ie) = e {
        if matches!(ie.order, Order::List(_)) {
            n = (n + 7) / 8 * 8;
            why += ", whole bytes (byte order list)";
        }
    }
    (Some(n.min(e.bits())), why)
}

/// Makes the report's rows for a packet's fields.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// A row for each value and each FixedValueEntry, nested ones included, in
/// the packet's order.
pub fn rows(n: &Shared<Node>, recs: &Records) -> Vec<Row> {
    let node = n.get(recs);
    let mut out = Vec::new();
    for it in walk(&n.all_items(recs), true, recs) {
        match it {
            Item::Value(v) => {
                let lc = v.local.get(recs);
                let vt = lc.vt();
                let bits = item_bits(vt);
                let (needs, mut why) = need(vt, recs);
                let needs = needs.map(|x| x.min(bits));
                if lc.optional {
                    let parts: Vec<&str> =
                        [why.as_str(), "only when its include condition holds"]
                            .into_iter()
                            .filter(|x| !x.is_empty())
                            .collect();
                    why = parts.join("; ");
                }
                out.push(Row {
                    name: lc.name.clone(),
                    vtype: vt.key.clone(),
                    bits,
                    need: needs,
                    note: why,
                    fixed: node.fixed.contains_key(&v.local),
                });
            }
            Item::Fixed(f) => out.push(Row {
                name: "(FixedValueEntry)".into(),
                vtype: String::new(),
                bits: f.max_bits(),
                need: Some(f.bits),
                note: match &f.count {
                    Count::Dyn(d) => format!(
                        "0x{:x}, as many times as {} says",
                        f.value,
                        d.source(recs)
                    ),
                    Count::Int(_) => format!("0x{:x}", f.value),
                },
                fixed: true,
            }),
            _ => {}
        }
    }
    out
}

/// Counts the bits inside a packet that no entry covers (left by location
/// offsets and container padding).
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The uncovered bits, at the packet's largest size.
pub fn gap_bits(n: &Shared<Node>, recs: &Records) -> i64 {
    let mut pos = 0;
    let mut marks: HashMap<i64, i64> = HashMap::from([(0, 0)]);
    let mut spans = Vec::new();
    let items = n.all_items(recs);
    for it in walk(&items, false, recs) {
        match &it {
            Item::Seek(s) => {
                let from = match s.from_start {
                    Some(m) => marks[&m],
                    None => pos,
                };
                pos = from + s.max_offset();
            }
            Item::Mark(m) => {
                marks.insert(m.id, pos);
            }
            // Padding is not covered by an entry.
            Item::Pad(p) => pos += p.bits,
            Item::Fill(f) => pos = pos.max(marks[&f.start] + f.max_size()),
            _ => {
                let size = match &it {
                    Item::Value(v) if v.assembled != 0 => 0,
                    Item::Value(v) => item_bits(v.local.get(recs).vt()),
                    other => own_bits(other, recs),
                };
                spans.push((pos, pos + size));
                pos += size;
            }
        }
    }
    spans.sort();
    let (mut covered, mut end) = (0, 0);
    for (a, b) in spans {
        let a = a.max(end);
        if b > a {
            covered += b - a;
            end = b;
        }
    }
    max_bits(&items, recs) - covered
}

/// Lays out rows as an aligned text table with a heading line.
///
/// # Arguments
///
/// * `rs` - The rows.
///
/// # Returns
///
/// The table's lines, each indented two spaces.
pub fn table(rs: &[Row]) -> Vec<String> {
    let head: [String; 6] =
        ["field", "type", "bits", "needs", "saves", ""].map(String::from);
    let mut all = vec![head];
    for r in rs {
        all.push([
            format!("{}{}", r.name, if r.fixed { " =" } else { "" }),
            r.vtype.clone(),
            r.bits.to_string(),
            r.need.map_or_else(|| "-".into(), |n| n.to_string()),
            if r.saving() != 0 {
                r.saving().to_string()
            } else {
                String::new()
            },
            r.note.clone(),
        ]);
    }
    let width = |i: usize| {
        all.iter()
            .map(|row| row[i].chars().count())
            .max()
            .unwrap_or(0)
    };
    let widths: Vec<usize> = (0..5).map(width).collect();
    all.iter()
        .map(|row| {
            let mut cells = vec![
                format!("{:<w$}", row[0], w = widths[0]),
                format!("{:<w$}", row[1], w = widths[1]),
            ];
            for i in 2..5 {
                cells.push(format!("{:>w$}", row[i], w = widths[i]));
            }
            let note = if row[5].is_empty() {
                String::new()
            } else {
                format!("  {}", row[5])
            };
            format!("  {}{note}", cells.join("  "))
                .trim_end()
                .to_string()
        })
        .collect()
}

/// Writes the report on one packet: its size, its fields' table, what
/// right-sizing would save, and its skipped bits.
///
/// # Arguments
///
/// * `n`    - The packet (a container or a meta-command).
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The report's lines.
pub fn node_report(n: &Shared<Node>, recs: &Records) -> Vec<String> {
    let node = n.get(recs);
    let what = if node.kind == "tm" {
        "container"
    } else {
        "meta-command"
    };
    let items = n.all_items(recs);
    let total = max_bits(&items, recs);
    let rs = rows(n, recs);
    let saving: i64 = rs.iter().map(Row::saving).sum();
    let gaps = gap_bits(n, recs);
    let mut out = vec![format!(
        "{} ({what} {}): at most {total} bits, {}",
        node.key,
        node.ident,
        nbytes(node.max_bytes)
    )];
    out.extend(table(&rs));
    if saving != 0 {
        let smaller = total - saving;
        out.push(format!(
            "  right-sized fields save {saving} bits: at most {smaller} \
             bits, {}",
            nbytes((smaller + 7) / 8)
        ));
    } else {
        out.push("  no field is larger than the document says it needs".into());
    }
    if gaps != 0 {
        out.push(format!(
            "  {gaps} bits are skipped by location offsets or padding and \
             carry nothing"
        ));
    }
    if walk(&items, true, recs)
        .iter()
        .any(|it| matches!(it, Item::Seek(_)))
    {
        out.push(
            "  entries are placed with LocationInContainerInBits, so savings \
             assume the layout is repacked"
                .into(),
        );
    }
    out
}

/// Writes the report's summary: the packets right-sized fields would make
/// whole bytes smaller, and the integer types without a ValidRange.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The summary's lines.
pub fn summary(mission: &Mission) -> Vec<String> {
    let recs = &mission.recs;
    let mut out = vec!["Summary".to_string()];
    let mut shrink = Vec::new();
    let mut unchecked = BTreeSet::new();
    for n in &mission.nodes {
        let node = n.get(recs);
        let rs = rows(n, recs);
        let total = max_bits(&n.all_items(recs), recs);
        let saving: i64 = rs.iter().map(Row::saving).sum();
        let smaller = (total - saving + 7) / 8;
        if smaller < node.max_bytes {
            shrink.push(format!(
                "  {}: {} -> {}",
                node.key,
                node.max_bytes,
                nbytes(smaller)
            ));
        }
        unchecked.extend(
            rs.into_iter()
                .filter(|r| r.note == "no ValidRange")
                .map(|r| r.vtype),
        );
    }
    let count = mission.nodes.len();
    if shrink.is_empty() {
        out.push(format!(
            "None of the {count} packets would be a whole byte smaller with \
             right-sized fields."
        ));
    } else {
        out.push(format!(
            "{} of {count} packets would be whole bytes smaller with \
             right-sized fields:",
            shrink.len()
        ));
        out.extend(shrink);
    }
    if !unchecked.is_empty() {
        out.push(format!(
            "{} integer types have no ValidRange, so the report can't check \
             them; giving them one would let it:",
            unchecked.len()
        ));
        let all: Vec<String> = unchecked.into_iter().collect();
        out.push(format!("  {}", all.join(", ")));
    }
    out
}

/// Writes the size report for a mission.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The report's text, ending in a newline.
pub fn report(mission: &Mission) -> String {
    let plural = if mission.spaces.len() > 1 { "s" } else { "" };
    let spaces: Vec<String> =
        mission.spaces.iter().map(|s| pyfmt::repr(s)).collect();
    let mut out = vec![
        format!("Size report for SpaceSystem{plural} {}", spaces.join(", ")),
        String::new(),
        "bits: on the wire now; needs: what the document says the values \
         need;"
            .into(),
        "'=' marks constants (fixed by a criterion or a FixedValueEntry)."
            .into(),
    ];
    for n in &mission.nodes {
        out.push(String::new());
        out.extend(node_report(n, &mission.recs));
    }
    out.push(String::new());
    out.extend(summary(mission));
    for msg in &mission.skipped {
        out.push(format!("not analysed (unsupported): {msg}"));
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsigned() {
        assert_eq!(bits_for(0, 0, "unsigned"), Some(1));
        assert_eq!(bits_for(0, 1, "unsigned"), Some(1));
        assert_eq!(bits_for(0, 1000, "unsigned"), Some(10));
        assert_eq!(bits_for(0, 1023, "unsigned"), Some(10));
        assert_eq!(bits_for(0, 1024, "unsigned"), Some(11));
        assert_eq!(bits_for(-1, 5, "unsigned"), None);
    }

    #[test]
    fn twos_complement() {
        assert_eq!(bits_for(-128, 127, "twosComplement"), Some(8));
        assert_eq!(bits_for(-129, 127, "twosComplement"), Some(9));
        assert_eq!(bits_for(-128, 128, "twosComplement"), Some(9));
        // No 1-bit signed.
        assert_eq!(bits_for(-1, 0, "twosComplement"), Some(2));
    }

    #[test]
    fn sign_magnitude_and_ones_complement() {
        for enc in ["signMagnitude", "onesComplement"] {
            assert_eq!(bits_for(-127, 127, enc), Some(8));
            assert_eq!(bits_for(-128, 0, enc), Some(9));
        }
    }

    #[test]
    fn bcd() {
        assert_eq!(bits_for(0, 99, "BCD"), Some(16));
        assert_eq!(bits_for(0, 999, "packedBCD"), Some(16));
        assert_eq!(bits_for(0, 9999, "packedBCD"), Some(16));
        assert_eq!(bits_for(0, 9, "packedBCD"), Some(8));
        assert_eq!(bits_for(-1, 9, "BCD"), None);
    }
}
