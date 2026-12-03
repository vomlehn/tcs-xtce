//! Text that the library gives C, copied into a buffer C gives.

use safer_ffi::prelude::*;
use tcsxtce::flat::text::Text;

/// Copies text into a buffer as `snprintf` does: as much as fits, ended
/// by a NUL.
///
/// # Arguments
///
/// * `buf`  - The buffer, which may be empty.
/// * `text` - The text.
///
/// # Returns
///
/// The bytes the whole text takes, without its NUL: the buffer was large
/// enough if this is less than its size.
pub fn put(buf: c_slice::Mut<'_, u8>, text: &[u8]) -> usize {
    let mut t = Text::new(buf.as_slice());
    t.put(text);
    t.len
}

/// Copies text into an array of C characters, as much as fits, ended by
/// a NUL.
///
/// # Arguments
///
/// * `out`  - The array.
/// * `text` - The text.
pub fn put_chars(out: &mut [core::ffi::c_char], text: &[u8]) {
    let n = text.len().min(out.len().saturating_sub(1));
    for (o, &b) in out.iter_mut().zip(&text[..n]) {
        *o = b as core::ffi::c_char;
    }
    if let Some(end) = out.get_mut(n) {
        *end = 0;
    }
}
