//! Streams: FixedFrameStreams, VariableFrameStreams and CustomStreams, and
//! the chains in which one feeds another, as the Python parser's
//! `stream` and `link_streams` make them.

use crate::generated as x;
use num_bigint::BigInt;

use super::{qname, unqname, AlgorithmDef, Compiler};
use crate::dump::Mut;
use crate::model::{
    invalid, stream_chain, stream_loop, unsupported, Error, HookInput, Issue,
    Key, Location, Result, Stream,
};

/// What a stream refers to, which `link_streams` resolves once every
/// stream is compiled: the SpaceSystem it is in, its StreamRef, and a
/// CustomStream's decodedStreamRef and encodedStreamRef.
#[derive(Debug, Clone)]
pub(crate) struct StreamRefs {
    /// The key of the SpaceSystem it is defined in.
    pub(crate) path: Key,
    /// Its StreamRef, if any.
    pub(crate) stream_ref: Option<String>,
    /// A CustomStream's decodedStreamRef.
    pub(crate) decoded: Option<String>,
    /// A CustomStream's encodedStreamRef.
    pub(crate) encoded: Option<String>,
}

/// Reads a sync pattern's or mask's xs:hexBinary: hexadecimal digits
/// only, after the space before and after them that the schema's
/// whiteSpace `collapse` removes. A `0x` before them is taken too, as
/// tcs-xtce always has; a sign, a `_` or a space between digits, which
/// Python's `int(s, 16)` takes, are not.
///
/// # Arguments
///
/// * `s`      - The text, which may start with `0x`.
/// * `what`   - What it is, for error messages.
/// * `where_` - Where it is, for error messages.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// Invalid, if it isn't hexadecimal digits.
fn hex(s: &str, what: &str, where_: &str) -> Result<BigInt> {
    let t = s.trim();
    let body = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .unwrap_or(t);
    match super::plain_digits(body, 16) {
        Some(v) => Ok(v),
        None => invalid(format!(
            "{where_}: {what} {} is not hexadecimal: the schema gives it \
             as xs:hexBinary, hexadecimal digits (0-9, a-f, A-F) only, such \
             as 1ACFFC1D; remove any sign, `_` or space between them",
            crate::pyfmt::repr(s)
        )),
    }
}

/// Gives the low bits of an integer.
///
/// # Arguments
///
/// * `v` - The integer.
/// * `n` - How many bits.
///
/// # Returns
///
/// `v & ((1 << n) - 1)`.
fn low(v: &BigInt, n: i64) -> BigInt {
    v & ((BigInt::from(1) << (n as usize)) - 1)
}

/// Reads a SyncPattern's mask: a 1 in it marks a bit of the pattern that
/// the stream's bit there must match, and a 0 one that is ignored, as a
/// bit mask is ANDed with the bits it masks (the user, Q-352-2). The mask
/// is as long as its `maskLengthInBits`, or, without one, as its
/// hexadecimal digits make it, four bits to a digit (the user, Q-352-4);
/// either way it must be as long as the pattern (the user, Q-352-3). A
/// mask that holds more than `maskLengthInBits` is truncated from the
/// left, as the schema's annotation of `maskLengthInBits` says.
///
/// # Arguments
///
/// * `text`    - The mask's xs:hexBinary.
/// * `length`  - Its `maskLengthInBits`, if given.
/// * `n`       - The pattern's `patternLengthInBits`.
/// * `where_`  - What the stream is, for error messages.
///
/// # Returns
///
/// The mask, `n` bits.
///
/// # Errors
///
/// Invalid, if the mask isn't hexadecimal digits, or if its length isn't
/// the pattern's.
fn sync_mask(
    text: &str,
    length: Option<i64>,
    n: i64,
    where_: &str,
) -> Result<BigInt> {
    let t = text.trim();
    let digits = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .unwrap_or(t)
        .len() as i64;
    let value = hex(if t.is_empty() { "0" } else { t }, "mask", where_)?;
    let (bits, said, fix) = match length {
        Some(b) => (
            b,
            format!("maskLengthInBits=\"{b}\""),
            format!("set maskLengthInBits to {n}"),
        ),
        None => (
            digits * 4,
            format!(
                "{digits} hexadecimal digits and no maskLengthInBits, \
                 which make it {} bits long",
                digits * 4
            ),
            if n % 8 == 0 {
                format!(
                    "give the mask {} hexadecimal digits, or add \
                     maskLengthInBits=\"{n}\" to truncate it from the \
                     left to {n} bits",
                    n / 4
                )
            } else {
                format!(
                    "add maskLengthInBits=\"{n}\", as xs:hexBinary \
                     writes whole octets, two digits to each, and {n} \
                     bits aren't a whole number of octets"
                )
            },
        ),
    };
    if bits != n {
        return invalid(format!(
            "{where_}: a SyncPattern whose mask {} has {said}, but whose \
             pattern has patternLengthInBits=\"{n}\"; a mask must be as \
             long as its pattern, each 1 in it marking a bit of the \
             stream that must match the pattern's bit there and each 0 \
             one that is ignored, so {fix}",
            crate::pyfmt::repr(text)
        ));
    }
    Ok(low(&value, n))
}

impl Compiler<'_> {
    /// Resolves the containers a service names, directly or through its
    /// messages.
    ///
    /// # Arguments
    ///
    /// * `skey` - The service's key.
    ///
    /// # Returns
    ///
    /// The qualified name of each container, in the order the service
    /// gives them.
    ///
    /// # Errors
    ///
    /// Invalid, for a reference that names nothing.
    pub(crate) fn service_containers(&self, skey: &Key) -> Result<Vec<String>> {
        let (spath, sv) = self.services.get(skey).unwrap().clone();
        let mut refs: Vec<(Key, String)> = Vec::new();
        match &sv.choice {
            x::ServiceChoice::ContainerRefSet(s) => {
                for c in &s.container_ref {
                    refs.push((spath.clone(), c.container_ref.clone()));
                }
            }
            x::ServiceChoice::MessageRefSet(s) => {
                let has = |k: &[String]| self.messages.contains(k);
                for m in &s.message_ref {
                    let mkey =
                        self.resolve(&m.message_ref, &spath, &has, "message")?;
                    let (mpath, msg) =
                        self.messages.get(&mkey).unwrap().clone();
                    refs.push((mpath, msg.container_ref.container_ref.clone()));
                }
            }
        }
        let mut service = Vec::new();
        for (rpath, r) in refs {
            service.push(qname(&self.container_key(&r, &rpath)?));
        }
        Ok(service)
    }

    /// Compiles a FixedFrameStream, VariableFrameStream or CustomStream;
    /// the streams it refers to are linked later, by `link_streams`.
    ///
    /// # Arguments
    ///
    /// * `key` - The stream's key.
    ///
    /// # Returns
    ///
    /// The stream, and what it refers to.
    ///
    /// # Errors
    ///
    /// Unsupported, if its flag or sync pattern isn't supported, a
    /// variable stream has an AutoInvert (undefined 186), a CustomStream
    /// gives a `pcmType` or `inverted` other than the default (undefined
    /// 187), a setting of undefined 29 that it relies on is read as
    /// `reject`, a reference doesn't resolve, or it holds AncillaryData
    /// kept for tcs-xtce.
    pub(crate) fn stream(
        &mut self,
        key: &Key,
    ) -> Result<(Mut<Stream>, StreamRefs)> {
        use x::StreamSetChoice as S;
        let (path, st) = self.streams.get(key).unwrap().clone();
        let where_ = format!("stream {}", qname(key));
        super::refuse_own_ancillary(&|w| st.write_xml(w), &where_)?;
        let (pcm, inverted) = match st {
            S::FixedFrameStream(s) => (s.pcm_type, s.inverted),
            S::VariableFrameStream(s) => (s.pcm_type, s.inverted),
            S::CustomStream(s) => (s.pcm_type, s.inverted),
        };
        let pcm = pcm.map_or("NRZL", |p| p.as_str()).to_string();
        let inverted = inverted.unwrap_or(false);
        if let S::CustomStream(s) = st {
            custom_line(&pcm, inverted, &where_)?;
            // Its input is bytes of the encoded stream, which the
            // application's DecodingAlgorithm decodes; it has no frames.
            let alg = &s.decoding_algorithm;
            // Its outputs "may be used to set decoding quality
            // parameters" (XTCE 1.3 schema, line 2952), the work of the
            // system processing the data.
            if alg.output_set.is_some() {
                return unsupported(format!(
                    "{where_}: its DecodingAlgorithm {} has an OutputSet, \
                     whose parameters XTCE says may be set to the quality \
                     of the decoding; tcs-xtce doesn't set them, as that \
                     is the work of the system processing the data (see \
                     Not planned in the tcs-xtce manual): leave out the \
                     OutputSet",
                    alg.name
                ));
            }
            let (decoder_inputs, decoder_values) = stream_inputs(
                alg.input_set.as_ref(),
                "DecodingAlgorithm",
                &alg.name,
                &where_,
            )?;
            let decoder = self.algorithm(AlgorithmDef {
                kind: "stream_decode",
                name: &alg.name,
                path: &path,
                def: format!("element {:p}", alg),
                external: alg.external_algorithm_set.as_ref(),
                where_: &where_,
            })?;
            let out = Stream {
                key: qname(key),
                pcm,
                inverted,
                custom: true,
                decoder,
                decoder_inputs,
                decoder_values,
                ..stream_defaults()
            };
            let refs = StreamRefs {
                path: path.clone(),
                stream_ref: None,
                decoded: Some(s.decoded_stream_ref.clone()),
                encoded: Some(s.encoded_stream_ref.clone()),
            };
            return Ok((Mut::new(&mut self.recs, out), refs));
        }
        let (choice_service, choice_container, stream_ref) = match st {
            S::FixedFrameStream(s) => match &s.choice {
                x::FixedFrameStreamChoice::ServiceRef(r) => {
                    (Some(&r.service_ref), None, &s.stream_ref)
                }
                x::FixedFrameStreamChoice::ContainerRef(r) => {
                    (None, Some(&r.container_ref), &s.stream_ref)
                }
            },
            S::VariableFrameStream(s) => match &s.choice {
                x::VariableFrameStreamChoice::ServiceRef(r) => {
                    (Some(&r.service_ref), None, &s.stream_ref)
                }
                x::VariableFrameStreamChoice::ContainerRef(r) => {
                    (None, Some(&r.container_ref), &s.stream_ref)
                }
            },
            S::CustomStream(_) => unreachable!("a CustomStream returned"),
        };
        let mut service = Vec::new();
        let ckey = if let Some(sref) = choice_service {
            let has = |k: &[String]| self.services.contains(k);
            let skey = self.resolve(sref, &path, &has, "service")?;
            self.reach(super::Checked::Service, &skey);
            service = self.service_containers(&skey)?;
            qname(&skey)
        } else {
            qname(&self.container_key(choice_container.unwrap(), &path)?)
        };
        let fixed = matches!(st, S::FixedFrameStream(_));
        let mut out = Stream {
            key: qname(key),
            container: ckey,
            fixed,
            pcm,
            inverted,
            service,
            ..stream_defaults()
        };
        let refs = StreamRefs {
            path: path.clone(),
            stream_ref: stream_ref.as_ref().map(|r| r.stream_ref.clone()),
            decoded: None,
            encoded: None,
        };
        let (auto_invert, verify, check, max_errors) = match st {
            S::FixedFrameStream(s) => (
                &s.sync_strategy.auto_invert,
                s.sync_strategy.verify_to_lock_good_frames,
                s.sync_strategy.check_to_lock_good_frames,
                s.sync_strategy.max_bit_errors_in_sync_pattern,
            ),
            S::VariableFrameStream(s) => (
                &s.sync_strategy.auto_invert,
                s.sync_strategy.verify_to_lock_good_frames,
                s.sync_strategy.check_to_lock_good_frames,
                s.sync_strategy.max_bit_errors_in_sync_pattern,
            ),
            S::CustomStream(_) => unreachable!("a CustomStream returned"),
        };
        if !out.fixed && auto_invert.is_some() {
            return crate::resolve::rejected_only(
                "variable-stream-auto-invert",
                &where_,
                "a VariableFrameStream whose SyncStrategy has an AutoInvert, \
                 which the schema allows, but XTCE has it invert the stream \
                 after searching for the frame sync marker for \
                 badFramesToAutoInvert frames, and a variable stream has no \
                 sync marker, no frame length to count frames by and no \
                 Verify state whose failures could be counted, so what it \
                 would do is undefined (undefined 186); leave out the \
                 AutoInvert, and give the stream inverted=\"true\" if its \
                 levels are known to be inverted",
            );
        }
        self.invert_target(&mut out, auto_invert.is_some(), &where_)?;
        self.start_level_value(&mut out, &where_)?;
        if let Some(alg) = auto_invert
            .as_ref()
            .and_then(|a| a.invert_algorithm.as_ref())
        {
            (out.inverter_inputs, out.inverter_values) = stream_inputs(
                alg.input_set.as_ref(),
                "InvertAlgorithm",
                &alg.name,
                &where_,
            )?;
            out.inverter = self.algorithm(AlgorithmDef {
                kind: "bit_invert",
                name: &alg.name,
                path: &path,
                def: format!("element {:p}", alg),
                external: alg.external_algorithm_set.as_ref(),
                where_: &where_,
            })?;
        }
        let s = match st {
            S::VariableFrameStream(v) => {
                let flag = &v.sync_strategy.flag;
                out.flag_bits =
                    flag.flag_size_in_bits.filter(|b| *b != 0).unwrap_or(6);
                if out.flag_bits < 2 {
                    return crate::resolve::rejected(
                        "short-flag",
                        &where_,
                        &format!(
                            "a flag of {} bit, and XTCE gives no pattern for \
                             a flag, nor says which bits are inserted to \
                             keep it out of the frames; tcs-xtce inserts one \
                             after flagSizeInBits - 1 ones, none for 1 bit \
                             (undefined 29)",
                            out.flag_bits
                        ),
                    );
                }
                out.flag_ones =
                    flag.flag_bit_type.is_none_or(|t| t.as_str() == "ones");
                if self.resolve.is("flag-pattern", "reject") {
                    let (run, other) = if out.flag_ones {
                        ("ones", "zero")
                    } else {
                        ("zeros", "one")
                    };
                    return crate::resolve::rejected(
                        "flag-pattern",
                        &where_,
                        &format!(
                            "a VariableFrameStream, whose flag XTCE calls \
                             only a series of {n} {run} kept out of the \
                             frames by bit insertion, without giving the \
                             flag's whole pattern or which bits are \
                             inserted (undefined 29); hdlc reads it as {n} \
                             {run} with a {other} on each side, and a \
                             {other} inserted after {m} {run} in a row",
                            n = out.flag_bits,
                            m = out.flag_bits - 1
                        ),
                    );
                }
                // A frame longer than the largest container the stream
                // holds (undefined 193): cut to that size, or refused at
                // run time by the input that completes it.
                out.frame_too_long =
                    self.resolve.get("frame-too-long").to_string();
                return Ok((Mut::new(&mut self.recs, out), refs));
            }
            S::FixedFrameStream(s) => s,
            S::CustomStream(_) => unreachable!("a CustomStream returned"),
        };
        // frameLengthInBits counts data bits, a Bi-phase stream's too, as
        // every other length in XTCE does and the Element Description's
        // stream example has it (the user, Q-352-1).
        out.frame_bits = s.frame_length_in_bits;
        let sp = &s.sync_strategy.sync_pattern;
        let n = sp.pattern_length_in_bits;
        if n < 1 {
            return unsupported(format!("{where_}: a {n}-bit sync pattern"));
        }
        // The pattern and mask are truncated from the left, their most
        // significant bits dropped, as the schema says (contradictory
        // 43).
        let text = sp.pattern.trim();
        if text.is_empty() {
            return invalid(format!(
                "{where_}: an empty sync pattern, but its \
                 patternLengthInBits is {n}, and the schema requires that \
                 length to be positive, so the pattern must hold that many \
                 bits; give the pattern in hexadecimal"
            ));
        }
        let pattern = hex(text, "pattern", &where_)?;
        out.pattern = low(&pattern, n);
        let mask = match &sp.mask {
            Some(m) => sync_mask(m, sp.mask_length_in_bits, n, &where_)?,
            None => low(&BigInt::from(-1), n),
        };
        out.mask = mask;
        out.pattern_bits = n;
        out.location = sp.bit_location_from_start_of_container.unwrap_or(0);
        if out.location < 0
            || out.frame_bits < 1
            || out.location + n > out.frame_bits
        {
            return invalid(format!(
                "{where_}: a sync pattern outside the frame"
            ));
        }
        out.max_errors = max_errors.unwrap_or(0);
        out.aperture = s.sync_aperture_in_bits.unwrap_or(0);
        if let Some(v) = verify {
            out.verify = v;
        }
        if let Some(c) = check {
            out.check = c;
        }
        // XTCE doesn't say whether the marker Search found counts toward
        // verifyToLockGoodFrames, or what a missed marker in Verify does
        // (ambiguous 10), but every reading of sync-check counts only the
        // good markers Verify finds after it (the user, 2026-12-30,
        // Q-frames-1) and goes back to Search on a miss (2026-12-22,
        // Q254), so they differ only in Check, and only where it needs more
        // than one good marker (the user, 2026-12-23, Q282).
        if out.check > 1 && self.resolve.is("sync-check", "reject") {
            return crate::resolve::rejected(
                "sync-check",
                &where_,
                &format!(
                    "a SyncStrategy with checkToLockGoodFrames=\"{c}\", and \
                     XTCE's state machine goes back to Lock \"if the next \
                     sync marker is where it's expected within a specified \
                     number of frames\": {c} good markers in a row, or one \
                     within {c} frames (ambiguous 10)",
                    c = out.check
                ),
            );
        }
        // Under within-frames one good marker within that many frames
        // is enough; the two readings agree where it is 1 or less.
        out.check_within = self.resolve.is("sync-check", "within-frames");
        if out.check == 0 {
            self.check_zero(&mut out, &where_)?;
        }
        // Which frames are given XTCE doesn't say, only that the frames
        // in Lock are good (undefined 188); under reject the stream is
        // taken, and the runtime refuses the input that completes a frame
        // found outside Lock.
        out.frames_given = self.resolve.get("frames-given").to_string();
        if let Some(a) = auto_invert {
            let bad = a.bad_frames_to_auto_invert.filter(|b| *b != 0);
            let n = bad.unwrap_or(1024);
            self.auto_invert(&mut out, n, &where_)?;
        }
        Ok((Mut::new(&mut self.recs, out), refs))
    }

    /// Reads, as `--resolve-open check-zero` says (incomplete 40), what a
    /// fixed frame stream's Check does where its checkToLockGoodFrames is
    /// 0, which XTCE doesn't say: go back to Lock at the time of the miss
    /// that took the stream there (`relock-at-once`), or on to Search then
    /// (`search-at-once`); `reject` refuses the stream.
    ///
    /// # Arguments
    ///
    /// * `out`    - The stream, its checkToLockGoodFrames 0.
    /// * `where_` - What the stream is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`.
    fn check_zero(&self, out: &mut Stream, where_: &str) -> Result<()> {
        out.check_relock = match self.resolve.get("check-zero") {
            "relock-at-once" => true,
            "search-at-once" => false,
            _ => {
                return crate::resolve::rejected(
                    "check-zero",
                    where_,
                    "a SyncStrategy with checkToLockGoodFrames=\"0\": a \
                     missed marker takes a locked stream to Check, and XTCE \
                     doesn't say what Check does when it needs no good \
                     marker to lock again, go back to Lock at once or on to \
                     Search (incomplete 40)",
                );
            }
        };
        Ok(())
    }

    /// Reads, as `--resolve-open start-level-value` says (undefined 29),
    /// the level an NRZ-M or NRZ-S stream's first bit is decoded against,
    /// which XTCE doesn't give: 0 (`zero`) or 1 (`one`); `reject` refuses
    /// such a stream. Another line code has no starting level, so it is
    /// left as it is.
    ///
    /// # Arguments
    ///
    /// * `out`    - The stream, its line code set.
    /// * `where_` - What the stream is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, for an NRZ-M or NRZ-S stream.
    fn start_level_value(&self, out: &mut Stream, where_: &str) -> Result<()> {
        if !matches!(out.pcm.as_str(), "NRZM" | "NRZS") {
            return Ok(());
        }
        out.start_one = match self.resolve.get("start-level-value") {
            "zero" => false,
            "one" => true,
            _ => {
                return crate::resolve::rejected(
                    "start-level-value",
                    where_,
                    &format!(
                        "pcmType=\"{}\", which decodes each bit from the \
                         level before it, and XTCE doesn't give the level \
                         before the first bit, so the readings give the \
                         stream's first bit differently (undefined 29)",
                        out.pcm
                    ),
                );
            }
        };
        Ok(())
    }

    /// Reads a fixed stream's AutoInvert as `--resolve-open
    /// auto-invert-count` and `auto-invert-lock-loss` say (undefined
    /// 139): what `badFramesToAutoInvert` counts, frames' worth of bits
    /// searched without finding the pattern (`bits-searched`) or failed
    /// attempts to verify a pattern found (`failed-verify`); and whether
    /// losing the lock undoes the inversion (`revert`) or not (`keep`).
    /// Their `reject` refuses every AutoInvert, as the readings differ
    /// wherever one can invert the stream.
    ///
    /// # Arguments
    ///
    /// * `out`    - The stream, its frame size set.
    /// * `n`      - Its `badFramesToAutoInvert`, 1024 when not given.
    /// * `where_` - What the stream is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under either `reject`.
    fn auto_invert(
        &self,
        out: &mut Stream,
        n: i64,
        where_: &str,
    ) -> Result<()> {
        match self.resolve.get("auto-invert-count") {
            "bits-searched" => out.invert_after = n * out.frame_bits,
            "failed-verify" => out.invert_fails = n,
            _ => {
                return crate::resolve::rejected(
                    "auto-invert-count",
                    where_,
                    &format!(
                        "an AutoInvert with badFramesToAutoInvert=\"{n}\" \
                         (1024 when not given), and XTCE doesn't say what it \
                         counts (ambiguous 114): frames' worth of bits \
                         searched without finding the sync pattern, as the \
                         schema's note on searching \"for some number of \
                         bits\" suggests, or attempts to verify a pattern \
                         found that failed, which invert the stream after \
                         different stretches of data"
                    ),
                );
            }
        }
        match self.resolve.get("auto-invert-lock-loss") {
            "keep" => out.invert_revert = false,
            "revert" => out.invert_revert = true,
            _ => {
                return crate::resolve::rejected(
                    "auto-invert-lock-loss",
                    where_,
                    "an AutoInvert, and XTCE doesn't say whether losing the \
                     lock on a stream it has inverted undoes the inversion \
                     (ambiguous 114): kept, the next search goes on with \
                     the bits inverted; undone, it starts with them as they \
                     come",
                );
            }
        }
        Ok(())
    }

    /// Reads what a fixed or variable stream's `inverted` and a fixed
    /// stream's AutoInvert invert as `--resolve-open invert-target` says
    /// (undefined 29): the levels before decoding (`levels`) or the
    /// decoded bits (`decoded-bits`). The readings differ only for a
    /// line code that decodes a bit from a change of level, NRZ-M,
    /// NRZ-S, Bi-phase-M and Bi-phase-S, whose bits inverting every
    /// level leaves as they are; its `reject` refuses a stream of one of
    /// them that is inverted or has an AutoInvert. Where the levels of an
    /// NRZ-M or NRZ-S stream are inverted, it reads the starting level
    /// as [`Self::start_level`] says.
    ///
    /// # Arguments
    ///
    /// * `out`         - The stream, its line code and `inverted` set.
    /// * `auto_invert` - Whether it is a fixed stream with an AutoInvert.
    /// * `where_`      - What the stream is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, where the readings differ, and as
    /// [`Self::start_level`] refuses.
    fn invert_target(
        &self,
        out: &mut Stream,
        auto_invert: bool,
        where_: &str,
    ) -> Result<()> {
        out.invert_bits = match self.resolve.get("invert-target") {
            "levels" => false,
            "decoded-bits" => true,
            _ => {
                let changes = matches!(
                    out.pcm.as_str(),
                    "NRZM" | "NRZS" | "BiPhaseM" | "BiPhaseS"
                );
                if changes && (out.inverted || auto_invert) {
                    let what = match (out.inverted, auto_invert) {
                        (true, true) => "inverted=\"true\" and an AutoInvert",
                        (true, false) => "inverted=\"true\"",
                        _ => "an AutoInvert",
                    };
                    return crate::resolve::rejected(
                        "invert-target",
                        where_,
                        &format!(
                            "pcmType=\"{}\" with {what}, and XTCE doesn't \
                             say whether a stream is inverted by inverting \
                             its levels before they are decoded, which for \
                             {} changes {}, or by complementing the bits \
                             decoded (undefined 29)",
                            out.pcm,
                            out.pcm,
                            if out.pcm.starts_with("NRZ") {
                                "only the stream's first bit"
                            } else {
                                "no bit"
                            }
                        ),
                    );
                }
                false
            }
        };
        if !out.invert_bits && (out.inverted || auto_invert) {
            self.start_level(out, auto_invert, where_)?;
        }
        Ok(())
    }

    /// Reads, as `--resolve-open start-level` says (undefined 184),
    /// whether an NRZ-M or NRZ-S stream whose levels are inverted, by its
    /// `inverted` or its AutoInvert, inverts its starting level too,
    /// against which its first bit is decoded: the starting level, 0 or 1
    /// as [`Self::start_level_value`] reads it, is a level of the line as
    /// it comes, inverted with the rest (`before-inversion`), or the level
    /// after the inversion (`after-inversion`). The readings differ in the
    /// stream's first bit; `reject` refuses such a stream. Another line
    /// code has no starting level, so it is left as it is.
    ///
    /// # Arguments
    ///
    /// * `out`         - The stream, its line code and `inverted` set.
    /// * `auto_invert` - Whether it is a fixed stream with an AutoInvert.
    /// * `where_`      - What the stream is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, for an NRZ-M or NRZ-S stream.
    fn start_level(
        &self,
        out: &mut Stream,
        auto_invert: bool,
        where_: &str,
    ) -> Result<()> {
        if !matches!(out.pcm.as_str(), "NRZM" | "NRZS") {
            return Ok(());
        }
        out.invert_start = match self.resolve.get("start-level") {
            "before-inversion" => true,
            "after-inversion" => false,
            _ => {
                let what = match (out.inverted, auto_invert) {
                    (true, true) => "inverted=\"true\" and an AutoInvert",
                    (true, false) => "inverted=\"true\"",
                    _ => "an AutoInvert",
                };
                return crate::resolve::rejected(
                    "start-level",
                    where_,
                    &format!(
                        "pcmType=\"{}\" with {what}, which invert the \
                         stream's levels under invert-target:levels, and \
                         XTCE doesn't say whether the starting level \
                         that the first bit is decoded against is a level \
                         of the line as it comes, which is inverted with \
                         the others, or the level after the inversion; the \
                         two give the stream's first bit differently \
                         (undefined 184)",
                        out.pcm
                    ),
                );
            }
        };
        Ok(())
    }

    /// Checks that each RateInStream of a container's RateInStreamSet
    /// names a stream, as a validation rule of the XTCE schema requires
    /// ([`super::RATE_STREAM_RULE`]). tcs-xtce uses the rates for
    /// nothing else.
    ///
    /// # Arguments
    ///
    /// * `set`    - The container's RateInStreamSet, if it has one.
    /// * `path`   - The key of the SpaceSystem the container is in.
    /// * `where_` - The container, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, for the first streamRef that names no stream.
    pub(crate) fn check_rate_streams(
        &self,
        set: Option<&x::RateInStreamSetType>,
        path: &[String],
        where_: &str,
    ) -> Result<()> {
        let has = |k: &[String]| self.streams.contains(k);
        for r in set.iter().flat_map(|s| s.rate_in_stream.iter()) {
            self.resolve_required(
                &r.stream_ref,
                path,
                &has,
                "stream",
                super::RATE_STREAM_RULE,
            )
            .map_err(|e| super::prefixed(e, &format!("{where_}: ")))?;
        }
        Ok(())
    }

    /// Finds a compiled stream by reference.
    ///
    /// # Arguments
    ///
    /// * `streams` - The streams compiled.
    /// * `path`    - The key of the SpaceSystem the reference is in.
    /// * `ref_`    - The reference.
    /// * `where_`  - What refers to it, for error messages.
    /// * `rule`    - The validation rule that requires the stream it names
    ///               to exist, if one does: a CustomStream's
    ///               [`super::CUSTOM_STREAM_RULE`].
    ///
    /// # Returns
    ///
    /// The stream.
    ///
    /// # Errors
    ///
    /// If it names no stream: Invalid where `rule` is given, Unsupported
    /// where it isn't. Unsupported, if it names one not compiled.
    fn find_stream(
        &self,
        streams: &[(Mut<Stream>, StreamRefs)],
        path: &Key,
        ref_: &str,
        where_: &str,
        rule: Option<&str>,
    ) -> Result<Mut<Stream>> {
        let has = |k: &[String]| self.streams.contains(k);
        let found = match rule {
            Some(rule) => {
                self.resolve_required(ref_, path, &has, "stream", rule)
            }
            None => self.resolve(ref_, path, &has, "stream"),
        };
        let key = qname(&found?);
        match streams.iter().find(|s| s.0.get(&self.recs).key == key) {
            Some(s) => Ok(s.0),
            None => {
                unsupported(format!("{where_}: stream {key} is not supported"))
            }
        }
    }

    /// Connects each stream to the one that feeds it, and leaves out
    /// those whose chain doesn't work.
    ///
    /// # Arguments
    ///
    /// * `streams` - The streams compiled, with what they refer to.
    /// * `errors`  - Where to add why each one left out is.
    ///
    /// # Returns
    ///
    /// The streams kept, each after those that feed it.
    ///
    /// # Errors
    ///
    /// Cycle, if streams feed one another in a loop, or a CustomStream
    /// decodes into itself.
    pub(crate) fn link_streams(
        &mut self,
        streams: &[(Mut<Stream>, StreamRefs)],
        errors: &mut Vec<Issue>,
    ) -> Result<Vec<Mut<Stream>>> {
        let mut bad: Vec<(String, Vec<Issue>)> = Vec::new();
        // Each StreamRef first, then each CustomStream's streams, so that a
        // CustomStream that decodes into a stream another one feeds is
        // found whatever order they are written in.
        let passes = streams.iter().map(|s| (s, false));
        let passes = passes.chain(streams.iter().map(|s| (s, true)));
        for ((st, refs), custom) in passes {
            let key = st.get(&self.recs).key.clone();
            if custom && bad.iter().any(|b| b.0 == key) {
                continue;
            }
            let where_ = format!("stream {key}");
            let place = self.stream_place(&key);
            let linked: Result<()> = (|| {
                if let (Some(r), false) = (&refs.stream_ref, custom) {
                    let f = self
                        .find_stream(streams, &refs.path, r, &where_, None)?;
                    st.get_mut(&mut self.recs).feeder = Some(f);
                }
                if custom && st.get(&self.recs).custom {
                    let d = refs.decoded.as_deref().unwrap();
                    let target = self.find_stream(
                        streams,
                        &refs.path,
                        d,
                        &where_,
                        Some(super::CUSTOM_STREAM_RULE),
                    )?;
                    let tf = target.get(&self.recs).feeder;
                    if let Some(tf) = tf.filter(|f| !f.same(st)) {
                        let tk = target.get(&self.recs).key.clone();
                        let fk = tf.get(&self.recs).key.clone();
                        return two_sources(&where_, &tk, &key, &fk);
                    }
                    if target.same(st) {
                        return Err(Error::Cycle(
                            Issue::at(
                                place.clone(),
                                format!(
                                    "{where_}: decodes into itself, a loop"
                                ),
                            )
                            .into(),
                        ));
                    }
                    target.get_mut(&mut self.recs).feeder = Some(*st);
                    let e = refs.encoded.as_deref().unwrap();
                    let source = self.find_stream(
                        streams,
                        &refs.path,
                        e,
                        &where_,
                        Some(super::CUSTOM_STREAM_RULE),
                    )?;
                    if !source.same(st) {
                        // Another CustomStream may decode into this one
                        // already: two sources too, whichever comes first.
                        let sf = st.get(&self.recs).feeder;
                        if let Some(sf) = sf.filter(|f| !f.same(&source)) {
                            let fk = sf.get(&self.recs).key.clone();
                            let ek = source.get(&self.recs).key.clone();
                            return two_sources(&where_, &key, &ek, &fk);
                        }
                        st.get_mut(&mut self.recs).feeder = Some(source);
                    }
                }
                Ok(())
            })();
            match linked {
                Ok(()) => {}
                Err(e) => {
                    let e = match e {
                        // A loop says where it is already.
                        e @ Error::Cycle(_) => e,
                        e => e.map_reason(|r| r.located(place)),
                    };
                    let m = self.caught(e)?;
                    bad.push((key, m.into_issues()));
                }
            }
        }
        let is_bad = |bad: &[(String, Vec<Issue>)], k: &str| {
            bad.iter().any(|b| b.0 == k)
        };
        for (st, _) in streams {
            let mut seen: Vec<Mut<Stream>> = Vec::new();
            let mut s = Some(*st);
            while let Some(x) = s {
                if let Some(i) = seen.iter().position(|o| o.same(&x)) {
                    let place = self.stream_place(&x.get(&self.recs).key);
                    let m = stream_loop(&seen[i..], &self.recs);
                    return Err(Error::Cycle(Issue::at(place, m).into()));
                }
                let xk = x.get(&self.recs).key.clone();
                if is_bad(&bad, &xk) && !x.same(st) {
                    let sk = st.get(&self.recs).key.clone();
                    if !is_bad(&bad, &sk) {
                        let place = self.stream_place(&sk);
                        bad.push((
                            sk.clone(),
                            vec![Issue::at(
                                place,
                                format!(
                                    "stream {sk}: fed by {xk}, which is not \
                                     supported"
                                ),
                            )],
                        ));
                    }
                    break;
                }
                s = x.get(&self.recs).feeder;
                seen.push(x);
            }
        }
        errors.extend(bad.iter().flat_map(|b| b.1.iter().cloned()));
        // Each stream after those that feed it, whose types it holds.
        let mut out: Vec<Mut<Stream>> = Vec::new();
        for (st, _) in streams {
            if is_bad(&bad, &st.get(&self.recs).key) {
                continue;
            }
            for s in stream_chain(st, &self.recs)?.into_iter().rev() {
                if !out.iter().any(|o| o.same(&s)) {
                    out.push(s);
                }
            }
        }
        Ok(out)
    }

    /// Says where a stream's element is, as [`Compiler::place`] does.
    ///
    /// # Arguments
    ///
    /// * `qkey` - The stream's qualified name.
    ///
    /// # Returns
    ///
    /// The place, or nothing when it isn't known.
    fn stream_place(&self, qkey: &str) -> Option<Location> {
        let key = unqname(qkey);
        let (_, s) = self.streams.get(&key)?;
        self.place(&key, super::mission::stream_at(s))
    }
}

/// Refuses a stream fed from two places, which XTCE gives no meaning
/// (undefined 84): `--resolve-open stream-sources:reject`, its only
/// resolution.
///
/// # Arguments
///
/// * `where_` - The stream whose link found it, for the message.
/// * `fed`    - The stream fed twice.
/// * `one`    - One stream that feeds it.
/// * `other`  - The other.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue and the workaround.
fn two_sources<T>(
    where_: &str,
    fed: &str,
    one: &str,
    other: &str,
) -> Result<T> {
    crate::resolve::rejected(
        "stream-sources",
        where_,
        &format!(
            "stream {fed} is fed by both {one} and {other}, and XTCE \
             doesn't say how the bytes of two sources would combine \
             (undefined 84); a CustomStream may decode into a stream of its \
             own instead, a copy of {fed} with another name, so that each \
             stream has one source"
        ),
    )
}

/// Refuses a CustomStream whose `pcmType` or `inverted` asks for
/// anything but the defaults, NRZ-L and not inverted, which pass its
/// bytes on as they are, as `--resolve-open custom-stream-line-code:reject`,
/// its only resolution, does (undefined 187): XTCE doesn't say whether
/// they apply before or after the stream's DecodingAlgorithm, and no
/// reading has yet been found reasonable. tcs-xtce gives the
/// DecodingAlgorithm the bytes of its input as they come.
///
/// # Arguments
///
/// * `pcm`      - Its `pcmType`, `NRZL` when it gives none.
/// * `inverted` - Its `inverted`, false when it gives none.
/// * `where_`   - What the stream is, for error messages.
///
/// # Errors
///
/// Unsupported, for a line code other than NRZ-L or an inverted stream.
fn custom_line(pcm: &str, inverted: bool, where_: &str) -> Result<()> {
    let what = match (pcm != "NRZL", inverted) {
        (false, false) => return Ok(()),
        (true, false) => format!("pcmType=\"{pcm}\""),
        (false, true) => "inverted=\"true\"".to_string(),
        (true, true) => format!("pcmType=\"{pcm}\" and inverted=\"true\""),
    };
    crate::resolve::rejected_only(
        "custom-stream-line-code",
        where_,
        &format!(
            "a CustomStream with {what}, which the schema allows, as a \
             CustomStream is a PCM stream, but XTCE doesn't say whether the \
             line code and the inversion apply to the stream's input, \
             before its DecodingAlgorithm, or to its output, after it \
             (undefined 187); leave out pcmType and inverted, and decode \
             the line code and any inversion in the DecodingAlgorithm"
        ),
    )
}

/// Gives a stream with the Python's defaults.
///
/// # Returns
///
/// The stream: no name, NRZL, 4 frames to verify and 1 to check, 6-bit
/// flags of ones.
pub(crate) fn stream_defaults() -> Stream {
    Stream {
        pcm: "NRZL".into(),
        verify: 4,
        check: 1,
        flag_bits: 6,
        flag_ones: true,
        ..Stream::default()
    }
}

/// Takes the inputs of a stream's algorithm: its Constants, which its
/// function is given. A stream is decoded outside any packet, so it has
/// no parameter's value to give.
///
/// # Arguments
///
/// * `set`     - The algorithm's InputSet, if it has one.
/// * `element` - The algorithm's element, such as `InvertAlgorithm`.
/// * `name`    - The algorithm's name.
/// * `where_`  - What the stream is, for error messages.
///
/// # Returns
///
/// Each Constant as its function is given it, and its text, in order.
///
/// # Errors
///
/// Unsupported, for an InputParameterInstanceRef, which has no value
/// yet when the algorithm runs (undefined 85, `--resolve-open
/// hook-input-order:reject`); Invalid, if two Constants have one
/// `constantName`.
fn stream_inputs(
    set: Option<&x::InputSetType>,
    element: &str,
    name: &str,
    where_: &str,
) -> Result<(Vec<HookInput>, Vec<String>)> {
    let (mut shape, mut values) = (Vec::new(), Vec::new());
    for ch in set.iter().flat_map(|s| s.items.iter()) {
        match ch {
            x::InputSetChoice::Constant(c) => {
                shape.push(HookInput {
                    name: c.constant_name.clone(),
                    ..HookInput::default()
                });
                values.push(c.value.clone());
            }
            x::InputSetChoice::InputParameterInstanceRef(p) => {
                // A parameter is decoded from a packet after the stream's
                // hook runs, so it has no value yet (undefined 85):
                // refused, with no reading.
                return crate::resolve::rejected_only(
                    "hook-input-order",
                    where_,
                    &format!(
                        "its {element} {name} has input {}, a parameter's \
                         value, but a stream is decoded outside any packet, \
                         before the packets in it are, so the parameter has \
                         no value yet when the algorithm runs (undefined \
                         85); give the algorithm Constants only",
                        p.parameter_ref
                    ),
                );
            }
        }
    }
    super::criteria::distinct_input_names(
        &super::criteria::set_inputs(set),
        &format!("{element} {name}"),
        where_,
    )?;
    super::criteria::name_inputs(&mut shape);
    Ok((shape, values))
}
