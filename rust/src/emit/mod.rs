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
use tcsxtce_parse::setting::{render, Spelling, IN_FORCE, RELAXES};

/// Why a generator could not write a mission's definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What went wrong, with each setting it names marked, as
    /// [`tcsxtce_parse::setting`] marks them: [`Error::render`] words it
    /// for a front end.
    pub message: String,
}

impl Error {
    /// Gives what went wrong, naming each setting in a front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`Spelling::CommandLine`] for the `tcs-xtce`
    ///                program.
    ///
    /// # Returns
    ///
    /// The text, with no marks left in it.
    pub fn render(&self, spelling: Spelling) -> String {
        render(&self.message, spelling)
    }
}

impl fmt::Display for Error {
    /// Writes what went wrong in the Rust library's terms, as
    /// [`Error::render`] gives it for [`Spelling::Library`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(Spelling::Library))
    }
}

impl std::error::Error for Error {}

impl From<tcs_xtce_format::Error> for Error {
    fn from(e: tcs_xtce_format::Error) -> Self {
        Error { message: e.message }
    }
}

/// The words every refusal of something only the run-time codec reads
/// holds, after the reading it names, so that a tool, such as
/// a conformance suite, can tell such a refusal from any other: the
/// manual gives them as a stable phrase.
pub const NOT_IN_GENERATED: &str = "isn't supported in generated code";

/// Makes the refusal of a reading the run-time codec reads but the
/// generated code doesn't hold: the one place its words are made, so
/// that every such refusal has the same stable form, `SUBJECT: WHY;
/// --resolve-open P:R isn't supported in generated code for it: INSTEAD`,
/// with the setting marked as in force, so that it is named in each
/// front end's terms.
///
/// # Arguments
///
/// * `subject` - What is refused, such as `type /Sat/T`.
/// * `why`     - The plain explanation of what the generated code
///               lacks.
/// * `reading` - The reading in force, as `P:R`: the issue's tag and the
///               reading.
/// * `instead` - What to do instead, with any setting that relaxes the
///               refusal marked with [`RELAXES`].
///
/// # Returns
///
/// The error.
fn not_in_generated(
    subject: &str,
    why: &str,
    reading: &str,
    instead: &str,
) -> Error {
    Error {
        message: format!(
            "{subject}: {why}; {IN_FORCE}--resolve-open {reading} \
             {NOT_IN_GENERATED} for it: {instead}"
        ),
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
        return Err(not_in_generated(
            &format!("type {key}"),
            "a boolean whose value is the text of its oneStringValue or \
             zeroStringValue (ambiguous 22), which the generated code \
             doesn't hold yet",
            "boolean-value:string",
            &format!(
                "give {RELAXES}--resolve-open boolean-value:boolean, or read \
                 the document with the run-time codec"
            ),
        ));
    }
    if let Some(key) = find_type(mission, |vt| vt.bool_raw) {
        return Err(not_in_generated(
            &format!("type {key}"),
            "a boolean held in an integer that can hold raw values other \
             than 0 and 1 (undefined 13), which the generated code holds \
             only as true or false",
            "unlisted-enum:accept",
            &format!(
                "give {RELAXES}--resolve-open unlisted-enum:runtime-error, \
                 which refuses such a value when decoding, or read the \
                 document with the run-time codec, which keeps it as an \
                 integer"
            ),
        ));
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
