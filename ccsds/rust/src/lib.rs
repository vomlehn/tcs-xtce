//! CCSDS standards for flight software: part of tcs-xtce, with matching C,
//! C++ (`ccsds/include/tcsccsds-time.h`) and Python (`tcsccsds`) libraries
//! that give the same results.  It allocates nothing and needs nothing but
//! `core`.
//!
//! [`time`] reads and writes the binary time codes of CCSDS 301.0-B-4,
//! *Time Code Formats*: CUC (unsegmented) and CDS (day segmented).  Their
//! decoding and encoding functions have the shapes that tcs-xtce's time
//! transform hooks take, so a packet codec generated from a mission's XTCE
//! document can use them directly.
//!
//! **Warning:** this is an alpha release. It is not fully tested, it is not
//! feature complete, and it is subject to rapid change. Until 1.0, any
//! change to its API changes the minor version number (0.1 to 0.2), so a
//! release that changes only the patch number never breaks code built
//! against it. Feedback is welcome, even at this stage: open an issue at
//! <https://github.com/vomlehn/tcs-xtce/issues>.

//!
//! [`calendar`] reads and writes the calendar time codes of the same
//! standard: CCS (calendar segmented) and the ASCII codes A and B, as dates
//! and times held exactly. [`utc`] converts between TAI, which the binary
//! codes count, and UTC, which the calendar codes give, with a table of leap
//! seconds.
//!
//! Every type here is Send and Sync, so values can be handed to other
//! threads and shared between them, and none of the crate's code is unsafe.

#![no_std]
#![forbid(unsafe_code)]
// Each argument's description in a doc comment, continuation lines and all,
// starts in one column, as the TCS projects' documentation rule has it, which
// is deeper than this lint asks of a list item's continuation.
#![allow(clippy::doc_overindented_list_items)]

pub mod calendar;
pub mod time;
pub mod utc;

/// Refuses to build unless a type can be sent to and shared between
/// threads.
///
/// # Type Parameters
///
/// * `T` - The type, which must be Send and Sync.
const fn assert_send_sync<T: Send + Sync + ?Sized>() {}

// Every public type can be sent to another thread and shared between
// threads.
const _: () = {
    assert_send_sync::<time::Epoch>();
    assert_send_sync::<time::CucTime>();
    assert_send_sync::<time::CdsTime>();
    assert_send_sync::<time::Cuc>();
    assert_send_sync::<time::SubMs>();
    assert_send_sync::<time::Cds>();
    assert_send_sync::<calendar::CalendarTime>();
    assert_send_sync::<calendar::Ccs>();
    assert_send_sync::<calendar::AsciiForm>();
    assert_send_sync::<utc::TaiTime>();
    assert_send_sync::<utc::LeapSecond>();
    assert_send_sync::<utc::LeapSeconds<'static>>();
};
