//! The tcs-xtce parser, a software tool: reads a mission's OMG XTCE
//! (XML Telemetric and Command Exchange) documents with `tcsxtce-parse` and
//! generates the Rust, C/C++ and Python definitions of its packets, which
//! pack and unpack them on `tcsxtce`, the packet runtime.
//!
//! The parser is being ported from Python (`python/tcs_xtce`); until its
//! generators are here, this crate holds the tests and examples of the code
//! it generates.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]
