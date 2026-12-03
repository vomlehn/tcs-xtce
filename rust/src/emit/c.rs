//! The C and C++ generator: to be ported from
//! `python/tcs_xtce/compiler/emit_c.py`.

use tcsxtce_parse::model::Mission;

use super::Error;

/// Writes the C/C++ header of a mission's packet codecs.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `source`  - The name of the XTCE documents, for the notice at the top.
/// * `prefix`  - The prefix of every C name, or `None` for the root
///               SpaceSystem's name in snake case, then `_`.
///
/// # Returns
///
/// The header's source, before it is wrapped.
///
/// # Errors
///
/// Always, for now: the C generator is not ported yet.
pub fn emit(
    mission: &Mission,
    source: &str,
    prefix: Option<&str>,
) -> Result<String, Error> {
    let _ = (mission, source, prefix);
    Err(Error {
        message: "--lang c and --lang c++ are not ported to Rust yet".into(),
    })
}
