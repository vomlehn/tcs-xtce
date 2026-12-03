//! The Python generator: to be ported from
//! `python/tcs_xtce/compiler/emit_python.py`.

use tcsxtce_parse::model::Mission;

use super::Error;

/// Writes the Python module of a mission's packet codecs.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `source`  - The name of the XTCE documents, for the notice at the top.
///
/// # Returns
///
/// The module's source, before it is wrapped.
///
/// # Errors
///
/// Always, for now: the Python generator is not ported yet.
pub fn emit(mission: &Mission, source: &str) -> Result<String, Error> {
    let _ = (mission, source);
    Err(Error {
        message: "--lang python is not ported to Rust yet".into(),
    })
}
