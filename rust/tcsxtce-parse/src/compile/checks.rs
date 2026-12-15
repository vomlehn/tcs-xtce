//! A packet's ErrorDetectCorrect checks, and the checks of what a packet
//! may hold, as the Python parser's `check`, `node_checks`,
//! `check_rest` and their kin make them.

use crate::generated as x;
use num_bigint::BigInt;
use num_traits::ToPrimitive;

use super::bind::{checksum_size, plain_order};
use super::layout::{conds, fixed_bits, max_bits, measure};
use super::mission::item_dyns;
use super::types::hex_bytes;
use super::{qname, AlgorithmDef, Bin, Compiler};

use crate::dump::{Mut, Shared};
use crate::model::Records;
use crate::model::{
    invalid, unsupported, walk, walk_copies, Check, CheckPart, Encoding, Input,
    IntEnc, Item, Key, Local, Mark, Node, Require, Result, Spec, Term,
    Transform, VType,
};
use std::sync::Arc;

/// Lists the ErrorDetectCorrect items of a container's BinaryEncoding
/// that name the parameter holding their value; the others only document
/// the container.
///
/// # Arguments
///
/// * `be` - The container's BinaryEncoding, or `None`.
///
/// # Returns
///
/// Each, with its element name.
pub fn edc_items(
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
/// * `mask`   - The width's mask.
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

impl<'a> Compiler<'a> {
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
    ///                 [`Compiler::check_inputs`] binds a custom
    ///                 checksum's inputs; one checked where a container
    ///                 ends can't have any.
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
    pub fn check(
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
        let plain = matches!(&vt.enc, Encoding::Int(e)
            if vt.kind == "int" && !e.signed() && !e.bcd()
                && vt.calibrator.is_none() && plain_order(e));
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
                // The readings differ only where both are given.
                if reflect
                    && c.direction.is_some()
                    && self.resolve.is("crc-direction", "reject")
                {
                    return crate::resolve::rejected(
                        "crc-direction",
                        where_,
                        "a CRC with both a direction and reflectData=\"true\" \
                         reflects its data once, twice or as the direction \
                         alone says, by the readings of undefined 51",
                    );
                }
                let reflect = match self.resolve.get("crc-direction") {
                    "reflect-once" => reflect || lsb,
                    "direction-wins" if c.direction.is_some() => lsb,
                    "direction-wins" => reflect,
                    _ => reflect != lsb,
                };
                Spec::Crc(
                    width,
                    hexnum(Some(&c.polynomial), m, where_)?,
                    hexnum(c.init_remainder.as_deref(), m, where_)?,
                    hexnum(c.final_xor.as_deref(), m, where_)?,
                    reflect,
                    c.reflect_remainder.unwrap_or(false),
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
                    if !head.is_empty()
                        && !digits.is_empty()
                        && digits.chars().all(|c| c.is_ascii_digit())
                    {
                        Spec::Named(
                            head.into(),
                            Some(digits.parse().expect("digits")),
                        )
                    } else {
                        Spec::Named(algo.into(), None)
                    }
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
    /// integer, most significant bit first, as `--resolve-open
    /// check-field:raw-bits` asks: as its raw bits, an unsigned integer of its
    /// size in its byte order, its calibrator, signedness and kind left
    /// aside (undefined 75).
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
                 so it has no raw bits in a byte order for --resolve-open \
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
                 --resolve-open check-field:raw-bits would apply to its \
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
    pub fn node_checks(
        &mut self,
        node: &Shared<Node>,
        where_: &str,
    ) -> Result<Vec<Shared<Check>>> {
        let mut out = Vec::new();
        // Each check, with its algorithm and where it is written.
        let mut defs = Vec::new();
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
            for (name, v) in edc_items(sc) {
                let c = self.check(
                    name, v, &path, &below, 0, None, &key, where_, true,
                )?;
                defs.push((c, v, path.clone()));
                out.push(c);
            }
        }
        for n in &chain {
            let inc = self
                .node_included
                .get(&n.index())
                .cloned()
                .unwrap_or_default();
            for i in inc {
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
                }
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
        Ok(out)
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

    /// Refuses, under `--resolve-open check-span:reject`, a check whose
    /// covered bits the readings of where a check stops (undefined 25)
    /// may make different: with `reference="start"`, one whose field may
    /// have bits after it in what the check covers, which `to-field`
    /// leaves out and the Green Book's rule for a parity, to the last bit
    /// leaving out the field, takes in; with `reference="end"`, one whose
    /// field isn't surely the last `bitsFromReference` bits, where
    /// `to-field`'s end and the field's start part.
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
        &self,
        node: &Shared<Node>,
        c: &Shared<Check>,
        where_: &str,
    ) -> Result<()> {
        if !self.resolve.is("check-span", "reject") {
            return Ok(());
        }
        let (l, start, end, skip, from_end) = {
            let c = c.get(&self.recs);
            (c.local, c.start, c.end, c.skip, c.from_end)
        };
        let flat = walk(&node.all_items(&self.recs), true, &self.recs);
        let mark_at = |mid: i64| {
            flat.iter()
                .position(|it| matches!(it, Item::Mark(m) if m.id == mid))
        };
        let field =
            |it: &Item| matches!(it, Item::Value(v) if v.local.same(&l));
        let (Some(at), Some(stop)) = (
            flat.iter().rposition(field),
            match end {
                None => Some(flat.len()),
                Some(e) => mark_at(e),
            },
        ) else {
            return Ok(());
        };
        let after = max_bits(&flat[(at + 1).min(stop)..stop], &self.recs);
        let name = l.get(&self.recs).name.clone();
        let bits = fixed_bits(&l.get(&self.recs).vt().clone());
        let what = if from_end {
            if after == 0 && bits == Some(skip) {
                return Ok(());
            }
            format!(
                "its reference is \"end\", and its field {name} is not \
                 surely the last {skip} bits (bitsFromReference) of what it \
                 covers, so that the bits from the start to {skip} bits \
                 before the end, as check-span:to-field reads them, and \
                 those up to the field differ"
            )
        } else {
            // A field surely ended before the bits start is outside them
            // either way. Where it is on the wire is that of what holds
            // it: itself, or the outermost transformed data it is in.
            let wire = walk(&node.all_items(&self.recs), false, &self.recs);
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
            let before = match (from, wire.iter().rposition(holds)) {
                (Some(f), Some(h)) if f <= h => {
                    measure(&wire[f..=h], 0, &self.recs).0 <= skip
                }
                _ => false,
            };
            if after == 0 || before {
                return Ok(());
            }
            format!(
                "up to {after} bits may follow its field {name} in what it \
                 covers, which check-span:to-field leaves out and the Green \
                 Book's rule for a parity, to the last bit leaving out the \
                 field, takes in"
            )
        };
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
    pub fn check_rest(&self, node: &Shared<Node>, where_: &str) -> Result<()> {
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
            "unix_sum" => Some(16),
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
