//! The C and C++ interface to `tcsxtce`, the runtime of the packet codecs
//! tcs-xtce generates: `libtcsxtce.a` and `libtcsxtce.so`, whose functions
//! `cpp/include/tcsxtce.h` declares for C11 and C++ alike.
//!
//! Each function here is one of the header's, with C linkage, defined by
//! calling the Rust runtime: [`tcsxtce::packet`], [`tcsxtce::flat`] and
//! [`tcsxtce::writer`].  This crate holds no logic of its own beyond turning
//! C's arguments into Rust's and Rust's results back into C's: where C
//! needs something the Rust runtime lacks, it is added to the Rust
//! runtime.
//!
//! Conventions:
//!
//! - safer_ffi makes the functions and checks their types, so that no
//!   code here is `unsafe`.  A buffer and its size, which C passes as a
//!   pointer and a length, is one argument here, a `c_slice::Ref` or
//!   `c_slice::Mut`; the header's function-like macros of the C names
//!   make one from the pointer and the length, so that C calls the
//!   functions as it always has.
//! - A C string, a field's name, is an `Option<char_p::Ref<'static>>`:
//!   generated code passes string constants, which outlive everything.
//! - The Rust runtime is given [`error::FIELD`] for a field's name, and
//!   the C caller's own pointer is put back in the error it gives, so that
//!   nothing is copied or measured.
//! - Types that C code lays out itself, such as `xtce_pk_reader`, are
//!   `#[repr(C)]` here with the C layout.  A reader or writer is made into
//!   a [`tcsxtce::packet::BitReader`] or [`tcsxtce::flat::FlatWriter`] for
//!   each call and its state copied back after it.
//!
//! Threads: every function may be called from several threads at once,
//! on different objects; an object (a reader, writer, error, text, alarm
//! state, frame or flag synchronizer, batch) is used by one thread at a
//! time.  Nothing here has state of its own.

// C names, as the header gives them.
#![allow(non_camel_case_types)]
// Nothing is unsafe but the panic handler's call of C's abort().
#![deny(unsafe_code)]
// libtcsxtce needs no operating system and no allocator: core alone.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

#[cfg(not(any(feature = "std", test)))]
mod panic;

pub mod algorithm;
pub mod batch;
pub mod calibrate;
pub mod checksum;
pub mod error;
pub mod format;
pub mod int128;
pub mod number;
pub mod reader;
pub mod scan;
pub mod stream;
pub mod string;
pub mod text;
pub mod wide;
pub mod writer;

/// Writes the C declarations safer_ffi makes of the functions and types
/// here, which `make tcsxtce-h-check` compares with `tcsxtce.h`.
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
