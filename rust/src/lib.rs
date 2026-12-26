//! The tcs-xtce parser, a software tool: reads a mission's OMG XTCE
//! (XML Telemetric and Command Exchange) documents with `tcsxtce-parse` and
//! generates the Rust, C/C++ and Python definitions of its packets, which
//! pack and unpack them on `tcsxtce`, the packet runtime. It replaced the
//! Python parser, `tcs_xtce.compiler`, of which it is a port giving the
//! same bytes.
//!
//! The `tcs-xtce` command is its command line ([`cli`]); `xtce-digest`
//! is `tcsxtce_parse::digest`'s.
//!
//! Every type here is Send and Sync, and none of the crate's code is
//! unsafe.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

pub mod cli;
pub mod emit;
pub mod older;
pub mod report;
