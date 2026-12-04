//! The build script of tcsxtce-c and tcsxtce-parse-c, which gives each
//! one's shared library its soname: `libtcsxtce.so.N` and
//! `libtcsxtce-parse.so.N`, N being the ABI version in the crate's
//! `abi-version`. A program linked against the library records the
//! soname, and keeps working with any library that has it.
//!
//! N is not the package's version. It is raised by one only when a change
//! breaks programs already linked against the library: a function of
//! `tcsxtce.h` removed, or given other parameters or another meaning, or
//! a type it declares changed in size or layout. Adding a function does
//! not raise it. libtcsxtce-parse carries libtcsxtce's functions, so a
//! change that raises libtcsxtce's raises libtcsxtce-parse's too.
//!
//! Cargo passes a dependency's link arguments for a cdylib to its
//! dependents' too, so tcsxtce-parse-c turns on tcsxtce-c's feature
//! `bundled`, under which tcsxtce-c gives no soname, leaving
//! libtcsxtce-parse with its own.

use std::env;
use std::fs;

/// Tells cargo the soname to link the shared library with, on targets
/// whose linker takes one.
///
/// # Panics
///
/// If `abi-version` can't be read or doesn't hold a number.
fn main() {
    println!("cargo:rerun-if-changed=abi-version");
    let dir = env::var("CARGO_MANIFEST_DIR").expect("cargo sets it");
    let text = fs::read_to_string(format!("{dir}/abi-version"))
        .expect("the crate's abi-version can't be read");
    let abi: u32 = text
        .trim()
        .parse()
        .expect("the crate's abi-version holds no number");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let bundled = env::var_os("CARGO_FEATURE_BUNDLED").is_some();
    if !bundled && (os == "linux" || os.ends_with("bsd")) {
        let package = env::var("CARGO_PKG_NAME").expect("cargo sets it");
        let lib = package.strip_suffix("-c").unwrap_or(&package);
        println!("cargo:rustc-link-arg-cdylib=-Wl,-soname,lib{lib}.so.{abi}");
    }
}
