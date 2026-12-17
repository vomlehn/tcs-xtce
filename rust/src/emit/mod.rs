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
/// text, or the layout fails.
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
    if let Some(key) = text_boolean(mission) {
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

/// Finds a boolean type whose value is text, under `--resolve-open
/// boolean-value:string`, among the types of a mission's values and
/// aggregates, and their members and elements.
///
/// # Arguments
///
/// * `mission` - The compiled mission.
///
/// # Returns
///
/// The key of the first, if there is one.
fn text_boolean(mission: &Mission) -> Option<&str> {
    /// Finds one in a type.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// Its key or a member's or element's, if there is one.
    fn within(vt: &VType) -> Option<&str> {
        match &vt.enc {
            Encoding::Aggregate(e) => {
                e.members.iter().find_map(|m| within(&m.vtype))
            }
            Encoding::Array(e) => within(&e.elem),
            _ => vt.bool_text.then_some(vt.key.as_str()),
        }
    }
    mission
        .recs
        .locals
        .iter()
        .filter_map(|l| l.vtype.as_deref())
        .chain(mission.aggregates.iter().map(|t| &**t))
        .find_map(within)
}
