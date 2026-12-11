//! The binding generator: reads the XTCE schema and writes the Rust types,
//! reader and typed callbacks of tcsxtce-parse, the Python binding's
//! classes and conversions, and the C binding of libtcsxtce-parse (see
//! [`emit_c`]). It was ported from the Python generator that it replaced,
//! giving the same bytes. It doesn't depend on tcsxtce-parse, whose
//! generated code it writes.
//!
//! The command line, `tcs-xtce-binding`, only calls [`generate`] and
//! writes what it gives.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]

/// Appends a line, formatted as `format!` does, to [`Lines`]: `w!(out)`
/// appends an empty line.
macro_rules! w {
    ($o:expr) => {
        $o.w(String::new())
    };
    ($o:expr, $($a:tt)*) => {
        $o.w(format!($($a)*))
    };
}

pub mod binding;
pub mod docs;
pub mod emit_c;
pub mod emit_pyo3;
pub mod emit_python;
pub mod emit_rust;
pub mod emit_rust_handler;
pub mod model;
pub mod py;
pub mod sample;
pub mod xsd;

use std::fmt;
use std::path::{Path, PathBuf};

use tcs_xtce_format::wrap::{tabify, wrap, Lang, WIDTH};

/// The project's repository.
pub const REPOSITORY: &str = "https://github.com/vomlehn/tcs-xtce";
/// The Rust crate on crates.io.
pub const CRATE: &str = "https://crates.io/crates/tcs-xtce";

/// Why the binding couldn't be generated.
#[derive(Debug)]
pub enum Error {
    /// The schema can't be read, or uses a construct that isn't supported.
    Xsd(String),
    /// The schema's content models can't be bound.
    Binding(String),
    /// What was generated can't be laid out.
    Format(tcs_xtce_format::Error),
    /// A file can't be read or written.
    Io(PathBuf, std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Xsd(m) => write!(f, "schema: {m}"),
            Error::Binding(m) => write!(f, "binding: {m}"),
            Error::Format(e) => write!(f, "layout: {e}"),
            Error::Io(p, e) => write!(f, "{}: {e}", p.display()),
        }
    }
}

impl std::error::Error for Error {}

impl From<tcs_xtce_format::Error> for Error {
    fn from(e: tcs_xtce_format::Error) -> Self {
        Error::Format(e)
    }
}

/// Gives the notice at the top of every generated file.
///
/// # Returns
///
/// The notice's lines, without comment markers: what made the file, not
/// to edit it, and where tcs-xtce and its crate are.
pub fn header_lines() -> Vec<String> {
    vec![
        "@generated automatically by tcs-xtce (rust/tcs-xtce-binding) from \
         references/SpaceSystem.xsd."
            .to_string(),
        "Any changes made to this file will be lost when it is regenerated;"
            .to_string(),
        "change rust/tcs-xtce-binding instead and run `make generate`."
            .to_string(),
        format!("tcs-xtce: {REPOSITORY}"),
        format!("Rust crate: {CRATE}"),
    ]
}

/// The lines of a file being generated.
#[derive(Debug, Clone, Default)]
pub struct Lines(pub Vec<String>);

impl Lines {
    /// Appends one line.
    ///
    /// # Arguments
    ///
    /// * `line` - The line, without its newline.
    pub fn w(&mut self, line: impl Into<String>) {
        self.0.push(line.into());
    }

    /// Appends lines.
    ///
    /// # Arguments
    ///
    /// * `lines` - The lines.
    pub fn add(&mut self, lines: impl IntoIterator<Item = String>) {
        self.0.extend(lines);
    }

    /// Gives the file's text.
    ///
    /// # Returns
    ///
    /// The lines, each ended by a newline.
    pub fn text(&self) -> String {
        self.0.join("\n") + "\n"
    }
}

/// Sorts the keys of a map, as Python's `sorted` does.
///
/// # Arguments
///
/// * `keys` - The keys.
///
/// # Returns
///
/// The keys, sorted.
pub fn sorted<'k>(keys: impl Iterator<Item = &'k String>) -> Vec<&'k String> {
    let mut v: Vec<&String> = keys.collect();
    v.sort();
    v
}

/// What to generate, and where.
#[derive(Debug, Clone, Default)]
pub struct Request {
    /// Where to write the Rust module, if anywhere.
    pub rust: Option<PathBuf>,
    /// Where to write the Python module, if anywhere.
    pub python: Option<PathBuf>,
    /// Where to write the conversions between the Rust and Python
    /// bindings, if anywhere.
    pub pyo3: Option<PathBuf>,
    /// The directory to write the sample documents to, if any.
    pub sample: Option<PathBuf>,
    /// Where to write the Rust of the C binding, tcsxtce-parse-c's
    /// generated module, if anywhere.
    pub c_rust: Option<PathBuf>,
    /// The C header whose marked part the C binding's declarations
    /// replace, if any.
    pub c_header: Option<PathBuf>,
    /// Whether to lay out the code; without, it is as the emitters write
    /// it.
    pub layout: bool,
}

/// Reads the schema and generates what is asked for.
///
/// # Arguments
///
/// * `xsd` - The schema, such as references/SpaceSystem.xsd.
/// * `req` - What to generate, and where.
///
/// # Returns
///
/// Each file's path and contents: the Rust module, the Python module,
/// the conversions, the C binding's Rust and header, and the samples.
///
/// # Errors
///
/// Fails if the schema can't be read or bound, or the code can't be laid
/// out.
pub fn generate(
    xsd: &Path,
    req: &Request,
) -> Result<Vec<(PathBuf, String)>, Error> {
    let text = std::fs::read_to_string(xsd)
        .map_err(|e| Error::Io(xsd.to_path_buf(), e))?;
    let b = binding::build(xsd::parse(&text)?)?;
    let rustfmt = |text: String| -> Result<String, Error> {
        Ok(if req.layout {
            tcs_xtce_format::rustfmt::rustfmt(&text)?
        } else {
            text
        })
    };
    let mut out = Vec::new();
    if let Some(p) = &req.rust {
        out.push((p.clone(), rustfmt(emit_rust::emit(&b)?)?));
    }
    if let Some(p) = &req.python {
        let text = emit_python::emit(&b);
        let text = if req.layout {
            wrap(&text, Lang::Python, WIDTH)
        } else {
            text
        };
        out.push((p.clone(), text));
    }
    if let Some(p) = &req.pyo3 {
        out.push((p.clone(), rustfmt(emit_pyo3::emit(&b))?));
    }
    if let Some(p) = &req.c_rust {
        out.push((p.clone(), rustfmt(emit_c::emit_rust(&b)?)?));
    }
    if let Some(p) = &req.c_header {
        let old = std::fs::read_to_string(p)
            .map_err(|e| Error::Io(p.to_path_buf(), e))?;
        // Written and wrapped in spaces, as the wrapper measures a line
        // column for column, then indented with tabs as all C here is.
        let decls: Vec<String> = emit_c::emit_header(&b)?
            .iter()
            .map(|l| tabify(l))
            .collect();
        out.push((p.clone(), emit_c::splice(&old, &decls)?));
    }
    if let Some(dir) = &req.sample {
        for (name, text) in sample::generate(&b) {
            out.push((dir.join(name), text));
        }
    }
    Ok(out)
}

/// Writes a file only if its contents change, so that make stays
/// incremental, creating its directory if need be.
///
/// # Arguments
///
/// * `path` - The file.
/// * `text` - Its new contents.
///
/// # Returns
///
/// Whether the file was written.
///
/// # Errors
///
/// Fails if the file or its directory can't be written.
pub fn write_if_changed(path: &Path, text: &str) -> Result<bool, Error> {
    if std::fs::read(path).is_ok_and(|old| old == text.as_bytes()) {
        return Ok(false);
    }
    let io = |e| Error::Io(path.to_path_buf(), e);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    std::fs::write(path, text).map_err(io)?;
    Ok(true)
}
