//! Reading OMG XTCE (XML Telemetric and Command Exchange) documents, and
//! what is built on it: operational code, which a program uses while it
//! initializes. Reading may allocate memory; nothing here is meant for a
//! loop that must not.
//!
//! - [`generated`] holds a Rust type for each XTCE 1.3 schema type, made
//!   from the schema (`references/SpaceSystem.xsd`) by the binding
//!   generator; do not edit them by hand.
//! - [`handler`] reads a document by typed callbacks, one for each element
//!   type; its [`handler::Tree`] builds the tree of [`generated`] types,
//!   which [`Document`] holds. Serialization writes into managed
//!   [`Buffer`]s that are preallocated and reused for as long as their
//!   owner is alive.
//! - [`behaviour`] finds what XTCE says a mission's data does, beside how
//!   it is laid out, which a build without the `behaviour` feature
//!   refuses unless `--allow-behaviour` allows it.
//! - [`compile`] and [`model`] resolve a mission's documents into the
//!   model of its packets, which [`dump`] writes as canonical text.
//! - [`dynxtce`] is the run-time codec: it reads a mission's documents
//!   while a program runs and packs and unpacks their packets with values
//!   held dynamically.
//! - [`setting`] gives the settings an error names, such as the one
//!   that would relax a refusal, as structured values, and words them in
//!   each front end's terms.
//! - [`digest`] is the SHA-256 digest of what a document means, which two
//!   programs compare to check that they were built from the same XTCE.
//! - [`validate`] checks each document against OMG's schema for its
//!   version, with libxml2, before it is read, and [`omg`] finds that
//!   schema on this machine: OMG doesn't allow it to be shipped.
//!
//! The packet runtime that the definitions `tcs-xtce` generates run on is
//! the `tcsxtce` crate, which a vehicle that parses no XTCE carries alone;
//! its modules [`buffer`], [`fixed`], [`packet`] and [`value`] are
//! re-exported here.
//!
//! ```
//! use tcsxtce_parse::{Document, SpaceSystemType};
//!
//! let mut doc = Document::new(SpaceSystemType {
//!     name: "Demo".into(),
//!     ..Default::default()
//! });
//! let xml = doc.serialize().unwrap().to_vec();
//! let back = Document::from_bytes(&xml).unwrap();
//! assert_eq!(back.root, doc.root);
//! ```
//!
//! Every type here is Send and Sync, so documents can be handed to other
//! threads and shared between them, and none of the crate's code is
//! unsafe: libxml2, which checks documents against their schema, is
//! reached through the `tcsxtce-validate` crate, which holds the unsafe
//! code that calling C needs.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

pub mod behaviour;
pub mod compile;
pub mod digest;
pub mod document;
pub mod dump;
pub mod dynxtce;
// The XML binding, generated from the XTCE schema: left out of the
// program documentation, as all generated code is; the schema is its
// reference.
#[doc(hidden)]
pub mod generated;
pub mod leap;
pub mod model;
pub mod names;
pub mod namespace;
pub mod omg;
pub mod path_reference;
pub mod pyfmt;
pub mod regex;
pub mod resolve;
pub mod setting;
pub mod stages;
pub mod text;
pub mod validate;
pub mod xinclude;
pub mod xml;

pub use tcsxtce::{buffer, fixed, packet, value};

pub use buffer::{Buffer, DEFAULT_CAPACITY};
pub use document::{from_xml, from_xml_resolved, to_xml, Document};
#[doc(no_inline)]
pub use generated::*;
pub use packet::{Codec, Packet, PacketError};
pub use stages::{
    describe, dump_commands, dump_containers, dump_mission, dump_types, Built,
    Commands, Containers, Failed, Resolved, Types,
};
pub use value::Value;
pub use xml::{Error, Pos, Reader, Result, Writer, XmlElement};

/// Refuses to build unless a type is Send and Sync: the runtime's check,
/// for code built on this crate to use too.
pub use tcsxtce::assert_send_sync;

// The crate's public types can be sent to another thread and shared
// between threads: a document holds every generated type that its root,
// a SpaceSystem, can.  tests/threads.rs checks the run-time codec's.
const _: () = {
    assert_send_sync::<Document>();
    assert_send_sync::<SpaceSystemType>();
    assert_send_sync::<Error>();
    assert_send_sync::<Reader<'static>>();
    assert_send_sync::<Writer<'static>>();
    assert_send_sync::<xml::Tag<'static>>();
    assert_send_sync::<xml::Attrs<'static>>();
};
