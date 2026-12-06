//! The plan of a packet's codec that every generator renders in its own
//! language: what each of the compiled items asks of a reader or writer,
//! decided once so that the languages' codecs do the same thing, each
//! generator only writing it in its syntax.

use tcsxtce_parse::model::{Count, DynSize, Seek, Span};

use super::common::mark;

/// Where a seek moves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeekTo {
    /// On from where it is, by the offset: back is allowed.
    Skip,
    /// On from where it is, by the offset, failing if that goes back.
    AheadHere,
    /// The offset from a mark.
    Mark {
        /// The expression for the mark's position: `0` or `m<id>`.
        mark: String,
        /// Whether a place before the current one fails.
        ahead: bool,
    },
}

impl SeekTo {
    /// Names the reader's or writer's method that seeks from a mark.
    ///
    /// # Returns
    ///
    /// `seek_ahead` when going back fails, else `seek`.
    pub fn method(ahead: bool) -> &'static str {
        if ahead {
            "seek_ahead"
        } else {
            "seek"
        }
    }
}

/// Plans where a seek moves to.
///
/// # Arguments
///
/// * `s` - The seek.
///
/// # Returns
///
/// Where.
pub fn seek_to(s: &Seek) -> SeekTo {
    match s.from_start {
        None if s.ahead => SeekTo::AheadHere,
        None => SeekTo::Skip,
        Some(m) => SeekTo::Mark {
            mark: mark(m),
            ahead: s.ahead,
        },
    }
}

/// How far a seek moves, before the span it leaves room for.
#[derive(Debug, Clone, Copy)]
pub enum Offset<'m> {
    /// A number of bits, its back already taken off.
    Bits(i64),
    /// The bits another value gives, less `back`.
    Dyn {
        /// The size the other value gives.
        size: &'m DynSize,
        /// The bits to take off it.
        back: i64,
    },
}

/// Plans how far a seek moves.
///
/// # Arguments
///
/// * `s` - The seek.
///
/// # Returns
///
/// Its offset, and the span to take off it, if any.
pub fn seek_offset(s: &Seek) -> (Offset<'_>, Option<&Span>) {
    let off = match &s.offset {
        Count::Int(o) => Offset::Bits(o - s.back),
        Count::Dyn(d) => Offset::Dyn {
            size: d,
            back: s.back,
        },
    };
    (off, s.span.as_ref())
}
