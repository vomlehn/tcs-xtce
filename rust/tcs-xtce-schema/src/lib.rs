//! OMG's XTCE schemas and what is done with them, apart from any window:
//! a document held so that it is written back as it was read ([`tree`]),
//! each XTCE version's schema ([`schema`]) and the content models read
//! from it ([`content`]), the checking of a document against it
//! ([`validate`]), the conversion of a document from one version to
//! another ([`convert`]), and finding or downloading OMG's files, which
//! may not be redistributed ([`fetch`]).
//!
//! The editor, tcs-xtcee, and the parser, tcs-xtce, both use it, so that
//! there is one reading of each schema and one conversion between
//! versions.  Nothing here draws a window.
//!
//! Everything here is Send and Sync, and none of it is unsafe.

#![forbid(unsafe_code)]

pub mod content;
pub mod convert;
pub mod fetch;
pub mod schema;
pub mod tree;
pub mod validate;

/// Fails to compile unless a type can be sent to and shared between
/// threads.
const fn assert_send_sync<T: Send + Sync>() {}

// The workings can be sent to another thread and shared between threads,
// as a download done on a thread of its own needs.
const _: () = {
    assert_send_sync::<fetch::Missing>();
    assert_send_sync::<content::Automaton>();
    assert_send_sync::<convert::Outcome>();
    assert_send_sync::<convert::Need>();
    assert_send_sync::<schema::Version>();
    assert_send_sync::<schema::Schema>();
    assert_send_sync::<validate::Severity>();
    assert_send_sync::<validate::Problem>();
    assert_send_sync::<validate::Report>();
    assert_send_sync::<tree::Place>();
    assert_send_sync::<tree::ParseError>();
    assert_send_sync::<tree::Document>();
};
