//! Saving a current value table into bytes and making a table again from
//! them, as `docs/cvt-design.rst` (Persistence, D8) designs it: the
//! extent of the persistence that a parameter's `persistence` asks for
//! (XTCE 1.3 schema; CCSDS 660.1-G-2, 4.3.3.8), which "as far as the
//! implementation can or defines" leaves to tcs-xtce. The table does no
//! I/O: the program keeps the bytes where it likes.
//!
//! A save holds the latest value of each slot of a parameter whose
//! `persistence` is true, as it is where left out, that something
//! recorded: its value, its raw value where it has one apart from it, and
//! its record (origin, time, validity and sequence). A slot that holds its
//! initialValue, or no value, isn't saved; a table made from the save
//! starts it so again. Earlier values (the rings) aren't saved.
//!
//! The bytes, every number least significant byte first:
//!
//! - the mark `TCSXCVT\0`, 8 bytes;
//! - the format's version, 16 bits, [`VERSION`];
//! - the digest of the mission's documents, as `xtce-digest` computes it,
//!   32 bytes;
//! - the `--resolve-open` readings the mission was read with: how many
//!   points follow, 16 bits, and each point of tcs-xtce's list: the
//!   length of its tag, a byte, and the tag; the length of its reading, a
//!   byte, and the reading; and a byte, 0 where no `tcsxtce-<major>` pin
//!   chose the reading and the major version plus 1 where one did;
//! - how many entries follow, 32 bits;
//! - each entry: its slot's number, 32 bits; its time, 64 bits of
//!   nanoseconds; its validity, a byte (0 unjudged, 1 valid, 2 invalid);
//!   its sequence, 64 bits; its origin, a byte (1 a packet, 2 the data
//!   source, 3 an operator, 4 a restore) and 32 bits, the container's or
//!   meta-command's number for a packet and 0 otherwise; its value; and
//!   its raw value, or a 0 byte for none.
//! - A value is a byte saying its kind, then the value: 1 an integer, 128
//!   bits; 2 an integer of more than 128 bits, 192 bits; 3 an unsigned
//!   integer, 128 bits; 4 a float, 64-bit IEEE 754; 5 an enumeration's
//!   value, 128 bits; 6 a boolean, a byte of 0 or 1; 7 a string, 32 bits
//!   of length in bytes and its UTF-8; 8 binary data, 32 bits of length
//!   and the bytes; 9 a time, 64-bit IEEE 754 seconds.
//!
//! A table made from a save gives each saved slot its value, checked as
//! [`Cvt::set`] checks one, with the origin [`Origin::Restore`] and the
//! saved time, validity and sequence. Bytes of another mission (by its
//! digest), of the mission read with other `--resolve-open` readings, of
//! another version of the format, or that aren't exactly a save, are
//! refused, and no table is made. A save is bound to the readings as well
//! as the documents because a reading can change what a value means, or
//! the type a slot holds: what the user decided on 2026-12-28 (Q-343-2).

use crate::digest::DIGEST_SIZE;
use crate::dynxtce::api::{to_datum, Datum};
use crate::dynxtce::cvt::{
    Cvt, CvtError, Origin, Reading, SaveFormatError, State, Time, Validity,
};
use crate::dynxtce::interp::Look;
use crate::dynxtce::wide::{self, WIDE_BYTES};
use crate::dynxtce::{Mission, NodeId, SlotId};
use crate::resolve::{Resolutions, ISSUES};

/// The mark a save starts with.
const MARK: &[u8; 8] = b"TCSXCVT\0";

/// The version of the format this tcs-xtce writes and reads: 2, which
/// added the readings to version 1's header.
pub const VERSION: u16 = 2;

/// The bytes before the first entry but the readings: the mark, the
/// version, the digest and the count.
const HEADER: usize = MARK.len() + 2 + DIGEST_SIZE + 4;

/// Gives the bytes the readings of a mission take in a save.
///
/// # Arguments
///
/// * `r` - The readings.
///
/// # Returns
///
/// The bytes.
fn readings_size(r: &Resolutions) -> usize {
    2 + ISSUES
        .iter()
        .map(|i| 3 + i.tag.len() + r.get(i.tag).len())
        .sum::<usize>()
}

/// Gives the reading of a point a mission was read with, as a save names
/// it.
///
/// # Arguments
///
/// * `r` - The readings.
/// * `i` - The point's place in [`ISSUES`].
///
/// # Returns
///
/// The reading.
fn reading_of(r: &Resolutions, i: usize) -> Reading {
    let tag = ISSUES[i].tag;
    Reading {
        reading: r.get(tag),
        pinned: r.pinned(tag),
    }
}

/// The bytes of an entry besides its value and raw value: slot, time,
/// validity, sequence, origin's kind and its container's number.
const ENTRY: usize = 4 + 8 + 1 + 8 + 1 + 4;

/// Writes bytes into a buffer the caller gave, counting them even past
/// its end, so that a buffer too small is reported with the size needed.
struct Out<'b> {
    /// The buffer.
    buf: &'b mut [u8],
    /// How many bytes have been written, or would have been.
    at: usize,
}

impl Out<'_> {
    /// Writes bytes, where they fit.
    ///
    /// # Arguments
    ///
    /// * `b` - The bytes.
    fn put(&mut self, b: &[u8]) {
        if let Some(dst) = self.buf.get_mut(self.at..self.at + b.len()) {
            dst.copy_from_slice(b);
        }
        self.at += b.len();
    }

    /// Writes a value, with the byte saying its kind.
    ///
    /// # Arguments
    ///
    /// * `d` - The value.
    fn datum(&mut self, d: Datum<'_>) {
        match d {
            Datum::Int(v) => {
                self.put(&[1]);
                self.put(&v.to_le_bytes());
            }
            Datum::Big(w) => {
                self.put(&[2]);
                self.put(&w.to_le_bytes());
            }
            Datum::UInt(v) => {
                self.put(&[3]);
                self.put(&v.to_le_bytes());
            }
            Datum::Float(v) => {
                self.put(&[4]);
                self.put(&v.to_le_bytes());
            }
            Datum::Enum(v) => {
                self.put(&[5]);
                self.put(&v.to_le_bytes());
            }
            Datum::Bool(v) => self.put(&[6, u8::from(v)]),
            Datum::Str(v) => {
                self.put(&[7]);
                self.put(&(v.len() as u32).to_le_bytes());
                self.put(v.as_bytes());
            }
            Datum::Binary(v) => {
                self.put(&[8]);
                self.put(&(v.len() as u32).to_le_bytes());
                self.put(v);
            }
            Datum::Time(v) => {
                self.put(&[9]);
                self.put(&v.to_le_bytes());
            }
        }
    }
}

/// Reads bytes given as a save, failing with where it stopped.
struct In<'b> {
    /// The bytes.
    bytes: &'b [u8],
    /// How many have been read.
    at: usize,
}

impl<'b> In<'b> {
    /// Gives a format error at the byte being read.
    ///
    /// # Arguments
    ///
    /// * `why` - What is wrong there.
    ///
    /// # Returns
    ///
    /// The error.
    fn bad(&self, why: SaveFormatError) -> CvtError {
        CvtError::Format { at: self.at, why }
    }

    /// Reads bytes.
    ///
    /// # Arguments
    ///
    /// * `n` - How many.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// Format, Short, if fewer are left.
    fn take(&mut self, n: usize) -> Result<&'b [u8], CvtError> {
        let Some(b) = self.bytes.get(self.at..self.at.saturating_add(n)) else {
            return Err(self.bad(SaveFormatError::Short));
        };
        self.at += n;
        Ok(b)
    }

    /// Reads a fixed number of bytes.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// Format, Short, if fewer are left.
    fn array<const N: usize>(&mut self) -> Result<[u8; N], CvtError> {
        let mut a = [0u8; N];
        a.copy_from_slice(self.take(N)?);
        Ok(a)
    }

    /// Reads a byte.
    ///
    /// # Returns
    ///
    /// The byte.
    ///
    /// # Errors
    ///
    /// Format, Short, if none is left.
    fn byte(&mut self) -> Result<u8, CvtError> {
        Ok(self.array::<1>()?[0])
    }

    /// Reads the readings a save names and checks them against those a
    /// mission was read with.
    ///
    /// # Arguments
    ///
    /// * `mine` - The mission's readings.
    ///
    /// # Errors
    ///
    /// Format: Short, if the bytes end within them; Point, for a point or
    /// reading this tcs-xtce doesn't have, or a point named twice.
    /// Readings, for the first point, in the order of [`ISSUES`], whose
    /// reading differs, or that the save doesn't name.
    fn readings(&mut self, mine: &Resolutions) -> Result<(), CvtError> {
        let count = u16::from_le_bytes(self.array()?);
        // Made once, when the table is made from the save.
        let mut seen = vec![false; ISSUES.len()];
        let mut first: Option<(usize, Option<Reading>)> = None;
        let mut differs = |i: usize, saved: Option<Reading>| {
            if first.is_none_or(|(j, _)| i < j) {
                first = Some((i, saved));
            }
        };
        for _ in 0..count {
            let at = self.at;
            let bad = CvtError::Format {
                at,
                why: SaveFormatError::Point,
            };
            let n = usize::from(self.byte()?);
            let tag = self.take(n)?;
            let n = usize::from(self.byte()?);
            let reading = self.take(n)?;
            let pin = self.byte()?;
            let Some(i) = ISSUES.iter().position(|is| is.tag.as_bytes() == tag)
            else {
                return Err(bad);
            };
            let Some(r) = ISSUES[i]
                .resolutions
                .iter()
                .find(|r| r.as_bytes() == reading)
            else {
                return Err(bad);
            };
            if std::mem::replace(&mut seen[i], true) {
                return Err(bad);
            }
            let saved = Reading {
                reading: r,
                pinned: pin.checked_sub(1).map(u32::from),
            };
            if saved != reading_of(mine, i) {
                differs(i, Some(saved));
            }
        }
        for (i, _) in seen.iter().enumerate().filter(|(_, s)| !**s) {
            differs(i, None);
        }
        match first {
            Some((i, saved)) => Err(CvtError::Readings {
                point: ISSUES[i].tag,
                saved,
                mission: reading_of(mine, i),
            }),
            None => Ok(()),
        }
    }

    /// Reads a raw value: a 0 byte for none, or a value as
    /// [`In::datum`] reads one.
    ///
    /// # Arguments
    ///
    /// * `big` - Where an integer of more than 128 bits is kept, for the
    ///           value to borrow.
    ///
    /// # Returns
    ///
    /// The value, or `None` for a 0 byte.
    ///
    /// # Errors
    ///
    /// As [`In::datum`]'s.
    fn raw<'w>(
        &mut self,
        big: &'w mut Option<wide::WideInt>,
    ) -> Result<Option<Datum<'w>>, CvtError>
    where
        'b: 'w,
    {
        if self.bytes.get(self.at) == Some(&0) {
            self.at += 1;
            return Ok(None);
        }
        self.datum(big).map(Some)
    }

    /// Reads a value, with the byte saying its kind.
    ///
    /// # Arguments
    ///
    /// * `big` - Where an integer of more than 128 bits is kept, for the
    ///           value to borrow.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Format: Short, if the bytes end within it; Tag, for a kind the
    /// format doesn't define, or a boolean other than 0 or 1; Text, for a
    /// string that isn't UTF-8.
    fn datum<'w>(
        &mut self,
        big: &'w mut Option<wide::WideInt>,
    ) -> Result<Datum<'w>, CvtError>
    where
        'b: 'w,
    {
        let tag_at = self.at;
        let tag = self.byte()?;
        let bad_tag = CvtError::Format {
            at: tag_at,
            why: SaveFormatError::Tag,
        };
        Ok(match tag {
            1 => Datum::Int(i128::from_le_bytes(self.array()?)),
            2 => {
                let b: [u8; WIDE_BYTES] = self.array()?;
                let w = wide::from_le_bytes(&b).ok_or(bad_tag)?;
                Datum::Big(big.insert(w))
            }
            3 => Datum::UInt(u128::from_le_bytes(self.array()?)),
            4 => Datum::Float(f64::from_le_bytes(self.array()?)),
            5 => Datum::Enum(i128::from_le_bytes(self.array()?)),
            6 => match self.byte()? {
                0 => Datum::Bool(false),
                1 => Datum::Bool(true),
                _ => return Err(bad_tag),
            },
            7 => {
                let n = u32::from_le_bytes(self.array()?) as usize;
                let text_at = self.at;
                let b = self.take(n)?;
                let s =
                    std::str::from_utf8(b).map_err(|_| CvtError::Format {
                        at: text_at,
                        why: SaveFormatError::Text,
                    })?;
                Datum::Str(s)
            }
            8 => {
                let n = u32::from_le_bytes(self.array()?) as usize;
                Datum::Binary(self.take(n)?)
            }
            9 => Datum::Time(f64::from_le_bytes(self.array()?)),
            _ => return Err(bad_tag),
        })
    }
}

impl Mission {
    /// Gives the most bytes a save of a table of the mission takes: every
    /// persistent slot recorded, each string and binary value and raw
    /// value at its room.
    ///
    /// # Returns
    ///
    /// The bytes.
    pub(super) fn save_size(&self) -> usize {
        let mut n = HEADER + readings_size(&self.read_with);
        for (i, &keep) in self.slot_persistent.iter().enumerate() {
            if keep {
                // The value and the raw value, each with its kind's byte:
                // at most a wide integer, or a length and the slot's room.
                let most = WIDE_BYTES.max(4 + self.slot_caps[i]);
                n += ENTRY + 2 * (1 + most);
            }
        }
        n
    }

    /// Makes a current value table, as [`Mission::cvt`] does, and gives
    /// it the values a save of a table of this mission holds, each with
    /// the origin [`Origin::Restore`] and the time, validity and sequence
    /// saved with it. Every other slot starts as [`Mission::cvt`] starts
    /// it: with its initialValue, or no value. A program calls it at
    /// setup, as it calls [`Mission::cvt`].
    ///
    /// # Arguments
    ///
    /// * `bytes` - The save, as [`Cvt::save_into`] wrote it.
    ///
    /// # Returns
    ///
    /// The table.
    ///
    /// # Errors
    ///
    /// Format, for bytes that aren't exactly a save, saying where and
    /// what; Version, for a save of another version of the format;
    /// Digest, for a save of a table of another mission, naming both
    /// digests; Readings, for a save of a table of the mission read with
    /// other `--resolve-open` readings, naming the first point that
    /// differs and both readings; Set, for a saved value the slot
    /// refuses, as [`Cvt::set`] refuses one; and as [`Mission::cvt`]'s. No
    /// table is made after an error.
    pub fn cvt_restored(&self, bytes: &[u8]) -> Result<Cvt, CvtError> {
        let mut r = In { bytes, at: 0 };
        if r.take(MARK.len()).ok() != Some(&MARK[..]) {
            return Err(CvtError::Format {
                at: 0,
                why: SaveFormatError::Mark,
            });
        }
        let saved = u16::from_le_bytes(r.array()?);
        if saved != VERSION {
            return Err(CvtError::Version {
                saved,
                supported: VERSION,
            });
        }
        let digest: [u8; DIGEST_SIZE] = r.array()?;
        if digest != self.digest {
            return Err(CvtError::Digest {
                saved: digest,
                mission: self.digest,
            });
        }
        r.readings(&self.read_with)?;
        let count = u32::from_le_bytes(r.array()?);
        let cvt = self.cvt()?;
        {
            let mut table = cvt.write()?;
            let mut seen = vec![false; self.slots.len()];
            for _ in 0..count {
                let slot_at = r.at;
                let index = u32::from_le_bytes(r.array()?) as usize;
                let bad = |why| CvtError::Format { at: slot_at, why };
                match self.slot_persistent.get(index) {
                    None => return Err(bad(SaveFormatError::Slot)),
                    Some(false) => {
                        return Err(bad(SaveFormatError::NotPersistent))
                    }
                    Some(true) => {}
                }
                if std::mem::replace(&mut seen[index], true) {
                    return Err(bad(SaveFormatError::Twice));
                }
                let time = Time(i64::from_le_bytes(r.array()?));
                let validity_at = r.at;
                let validity = match r.byte()? {
                    0 => Validity::Unjudged,
                    1 => Validity::Valid,
                    2 => Validity::Invalid,
                    _ => {
                        return Err(CvtError::Format {
                            at: validity_at,
                            why: SaveFormatError::Tag,
                        })
                    }
                };
                let sequence = u64::from_le_bytes(r.array()?);
                let origin_at = r.at;
                let origin = r.byte()?;
                let node = u32::from_le_bytes(r.array()?) as usize;
                // The origin saved is checked, though the table made
                // records the restore as the value's origin.
                let known = match origin {
                    1 => node < self.nodes.len(),
                    2..=4 => node == 0,
                    _ => false,
                };
                if !known {
                    return Err(CvtError::Format {
                        at: origin_at,
                        why: SaveFormatError::Tag,
                    });
                }
                let mut big = None;
                let mut raw_big = None;
                let value = r.datum(&mut big)?;
                let raw = r.raw(&mut raw_big)?;
                let slot = SlotId {
                    mission: self.id,
                    index,
                };
                table
                    .store
                    .restore_slot(slot, value, raw)
                    .map_err(|why| CvtError::Set { slot, why })?;
                let rec = &mut table.records;
                rec.origin[index] = Some(Origin::Restore);
                rec.time[index] = Some(time);
                rec.validity[index] = validity;
                rec.sequence[index] = sequence;
            }
            if r.at != bytes.len() {
                return Err(r.bad(SaveFormatError::Trailing));
            }
        }
        Ok(cvt)
    }
}

impl Cvt {
    /// Gives the most bytes a save of the table takes, known when the
    /// table is made, so that a program can make the buffer for
    /// [`Cvt::save_into`] at setup.
    ///
    /// # Returns
    ///
    /// The bytes.
    pub fn save_size(&self) -> usize {
        self.save_size
    }

    /// Saves the table into a buffer the caller gives, under the read
    /// lock, without allocating: the latest value of each slot of a
    /// parameter whose `persistence` is true that something recorded,
    /// with its raw value and record, after a header naming the format's
    /// version, the mission's digest and the `--resolve-open` readings it
    /// was read with (see the module's documentation).
    /// [`Mission::cvt_restored`] makes a table from the bytes.
    ///
    /// # Arguments
    ///
    /// * `out` - Where the save goes.
    ///
    /// # Returns
    ///
    /// How many bytes the save took, from the buffer's start.
    ///
    /// # Errors
    ///
    /// TooSmall, naming the bytes needed, for a buffer shorter than the
    /// save; Poisoned, as [`Cvt::read`]'s.
    pub fn save_into(&self, out: &mut [u8]) -> Result<usize, CvtError> {
        let guard = self.table.read().map_err(|_| CvtError::Poisoned)?;
        let t = &*guard;
        let mut w = Out { buf: out, at: 0 };
        w.put(MARK);
        w.put(&VERSION.to_le_bytes());
        w.put(&self.digest);
        w.put(&(ISSUES.len() as u16).to_le_bytes());
        for (i, is) in ISSUES.iter().enumerate() {
            let r = reading_of(&self.read_with, i);
            w.put(&[is.tag.len() as u8]);
            w.put(is.tag.as_bytes());
            w.put(&[r.reading.len() as u8]);
            w.put(r.reading.as_bytes());
            w.put(&[r.pinned.map_or(0, |v| (v + 1) as u8)]);
        }
        // A recorded slot holds a value.
        let saved = |i: usize| {
            self.persistent[i] && t.record(i).state == State::Recorded
        };
        let count = (0..self.persistent.len()).filter(|&i| saved(i)).count();
        w.put(&(count as u32).to_le_bytes());
        for i in (0..self.persistent.len()).filter(|&i| saved(i)) {
            let rec = t.record(i);
            let slot = SlotId {
                mission: self.mission,
                index: i,
            };
            w.put(&(i as u32).to_le_bytes());
            w.put(&rec.time.map_or(0, |x| x.0).to_le_bytes());
            w.put(&[match rec.validity {
                Validity::Unjudged => 0,
                Validity::Valid => 1,
                Validity::Invalid => 2,
            }]);
            w.put(&rec.sequence.to_le_bytes());
            let (kind, node) = match rec.origin {
                Some(Origin::Packet(NodeId { index, .. })) => (1, index),
                Some(Origin::DataSource) => (2, 0),
                Some(Origin::Operator) => (3, 0),
                Some(Origin::Restore) | None => (4, 0),
            };
            w.put(&[kind]);
            w.put(&(node as u32).to_le_bytes());
            if let Some(d) = t.store.get(slot) {
                w.datum(d);
            }
            match t.store.raws.val(i as i64) {
                Some(v) => w.datum(to_datum(v)),
                None => w.put(&[0]),
            }
        }
        if w.at > w.buf.len() {
            return Err(CvtError::TooSmall { need: w.at });
        }
        Ok(w.at)
    }
}
