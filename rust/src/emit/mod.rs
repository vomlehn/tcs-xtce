//! The generators: each writes one language's definitions of a mission's
//! packets from its resolved model.

pub mod alarm_plan;
pub mod c;
pub mod codec_plan;
pub mod common;
pub mod expr;
pub mod python;
pub mod rust;

use std::fmt;

use tcs_xtce_format::wrap::{wrap, Lang, WIDTH};
use tcsxtce_parse::model::{Encoding, Mission, VType};

/// Why a generator could not write a mission's definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What went wrong.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<tcs_xtce_format::Error> for Error {
    fn from(e: tcs_xtce_format::Error) -> Self {
        Error { message: e.message }
    }
}

/// The languages the generators write, as `--lang` names them.
pub const LANGS: [&str; 4] = ["c", "c++", "rust", "python"];

/// Writes a mission's packet codecs in one language, laid out as the
/// project's style asks: Rust through rustfmt, C and Python wrapped, and C
/// indented with tabs.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `source`  - The name of the XTCE documents, for the notice at the top.
/// * `lang`    - The language, one of [`LANGS`]: `c` and `c++` write the same
///               header.
/// * `alloc`   - Whether the Rust may allocate at any time.
/// * `prefix`  - The prefix of every C name, or `None` for the default.
///
/// # Returns
///
/// The code.
///
/// # Errors
///
/// If the generator can't write the language, as for a boolean read as
/// text or one whose raw values other than 0 and 1 are kept, or the
/// layout fails.
///
/// # Panics
///
/// For a language not in [`LANGS`].
pub fn generate(
    mission: &Mission,
    source: &str,
    lang: &str,
    alloc: bool,
    prefix: Option<&str>,
) -> Result<String, Error> {
    if let Some(key) = find_type(mission, |vt| vt.bool_text) {
        return Err(Error {
            message: format!(
                "type {key}: a boolean whose value is the text of its \
                 oneStringValue or zeroStringValue, as --resolve-open \
                 boolean-value:string reads it (ambiguous 22), which the \
                 generated code doesn't hold yet: give boolean-value:boolean, \
                 or read the document with the run-time codec"
            ),
        });
    }
    if let Some(key) = find_type(mission, |vt| vt.bool_raw) {
        return Err(Error {
            message: format!(
                "type {key}: a boolean held in an integer that can hold raw \
                 values other than 0 and 1, which --resolve-open \
                 unlisted-enum:accept keeps as integers (undefined 13), and \
                 the generated code holds only true or false: give \
                 unlisted-enum:runtime-error, which refuses such a value when \
                 decoding, or read the document with the run-time codec, \
                 which keeps it"
            ),
        });
    }
    match lang {
        // Generated Rust must follow standard formatting, like all Rust
        // here.
        "rust" => Ok(tcs_xtce_format::rustfmt::rustfmt(&rust::emit(
            mission, source, alloc,
        ))?),
        "python" => {
            Ok(wrap(&python::emit(mission, source)?, Lang::Python, WIDTH))
        }
        // C is wrapped in spaces and then indented with tabs, as the Linux
        // kernel indents: see `.clang-format`.
        "c" | "c++" => Ok(tcs_xtce_format::wrap::tabify(&wrap(
            &c::emit(mission, source, prefix)?,
            Lang::C,
            WIDTH,
        ))),
        l => panic!("unknown language {l}"),
    }
}

/// Finds a type that meets a test among the types of a mission's values
/// and aggregates, and their members and elements.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
/// * `test`    - Says whether a type, not an aggregate or array, is the
///               one looked for.
///
/// # Returns
///
/// The key of the first, if there is one.
fn find_type(mission: &Mission, test: fn(&VType) -> bool) -> Option<&str> {
    /// Finds one in a type.
    ///
    /// # Arguments
    ///
    /// * `vt`   - The type.
    /// * `test` - The test.
    ///
    /// # Returns
    ///
    /// Its key or a member's or element's, if there is one.
    fn within(vt: &VType, test: fn(&VType) -> bool) -> Option<&str> {
        match &vt.enc {
            Encoding::Aggregate(e) => {
                e.members.iter().find_map(|m| within(&m.vtype, test))
            }
            Encoding::Array(e) => within(&e.elem, test),
            _ => test(vt).then_some(vt.key.as_str()),
        }
    }
    mission
        .recs
        .locals
        .iter()
        .filter_map(|l| l.vtype.as_deref())
        .chain(mission.aggregates.iter().map(|t| &**t))
        .find_map(|vt| within(vt, test))
}
