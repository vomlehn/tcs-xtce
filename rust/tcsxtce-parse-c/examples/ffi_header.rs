//! Writes the C declarations that safer_ffi makes of libtcsxtce-parse's
//! functions and types, which `make tcsxtce-h-check` compares with
//! cpp/include/tcsxtce.h.
//!
//! usage: cargo run -p tcsxtce-parse-c --features headers --example
//! ffi_header OUT

/// Writes the declarations to the file the command line names.
///
/// # Errors
///
/// Any error writing the file, or a missing argument.
fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "usage: OUT")
    })?;
    tcsxtce_parse_c::write_header(&path)
}
