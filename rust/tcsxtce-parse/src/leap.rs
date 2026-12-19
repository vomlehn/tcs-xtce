//! The leap seconds between UTC and TAI, which turn a date and time
//! written in a document into seconds from the TAI, GPS or J2000 epochs.
//!
//! The table is tcsccsds's, the IERS's `leap-seconds.list` as of the
//! release, unless a newer `leap-seconds.list` is given, as the IERS,
//! NIST and IANA publish it. A list is read once, when the mission is set
//! up, and refused if the hash it carries doesn't match its data.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};

use sha1::{Digest, Sha1};
use tcsccsds::utc::{LeapSecond, LeapSeconds, LEAP_SECONDS};

// Duplicated: days_from_civil and civil_from_days repeat tcsccsds's
// calendar functions of the same names, which are private in tcsccsds
// 0.3.1, the release set's. Once a release set publishes them public,
// use them and remove these two.

/// Counts the days from 1970-01-01 to a date of the proleptic Gregorian
/// calendar.
///
/// # Arguments
///
/// * `y` - The year.
/// * `m` - The month, 1 to 12.
/// * `d` - The day of the month.
///
/// # Returns
///
/// The days; negative before 1970.
pub(crate) fn days_from_civil(y: i128, m: i128, d: i128) -> i128 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Gives the date a count of days from 1970-01-01 falls on, in the
/// proleptic Gregorian calendar: the inverse of [`days_from_civil`].
///
/// # Arguments
///
/// * `days` - The days, negative before 1970.
///
/// # Returns
///
/// The year, month and day; `None` outside years 1 to 9999.
pub(crate) fn civil_from_days(days: i64) -> Option<(u16, u8, u8)> {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    if !(1..=9999).contains(&year) {
        return None;
    }
    Some((year as u16, month as u8, day as u8))
}

/// Days from 1900-01-01, where a `leap-seconds.list` counts its seconds
/// from (the NTP epoch), to 1970-01-01.
const NTP_DAYS: i64 = 25_567;

/// Seconds in a day.
const DAY: i64 = 86_400;

/// A table of leap seconds: tcsccsds's, or one read from a
/// `leap-seconds.list`.
#[derive(Debug, Default)]
pub struct LeapTable {
    /// The changes in TAI - UTC, in order; empty for tcsccsds's own.
    changes: Vec<LeapSecond>,
    /// The first day the list doesn't cover, for one read from a list.
    expires: Option<(u16, u8, u8)>,
    /// Whether a time has been converted with it, so that its expiry
    /// matters.
    used: AtomicBool,
}

impl Clone for LeapTable {
    /// Copies the table, not yet used.
    fn clone(&self) -> Self {
        LeapTable {
            changes: self.changes.clone(),
            expires: self.expires,
            used: AtomicBool::new(false),
        }
    }
}

impl PartialEq for LeapTable {
    /// Compares the leap seconds, not whether they have been used.
    fn eq(&self, other: &Self) -> bool {
        self.changes == other.changes && self.expires == other.expires
    }
}

impl Eq for LeapTable {}

/// Why a `leap-seconds.list` can't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LeapError {
    /// A line that is neither a comment nor a change, by its number.
    Line(usize),
    /// A change that isn't at midnight, or isn't later than the one
    /// before, by its line number.
    Order(usize),
    /// No change at all.
    Empty,
    /// No `#@` line, giving when the list expires.
    NoExpiry,
    /// No `#$` line, giving when it was updated, which its hash covers.
    NoUpdate,
    /// No `#h` line, giving its hash.
    NoHash,
    /// A hash that doesn't match the data: the file was changed or
    /// damaged.
    Hash,
}

impl fmt::Display for LeapError {
    /// Says what is wrong, for someone who may not know the file's form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LeapError::Line(n) => write!(
                f,
                "line {n} is neither a comment (starting with #) nor a leap \
                 second (seconds since 1900 and TAI - UTC)"
            ),
            LeapError::Order(n) => write!(
                f,
                "line {n} gives a leap second that isn't at midnight or \
                 isn't after the one before it"
            ),
            LeapError::Empty => f.write_str("it lists no leap seconds"),
            LeapError::NoExpiry => f.write_str(
                "it has no #@ line, saying when it expires; use the \
                 leap-seconds.list the IERS, NIST or IANA publishes",
            ),
            LeapError::NoUpdate => f.write_str(
                "it has no #$ line, saying when it was updated; use the \
                 leap-seconds.list the IERS, NIST or IANA publishes",
            ),
            LeapError::NoHash => f.write_str(
                "it has no #h line, the hash that shows it is undamaged; \
                 use the leap-seconds.list the IERS, NIST or IANA publishes",
            ),
            LeapError::Hash => f.write_str(
                "its #h hash doesn't match its data, so it was changed or \
                 damaged; fetch it again from the IERS, NIST or IANA",
            ),
        }
    }
}

impl std::error::Error for LeapError {}

/// Turns seconds since 1900-01-01 into the date they start.
///
/// # Arguments
///
/// * `ntp` - The seconds.
///
/// # Returns
///
/// The year, month and day, and whether the seconds are at its midnight;
/// `None` outside years 1 to 9999.
fn ntp_date(ntp: i64) -> Option<((u16, u8, u8), bool)> {
    let date = civil_from_days(ntp.div_euclid(DAY) - NTP_DAYS)?;
    Some((date, ntp.rem_euclid(DAY) == 0))
}

/// Reads a whole number of a `leap-seconds.list`.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The number, or `None` if it isn't one.
fn number(s: &str) -> Option<i64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

impl LeapTable {
    /// Reads a `leap-seconds.list`, as the IERS, NIST and IANA publish it.
    ///
    /// # Arguments
    ///
    /// * `text` - The file's text.
    ///
    /// # Returns
    ///
    /// Its table.
    ///
    /// # Errors
    ///
    /// A LeapError, if a line isn't in the list's form, the changes
    /// aren't in order, a line it needs is missing, or its hash doesn't
    /// match.
    pub fn from_list(text: &str) -> Result<LeapTable, LeapError> {
        let (mut update, mut expiry, mut hash) = (None, None, None);
        let mut hashed = String::new();
        let mut changes: Vec<LeapSecond> = Vec::new();
        let mut last = None;
        for (i, line) in text.lines().enumerate() {
            let n = i + 1;
            let mut words = line.split_whitespace();
            if let Some(rest) = line.strip_prefix("#$") {
                update = Some(rest.trim().to_string());
                continue;
            }
            if let Some(rest) = line.strip_prefix("#@") {
                let e = rest.trim();
                let date =
                    number(e).and_then(ntp_date).ok_or(LeapError::Line(n))?;
                expiry = Some((e.to_string(), date.0));
                continue;
            }
            if let Some(rest) = line.strip_prefix("#h") {
                let words: Vec<u32> = rest
                    .split_whitespace()
                    .map(|w| u32::from_str_radix(w, 16))
                    .collect::<Result<_, _>>()
                    .map_err(|_| LeapError::Line(n))?;
                hash = Some(words);
                continue;
            }
            let Some(first) = words.next() else {
                continue;
            };
            if first.starts_with('#') {
                continue;
            }
            let data = line.split('#').next().unwrap_or("");
            let mut fields = data.split_whitespace();
            let (Some(t), Some(o), None) =
                (fields.next(), fields.next(), fields.next())
            else {
                return Err(LeapError::Line(n));
            };
            let (Some(ntp), Some(offset)) = (number(t), number(o)) else {
                return Err(LeapError::Line(n));
            };
            let Some(((year, month, day), true)) = ntp_date(ntp) else {
                return Err(LeapError::Order(n));
            };
            if last.is_some_and(|l| l >= ntp) {
                return Err(LeapError::Order(n));
            }
            last = Some(ntp);
            hashed.push_str(t);
            hashed.push_str(o);
            changes.push(LeapSecond {
                year,
                month,
                day,
                tai_minus_utc: i32::try_from(offset)
                    .map_err(|_| LeapError::Line(n))?,
            });
        }
        if changes.is_empty() {
            return Err(LeapError::Empty);
        }
        let update = update.ok_or(LeapError::NoUpdate)?;
        let (expiry, expires) = expiry.ok_or(LeapError::NoExpiry)?;
        let hash = hash.ok_or(LeapError::NoHash)?;
        // The hash covers the update and expiry times, then each change's
        // two numbers, as written, without the spaces between them.
        let digest = Sha1::new()
            .chain_update(update.as_bytes())
            .chain_update(expiry.as_bytes())
            .chain_update(hashed.as_bytes())
            .finalize();
        let want: Vec<u32> = digest
            .chunks(4)
            .map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        if hash != want {
            return Err(LeapError::Hash);
        }
        Ok(LeapTable {
            changes,
            expires: Some(expires),
            used: AtomicBool::new(false),
        })
    }

    /// Gives the table, for tcsccsds's conversions, and notes that it is
    /// used.
    ///
    /// # Returns
    ///
    /// The leap seconds.
    pub fn table(&self) -> LeapSeconds<'_> {
        self.used.store(true, Ordering::Relaxed);
        match self.expires {
            Some(expires) => LeapSeconds {
                changes: &self.changes,
                expires,
            },
            None => LEAP_SECONDS,
        }
    }

    /// Gives the first day the table doesn't cover.
    ///
    /// # Returns
    ///
    /// The year, month and day.
    pub fn expires(&self) -> (u16, u8, u8) {
        self.expires.unwrap_or(LEAP_SECONDS.expires)
    }

    /// Says whether a time has been converted with the table and it has
    /// expired by a day, so that a leap second it doesn't list may have
    /// been announced.
    ///
    /// # Arguments
    ///
    /// * `today` - Days since 1970-01-01.
    ///
    /// # Returns
    ///
    /// Whether it was used and has expired.
    pub fn used_expired(&self, today: i64) -> bool {
        let (y, m, d) = self.expires();
        let end = days_from_civil(y.into(), m.into(), d.into());
        self.used.load(Ordering::Relaxed) && i128::from(today) >= end
    }

    /// Gives the warning for a table that was used after it expired,
    /// naming the setting that gives a newer one in this crate's terms.
    ///
    /// # Returns
    ///
    /// The message.
    pub fn expiry_warning(&self) -> String {
        crate::setting::render(
            &self.marked_expiry_warning(),
            crate::setting::Spelling::Library,
        )
    }

    /// Gives the warning for a table that was used after it expired, as
    /// [`LeapTable::expiry_warning`] does, with the setting marked, as a
    /// warning of a compiled mission holds it.
    ///
    /// # Returns
    ///
    /// The message.
    pub(crate) fn marked_expiry_warning(&self) -> String {
        let (y, m, d) = self.expires();
        format!(
            "the leap-second table expired on {y:04}-{m:02}-{d:02}, so a \
             leap second announced since may be missing from the times \
             converted with it; give a newer leap-seconds.list, from the \
             IERS, NIST or IANA, with \x01--leap-seconds"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A short list in the published form, with its true hash.
    const LIST: &str = "\
#$\t3992312697
#@\t4023129600
2272060800\t10\t# 1 Jan 1972
2287785600\t11\t# 1 Jul 1972
#h\tf5067c6b b4635d09 64bbf99c 54796cde 14124049
";

    #[test]
    fn a_published_list_is_read() {
        let t = LeapTable::from_list(LIST).expect("a good list");
        assert_eq!(t.expires(), (2027, 6, 28));
        let table = t.table();
        assert_eq!(table.changes.len(), 2);
        assert_eq!((table.changes[1].year, table.changes[1].month), (1972, 7));
    }

    #[test]
    fn a_damaged_list_is_refused() {
        let bad = LIST.replace("\t11\t", "\t12\t");
        assert_eq!(LeapTable::from_list(&bad), Err(LeapError::Hash));
    }

    #[test]
    fn missing_lines_are_refused() {
        let no_h: String = LIST
            .lines()
            .filter(|l| !l.starts_with("#h"))
            .map(|l| format!("{l}\n"))
            .collect();
        assert_eq!(LeapTable::from_list(&no_h), Err(LeapError::NoHash));
        assert_eq!(LeapTable::from_list("#$ 1\n#@ 2\n"), Err(LeapError::Empty));
    }

    #[test]
    fn the_built_in_table_until_one_is_read() {
        let t = LeapTable::default();
        assert_eq!(t.expires(), (2027, 6, 28));
        assert!(!t.used_expired(i64::MAX / 2));
        assert_eq!(t.table(), LEAP_SECONDS);
        assert!(t.used_expired(days_from_civil(2027, 6, 28) as i64));
        assert!(!t.used_expired(days_from_civil(2027, 6, 27) as i64));
    }
}
