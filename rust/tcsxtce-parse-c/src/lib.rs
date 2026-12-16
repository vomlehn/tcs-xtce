//! The C and C++ interface to `tcsxtce-parse`: `libtcsxtce-parse.a` and
//! `libtcsxtce-parse.so`, whose functions the libtcsxtce-parse sections
//! of `cpp/include/tcsxtce.h` declare for C11 and C++ alike.
//!
//! - [`digest`] gives the digest of what an XTCE document means.
//! - [`tree`] reads a document into a tree of C structs, one for each
//!   XTCE element type, or by typed callbacks, one for each element type,
//!   called with each element's struct as it is made; and writes a tree
//!   back as XML. The structs and the callback table are `generated`
//!   from the XTCE schema by tcs-xtce-binding.
//! - [`dynxtce`] is the run-time codec, which reads a mission's documents
//!   while a program runs and packs and unpacks their packets.
//!
//! The library carries libtcsxtce too, the packet runtime that
//! `tcsxtce-c` builds, so that a program that both reads XTCE and runs
//! the codecs tcs-xtce generates links this library alone: linking two
//! Rust static libraries into one program would give it two copies of
//! Rust's standard library.
//!
//! Each function here holds no logic of its own beyond turning C's
//! arguments into Rust's and Rust's results back into C's, as in
//! `tcsxtce-c`, whose conventions these follow: safer_ffi makes the
//! functions and checks their types, so that no code here is `unsafe`,
//! and a buffer and its size is one slice, which the header's macros make
//! from the pointer and the length C passes.
//!
//! Reading XTCE allocates memory: this library is for a program's
//! initialization, not for a loop that must not allocate.
//!
//! Threads: nothing here has state of its own but the run-time codec's
//! buffers for the stream decoders an application supplies, which are
//! each thread's own; a failure is given back by the call that failed,
//! not kept. Which objects several threads may use at once is said with
//! each.

// C names, as the header gives them.
#![allow(non_camel_case_types)]
// The run-time codec's functions carry a failure inward as
// `Result<_, xtce_dyn_result>`, the struct C is given by value, which
// is past clippy's size for an error since it gained where a read issue
// is and room for later fields. Boxing it, as the lint suggests, would
// allocate on every failure, which the codec must not do once it is
// set up, and making it smaller would take that room from C's ABI.
#![allow(clippy::result_large_err)]
#![forbid(unsafe_code)]

/// libtcsxtce, whose functions this library exports too.
pub use tcsxtce_c;

pub mod convert;
pub mod digest;
pub mod dynxtce;
pub mod error;
// The XML binding, generated from the XTCE schema: left out of the
// program documentation, as all generated code is; the schema is its
// reference.
#[doc(hidden)]
pub mod generated;
pub mod text;
pub mod tree;

/// Writes the C declarations safer_ffi makes of the functions and types
/// here and in libtcsxtce, which `make tcsxtce-h-check` compares with
/// `tcsxtce.h`.
///
/// # Arguments
///
/// * `path` - The file to write.
///
/// # Errors
///
/// Any error writing the file.
#[cfg(feature = "headers")]
pub fn write_header(path: &str) -> std::io::Result<()> {
    safer_ffi::headers::builder().to_file(path)?.generate()
}
