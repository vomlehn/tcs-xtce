//! The XTCE editor's workings, apart from its windows: a document held so
//! that it is written back as it was read ([`tree`]), each XTCE version's
//! schema ([`schema`]) and the checking of a document against it.
//!
//! Everything here but [`gui`] is Send and Sync, and none of the editor's
//! own code is unsafe.  The windows' state is not Send: Slint's windows and
//! models may be used only on the thread that runs its event loop, and its
//! callbacks are not Send, so [`gui`] keeps the editor's state in an
//! `Rc<RefCell<_>>` on that thread, where a lock would gain nothing.

// Not forbid: the code Slint generates for the windows allows its own.
#![deny(unsafe_code)]

pub mod cli;
pub mod codec;
pub mod content;
pub mod convert;
pub mod edit;
pub mod fetch;
pub mod find;
pub mod gui;
pub mod help;
pub mod make;
pub mod refs;
pub mod save;
pub mod schema;
pub mod session;
pub mod settings;
pub mod title;
pub mod tools;
pub mod transfer;
pub mod tree;
pub mod validate;

// The workings, apart from the windows, can be sent to another thread and
// shared between threads, as a download done on a thread of its own needs.
const _: () = {
    use tcsxtce_parse::assert_send_sync;
    assert_send_sync::<fetch::Missing>();
    assert_send_sync::<content::Automaton>();
    assert_send_sync::<transfer::Place>();
    assert_send_sync::<transfer::Moved>();
    assert_send_sync::<transfer::Pasted>();
    assert_send_sync::<transfer::Named>();
    assert_send_sync::<transfer::RefNote>();
    assert_send_sync::<codec::Written>();
    assert_send_sync::<codec::Field>();
    assert_send_sync::<codec::Layout>();
    assert_send_sync::<codec::Tester>();
    assert_send_sync::<edit::Op>();
    assert_send_sync::<tools::Template>();
    assert_send_sync::<convert::Outcome>();
    assert_send_sync::<convert::Need>();
    assert_send_sync::<schema::Version>();
    assert_send_sync::<schema::Schema>();
    assert_send_sync::<session::Entry>();
    assert_send_sync::<session::Open>();
    assert_send_sync::<session::Change>();
    assert_send_sync::<session::Session>();
    assert_send_sync::<session::Recovery>();
    assert_send_sync::<validate::Severity>();
    assert_send_sync::<validate::Problem>();
    assert_send_sync::<validate::Report>();
    assert_send_sync::<tree::Place>();
    assert_send_sync::<tree::ParseError>();
    assert_send_sync::<tree::Document>();
    assert_send_sync::<make::Maker<'static>>();
    assert_send_sync::<make::Random>();
    assert_send_sync::<refs::Kind>();
    assert_send_sync::<refs::Index>();
    assert_send_sync::<settings::Settings>();
    assert_send_sync::<help::Whence>();
};
