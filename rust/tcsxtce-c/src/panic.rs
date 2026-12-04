//! What a panic does in libtcsxtce, which is built without the standard
//! library and so without its panic handler: it stops the program with C's
//! `abort()`, as the standard library's would, for a panic must not cross
//! into C. The runtime means never to panic; this is for a mistake in it.
//!
//! A crate built with the standard library that links this one turns on
//! its `std` feature, which leaves this out, so that a program has one
//! panic handler.

// The one unsafe call in the crate: abort() takes nothing and returns
// nothing, so calling it can break nothing.
#![allow(unsafe_code)]

unsafe extern "C" {
    /// C's abort(), from the C library every program that links
    /// libtcsxtce has.
    safe fn abort() -> !;
}

/// Stops the program when the runtime panics.
///
/// # Arguments
///
/// * `_info` - Where and why it panicked, which is not shown: showing it
///             needs the standard library's output.
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    abort()
}

/// The unwinder's personality routine, which the precompiled core library
/// names in its unwinding tables though libtcsxtce never unwinds: built
/// with `panic = "abort"`, nothing calls it. Without a definition the
/// shared library could not be loaded.
#[no_mangle]
extern "C" fn rust_eh_personality() {}
