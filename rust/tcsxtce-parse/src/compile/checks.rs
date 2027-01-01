//! A packet's ErrorDetectCorrect checks, and the checks of what a packet
//! may hold, as the Python parser's `check`, `node_checks`,
//! `check_rest` and their kin make them.

use crate::generated as x;
use num_bigint::BigInt;
use num_traits::ToPrimitive;
use tcsxtce::packet as pk;

use super::bind::{checksum_size, plain_order};
use super::layout::{
    conds, ends_on_byte, fixed_bits, max_bits, measure, static_end,
};
use super::mission::item_dyns;
use super::types::hex_bytes;
use super::{qname, AlgorithmDef, Bin, Compiler};

use crate::dump::{Mut, Shared};
use crate::model::Records;
use crate::model::{
    invalid, unsupported, walk, walk_copies, AnyOf, Check, CheckPart, Encoding,
    Input, IntEnc, Item, Key, Local, Mark, Node, Require, Result, Spec, Term,
    Transform, VType,
};
use std::sync::Arc;

/// Lists the ErrorDetectCorrect items of a container's BinaryEncoding
/// that name the parameter holding their value;
/// [`Compiler::check_locations`] handles the others.
///
/// # Arguments
///
/// * `be` - The container's BinaryEncoding, or `None`.
///
/// # Returns
///
/// Each, with its element name.
pub(crate) fn edc_items(
    be: Bin<'_>,
) -> Vec<(&'static str, &x::ErrorDetectCorrectChoice)> {
    let Some(edc) = be.and_then(|b| b.error_detect_correct.as_ref()) else {
        return Vec::new();
    };
    edc.items
        .iter()
        .filter_map(|ch| {
            use x::ErrorDetectCorrectChoice as E;
            let (name, pref) = match ch {
                E::Checksum(c) => ("Checksum", &c.parameter_ref),
                E::CRC(c) => ("CRC", &c.parameter_ref),
                E::XOR(c) => ("XOR", &c.parameter_ref),
                E::Parity(c) => ("Parity", &c.parameter_ref),
            };
            pref.as_ref().map(|_| (name, ch))
        })
        .collect()
}

/// Names each ErrorDetectCorrect item of a container's BinaryEncoding
/// that names no parameter to hold its value, as messages name it.
///
/// # Arguments
///
/// * `be` - The container's BinaryEncoding, or `None`.
///
/// # Returns
///
/// Each such item's name, such as `16-bit CRC`, in document order.
fn unplaced_checks(be: Bin<'_>) -> Vec<String> {
    let Some(edc) = be.and_then(|b| b.error_detect_correct.as_ref()) else {
        return Vec::new();
    };
    use x::ErrorDetectCorrectChoice as E;
    edc.items
        .iter()
        .filter(|ch| match ch {
            E::Checksum(c) => c.parameter_ref.is_none(),
            E::CRC(c) => c.parameter_ref.is_none(),
            E::XOR(c) => c.parameter_ref.is_none(),
            E::Parity(c) => c.parameter_ref.is_none(),
        })
        .map(check_label)
        .collect()
}

/// Names an ErrorDetectCorrect item as messages name it.
///
/// # Arguments
///
/// * `ch` - The item.
///
/// # Returns
///
/// Its name, such as `Checksum sum8`, `16-bit CRC`, `XOR` or `Parity`.
fn check_label(ch: &x::ErrorDetectCorrectChoice) -> String {
    use x::ErrorDetectCorrectChoice as E;
    match ch {
        E::Checksum(c) => format!("Checksum {}", c.name),
        E::CRC(c) => format!("{}-bit CRC", c.width),
        E::XOR(_) => "XOR".to_string(),
        E::Parity(_) => "Parity".to_string(),
    }
}

/// The `--resolve-open` tag of a check that an abstract container packed
/// as a packet of its own doesn't place (undefined 178).
const ABSTRACT_CHECK: &str = "abstract-packet-check";

/// Refuses a check from outside a transformed container, on a field
/// inside it, whose bits cover the container's bytes, as `--resolve-open
/// check-into-transform:reject` says (undefined 74).
///
/// # Arguments
///
/// * `why`  - What the packet and the field are, for the message.
/// * `runs` - How the bits reach the container: "run into it" or "may run
///            into it".
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue.
fn into_transform<T>(why: &str, runs: &str) -> Result<T> {
    crate::resolve::rejected(
        "check-into-transform",
        why,
        &format!(
            "they {runs}, and XTCE doesn't say whether the check covers the \
             container's bytes on the wire, which hold its own value after \
             the transform, or its bytes before the transform (undefined 74)"
        ),
    )
}

/// Reads a CRC parameter in hexadecimal.
///
/// # Arguments
///
/// * `h`      - The digits, if given.
/// * `mask`   - The bits allowed.
/// * `where_` - Where they are, for error messages.
///
/// # Returns
///
/// The number, masked, or 0 when none is given.
///
/// # Errors
///
/// Unsupported, if they aren't hexadecimal.
fn hexnum(h: Option<&str>, mask: u64, where_: &str) -> Result<u64> {
    let Some(h) = h.filter(|h| !h.trim().is_empty()) else {
        return Ok(0);
    };
    let b = hex_bytes(h, where_)?;
    let n =
        BigInt::from_bytes_be(num_bigint::Sign::Plus, &b) & BigInt::from(mask);
    Ok(n.to_u64().expect("a masked number"))
}

/// Says whether a CRC parameter's hexadecimal digits set bits above those
/// a mask allows: above the CRC's width, which XTCE gives no meaning
/// (incomplete 26), or, for a Polynomial under
/// `--resolve-open crc-parameter-bits:full-polynomial`, above bit
/// `width`.
///
/// # Arguments
///
/// * `h`      - The digits, if given.
/// * `mask`   - The bits allowed.
/// * `where_` - Where they are, for error messages.
///
/// # Returns
///
/// Whether they do.
///
/// # Errors
///
/// Unsupported, if they aren't hexadecimal.
fn above_width(h: Option<&str>, mask: u64, where_: &str) -> Result<bool> {
    let Some(h) = h.filter(|h| !h.trim().is_empty()) else {
        return Ok(false);
    };
    let b = hex_bytes(h, where_)?;
    let n = BigInt::from_bytes_be(num_bigint::Sign::Plus, &b);
    Ok(n > BigInt::from(mask))
}

/// Gives the value a direct register starts from that computes the CRC
/// an augmented register gives from `init`: `init` times x to the power
/// `width`, modulo the polynomial, which is what the augmented register
/// holds once the first `width` bits of the message have reached its top
/// (Williams, "A Painless Guide to CRC Error Detection Algorithms", 1993,
/// sections 7 and 10). From zero the two are the same.
///
/// # Arguments
///
/// * `width` - The CRC's width in bits, 1 to 64.
/// * `poly`  - Its polynomial, without the top term.
/// * `init`  - The augmented register's initial value.
///
/// # Returns
///
/// The direct register's initial value.
fn augmented_init(width: i64, poly: u64, init: u64) -> u64 {
    let top = 1u64 << (width - 1);
    let mask = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    let mut reg = init;
    for _ in 0..width {
        let carry = reg & top != 0;
        reg = (reg << 1) & mask;
        if carry {
            reg ^= poly;
        }
    }
    reg
}

impl<'a> Compiler<'a> {
    /// Gives the name in the model of a named checksum of XTCE's
    /// `ChecksumType`, as `--resolve-open` reads what XTCE leaves open of
    /// it. A reading is offered only where a published standard or a
    /// reference implementation defines the checksum, and every other
    /// use is refused:
    ///
    /// * `checksum-sum` (incomplete 24): `octets` reads `sum8` to `sum32`
    ///   as Jacksum's Sum8 to Sum32 compute them, and `ones-complement`
    ///   reads `sum16` as RFC 1071's Internet checksum.
    /// * `checksum-unix-sum` (ambiguous 115): BSD's or System V's `sum`.
    /// * `checksum-fletcher` (incomplete 25): `fletcher16` and
    ///   `fletcher32` as RFC 1146 computes them (`a-first`), as the
    ///   published values give them (`b-first`), or as the `fletcher`
    ///   crate's Fletcher-32 values are of little-endian words
    ///   (`b-first-little-endian`).
    /// * `check-digit` (undefined 141): no reading.
    ///
    /// `adler32` is RFC 1950's, and no issue.
    ///
    /// # Arguments
    ///
    /// * `head`   - The XTCE name, less the bits of a sum or a Fletcher
    ///              checksum: `sum`, `fletcher`, `unix_sum`, `adler32`,
    ///              `luhn`, `verhoeff` or `damm`.
    /// * `bits`   - The bits of a sum or a Fletcher checksum.
    /// * `xtce`   - The whole XTCE name, for messages.
    /// * `where_` - What the container is, for messages.
    ///
    /// # Returns
    ///
    /// The name in the model.
    ///
    /// # Errors
    ///
    /// Unsupported, for a checksum no reading chosen defines.
    fn checksum_reading(
        &self,
        head: &str,
        bits: Option<i64>,
        xtce: &str,
        where_: &str,
    ) -> Result<String> {
        use crate::resolve::{rejected, rejected_offering, rejected_only};
        let what = format!("it has a Checksum named {xtce}");
        match head {
            "sum" => {
                let why = format!(
                    "{what}, and XTCE doesn't say what it adds or how \
                     (incomplete 24)"
                );
                match self.resolve.get("checksum-sum") {
                    "octets" => Ok("sum".into()),
                    "ones-complement" if bits == Some(16) => {
                        Ok("sum_ones".into())
                    }
                    "ones-complement" => rejected_offering(
                        "checksum-sum",
                        where_,
                        &format!(
                            "{why}; RFC 1071's ones' complement sum, which \
                             checksum-sum:ones-complement reads, is of \
                             16-bit words, and so defines sum16 only"
                        ),
                        &["octets"],
                    ),
                    _ if bits == Some(16) => {
                        rejected("checksum-sum", where_, &why)
                    }
                    _ => rejected_offering(
                        "checksum-sum",
                        where_,
                        &why,
                        &["octets"],
                    ),
                }
            }
            "unix_sum" => match self.resolve.get("checksum-unix-sum") {
                "bsd" => Ok("unix_sum".into()),
                "sysv" => Ok("unix_sum_sysv".into()),
                _ => rejected(
                    "checksum-unix-sum",
                    where_,
                    &format!(
                        "{what}, and the BSD and System V sum commands \
                         compute different checksums, and XTCE doesn't \
                         say which it is (ambiguous 115)"
                    ),
                ),
            },
            "fletcher" if !matches!(bits, Some(16 | 32)) => rejected_only(
                "checksum-fletcher",
                where_,
                &format!(
                    "{what}, and XTCE doesn't say which form of Fletcher's \
                     checksum it is (incomplete 25); no published standard \
                     or reference implementation that tcs-xtce knows of \
                     defines {xtce}: those it knows define fletcher16 and \
                     fletcher32 only"
                ),
            ),
            "fletcher" => match self.resolve.get("checksum-fletcher") {
                "a-first" => Ok("fletcher_a_first".into()),
                "b-first" => Ok("fletcher".into()),
                "b-first-little-endian" => Ok("fletcher_le".into()),
                _ => rejected(
                    "checksum-fletcher",
                    where_,
                    &format!(
                        "{what}, and XTCE doesn't say which form of \
                         Fletcher's checksum it is: how its two sums are \
                         added, in which order they are given, and in \
                         which byte order its words are (incomplete 25)"
                    ),
                ),
            },
            "luhn" | "verhoeff" | "damm" => rejected(
                "check-digit",
                where_,
                &format!(
                    "{what}, a check digit of decimal digits, and XTCE \
                     doesn't say how the digits are held in binary data \
                     (undefined 141); no published standard or reference \
                     implementation that tcs-xtce knows of says either"
                ),
            ),
            _ => Ok(head.into()),
        }
    }

    /// Refuses a named checksum whose bits are not a whole number of the
    /// octets it takes them in (undefined 142), where that is known from
    /// the document; where it depends on the data, the runtimes refuse
    /// the packet. RFC 1071 and RFC 1146 pad an odd octet to make a
    /// 16-bit word, but nothing that defines one of these checksums says
    /// what is done with a last partial octet.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, for such a check.
    fn partial_word(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        where_: &str,
    ) -> Result<()> {
        let Spec::Named(name, _) = &c.get(&self.recs).spec else {
            return Ok(());
        };
        // The check digits take 4-bit digits and are refused anyway.
        if matches!(name.as_str(), "luhn" | "verhoeff" | "damm") {
            return Ok(());
        }
        let Some(n) = self.covered_bits(node, c).filter(|n| n % 8 != 0) else {
            return Ok(());
        };
        let field = c.get(&self.recs).local.get(&self.recs).name.clone();
        crate::resolve::rejected(
            "checksum-partial-word",
            where_,
            &format!(
                "the bits that the checksum in field {field} covers are {n} \
                 bits, which aren't a whole number of octets, and neither \
                 XTCE nor any published definition of the checksum says \
                 what is done with a last partial octet (undefined 142); \
                 make what it covers a whole number of octets"
            ),
        )
    }

    /// Finds how many bits a check covers, where that doesn't depend on
    /// the data, as the generated code's regions take them (see
    /// `region_skip` in the emitters).
    ///
    /// # Arguments
    ///
    /// * `node` - The packet.
    /// * `c`    - The check.
    ///
    /// # Returns
    ///
    /// The bits, or `None` where they may depend on the data, or where
    /// tcs-xtce doesn't work them out: a check of a field in a condition,
    /// transformed data or a repeated container, or split into segments.
    fn covered_bits(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
    ) -> Option<i64> {
        let recs = &self.recs;
        let c = c.get(recs);
        if c.stop.is_some() || c.late.is_some() || !c.parts.is_empty() {
            return None;
        }
        let items = node.all_items(recs);
        let l = c.local;
        let is_field =
            |it: &Item| matches!(it, Item::Value(v) if v.local.same(&l));
        // Where an item is, from the packet's start.
        let at = |i: usize| static_end(&items[..i], 0, recs).map(|p| p.0);
        if items.iter().filter(|it| is_field(it)).count() != 1 {
            return None;
        }
        let field = at(items.iter().position(is_field)?)?;
        let mark = |id: i64| {
            if id == 0 {
                return Some(0);
            }
            at(items
                .iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == id))?)
        };
        let fbits = fixed_bits(&l.get(recs).vt().clone())?;
        let skip = if c.from_end { 0 } else { c.skip };
        let start = mark(c.start)? + skip;
        let end = match c.end {
            Some(e) => mark(e)?,
            // The packet's end is its last byte's.
            None => (static_end(&items, 0, recs)?.0 + 7) / 8 * 8,
        };
        let n = if c.exclude {
            let lo = field.clamp(start, end);
            let hi = (field + fbits).clamp(start, end);
            end - start - (hi - lo)
        } else if c.from_end {
            end - c.skip - start
        } else if field >= start {
            field - start
        } else {
            end - start
        };
        Some(n.max(0))
    }

    /// Gives the value a CRC's register starts from, its InitRemainder
    /// read as `--resolve-open crc-init` says (ambiguous 21): as the
    /// direct register's, which the computation uses, under
    /// `direct-register`, or as an augmented register's, turned into the
    /// direct register's, under `augmented-register`. The two differ only
    /// where it isn't zero, and only there does `reject`, the default,
    /// refuse it.
    ///
    /// # Arguments
    ///
    /// * `width`  - The CRC's width in bits, 1 to 64.
    /// * `poly`   - Its polynomial, without the top term.
    /// * `init`   - Its InitRemainder, 0 if none is given.
    /// * `where_` - Where the CRC is, for messages.
    ///
    /// # Returns
    ///
    /// The direct register's initial value.
    ///
    /// # Errors
    ///
    /// Unsupported, for an InitRemainder other than zero under
    /// `crc-init:reject`.
    fn crc_init(
        &self,
        width: i64,
        poly: u64,
        init: u64,
        where_: &str,
    ) -> Result<u64> {
        if init == 0 {
            return Ok(0);
        }
        match self.resolve.get("crc-init") {
            "direct-register" => Ok(init),
            "augmented-register" => Ok(augmented_init(width, poly, init)),
            _ => crate::resolve::rejected(
                "crc-init",
                where_,
                &format!(
                    "a CRC with the InitRemainder {init:X}, which the \
                     direct register, of table-driven code, and the \
                     augmented one, of long division, start from to give \
                     different CRCs (ambiguous 21)"
                ),
            ),
        }
    }

    /// Handles each ErrorDetectCorrect item of a container's
    /// BinaryEncoding that names no parameter to hold its value, as
    /// `--resolve-open check-location` says (undefined 104): no XTCE
    /// document says where such a check's value is. Under `reject`, the
    /// default, the container is refused; under `ignore`, the packet is
    /// read and written without the check, with a warning that it is
    /// neither computed nor verified.
    ///
    /// # Arguments
    ///
    /// * `be`     - The container's BinaryEncoding, or `None`.
    /// * `where_` - What the container is, for messages.
    ///
    /// # Errors
    ///
    /// Unsupported under `reject`, naming the first such item.
    pub(crate) fn check_locations(
        &mut self,
        be: Bin<'_>,
        where_: &str,
    ) -> Result<()> {
        for what in unplaced_checks(be) {
            let has = format!(
                "the ErrorDetectCorrect of its BinaryEncoding has a {what} \
                 with no parameterRef, so nothing says which field holds \
                 the value it computes (undefined 104)"
            );
            if self.resolve.is("check-location", "reject") {
                return crate::resolve::rejected(
                    "check-location",
                    where_,
                    &format!(
                        "{has}; to have it made and checked, add a \
                         parameterRef naming the field that holds the \
                         value (XTCE 1.2 had no parameterRef, so a \
                         document converted from it needs one added)"
                    ),
                );
            }
            self.warn(format!(
                "{where_}: {has}; under \x02--resolve-open \
                 check-location:ignore the packet is read and written \
                 without it, and the {what} is neither computed nor \
                 verified"
            ));
        }
        Ok(())
    }

    /// Compiles one ErrorDetectCorrect algorithm, and marks its field as a
    /// checksum.
    ///
    /// # Arguments
    ///
    /// * `name`      - The algorithm's element name.
    /// * `v`         - The XTCE algorithm.
    /// * `path`      - The key of the SpaceSystem it is written in.
    /// * `scope`     - The values it may be held in; the latest that is its
    ///                 parameter is used.
    /// * `start`     - The id of the Mark at the start of what it covers.
    /// * `end`       - The id of the Mark at the end, or `None` for the end of
    ///                 the packet.
    /// * `container` - The name of the container it belongs to.
    /// * `where_`    - What it is in, for error messages.
    /// * `ends`      - Whether it is checked when the packet ends, where
    ///                 a custom checksum's inputs are bound; one checked
    ///                 where a container ends can't have any.
    ///
    /// # Returns
    ///
    /// The Check.
    ///
    /// # Errors
    ///
    /// Unsupported, if its field isn't in the scope, isn't a plain
    /// unsigned integer, is split into segments or is already computed,
    /// a CRC isn't 1 to 64 bits, or a custom checksum checked where a
    /// container ends has inputs.
    #[allow(clippy::too_many_arguments)] // a check and where it applies
    pub(crate) fn check(
        &mut self,
        name: &str,
        v: &x::ErrorDetectCorrectChoice,
        path: &Key,
        scope: &[Shared<Local>],
        start: i64,
        end: Option<i64>,
        container: &str,
        where_: &str,
        ends: bool,
    ) -> Result<Shared<Check>> {
        use x::ErrorDetectCorrectChoice as E;
        let (pref, bits_from, reference) = match v {
            E::Checksum(c) => {
                (&c.parameter_ref, c.bits_from_reference, c.reference)
            }
            E::CRC(c) => (&c.parameter_ref, c.bits_from_reference, c.reference),
            E::XOR(c) => (&c.parameter_ref, c.bits_from_reference, c.reference),
            E::Parity(c) => {
                (&c.parameter_ref, c.bits_from_reference, c.reference)
            }
        };
        let pk =
            self.resolve_param(pref.as_deref().expect("a parameter"), path)?;
        let pkey = qname(&pk);
        let Some(local) = scope
            .iter()
            .rev()
            .find(|l| l.get(&self.recs).key == pkey)
            .cloned()
        else {
            return invalid(format!(
                "{where_}: the {name} value {pkey} is not in container \
                 {container}"
            ));
        };
        let mut vt = local.get(&self.recs).vt().clone();
        let lname = local.get(&self.recs).name.clone();
        if matches!(vt.enc, Encoding::Array(_))
            && !matches!(self.param_parts(&pk)?.0.enc, Encoding::Array(_))
        {
            // An array only by its entry's RepeatEntry.
            return crate::resolve::rejected(
                "repeated-check-field",
                where_,
                &format!(
                    "checksum field {lname} has a RepeatEntry, and XTCE \
                     doesn't say which bits each copy's value covers \
                     (undefined 31)"
                ),
            );
        }
        // The field tcs-xtce holds a check in without a reading of
        // undefined 75, which includes being in whole bytes.
        let plain = matches!(&vt.enc, Encoding::Int(e)
            if vt.kind == "int" && !e.signed() && !e.bcd()
                && vt.calibrator.is_none() && plain_order(e)
                && e.bits % 8 == 0);
        if !plain {
            vt = self.raw_check_field(&vt, &lname, where_)?;
            local.get_mut(&mut self.recs).vtype = Some(vt.clone());
        }
        if self.segmented.contains(&local.get(&self.recs).id) {
            self.segmented_check(&lname, bits_from, reference, where_)?;
        }
        // The same check, made again for each packet derived from its
        // container, claims its field again; another may not.
        let me = std::ptr::from_ref(v) as usize;
        let id = local.index();
        if self.claims.get(&id).is_some_and(|c| *c != me) {
            return invalid(format!(
                "{where_}: checksum field {lname} is already a packet length \
                 or checksum field"
            ));
        }
        let spec = match v {
            E::CRC(c) => {
                let width = c.width;
                if !(1..=64).contains(&width) {
                    return unsupported(format!("{where_}: a {width}-bit CRC"));
                }
                let m = if width == 64 {
                    u64::MAX
                } else {
                    (1u64 << width) - 1
                };
                let lsb = c.direction
                    == Some(x::BitOrderType::LeastSignificantBitFirst);
                // Nothing says how direction and reflectData combine
                // (undefined 51).
                let reflect = c.reflect_data.unwrap_or(false);
                // Whether reflectData reflects the bits of each byte or
                // names a byte order (ambiguous 11). XTCE 1.2's schema
                // gives the attribute no annotation of its own, and its
                // CRCType annotation reverses "the bit order in the
                // incoming data" (XTCE 1.2 schema, lines 3737 and 3738),
                // so a 1.2 document's reflectData reflects bits, with no
                // option.
                let v12 = self.converted_from_12(path);
                if reflect && !v12 && self.resolve.is("data-reflect", "reject")
                {
                    return crate::resolve::rejected(
                        "data-reflect",
                        where_,
                        "a CRC with reflectData=\"true\", which XTCE 1.3's \
                         CRCType annotation says reverses the bit order of \
                         the incoming data, the bits of each byte as in the \
                         usual model of CRCs, while the attribute's own \
                         annotation calls it the endianness of the input \
                         data, a byte order (ambiguous 11)",
                    );
                }
                // Under data-reflect:little-endian, reflectData is a byte
                // order, and data-reflect-direction, not crc-direction,
                // says how a direction goes with it (incomplete 23).
                let little = reflect
                    && !v12
                    && self.resolve.is("data-reflect", "little-endian");
                let (reflect, little_endian) = if little {
                    let le = self.little_endian(width, c.direction, where_)?;
                    (lsb, Some(le))
                } else {
                    let given = CrcGiven {
                        width,
                        reflect,
                        remainder: c.reflect_remainder.unwrap_or(false),
                        direction: c.direction,
                    };
                    (self.crc_direction(&given, where_)?, None)
                };
                // Under crc-direction:reflect-both a least significant bit
                // first direction reflects the remainder too, as the usual
                // reflected CRC does (undefined 51); crc_direction refuses
                // it with a reflectRemainder of true.
                let direction_reflects = !little
                    && lsb
                    && self.resolve.is("crc-direction", "reflect-both");
                // Under crc-parameter-bits:full-polynomial the Polynomial
                // may include the x^width term, bit `width`, which is
                // dropped, as crcmod writes polynomials.
                let full =
                    self.resolve.is("crc-parameter-bits", "full-polynomial");
                let top = if width < 64 { (m << 1) | 1 } else { m };
                let poly = Some(c.polynomial.as_str());
                let given = [
                    ("Polynomial", poly, if full { top } else { m }),
                    ("InitRemainder", c.init_remainder.as_deref(), m),
                    ("FinalXOR", c.final_xor.as_deref(), m),
                ];
                for (what, h, limit) in given {
                    if !above_width(h, limit, where_)? {
                        continue;
                    }
                    let text = format!(
                        "the {width}-bit CRC's {what}, {}, sets bits above \
                         its width, and XTCE doesn't say what they mean \
                         (incomplete 26); give it in no more than {width} \
                         bits",
                        h.unwrap_or_default().trim()
                    );
                    // Only a Polynomial's bit `width` has a reading.
                    let offered = what == "Polynomial"
                        && !full
                        && !above_width(h, top, where_)?;
                    return if offered {
                        crate::resolve::rejected(
                            "crc-parameter-bits",
                            where_,
                            &text,
                        )
                    } else {
                        crate::resolve::rejected_only(
                            "crc-parameter-bits",
                            where_,
                            &text,
                        )
                    };
                }
                let poly = hexnum(Some(&c.polynomial), m, where_)?;
                let init = hexnum(c.init_remainder.as_deref(), m, where_)?;
                let (reflect_rem, swap_rem) =
                    self.remainder(width, c.reflect_remainder, v12, where_)?;
                let reflect_rem = reflect_rem || direction_reflects;
                Spec::Crc(
                    width,
                    poly,
                    self.crc_init(width, poly, init, where_)?,
                    hexnum(c.final_xor.as_deref(), m, where_)?,
                    reflect,
                    reflect_rem,
                    swap_rem,
                    little_endian,
                )
            }
            E::Checksum(c) => {
                let algo = c.name.as_str();
                if algo == "custom" {
                    let n = match &c.input_algorithm {
                        Some(a) => a.name.clone(),
                        None => format!(
                            "{}Checksum",
                            pkey.rsplit('/').next().unwrap_or("")
                        ),
                    };
                    let def = match &c.input_algorithm {
                        Some(a) => format!("element {:p}", a),
                        None => format!("element {:p}", c),
                    };
                    let external = c
                        .input_algorithm
                        .as_ref()
                        .and_then(|a| a.external_algorithm_set.as_ref());
                    let given = c.input_algorithm.as_ref().is_some_and(|a| {
                        super::has_inputs(a.input_set.as_ref())
                    });
                    if given && !ends {
                        return unsupported(format!(
                            "{where_}: the InputAlgorithm {n} of its Checksum \
                             has an InputSet, and the check is made where its \
                             container ends (a container with an \
                             IncludeCondition, a repeated one, or one with \
                             transform algorithms), where tcs-xtce doesn't \
                             pass a checksum its inputs (see Limitations in \
                             the manual): remove the InputSet, or check a \
                             container that is always there once"
                        ));
                    }
                    let q = self.algorithm(AlgorithmDef {
                        kind: "checksum",
                        name: &n,
                        path,
                        def,
                        external,
                        where_,
                    })?;
                    let hook = self.hook("checksum", &q, 0);
                    if !ends {
                        // Noted with no inputs, which every use must have.
                        self.bytes_hook_inputs(
                            hook,
                            &[],
                            path,
                            scope,
                            where_,
                            None,
                            "",
                        )?;
                    }
                    Spec::Custom(hook)
                } else {
                    let (head, digits) = ["sum", "fletcher"]
                        .iter()
                        .find_map(|p| algo.strip_prefix(p).map(|d| (*p, d)))
                        .unwrap_or(("", ""));
                    let (head, bits) = if !head.is_empty()
                        && !digits.is_empty()
                        && digits.chars().all(|c| c.is_ascii_digit())
                    {
                        (head, Some(digits.parse().expect("digits")))
                    } else {
                        (algo, None)
                    };
                    let name =
                        self.checksum_reading(head, bits, algo, where_)?;
                    Spec::Named(name, bits)
                }
            }
            E::XOR(_) => Spec::Xor(vt.enc.bits()),
            E::Parity(p) => Spec::Parity(p.type_.as_str() == "Odd"),
        };
        if let Some(bits) = check_bits(&spec) {
            let what = match v {
                E::CRC(_) => "CRC",
                E::Checksum(_) => "Checksum",
                E::XOR(_) => "XOR",
                E::Parity(_) => "Parity",
            };
            // Nothing says how a value of another size than its field's
            // fills it (undefined 26): refused, or its low bits, the
            // field's zero-extended or the value's cut, as CRC tools hold
            // a truncated CRC.
            // tcs-xtce 0 refused a value wider than its field, though it
            // read a narrower one as low-bits does, and so its pin
            // refuses a wider one.
            let field = vt.enc.bits();
            let pinned =
                bits > field && self.resolve.pinned("check-size") == Some(0);
            if pinned
                || bits != field && self.resolve.is("check-size", "reject")
            {
                let (size, fill) = if bits < field {
                    ("smaller than", "fills")
                } else {
                    ("larger than", "is cut to")
                };
                return crate::resolve::rejected_as(
                    "check-size",
                    where_,
                    &format!(
                        "the {bits}-bit value of its {what} is {size} its \
                         {field}-bit field {lname}, and XTCE doesn't say \
                         how it {fill} the field (undefined 26); make the \
                         field {bits} bits"
                    ),
                    pinned,
                );
            }
        }
        // Encoding computes the field (undefined 93, settled by the
        // schema: the parameter holds the check computed).
        local.get_mut(&mut self.recs).checksum = true;
        self.claims.insert(id, me);
        Ok(Shared::new(
            &mut self.recs,
            Check {
                spec,
                local,
                start,
                end,
                skip: bits_from.unwrap_or(0),
                from_end: reference.map(|r| r.as_str()) == Some("end"),
                exclude: false,
                container: container.into(),
                stop: None,
                stop_back: 0,
                late: None,
                verified: false,
                parts: Vec::new(),
                inputs: Vec::new(),
            },
        ))
    }

    /// Notes where each segment of a check's field is, when it is split
    /// into segments (`--resolve-open segmented-check:first-segment`): a
    /// Mark before each, which its `parts` name.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check; left alone unless its field is segmented.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if a segment is inside an IncludeCondition, transformed
    /// data or a repeated container, or the field is in transformed data.
    fn segment_parts(
        &mut self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        where_: &str,
    ) -> Result<()> {
        let l = c.get(&self.recs).local;
        if !self.segmented.contains(&l.get(&self.recs).id) {
            return Ok(());
        }
        let is_part = |it: &Item, recs: &Records| match it {
            Item::Segment(g) => g.get(recs).local.same(&l),
            _ => false,
        };
        let all = walk_copies(&node.all_items(&self.recs), &self.recs);
        let inside = all.iter().filter(|i| is_part(i, &self.recs)).count();
        let chain = node.chain(&self.recs);
        let top: usize = chain
            .iter()
            .map(|n| {
                let items = &n.get(&self.recs).items;
                items.iter().filter(|i| is_part(i, &self.recs)).count()
            })
            .sum();
        let transformed = all.iter().any(|i| match i {
            Item::Transform(t) => {
                walk(&t.get(&self.recs).items, true, &self.recs)
                    .iter()
                    .any(|x| matches!(x, Item::Value(v) if v.local.same(&l)))
            }
            _ => false,
        });
        let c_ = c.get(&self.recs);
        if top != inside
            || transformed
            || c_.stop.is_some()
            || c_.late.is_some()
        {
            return unsupported(format!(
                "{where_}: checksum field {} is split into segments inside \
                 an IncludeCondition, transformed data or a repeated \
                 container, where tcs-xtce can't write its value into each \
                 segment (see Limitations)",
                l.get(&self.recs).name
            ));
        }
        let mut parts = Vec::new();
        for n in chain {
            let mut i = 0;
            while i < n.get(&self.recs).items.len() {
                let it = n.get(&self.recs).items[i].clone();
                let Item::Segment(g) = &it else {
                    i += 1;
                    continue;
                };
                if !g.get(&self.recs).local.same(&l) {
                    i += 1;
                    continue;
                }
                // Each packet derived from the container makes the check
                // again, and finds the Mark already there.
                let mark = match self.seg_marks.get(&g.index()) {
                    Some(m) => *m,
                    None => {
                        let m = self.next_id();
                        self.seg_marks.insert(g.index(), m);
                        n.get_mut(&mut self.recs)
                            .items
                            .insert(i, Item::Mark(Mark { id: m }));
                        i += 1;
                        m
                    }
                };
                let g = g.get(&self.recs);
                parts.push(CheckPart {
                    mark,
                    bits: g.bits,
                    shift: g.shift,
                    total: g.total,
                });
                i += 1;
            }
        }
        c.get_mut(&mut self.recs).parts = parts;
        Ok(())
    }

    /// Refuses a checksum field split into ParameterSegmentRefEntry
    /// segments, as `--resolve-open segmented-check:reject` says
    /// (undefined 83), unless `segmented-check:first-segment` ends its
    /// bits at the first segment; then refuses one whose bits are given
    /// otherwise than up to the field from where its container starts.
    ///
    /// # Arguments
    ///
    /// * `lname`     - The field's name.
    /// * `bits_from` - The check's bitsFromReference, if given.
    /// * `reference` - The check's reference, if given.
    /// * `where_`    - What the check is of, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, as above.
    fn segmented_check(
        &self,
        lname: &str,
        bits_from: Option<i64>,
        reference: Option<x::ReferencePointType>,
        where_: &str,
    ) -> Result<()> {
        if !self.resolve.is("segmented-check", "first-segment") {
            return crate::resolve::rejected(
                "segmented-check",
                where_,
                &format!(
                    "checksum field {lname} is split into \
                     ParameterSegmentRefEntry segments, and XTCE doesn't say \
                     where the bits a check covers up to its field end, nor \
                     whether segments among those bits are covered \
                     (undefined 83)"
                ),
            );
        }
        let from_end = reference.map(|r| r.as_str()) == Some("end");
        if from_end || bits_from.unwrap_or(0) != 0 {
            // Its bits might take in segments after the first, which the
            // reading refuses, and only running it would tell.
            return unsupported(format!(
                "{where_}: checksum field {lname} is split into segments, \
                 and its check gives its bits by reference=\"end\" or \
                 bitsFromReference, which may take in segments after the \
                 first; tcs-xtce reads a segmented field's check only from \
                 its container's start to the first segment (see \
                 Limitations)"
            ));
        }
        Ok(())
    }

    /// Reads a checksum field that isn't an uncalibrated unsigned binary
    /// integer in whole bytes, most significant bit first, as
    /// `--resolve-open check-field:raw-bits` asks: as its raw bits, an
    /// unsigned integer of its size in its byte order, its calibrator,
    /// signedness and kind left aside (undefined 75).
    ///
    /// # Arguments
    ///
    /// * `vt`     - The field's type.
    /// * `lname`  - The field's name, for messages.
    /// * `where_` - What the check is in, for messages.
    ///
    /// # Returns
    ///
    /// The type the field is read and written as.
    ///
    /// # Errors
    ///
    /// Unsupported: under `check-field:reject`, naming the issue; under
    /// `check-field:raw-bits`, for a field without an integer encoding, one
    /// whose bits are least significant first or not whole bytes
    /// little-endian, which tcs-xtce doesn't write a check into, or one
    /// with alarms, which would read the raw bits.
    fn raw_check_field(
        &self,
        vt: &Arc<VType>,
        lname: &str,
        where_: &str,
    ) -> Result<Arc<VType>> {
        if self.resolve.is("check-field", "reject") {
            return crate::resolve::rejected(
                "check-field",
                where_,
                &format!(
                    "checksum field {lname} isn't an uncalibrated unsigned \
                     binary integer, big or little endian in whole bytes, \
                     most significant bit first, and XTCE doesn't say how a \
                     check is held in another (undefined 75)"
                ),
            );
        }
        let Encoding::Int(e) = &vt.enc else {
            return unsupported(format!(
                "{where_}: checksum field {lname} has no IntegerDataEncoding, \
                 so it has no raw bits in a byte order for \x02--resolve-open \
                 check-field:raw-bits to hold the check in"
            ));
        };
        if !plain_order(e) {
            return unsupported(format!(
                "{where_}: checksum field {lname} is least significant bit \
                 first, or little-endian in a part of a byte, which tcs-xtce \
                 doesn't write a check into (see Limitations)"
            ));
        }
        if vt.alarm.is_some() {
            return unsupported(format!(
                "{where_}: checksum field {lname} has alarms, which \
                 \x02--resolve-open check-field:raw-bits would apply to its \
                 raw bits"
            ));
        }
        let enc = IntEnc {
            encoding: "unsigned".into(),
            ..e.clone()
        };
        Ok(Arc::new(VType::new(
            &format!("{} (raw)", vt.key),
            &vt.name,
            "int",
            Encoding::Int(enc),
        )))
    }

    /// Compiles the ErrorDetectCorrect checks of a concrete packet: those
    /// of the containers in its inheritance chain, which cover the packet,
    /// and those of the containers it includes.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Returns
    ///
    /// The checks, in the order of their fields in the packet.
    ///
    /// # Errors
    ///
    /// Unsupported, if a checksum field is in transformed data and its
    /// check covers bytes that can't be computed first, or a criterion or
    /// assignment is on one.
    pub(crate) fn node_checks(
        &mut self,
        node: &Shared<Node>,
        where_: &str,
    ) -> Result<Vec<Shared<Check>>> {
        let mut out = Vec::new();
        // Each check, with its algorithm and where it is written.
        let mut defs = Vec::new();
        // The checks of each ErrorDetectCorrect, in document order.
        let mut groups: Vec<Vec<Shared<Check>>> = Vec::new();
        let chain = node.chain(&self.recs);
        for (k, n) in chain.iter().enumerate() {
            let edc = self.node_edc.get(&n.index()).cloned().flatten();
            let (sc, path) = match &edc {
                Some((be, p)) => (*be, p.clone()),
                None => (None, Key::new()),
            };
            // A check's field is in its container or one derived from it,
            // which all share the check.
            let below: Vec<Shared<Local>> = chain[k..]
                .iter()
                .flat_map(|m| walk(&m.get(&self.recs).items, true, &self.recs))
                .filter_map(|i| match i {
                    Item::Value(v) => Some(v.local),
                    _ => None,
                })
                .collect();
            let key = n.get(&self.recs).key.clone();
            let mut group = Vec::new();
            for (name, v) in edc_items(sc) {
                if !self.alone_check(node, v, &path, &below, where_)? {
                    continue;
                }
                let c = self.check(
                    name, v, &path, &below, 0, None, &key, where_, true,
                )?;
                defs.push((c, v, path.clone()));
                out.push(c);
                group.push(c);
            }
            groups.push(group);
        }
        for n in &chain {
            let inc = self
                .node_included
                .get(&n.index())
                .cloned()
                .unwrap_or_default();
            for i in inc {
                let mut group = Vec::new();
                for (name, v) in edc_items(i.container) {
                    let c = self.check(
                        name,
                        v,
                        &i.path,
                        &i.scope,
                        i.start,
                        Some(i.end),
                        &i.key,
                        where_,
                        true,
                    )?;
                    defs.push((c, v, i.path.clone()));
                    out.push(c);
                    group.push(c);
                }
                groups.push(group);
            }
        }
        // A check's field an indirect entry chooses would be in the packet
        // only when the selector names it (undefined 76).
        for c in &out {
            let l = c.get(&self.recs).local;
            if self.chosen.contains(&l.index()) {
                return crate::resolve::rejected(
                    "indirect-checksum",
                    where_,
                    &format!(
                        "an IndirectParameterRefEntry may choose {}, a \
                         checksum field, and XTCE doesn't say what its \
                         check covers, or where, when only the selector \
                         puts it in the packet (undefined 76)",
                        l.get(&self.recs).name
                    ),
                );
            }
        }
        for c in &out {
            self.check_span(node, c, where_)?;
            self.partial_word(node, c, where_)?;
        }
        groups.retain(|g| g.len() > 1);
        let orders: Vec<Vec<Shared<Check>>> = groups
            .iter()
            .map(|g| self.check_order(node, g, where_))
            .collect::<Result<_>>()?;
        for c in &out {
            let mate = |o: &Shared<Check>| {
                groups.iter().any(|g| {
                    g.iter().any(|x| x.same(c)) && g.iter().any(|x| x.same(o))
                })
            };
            // Under check-order's other readings, the order of the checks
            // of one ErrorDetectCorrect is check_order's to settle.
            let others: Vec<Shared<Check>> =
                if self.resolve.is("check-order", "field-order") {
                    out.clone()
                } else {
                    out.iter().filter(|o| !mate(o)).cloned().collect()
                };
            self.exclude_limits(node, c, &others, where_)?;
            self.early_check(node, c, &out, where_)?;
            self.segment_parts(node, c, where_)?;
        }
        for (c, v, path) in defs {
            self.check_inputs(node, c, v, &path, where_)?;
        }
        // A size, count or location from a checksum field of the packet:
        // encoding needs it to lay out what the checksum covers, a cycle.
        let fields: Vec<Shared<Local>> =
            out.iter().map(|c| c.get(&self.recs).local).collect();
        for it in walk(&node.all_items(&self.recs), true, &self.recs) {
            for d in item_dyns(&it, &self.recs) {
                for part in d.parts() {
                    if let Some(l) = part.local.filter(|l| fields.contains(l)) {
                        return checksum_size(where_, &l.get(&self.recs).name);
                    }
                }
            }
        }
        let items = node.all_items(&self.recs);
        let verified: Vec<Shared<Check>> = walk(&items, true, &self.recs)
            .into_iter()
            .filter_map(|i| match i {
                Item::Verify(v) => Some(v.check),
                _ => None,
            })
            .collect();
        for k in &verified {
            k.get_mut(&mut self.recs).verified = true;
        }
        let all: Vec<Shared<Check>> =
            out.iter().chain(&verified).cloned().collect();
        // The checks made where a container ends, in the copies of
        // repeated containers too, stop where the others do.
        let ended: Vec<Shared<Check>> = walk_copies(&items, &self.recs)
            .into_iter()
            .filter_map(|i| match i {
                Item::Verify(v) => Some(v.check),
                _ => None,
            })
            .collect();
        let every: Vec<Shared<Check>> =
            out.iter().chain(&ended).cloned().collect();
        for k in &ended {
            self.check_span(node, k, where_)?;
            self.partial_word(node, k, where_)?;
            self.exclude_limits(node, k, &every, where_)?;
        }
        for k in &every {
            self.data_tail(node, k, where_)?;
        }
        stale_checks(node, &all, where_, &self.recs)?;
        let fields: Vec<Shared<Local>> =
            all.iter().map(|c| c.get(&self.recs).local).collect();
        let missing = computed_inputs(
            node,
            &all,
            &fields,
            where_,
            &self.resolve,
            &self.recs,
        )?;
        node.get_mut(&mut self.recs).encode_missing = missing;
        self.checksum_criteria(node, &fields, where_)?;
        let order: Vec<Shared<Local>> =
            walk(&node.all_items(&self.recs), true, &self.recs)
                .into_iter()
                .filter_map(|i| match i {
                    Item::Value(v) => Some(v.local),
                    _ => None,
                })
                .collect();
        let pos = |c: &Shared<Check>| {
            let l = c.get(&self.recs).local;
            // The last Value of the local, as the Python's dict keeps.
            order
                .iter()
                .rposition(|x| x.same(&l))
                .expect("a checked field")
        };
        out.sort_by_key(|c| pos(c));
        // Each ErrorDetectCorrect's checks take the places its checks have
        // in field order, in the order check-order gives them.
        for order in &orders {
            let places: Vec<usize> = out
                .iter()
                .enumerate()
                .filter(|(_, c)| order.iter().any(|o| o.same(c)))
                .map(|(i, _)| i)
                .collect();
            for (i, c) in places.into_iter().zip(order) {
                out[i] = *c;
            }
        }
        Ok(out)
    }

    /// Settles a check of a container in the inheritance chain of an
    /// abstract container or meta-command that `--resolve-open
    /// abstract-packet:pack` makes a packet of its own (contradictory 61),
    /// whose field it doesn't place, as only those derived from it may
    /// (undefined 178): `--resolve-open abstract-packet-check:reject`
    /// refuses it; `runtime-error` makes decoding or encoding a packet
    /// that is that container alone fail, naming the check and its field,
    /// with a Require that never holds among the items it has only as the
    /// packet; and `ignore` reads and writes such a packet without the
    /// check, with a warning, as `check-location:ignore` does a check
    /// that names no field (undefined 104).
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet whose checks are being compiled.
    /// * `v`      - The check.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `scope`  - The values its field may be among.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Returns
    ///
    /// Whether the check is made in the packet: false where its field
    /// isn't there and a reading other than `reject` leaves it out.
    ///
    /// # Errors
    ///
    /// Unsupported, under `abstract-packet-check:reject`; or if the
    /// field's reference doesn't resolve.
    fn alone_check(
        &mut self,
        node: &Shared<Node>,
        v: &x::ErrorDetectCorrectChoice,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
    ) -> Result<bool> {
        if !node.get(&self.recs).abstract_packet {
            return Ok(true);
        }
        use x::ErrorDetectCorrectChoice as E;
        let pref = match v {
            E::Checksum(c) => &c.parameter_ref,
            E::CRC(c) => &c.parameter_ref,
            E::XOR(c) => &c.parameter_ref,
            E::Parity(c) => &c.parameter_ref,
        };
        let pk =
            self.resolve_param(pref.as_deref().expect("a parameter"), path)?;
        let pkey = qname(&pk);
        if scope.iter().any(|l| l.get(&self.recs).key == pkey) {
            return Ok(true);
        }
        let what = format!(
            "its {} has its value in parameter {pkey}, which only the \
             containers derived from it may hold",
            check_label(v)
        );
        if self.resolve.is(ABSTRACT_CHECK, "reject") {
            return crate::resolve::rejected(
                ABSTRACT_CHECK,
                where_,
                &format!(
                    "{what}, and \x02--resolve-open abstract-packet:pack \
                     makes it a packet of its own entries, without that \
                     field; XTCE doesn't say what such a packet does with \
                     the check (undefined 178)"
                ),
            );
        }
        if self.resolve.is(ABSTRACT_CHECK, "ignore") {
            self.warn(format!(
                "{where_}: {what}; under \x02--resolve-open \
                 abstract-packet-check:ignore a packet that is this \
                 container alone is read and written without the check, \
                 which is neither computed nor verified"
            ));
            return Ok(false);
        }
        // runtime-error: a packet that is it alone can't be checked.
        let key = node.get(&self.recs).key.clone();
        let never = Shared::new(
            &mut self.recs,
            AnyOf {
                terms: Vec::new(),
                text: String::new(),
            },
        );
        let fail = Item::Require(Require {
            criteria: vec![Term::AnyOf(never)],
            container: key,
            text: format!(
                "the field {pkey} of its {}, which only the containers \
                 derived from it hold, so that a packet that is it alone \
                 can't be checked (\x02--resolve-open \
                 abstract-packet-check:runtime-error)",
                check_label(v)
            ),
            fixes: false,
            late: false,
            in_command_metadata: false,
            assigned: Vec::new(),
        });
        node.get_mut(&mut self.recs).own_items.insert(0, fail);
        Ok(false)
    }

    /// Binds the inputs of a custom checksum checked when the packet ends
    /// to the packet's values, all decoded by then, and notes them in its
    /// hook; a check with none is noted too.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check; left alone unless it is a custom checksum.
    /// * `v`      - Its XTCE algorithm.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if an input is refused as
    /// [`Compiler::bytes_hook_inputs`] refuses it, or the check has inputs
    /// and its field is split into segments or is in transformed data
    /// whose bits it is computed after, where tcs-xtce doesn't pass them.
    fn check_inputs(
        &mut self,
        node: &Shared<Node>,
        c: Shared<Check>,
        v: &x::ErrorDetectCorrectChoice,
        path: &Key,
        where_: &str,
    ) -> Result<()> {
        let Spec::Custom(hook) = c.get(&self.recs).spec else {
            return Ok(());
        };
        let x::ErrorDetectCorrectChoice::Checksum(cs) = v else {
            return Ok(());
        };
        let set = cs
            .input_algorithm
            .as_ref()
            .and_then(|a| a.input_set.as_ref());
        let name = hook.get(&self.recs).name.clone();
        if super::has_inputs(set) {
            let ch = c.get(&self.recs);
            if ch.late.is_some() || !ch.parts.is_empty() {
                return unsupported(format!(
                    "{where_}: the InputAlgorithm {name} of its Checksum has \
                     an InputSet, and its field {} is split into segments, \
                     or is in transformed data whose bits after it the \
                     check covers, where tcs-xtce doesn't pass a checksum \
                     its inputs (see Limitations in the manual): remove the \
                     InputSet",
                    ch.local.get(&self.recs).name
                ));
            }
        }
        let scope: Vec<Shared<Local>> =
            walk(&node.all_items(&self.recs), true, &self.recs)
                .into_iter()
                .filter_map(|i| match i {
                    Item::Value(v) => Some(v.local),
                    _ => None,
                })
                .collect();
        let runs = format!(
            "the InputAlgorithm {name} of its Checksum runs once the packet \
             is decoded, or, when encoding, once it is written"
        );
        let inputs = self.bytes_hook_inputs(
            hook,
            &super::criteria::set_inputs(set),
            path,
            &scope,
            where_,
            None,
            &runs,
        )?;
        c.get_mut(&mut self.recs).inputs = inputs;
        Ok(())
    }

    /// Checks the criteria reading a packet's checksum fields, which XTCE
    /// doesn't say how to read (undefined 31): with `--resolve-open
    /// check-criteria:computed`, they read the value the check computes,
    /// and so are checked once the checks are, which marks each
    /// RestrictionCriteria of an included container that does `late`.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `fields` - Its checks' fields.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, with `check-criteria:reject`, for any criterion on a
    /// checksum field; and with either reading for one that decides which
    /// entries the packet holds, or that is inside a conditional or
    /// repeated container or transformed data.
    fn checksum_criteria(
        &mut self,
        node: &Shared<Node>,
        fields: &[Shared<Local>],
        where_: &str,
    ) -> Result<()> {
        let recs = &self.recs;
        let reads = |t: &Term| {
            t.locals(recs)
                .into_iter()
                .find(|x| fields.iter().any(|f| f.same(x)))
                .map(|l| l.get(recs).name.clone())
        };
        let chain = node.chain(recs);
        // A criterion that decides which entries follow it: the check
        // would need the entries, and they the check (see Limitations).
        let cycle = |name: &str, what: &str| {
            unsupported(format!(
                "{where_}: {what} on checksum field {name} decides which \
                 entries the packet holds, and a check computed over them \
                 would need them first; tcs-xtce computes and verifies a \
                 check once the whole packet is read or written (see \
                 Limitations): decide the entries by another value"
            ))
        };
        let follows = |k: usize| {
            chain[k..].iter().any(|n| {
                walk(&n.get(recs).items, true, recs)
                    .iter()
                    .any(|i| matches!(i, Item::Value(_)))
            })
        };
        let mut derived = None;
        for (k, n) in chain.iter().enumerate() {
            if let Some(name) = n.get(recs).criteria.iter().find_map(reads) {
                // A derived container's criteria decide nothing when no
                // entry follows them.
                if follows(k) {
                    return cycle(&name, "a RestrictionCriteria");
                }
                derived.get_or_insert(name);
            }
        }
        for n in &chain {
            for it in &n.get(recs).items {
                if let Some(name) = conds(it).iter().find_map(reads) {
                    return cycle(&name, "an IncludeCondition");
                }
            }
        }
        let own = &node.get(recs).own_criteria;
        if let Some(name) = own.iter().find_map(reads) {
            return unsupported(format!(
                "{where_}: an assignment on checksum field {name}"
            ));
        }
        // The RestrictionCriteria of included containers: those at the top
        // of a container's entries are checked last.
        let mut top: Vec<(Shared<Node>, usize)> = Vec::new();
        let mut first: Option<String> = None;
        for n in &chain {
            for (i, it) in n.get(recs).items.iter().enumerate() {
                if let Item::Require(r) = it {
                    if let Some(name) = r.criteria.iter().find_map(reads) {
                        first.get_or_insert(name);
                        top.push((*n, i));
                    }
                }
            }
        }
        for it in walk(&node.all_items(recs), true, recs) {
            if let Item::Require(r) = &it {
                let inner = r.criteria.iter().find_map(reads);
                if let Some(name) = inner {
                    first.get_or_insert(name);
                }
            }
        }
        let nested = chain.iter().any(|n| {
            nested_requires(&n.get(recs).items, recs)
                .iter()
                .any(|r| r.criteria.iter().any(|t| reads(t).is_some()))
        });
        let Some(name) = derived.or(first) else {
            return Ok(());
        };
        if !self.resolve.is("check-criteria", "computed") {
            return crate::resolve::rejected(
                "check-criteria",
                where_,
                &format!(
                    "a criterion on checksum field {name}, and XTCE doesn't \
                     say whether it reads the value received or the one the \
                     check computes (undefined 31)"
                ),
            );
        }
        let read = fields.iter().find(|f| {
            let l = f.get(recs);
            l.name == name && (l.optional || l.vt().enc.bits() > 64)
        });
        if read.is_some() {
            return unsupported(format!(
                "{where_}: a criterion on checksum field {name}, which may be \
                 absent or is wider than 64 bits (see Limitations)"
            ));
        }
        if nested {
            return unsupported(format!(
                "{where_}: a RestrictionCriteria on checksum field {name} in a \
                 container included under a condition, repeated or \
                 transformed (see Limitations)"
            ));
        }
        for (n, i) in top {
            if let Item::Require(r) = &mut n.get_mut(&mut self.recs).items[i] {
                r.late = true;
            }
        }
        Ok(())
    }

    /// Says whether a CRC's data is reflected, from its reflectData and
    /// direction as `--resolve-open crc-direction` combines them
    /// (undefined 51), where reflectData reflects the bits of each byte.
    /// Under `reflect-both` a direction of leastSignificantBitFirst
    /// reflects the data, and its caller reflects the remainder too.
    ///
    /// # Arguments
    ///
    /// * `given`  - What the CRC gives.
    /// * `where_` - What has the CRC, for error messages.
    ///
    /// # Returns
    ///
    /// Whether the bits of each byte are reflected.
    ///
    /// # Errors
    ///
    /// Unsupported, under `crc-direction:reject`, if both a direction and
    /// reflectData="true" are given, or a direction of
    /// leastSignificantBitFirst on a CRC of 2 bits or more, which
    /// `reflect-both` reads as reflecting the remainder too; and under
    /// `reflect-both`, if that direction comes with reflectData or
    /// reflectRemainder true, which the reading doesn't say how to
    /// combine with it.
    fn crc_direction(&self, given: &CrcGiven, where_: &str) -> Result<bool> {
        let CrcGiven {
            width,
            reflect,
            remainder,
            direction,
        } = *given;
        let lsb = direction == Some(x::BitOrderType::LeastSignificantBitFirst);
        // The readings differ where both are given, and where the
        // direction is least significant bit first, which reflect-both
        // reads as reflecting a remainder of 2 bits or more too.
        if self.resolve.is("crc-direction", "reject") {
            if reflect && direction.is_some() {
                return crate::resolve::rejected(
                    "crc-direction",
                    where_,
                    "a CRC with both a direction and reflectData=\"true\" \
                     reflects its data once, twice or as the direction \
                     alone says, by the readings of undefined 51",
                );
            }
            if lsb && width >= 2 {
                return crate::resolve::rejected(
                    "crc-direction",
                    where_,
                    &format!(
                        "a {width}-bit CRC with \
                         direction=\"leastSignificantBitFirst\" reflects its \
                         data, and its remainder too if the direction is \
                         read as the usual reflected CRC's, by the readings \
                         of undefined 51"
                    ),
                );
            }
        }
        let both = self.resolve.is("crc-direction", "reflect-both");
        if both && lsb && (reflect || remainder) {
            let what = if reflect {
                "reflectData"
            } else {
                "reflectRemainder"
            };
            return unsupported(format!(
                "{where_}: a CRC with direction=\"leastSignificantBitFirst\" \
                 and {what}=\"true\", under --resolve-open \
                 crc-direction:reflect-both, which reads the direction as \
                 reflecting both the data and the remainder, and doesn't \
                 say whether {what} then reflects them again or is the same \
                 reflection said twice (undefined 51); give the direction \
                 alone, or use --resolve-open crc-direction:cancel, \
                 reflect-once or direction-wins"
            ));
        }
        Ok(match self.resolve.get("crc-direction") {
            "reflect-once" => reflect || lsb,
            "direction-wins" if direction.is_some() => lsb,
            "direction-wins" => reflect,
            "reflect-both" => reflect || lsb,
            _ => reflect != lsb,
        })
    }

    /// Says how a CRC with reflectData="true" takes its data as
    /// little-endian words, under `--resolve-open
    /// data-reflect:little-endian` (incomplete 23): the words
    /// `data-reflect-word` gives, the tail `data-reflect-tail` gives, and
    /// a direction only under `data-reflect-direction:independent`.
    ///
    /// # Arguments
    ///
    /// * `width`     - The CRC's width in bits.
    /// * `direction` - Its direction, if the document gives one.
    /// * `where_`    - What has the CRC, for error messages.
    ///
    /// # Returns
    ///
    /// How it takes its data.
    ///
    /// # Errors
    ///
    /// Unsupported, under `data-reflect-word:reject`; under `crc-width`,
    /// if the width isn't whole bytes; and under
    /// `data-reflect-direction:reject`, if a direction is given.
    fn little_endian(
        &self,
        width: i64,
        direction: Option<x::BitOrderType>,
        where_: &str,
    ) -> Result<pk::LittleEndian> {
        let word =
            match self.resolve.get("data-reflect-word") {
                "crc-width" if width % 8 != 0 => {
                    return unsupported(format!(
                    "{where_}: a {width}-bit CRC with reflectData=\"true\", \
                     under --resolve-open data-reflect:little-endian and \
                     data-reflect-word:crc-width, which take its data as \
                     little-endian words of the CRC's width: {width} bits \
                     aren't a whole number of bytes, so the words have no \
                     byte order; use --resolve-open \
                     data-reflect-word:whole-data to take the data as one \
                     word, or data-reflect:reflect-bits if the bits of each \
                     byte are meant to be reflected"
                ))
                }
                "crc-width" => pk::DataWord::CrcWidth,
                "whole-data" => pk::DataWord::WholeData,
                _ => return crate::resolve::rejected(
                    "data-reflect-word",
                    where_,
                    "a CRC with reflectData=\"true\", which --resolve-open \
                     data-reflect:little-endian takes as little-endian \
                     data, and XTCE doesn't say the size of the words whose \
                     bytes are put in order (incomplete 23)",
                ),
            };
        if direction.is_some()
            && self.resolve.is("data-reflect-direction", "reject")
        {
            return crate::resolve::rejected(
                "data-reflect-direction",
                where_,
                "a CRC with both a direction and reflectData=\"true\", \
                 which --resolve-open data-reflect:little-endian takes as \
                 little-endian data, and XTCE doesn't say how the direction \
                 goes with the data's byte order (incomplete 23)",
            );
        }
        let tail = match self.resolve.get("data-reflect-tail") {
            "pad-front" => pk::DataTail::PadFront,
            "pad-back" => pk::DataTail::PadBack,
            "leave" => pk::DataTail::Leave,
            _ => pk::DataTail::Reject,
        };
        Ok(pk::LittleEndian { word, tail })
    }

    /// Refuses, under `--resolve-open data-reflect-tail:reject`, a CRC
    /// whose little-endian data always leaves bits that don't fill a word
    /// (incomplete 23); where the bits it covers may vary, the packet is
    /// refused instead when it has such bits.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, for such a CRC.
    fn data_tail(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        where_: &str,
    ) -> Result<()> {
        let k = c.get(&self.recs);
        let Spec::Crc(width, .., Some(le)) = &k.spec else {
            return Ok(());
        };
        if le.tail != pk::DataTail::Reject {
            return Ok(());
        }
        let Some(bits) = self.fixed_cover(node, c) else {
            return Ok(());
        };
        let word = match le.word {
            pk::DataWord::CrcWidth => *width as usize,
            _ => bits.next_multiple_of(8),
        };
        if bits == 0 || bits.is_multiple_of(word) {
            return Ok(());
        }
        let name = k.local.get(&self.recs).name.clone();
        let words = match le.word {
            pk::DataWord::CrcWidth => {
                format!("a whole number of its {word}-bit words")
            }
            _ => "whole bytes".to_string(),
        };
        crate::resolve::rejected(
            "data-reflect-tail",
            where_,
            &format!(
                "the CRC in field {name}, whose data --resolve-open \
                 data-reflect:little-endian takes as little-endian words, \
                 covers {bits} bits, which aren't {words}, and XTCE doesn't \
                 say what is done with the bits left over (incomplete 23)"
            ),
        )
    }

    /// Finds how many bits a check covers, where that is the same in
    /// every packet: its start, its end and its field are each at a place
    /// no value moves, and none of its bits is left out or found apart.
    /// Where are found as the run-time codec finds them, by
    /// [`crate::dynxtce::interp::region`], with the packet's end that of
    /// its last byte.
    ///
    /// # Arguments
    ///
    /// * `node` - The packet.
    /// * `c`    - The check.
    ///
    /// # Returns
    ///
    /// The bits, or `None` where they may vary or that isn't known.
    fn fixed_cover(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
    ) -> Option<usize> {
        let k = c.get(&self.recs);
        if k.exclude
            || k.stop.is_some()
            || k.late.is_some()
            || !k.parts.is_empty()
        {
            return None;
        }
        let items = node.packet_items(&self.recs);
        let at = |i: usize| {
            let (pos, _) = static_end(&items[..i], 0, &self.recs)?;
            usize::try_from(pos).ok()
        };
        let field = items.iter().rposition(
            |it| matches!(it, Item::Value(v) if v.local.same(&k.local)),
        )?;
        let pos = at(field)?;
        let mark = |id: i64| -> Option<usize> {
            if id == 0 {
                return Some(0);
            }
            at(items
                .iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == id))?)
        };
        let last = usize::try_from(k.start.max(k.end.unwrap_or(0))).ok()?;
        let mut marks = vec![0usize; last + 1];
        marks[usize::try_from(k.start).ok()?] = mark(k.start)?;
        if let Some(e) = k.end {
            marks[usize::try_from(e).ok()?] = mark(e)?;
        }
        let (stop, extent) = static_end(&items, 0, &self.recs)?;
        let end = usize::try_from(stop.max(extent)).ok()?.next_multiple_of(8);
        let (from, to) = crate::dynxtce::interp::region(k, &marks, pos, end);
        Some(to.saturating_sub(from))
    }

    /// Says what a CRC's `reflectRemainder` does to its remainder, by
    /// `--resolve-open remainder-reflect` (ambiguous 109): XTCE 1.3 calls
    /// it both reversing the bits of the result and the endianness of the
    /// output, which differ on every CRC of 2 bits or more. In a document
    /// written in XTCE 1.2, whose schema gives the attribute no annotation
    /// of its own and whose CRCType annotation reverses "the bit order in
    /// ... the result" (XTCE 1.2 schema, lines 3737 and 3738), it reverses
    /// the bits, with no option.
    ///
    /// # Arguments
    ///
    /// * `width`  - The CRC's width in bits.
    /// * `given`  - Its `reflectRemainder`, if given.
    /// * `v12`    - Whether the CRC is in a document written in XTCE 1.2.
    /// * `where_` - What has the CRC, for error messages.
    ///
    /// # Returns
    ///
    /// Whether the remainder's bits are reflected, and whether its bytes
    /// are swapped, each before the final XOR.
    ///
    /// # Errors
    ///
    /// Unsupported for `reflectRemainder="true"` on a CRC of 2 bits or
    /// more under `reject`, and on one that isn't whole bytes (but of 1
    /// bit, where every reading leaves it as it is) under `byte-swap`.
    fn remainder(
        &self,
        width: i64,
        given: Option<bool>,
        v12: bool,
        where_: &str,
    ) -> Result<(bool, bool)> {
        if !given.unwrap_or(false) || width < 2 {
            // Nothing to do, or a 1-bit remainder, the same reversed.
            return Ok((false, false));
        }
        if v12 {
            return Ok((true, false));
        }
        match self.resolve.get("remainder-reflect") {
            "bit-reflect" => Ok((true, false)),
            "byte-swap" if width % 8 != 0 => unsupported(format!(
                "{where_}: a {width}-bit CRC with reflectRemainder=\"true\", \
                 under --resolve-open remainder-reflect:byte-swap, which \
                 swaps the bytes of the remainder: {width} bits aren't a \
                 whole number of bytes, so there are no bytes to swap; use \
                 --resolve-open remainder-reflect:bit-reflect if the \
                 remainder's bits are meant to be reversed"
            )),
            "byte-swap" => Ok((false, true)),
            _ => crate::resolve::rejected(
                "remainder-reflect",
                where_,
                &format!(
                    "a {width}-bit CRC with reflectRemainder=\"true\" has \
                     its remainder's bits reversed, or its bytes swapped, \
                     which give different checksums, by the readings of \
                     ambiguous 109"
                ),
            ),
        }
    }

    /// Takes a check under `--resolve-open check-span` (undefined 25)
    /// where its readings may give it different bits: refuses it under
    /// `reject`, and marks it `exclude` under `exclude-field`, which
    /// [`Compiler::exclude_limits`] then checks. Where they can't differ,
    /// the check is left as `to-field` makes it.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `check-span:reject`, for such a check.
    fn check_span(
        &mut self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        where_: &str,
    ) -> Result<()> {
        if self.resolve.is("check-span", "to-field") {
            return match self.covers_own_field(node, c) {
                Some(what) => unsupported(format!(
                    "{where_}: under \x02--resolve-open check-span:to-field, \
                     {what}; encoding computes the check with the field \
                     still zero and decoding with its value in place, so \
                     tcs-xtce could not read the packets it writes: use \
                     \x01--resolve-open check-span:exclude-field, which leaves \
                     the field out, or put the field last in the container \
                     it checks, with reference=\"end\" bitsFromReference \
                     its size"
                )),
                None => Ok(()),
            };
        }
        let Some(what) = self.span_differs(node, c) else {
            return Ok(());
        };
        if self.resolve.is("check-span", "exclude-field") {
            c.get_mut(&mut self.recs).exclude = true;
            return Ok(());
        }
        crate::resolve::rejected(
            "check-span",
            where_,
            &format!(
                "{what}, and XTCE doesn't say where an error check stops \
                 (undefined 25): put the field last in the container it \
                 checks, with reference=\"end\" bitsFromReference its size"
            ),
        )
    }

    /// Says how the readings of where a check stops (undefined 25) may
    /// give a check different bits: `to-field`'s, up to its field with
    /// `reference="start"` and to `bitsFromReference` bits before the end
    /// with `reference="end"`, and `exclude-field`'s, to the end leaving
    /// the field out. With `reference="start"` they differ where bits may
    /// follow the field in what the check covers; with `reference="end"`,
    /// where the field isn't surely the last `bitsFromReference` bits.
    /// The end of a packet is that of its last byte, so padding to it
    /// counts as bits after the field.
    ///
    /// # Arguments
    ///
    /// * `node` - The packet.
    /// * `c`    - The check.
    ///
    /// # Returns
    ///
    /// How they may differ, for a message, or `None` where they can't.
    fn span_differs(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
    ) -> Option<String> {
        let (l, start, end, skip, from_end) = {
            let c = c.get(&self.recs);
            (c.local, c.start, c.end, c.skip, c.from_end)
        };
        let (flat, at, stop) = self.field_place(node, c)?;
        let after = bits_after(&flat, at, stop, &self.recs);
        // A packet's end is its last byte's: bits that don't fill it are
        // followed by padding.
        let padded = end.is_none()
            && !ends_on_byte(&node.all_items(&self.recs), &self.recs);
        let name = l.get(&self.recs).name.clone();
        let bits = fixed_bits(&l.get(&self.recs).vt().clone());
        let pad = if padded {
            ", or padding to the packet's last byte"
        } else {
            ""
        };
        if from_end {
            if after == 0 && !padded && bits == Some(skip) {
                return None;
            }
            return Some(format!(
                "its reference is \"end\", and its field {name} is not \
                 surely the last {skip} bits (bitsFromReference) of what it \
                 covers{pad}, so that the bits from the start to {skip} bits \
                 before the end, as check-span:to-field reads them, and \
                 those to the end less the field, as \
                 check-span:exclude-field reads them, differ"
            ));
        }
        // A field surely ended before the bits start is outside them
        // either way.
        let before = self.ends_before(node, start, skip, &l);
        if (after == 0 && !padded) || before {
            return None;
        }
        Some(format!(
            "up to {after} bits{pad} may follow its field {name} in what it \
             covers, which check-span:to-field leaves out and \
             check-span:exclude-field, to the end leaving out the field, \
             takes in"
        ))
    }

    /// Says whether a field surely ends within the first bits after a
    /// Mark, and so before the bits of a check that skips them start.
    /// Where it is on the wire is that of what holds it: itself, or the
    /// outermost transformed data it is in.
    ///
    /// # Arguments
    ///
    /// * `node`  - The packet.
    /// * `start` - The Mark, 0 for the packet's start.
    /// * `skip`  - The bits skipped after it.
    /// * `l`     - The field.
    ///
    /// # Returns
    ///
    /// Whether it surely ends within them; false where that isn't known.
    fn ends_before(
        &self,
        node: &Shared<Node>,
        start: i64,
        skip: i64,
        l: &Shared<Local>,
    ) -> bool {
        let wire = walk(&node.all_items(&self.recs), false, &self.recs);
        let field = |it: &Item| matches!(it, Item::Value(v) if v.local.same(l));
        let holds = |it: &Item| match it {
            Item::Transform(t) => {
                walk(&t.get(&self.recs).items, true, &self.recs)
                    .iter()
                    .any(field)
            }
            it => field(it),
        };
        let from = if start == 0 {
            Some(0)
        } else {
            wire.iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == start))
        };
        match (from, wire.iter().rposition(holds)) {
            (Some(f), Some(h)) if f <= h => {
                measure(&wire[f..=h], 0, &self.recs).0 <= skip
            }
            _ => false,
        }
    }

    /// Says whether a check's bits may hold another check's field, as the
    /// check-span reading in force places them: with `reference="start"`
    /// they start `bitsFromReference` bits after the start and run to the
    /// field, or, left out, to the end; with `reference="end"` they run
    /// from the start to the field, or, left out, to the end. A field the
    /// copies of a repeated container hold more than once counts where
    /// it is last.
    ///
    /// # Arguments
    ///
    /// * `node` - The packet.
    /// * `c`    - The check whose bits are looked at.
    /// * `o`    - The check whose field is looked for.
    ///
    /// # Returns
    ///
    /// Whether they may hold it; false where they surely don't.
    fn holds_field(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        o: &Shared<Check>,
    ) -> bool {
        let (start, skip, from_end, exclude) = {
            let k = c.get(&self.recs);
            (k.start, k.skip, k.from_end, k.exclude)
        };
        let ol = o.get(&self.recs).local;
        let Some((flat, at, stop)) = self.field_place(node, c) else {
            return false;
        };
        let first = if start == 0 {
            Some(0)
        } else {
            flat.iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == start))
        };
        let Some(first) = first else {
            return false;
        };
        let segment = |it: &Item| match it {
            Item::Segment(g) => g.get(&self.recs).local.same(&ol),
            _ => false,
        };
        let field =
            |it: &Item| matches!(it, Item::Value(v) if v.local.same(&ol));
        let Some(b) = flat
            .iter()
            .position(segment)
            .or_else(|| flat.iter().rposition(field))
        else {
            return false;
        };
        let end = if exclude { stop } else { at };
        if b < first || b >= end || b == at {
            return false;
        }
        from_end || !self.ends_before(node, start, skip, &ol)
    }

    /// Orders the checks of one ErrorDetectCorrect as `--resolve-open
    /// check-order` says, where one's bits may hold another's field
    /// (undefined 140): `reject` refuses the checks where the readings
    /// may compute them differently, that is, where a check's bits hold
    /// the field of one that doesn't come before it both in the document
    /// and in the packet; `field-order` keeps the order of their fields,
    /// tcs-xtce 0's; `document-order` computes them in the order the
    /// document lists them; and `as-received` computes each check whose
    /// field another's bits hold before that one, so that each covers the
    /// data as it is sent.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `group`  - The checks, in document order.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Returns
    ///
    /// The order to compute them in, or an empty list to keep the order
    /// of their fields.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject` where the readings differ; under
    /// `document-order`, for a check whose bits hold the field of one
    /// computed after it, which tcs-xtce can't verify; and under
    /// `as-received`, for checks each of whose bits hold the other's
    /// field.
    fn check_order(
        &self,
        node: &Shared<Node>,
        group: &[Shared<Check>],
        where_: &str,
    ) -> Result<Vec<Shared<Check>>> {
        let reading = self.resolve.get("check-order");
        if reading == "field-order" {
            return Ok(Vec::new());
        }
        let name = |c: &Shared<Check>| {
            c.get(&self.recs).local.get(&self.recs).name.clone()
        };
        let place = |c: &Shared<Check>| {
            self.field_place(node, c).map_or(usize::MAX, |p| p.1)
        };
        // held[i] lists the checks whose fields check i's bits hold.
        let held: Vec<Vec<usize>> = group
            .iter()
            .map(|c| {
                (0..group.len())
                    .filter(|&j| {
                        !group[j].same(c)
                            && self.holds_field(node, c, &group[j])
                    })
                    .collect()
            })
            .collect();
        match reading {
            "document-order" => {
                for (i, hs) in held.iter().enumerate() {
                    if let Some(&j) = hs.iter().find(|&&j| j > i) {
                        return unsupported(format!(
                            "{where_}: under \x02--resolve-open \
                             check-order:document-order, the check in field \
                             {} is computed before checksum field {}, which \
                             its bits hold, is filled in, and tcs-xtce can't \
                             verify a check over a field as it was before it \
                             was filled in (see Limitations): list the \
                             checks the other way round, or use \
                             \x01--resolve-open check-order:as-received",
                            name(&group[i]),
                            name(&group[j])
                        ));
                    }
                }
                Ok(group.to_vec())
            }
            "as-received" => {
                // Each check after those whose fields it holds; among those
                // free to go, the one whose field comes first.
                let mut done = vec![false; group.len()];
                let mut order = Vec::new();
                while order.len() < group.len() {
                    let next = (0..group.len())
                        .filter(|&i| !done[i])
                        .filter(|&i| held[i].iter().all(|&j| done[j]))
                        .min_by_key(|&i| place(&group[i]));
                    let Some(i) = next else {
                        let left: Vec<String> = (0..group.len())
                            .filter(|&i| !done[i])
                            .map(|i| name(&group[i]))
                            .collect();
                        return unsupported(format!(
                            "{where_}: under \x02--resolve-open \
                             check-order:as-received, the bits of the checks \
                             in fields {} hold one another's fields, so no \
                             order computes each over the data as it is sent",
                            left.join(", ")
                        ));
                    };
                    done[i] = true;
                    order.push(group[i]);
                }
                Ok(order)
            }
            _ => {
                for (i, hs) in held.iter().enumerate() {
                    for &j in hs {
                        if j < i && place(&group[j]) < place(&group[i]) {
                            continue;
                        }
                        return crate::resolve::rejected(
                            "check-order",
                            where_,
                            &format!(
                                "the bits of the check in field {} may hold \
                                 checksum field {}, of the same \
                                 ErrorDetectCorrect, which comes {}, and \
                                 XTCE doesn't say in which order several \
                                 checks are computed (undefined 140): \
                                 computed in the document's order, the \
                                 order of their fields, or each over the \
                                 data as it is sent, they may give \
                                 different values; list the check whose \
                                 field the other's bits hold first, and put \
                                 its field first",
                                name(&group[i]),
                                name(&group[j]),
                                if j > i {
                                    "after it in the document"
                                } else {
                                    "after it in the packet"
                                }
                            ),
                        );
                    }
                }
                Ok(Vec::new())
            }
        }
    }

    /// Says whether, under `check-span:to-field`, a check with
    /// `reference="end"` may cover its own field. Its bits run from the
    /// start to `bitsFromReference` bits before the end, and so take in
    /// some of the field wherever the field, the bits that may follow it
    /// and any padding to the packet's last byte may be more than
    /// `bitsFromReference` bits. With `reference="start"` the bits stop
    /// at the field, and never take it in.
    ///
    /// # Arguments
    ///
    /// * `node` - The packet.
    /// * `c`    - The check.
    ///
    /// # Returns
    ///
    /// How it may cover its field, for a message, or `None` where it
    /// can't.
    fn covers_own_field(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
    ) -> Option<String> {
        let (l, end, skip, from_end) = {
            let c = c.get(&self.recs);
            (c.local, c.end, c.skip, c.from_end)
        };
        if !from_end {
            return None;
        }
        let (flat, at, stop) = self.field_place(node, c)?;
        let after = max_bits(&flat[(at + 1).min(stop)..stop], &self.recs);
        // Bits that don't fill a packet's last byte are followed by up to
        // 7 bits of padding.
        let pad = if end.is_none()
            && !ends_on_byte(&node.all_items(&self.recs), &self.recs)
        {
            7
        } else {
            0
        };
        let name = l.get(&self.recs).name.clone();
        let tail = match fixed_bits(&l.get(&self.recs).vt().clone()) {
            Some(bits) => bits.saturating_add(after).saturating_add(pad),
            None => i64::MAX,
        };
        if tail <= skip {
            return None;
        }
        Some(format!(
            "the check in field {name} covers the bits from the start to \
             {skip} bits (bitsFromReference) before the end, but the \
             field, with what may follow it, may take more than the last \
             {skip} bits, and so be among the bits it covers"
        ))
    }

    /// Finds where a check's field and the end of what it covers are
    /// among a packet's items, flattened with the copies of repeated
    /// containers, for the checks of each copy. A field split into
    /// segments is where its first segment is
    /// (`segmented-check:first-segment`).
    ///
    /// # Arguments
    ///
    /// * `node` - The packet.
    /// * `c`    - The check.
    ///
    /// # Returns
    ///
    /// The items, the field's index among them and the index where what
    /// the check covers ends, or `None` if either isn't among them.
    fn field_place(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
    ) -> Option<(Vec<Item>, usize, usize)> {
        let (l, end) = {
            let c = c.get(&self.recs);
            (c.local, c.end)
        };
        let flat = walk_copies(&node.all_items(&self.recs), &self.recs);
        let field =
            |it: &Item| matches!(it, Item::Value(v) if v.local.same(&l));
        let segment = |it: &Item| match it {
            Item::Segment(g) => g.get(&self.recs).local.same(&l),
            _ => false,
        };
        let at = match flat.iter().position(segment) {
            Some(first) => first,
            None => flat.iter().rposition(field)?,
        };
        let stop = match end {
            None => flat.len(),
            Some(e) => flat
                .iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == e))?,
        };
        Some((flat, at, stop))
    }

    /// Refuses, under `--resolve-open check-span:exclude-field`, a check
    /// marked `exclude` whose bits tcs-xtce can't take with its field left
    /// out: a custom checksum, whose function is given one range of bits;
    /// a field split into segments or in transformed data, whose bits on
    /// the wire aren't the field's; and a check whose bits may hold
    /// another check's field after its own, which encoding fills in after
    /// it.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check.
    /// * `checks` - The packet's checks.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, for such a check.
    fn exclude_limits(
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        checks: &[Shared<Check>],
        where_: &str,
    ) -> Result<()> {
        let k = c.get(&self.recs);
        if !k.exclude {
            return Ok(());
        }
        let l = k.local;
        let name = l.get(&self.recs).name.clone();
        let why = format!(
            "{where_}: under check-span:exclude-field, the check in field \
             {name} covers bits on both sides of the field"
        );
        let field =
            |it: &Item| matches!(it, Item::Value(v) if v.local.same(&l));
        let items = node.all_items(&self.recs);
        let transformed = walk(&items, true, &self.recs).iter().any(|i| {
            matches!(i, Item::Transform(t)
                if walk(&t.get(&self.recs).items, true, &self.recs)
                    .iter()
                    .any(field))
        });
        let limit = if matches!(k.spec, Spec::Custom(_)) {
            "a custom checksum, whose function is given one range of bits"
        } else if self.segmented.contains(&l.get(&self.recs).id) {
            "its field is split into segments"
        } else if transformed {
            "its field is in transformed data, where its bits on the wire \
             aren't the field's"
        } else {
            ""
        };
        if !limit.is_empty() {
            return unsupported(format!(
                "{why}, and {limit} (see Limitations)"
            ));
        }
        // Encoding computes the checks in the order of their fields, and
        // so one can't cover another's field after its own.
        let Some((flat, at, stop)) = self.field_place(node, c) else {
            return Ok(());
        };
        for o in checks.iter().filter(|o| !o.same(c)) {
            let ol = o.get(&self.recs).local;
            let later = flat[(at + 1).min(stop)..stop]
                .iter()
                .any(|it| matches!(it, Item::Value(v) if v.local.same(&ol)));
            if later {
                return unsupported(format!(
                    "{why}, among them checksum field {}, which encoding \
                     fills in after it (see Limitations)",
                    ol.get(&self.recs).name
                ));
            }
        }
        Ok(())
    }

    /// Lets a check of a packet cover bytes outside the transformed data
    /// its field is in, where encoding can compute it before the
    /// transform, or after it, `late`.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `c`      - The check; left alone unless its field is in transformed
    ///              data.
    /// * `checks` - The packet's checks.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if the container is conditional, the container
    /// follows the check's start, the check's bits run into it, or they
    /// hold a field that encoding fills in after the late check.
    fn early_check(
        &mut self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        checks: &[Shared<Check>],
        where_: &str,
    ) -> Result<()> {
        let cl = c.get(&self.recs).local;
        let holders: Vec<Mut<Transform>> =
            walk(&node.all_items(&self.recs), true, &self.recs)
                .into_iter()
                .filter_map(|i| match i {
                    Item::Transform(t) => Some(t),
                    _ => None,
                })
                .filter(|t| {
                    walk(&t.get(&self.recs).items, true, &self.recs).iter().any(
                        |x| matches!(x, Item::Value(v) if v.local.same(&cl)),
                    )
                })
                .collect();
        let Some(outer) = holders.first().cloned() else {
            return Ok(());
        };
        let why = format!(
            "{where_}: checksum field {} is in transformed data, but its check \
             covers bytes outside it",
            cl.get(&self.recs).name
        );
        let is_outer =
            |it: &Item| matches!(it, Item::Transform(t) if t.same(&outer));
        let owner = node
            .chain(&self.recs)
            .into_iter()
            .find(|n| n.get(&self.recs).items.iter().any(is_outer));
        let Some(owner) = owner else {
            return unsupported(format!("{why} in a conditional container"));
        };
        // A field with an IncludeCondition is computed only when it is
        // there, as one outside transformed data is: the Mark that ends
        // the bits is placed whether or not it is.
        let flat = walk(&node.all_items(&self.recs), false, &self.recs);
        let at = flat.iter().position(is_outer).expect("the container");
        let mark_at = |mid: i64| {
            flat.iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == mid))
        };
        let (start, end_mark, skip, from_end) = {
            let c = c.get(&self.recs);
            (c.start, c.end, c.skip, c.from_end)
        };
        let first = if start == 0 { Some(0) } else { mark_at(start) };
        let Some(first) = first.filter(|f| *f <= at) else {
            return unsupported(format!("{why}, after it"));
        };
        let raw = outer.get(&self.recs).raw;
        let later: Vec<Shared<Local>> = checks
            .iter()
            .filter(|k| !k.same(c))
            .map(|k| k.get(&self.recs).local)
            .collect();
        let in_later = |l: &Shared<Local>| later.iter().any(|x| x.same(l));
        let mut back = 0;
        if from_end {
            let end = match end_mark {
                None => Some(flat.len()),
                Some(e) => mark_at(e),
            };
            let bad = match (end, raw) {
                (Some(end), Some(raw)) => {
                    max_bits(&flat[at + 1..end], &self.recs) != 0
                        || skip < 8 * raw
                }
                _ => true,
            };
            if bad {
                return into_transform(&why, "may run into it");
            }
            back = skip - 8 * raw.unwrap();
        } else if skip != 0 {
            // The bits start past the field, and so run into the
            // container, unless what comes before it is surely as long.
            let mut bits = 0;
            for it in &flat[first..at] {
                let b = match it {
                    Item::Mark(_) | Item::Require(_) | Item::Verify(_) => {
                        Some(0)
                    }
                    Item::Pad(p) => Some(p.bits),
                    Item::Fixed(f) => Some(f.bits),
                    Item::Segment(s) => Some(s.get(&self.recs).bits),
                    Item::Value(v) if !v.local.get(&self.recs).optional => {
                        fixed_bits(&v.local.get(&self.recs).vt().clone())
                    }
                    Item::Transform(t) => t.get(&self.recs).raw.map(|r| 8 * r),
                    _ => None,
                };
                let Some(b) = b else {
                    return into_transform(&why, "may run into it");
                };
                bits += b;
            }
            if bits < skip {
                match raw {
                    Some(r) if bits + 8 * r <= skip => {}
                    Some(_) => return into_transform(&why, "run into it"),
                    None => {
                        return crate::resolve::rejected(
                            "check-after-transform",
                            &why,
                            "they start in or after the container, whose \
                             size on the wire varies, and XTCE doesn't say \
                             where a check stops that covers bytes after a \
                             transformed container whose size varies \
                             (undefined 32)",
                        )
                    }
                }
                if holders.len() > 1 {
                    return unsupported(format!(
                        "{why}, after it, in nested transformed data"
                    ));
                }
                let end = match end_mark {
                    None => flat.len(),
                    Some(e) => mark_at(e).unwrap_or(flat.len()),
                };
                for it in &flat[at + 1..end] {
                    if let Item::Value(v) = it {
                        if in_later(&v.local) {
                            return unsupported(format!(
                                "{why}, after it, among them {}, which \
                                 encoding fills in after it",
                                v.local.get(&self.recs).name
                            ));
                        }
                    }
                }
                c.get_mut(&mut self.recs).late = Some(outer);
                // Encoding keeps the bytes to compute the check from
                // (undefined 93).
                outer.get_mut(&mut self.recs).keeps = true;
                return Ok(());
            }
        }
        for it in &flat[first..at] {
            if let Item::Value(v) = it {
                let l = &v.local;
                if in_later(l) {
                    return unsupported(format!(
                        "{why}, among them {}, which encoding fills in after \
                         the transform",
                        l.get(&self.recs).name
                    ));
                }
            }
        }
        let stop = self.next_id();
        {
            let c = c.get_mut(&mut self.recs);
            c.stop = Some(stop);
            c.stop_back = back;
        }
        {
            let o = owner.get_mut(&mut self.recs);
            let i = o.items.iter().position(is_outer).expect("the container");
            o.items.insert(i, Item::Mark(Mark { id: stop }));
        }
        holders
            .last()
            .unwrap()
            .get_mut(&mut self.recs)
            .patches
            .push(*c);
        Ok(())
    }

    /// Checks that a transformed container that takes the rest of the
    /// packet comes last.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `where_` - What it is, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, if such a container isn't last.
    pub(crate) fn check_rest(
        &self,
        node: &Shared<Node>,
        where_: &str,
    ) -> Result<()> {
        let top = node.all_items(&self.recs);
        let items = walk(&top, false, &self.recs);
        for (i, it) in items.iter().enumerate() {
            let Item::Transform(t) = it else {
                continue;
            };
            let t = t.get(&self.recs);
            if !t.rest() {
                continue;
            }
            let last = items[i + 1..]
                .iter()
                .all(|x| matches!(x, Item::Require(_) | Item::Mark(_)));
            if !last {
                return invalid(format!(
                    "{where_}: {} takes the rest of the packet but is not \
                     last",
                    t.name
                ));
            }
        }
        Ok(())
    }
}

/// Checks that no check computed before a late one covers the container
/// it transforms again.
///
/// # Arguments
///
/// * `node`   - The packet.
/// * `checks` - Every check of the packet.
/// * `where_` - What the packet is, for error messages.
/// * `recs`   - The records of the model.
///
/// # Errors
///
/// Unsupported, if one does.
fn stale_checks(
    node: &Shared<Node>,
    checks: &[Shared<Check>],
    where_: &str,
    recs: &Records,
) -> Result<()> {
    let flat = walk(&node.all_items(recs), false, recs);
    let mark_at = |mid: i64, default: usize| {
        flat.iter()
            .position(|it| matches!(it, Item::Mark(m) if m.id == mid))
            .unwrap_or(default)
    };
    for c in checks {
        let Some(late) = c.get(recs).late else {
            continue;
        };
        let at = flat
            .iter()
            .position(|it| matches!(it, Item::Transform(t) if t.same(&late)))
            .expect("the late container");
        for k in checks {
            let kk = k.get(recs);
            if k.same(c)
                || (kk.late.is_none() && kk.stop.is_none() && !kk.verified)
            {
                continue;
            }
            let first = if kk.start == 0 {
                0
            } else {
                mark_at(kk.start, flat.len())
            };
            let end = match (kk.stop, kk.end) {
                (Some(s), _) => mark_at(s, flat.len()),
                (None, None) => flat.len(),
                (None, Some(e)) => mark_at(e, flat.len()),
            };
            if first <= at && at < end {
                let cn = c.get(recs).local.get(recs).name.clone();
                return unsupported(format!(
                    "{where_}: checksum field {cn}'s check is computed once \
                     the packet is written, after {}'s, which covers the \
                     transformed data {cn} is in",
                    kk.local.get(recs).name
                ));
            }
        }
    }
    Ok(())
}

/// Finds the bits of the value an ErrorDetectCorrect algorithm gives.
///
/// # Arguments
///
/// * `spec` - The algorithm, as a Check's `spec` gives it.
///
/// # Returns
///
/// Its bits, or `None` for an XOR, which is its field's size, and a custom
/// checksum, whose size the application's function decides.
fn check_bits(spec: &Spec) -> Option<i64> {
    match spec {
        Spec::Crc(width, ..) => Some(*width),
        Spec::Named(_, Some(bits)) => Some(*bits),
        // A check digit is from 0 to 9.
        Spec::Named(name, None) => match name.as_str() {
            "adler32" => Some(32),
            "unix_sum" | "unix_sum_sysv" => Some(16),
            "luhn" | "verhoeff" | "damm" => Some(4),
            _ => None,
        },
        Spec::Parity(_) => Some(1),
        Spec::Xor(_) | Spec::Custom(_) => None,
    }
}

/// Finds the Requires that aren't at the top of a container's entries:
/// those in a container included under a condition, in transformed data,
/// or in the copies of a repeated container.
///
/// # Arguments
///
/// * `items` - A container's entries.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The Requires.
fn nested_requires(items: &[Item], recs: &Records) -> Vec<Require> {
    /// Collects the Requires among items.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `out`   - Where they go.
    /// * `recs`  - The records of the model.
    fn all(items: &[Item], out: &mut Vec<Require>, recs: &Records) {
        for it in walk_copies(items, recs) {
            if let Item::Require(r) = it {
                out.push(r);
            }
        }
    }
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::Cond(c) => all(&c.items, &mut out, recs),
            Item::Transform(t) => all(&t.get(recs).items, &mut out, recs),
            Item::Value(_) => {
                let mut inner = Vec::new();
                all(std::slice::from_ref(it), &mut inner, recs);
                out.extend(inner);
            }
            _ => {}
        }
    }
    out
}

/// Gathers the inputs of a type's transform algorithms, in its elements
/// and members too.
///
/// # Arguments
///
/// * `vt`  - The type.
/// * `out` - Where the inputs go.
fn of_type<'r>(vt: &'r VType, out: &mut Vec<&'r Input>) {
    match &vt.enc {
        Encoding::Xform(e) => {
            out.extend(e.decode_inputs.iter().chain(&e.encode_inputs));
        }
        Encoding::Array(e) => of_type(&e.elem, out),
        Encoding::Aggregate(e) => {
            for m in &e.members {
                of_type(&m.vtype, out);
            }
        }
        _ => {}
    }
}

/// Finds an input of a transform algorithm or a custom checksum that is
/// a checksum field of the packet, whose value encoding computes only once
/// the packet is written, after the algorithm has run, and XTCE doesn't
/// say whether such an input is the value received or the one about to be
/// computed (undefined 88): refused, or, under `--resolve-open
/// checksum-input:received`, the value received when decoding, with
/// encoding refused at run time.
///
/// # Arguments
///
/// * `node`    - The packet.
/// * `checks`  - Its checks.
/// * `fields`  - Their fields.
/// * `where_`  - What the packet is, for error messages.
/// * `resolve` - The resolutions of the open issues.
/// * `recs`    - The records of the model.
///
/// # Returns
///
/// Under `received`, the first such field, which encoding the packet
/// fails on; else `None`.
///
/// # Errors
///
/// Unsupported, naming the field, for such an input under
/// `checksum-input:reject`.
fn computed_inputs(
    node: &Shared<Node>,
    checks: &[Shared<Check>],
    fields: &[Shared<Local>],
    where_: &str,
    resolve: &crate::resolve::Resolutions,
    recs: &Records,
) -> Result<Option<Shared<Local>>> {
    let mut inputs: Vec<&Input> = Vec::new();
    for it in walk(&node.all_items(recs), true, recs) {
        match &it {
            Item::Value(v) => of_type(v.local.get(recs).vt(), &mut inputs),
            Item::Transform(t) => {
                let t = t.get(recs);
                inputs.extend(t.decode_inputs.iter().chain(&t.encode_inputs));
            }
            _ => {}
        }
    }
    for c in checks {
        inputs.extend(&c.get(recs).inputs);
    }
    for i in inputs {
        if let Input::Value(l, ..) = i {
            if fields.iter().any(|f| f.same(l)) {
                if resolve.is("checksum-input", "received") {
                    return Ok(Some(*l));
                }
                return crate::resolve::rejected(
                    "checksum-input",
                    where_,
                    &format!(
                        "a transform algorithm or checksum is given \
                         checksum field {} as an input, whose value encoding \
                         computes only once the packet is written, after the \
                         algorithm has run, and XTCE doesn't say whether the \
                         input is the checksum received or the one about to \
                         be computed (undefined 88)",
                        l.get(recs).name
                    ),
                );
            }
        }
    }
    Ok(None)
}

/// Gives the most bits that may follow a check's field in what the check
/// covers. Where they end with a Fill counting from a Mark before the
/// field, as `--resolve-open end-not-last:fit` makes the entries after an
/// entry located from the packet's end fit in its distance from the end,
/// the Fill takes only what the entries between leave of that distance,
/// which is found from the Mark when their sizes are fixed; otherwise
/// every bit the items after the field may take is counted.
///
/// # Arguments
///
/// * `flat` - The packet's items, copies laid out.
/// * `at`   - Where the field is in them.
/// * `stop` - Where what the check covers ends in them.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The bits.
fn bits_after(flat: &[Item], at: usize, stop: usize, recs: &Records) -> i64 {
    let rest = &flat[(at + 1).min(stop)..stop];
    let fitted = rest.iter().find_map(|it| match it {
        Item::Fill(f) => flat[..=at]
            .iter()
            .rposition(|m| matches!(m, Item::Mark(m) if m.id == f.start))
            .map(|i| (i, f.start)),
        _ => None,
    });
    let measured = fitted.and_then(|(i, id)| {
        let (field_end, _) = static_end(&flat[i + 1..=at], id, recs)?;
        let (pos, extent) = static_end(&flat[i + 1..stop], id, recs)?;
        Some(pos.max(extent) - field_end)
    });
    measured.unwrap_or_else(|| max_bits(rest, recs))
}

/// What a CRC gives that `--resolve-open crc-direction` reads (undefined
/// 51).
#[derive(Debug, Clone, Copy)]
struct CrcGiven {
    /// Its width in bits.
    width: i64,
    /// Whether its reflectData is true.
    reflect: bool,
    /// Whether its reflectRemainder is true.
    remainder: bool,
    /// Its direction, if the document gives one.
    direction: Option<x::BitOrderType>,
}
