//! The conversions between Rust's values and C's that the generated
//! module makes the C tree with, and gives tcsxtce-parse's tree from.

use safer_ffi::prelude::*;
use tcsxtce_parse::{Error, Result};

/// Gives a string to C.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The string, NUL-terminated, for C.
///
/// # Errors
///
/// Fails if the string holds a NUL, which C can't hold.
pub fn cs(s: String) -> Result<char_p::Box> {
    char_p::Box::try_from(s)
        .map_err(|_| Error::new("a string holding a NUL, which C can't hold"))
}

/// Gives a list of strings to C.
///
/// # Arguments
///
/// * `v` - The strings.
///
/// # Returns
///
/// The strings, each NUL-terminated, for C.
///
/// # Errors
///
/// Fails if a string holds a NUL.
pub fn strs(v: Vec<String>) -> Result<c_slice::Box<char_p::Box>> {
    let v = v.into_iter().map(cs).collect::<Result<Vec<_>>>()?;
    Ok(v.into_boxed_slice().into())
}

/// Gives a list to C, each of its items made into C's.
///
/// # Arguments
///
/// * `v` - The list.
/// * `f` - Makes an item into C's.
///
/// # Returns
///
/// The list, for C.
pub fn sl<T, U>(v: Vec<T>, f: impl FnMut(T) -> U) -> c_slice::Box<U> {
    let v: Vec<U> = v.into_iter().map(f).collect();
    v.into_boxed_slice().into()
}

/// Gives a string C holds to Rust.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// Fails if it isn't UTF-8.
pub fn rs(s: &char_p::Box) -> Result<String> {
    std::str::from_utf8(s.to_bytes())
        .map(str::to_string)
        .map_err(|_| Error::new("a string that isn't UTF-8"))
}

/// Gives the value of an enumeration that C holds as its number.
///
/// # Arguments
///
/// * `v`    - The number.
/// * `all`  - The enumeration's values, in order.
/// * `what` - The enumeration's name, for the error.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// Fails if the number is no value's.
pub fn en<T: Copy>(v: i32, all: &[T], what: &str) -> Result<T> {
    usize::try_from(v)
        .ok()
        .and_then(|i| all.get(i))
        .copied()
        .ok_or_else(|| Error::new(format!("{v} is no value of {what}")))
}

/// Boxes a value for C.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The box, which C sees as a pointer.
pub fn bx<T>(v: T) -> repr_c::Box<T> {
    Box::new(v).into()
}

/// Gives the error of a choice C holds whose kind is none of its own, or
/// whose pointer for its kind is NULL.
///
/// # Arguments
///
/// * `what` - The choice's C struct's name.
/// * `kind` - Its kind.
///
/// # Returns
///
/// The error.
pub fn bad_kind(what: &str, kind: u32) -> Error {
    Error::new(format!(
        "{what}: kind {kind} is none of its kinds, or its pointer is NULL"
    ))
}
