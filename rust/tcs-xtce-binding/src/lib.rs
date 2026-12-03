//! The binding generator: reads the XTCE schema and writes the Rust types,
//! reader and typed callbacks of tcsxtce-parse, and the Python binding's
//! classes and conversions: a port of the Python `tcs_xtce.binding`,
//! giving the same bytes. It doesn't depend on tcsxtce-parse, whose
//! generated code it writes.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]
