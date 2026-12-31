//! The language-neutral model of a mission's packets, as the Python
//! parser's `model.py` has it. Everything here is resolved: references
//! point at what they name, defaults are filled in and sizes are in bits.
//!
//! Each record has the fields of its Python class, in the same order, so
//! that both write the same canonical text (see [`crate::dump`]). Records
//! that the Python model compares by identity are [`Shared`]; the rest are
//! values, copied where the Python copies them.

use std::sync::Arc;

use crate::generated as x;
use num_bigint::BigInt;

use crate::dump::{Cx, Dict, Elem, Mut, Shared, ToTree, Tree};
pub use crate::packet::TagUnit;
use crate::setting::{Mention, Spelling};
use crate::{shared_record, value_record};

/// The path of SpaceSystem names to a definition, followed by its name.
pub type Key = Vec<String>;

/// An integer of any size, as Python's are.
pub type Int = BigInt;

/// An error: a construct the parser does not support, an issue in the
/// documents, or a loop in what it follows. Each says where in the
/// documents it is, where that is known, through its [`Reason`]'s
/// [`Issue`]s.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An XTCE construct the parser does not handle;
    /// `--skip-unsupported` skips what has one.
    Unsupported(Reason),
    /// An issue in the documents: a reference that names nothing, a type
    /// that doesn't fit, a contradiction or a bad value. Always fatal,
    /// whatever `--skip-unsupported` says.
    Invalid(Reason),
    /// A loop in something the parser follows: a chain of base types,
    /// containers or meta-commands that inherits from itself, or streams
    /// that feed one another. Always fatal.
    Cycle(Reason),
}

/// What a document is called in messages: its file's path, standard
/// input, or a name its reader chose. Copying one copies a reference to
/// the text, not the text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentName(
    /// The name as messages give it.
    Arc<str>,
);

impl DocumentName {
    /// Names a document as its reader chose.
    ///
    /// # Arguments
    ///
    /// * `name` - The name.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn new(name: &str) -> DocumentName {
        DocumentName(Arc::from(name))
    }

    /// Names a document read from a file by the file's path, as given.
    ///
    /// # Arguments
    ///
    /// * `path` - The path.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn file(path: &std::path::Path) -> DocumentName {
        DocumentName::new(&path.display().to_string())
    }

    /// Names a document read from standard input, as a command line's
    /// `-` reads one.
    ///
    /// # Returns
    ///
    /// The name, `standard input`.
    pub fn standard_input() -> DocumentName {
        DocumentName::new("standard input")
    }

    /// Names a document by its place in the order given, for a reader
    /// that has no name of its own to give.
    ///
    /// # Arguments
    ///
    /// * `index` - Its place, from 0.
    ///
    /// # Returns
    ///
    /// The name, `document N`, N counted from 1.
    pub fn numbered(index: usize) -> DocumentName {
        DocumentName::new(&format!("document {}", index + 1))
    }

    /// Gives the name as text.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for DocumentName {
    fn from(name: &str) -> Self {
        DocumentName::new(name)
    }
}

impl From<String> for DocumentName {
    fn from(name: String) -> Self {
        DocumentName(Arc::from(name))
    }
}

impl From<&String> for DocumentName {
    fn from(name: &String) -> Self {
        DocumentName::new(name)
    }
}

impl From<&std::path::Path> for DocumentName {
    fn from(path: &std::path::Path) -> Self {
        DocumentName::file(path)
    }
}

impl From<std::path::PathBuf> for DocumentName {
    fn from(path: std::path::PathBuf) -> Self {
        DocumentName::file(&path)
    }
}

impl std::fmt::Display for DocumentName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Names each of a set of documents by its place in the order given, for
/// a caller that has only their readers: `document 1`, `document 2` and
/// so on, as [`DocumentName::numbered`] names them.
///
/// # Arguments
///
/// * `readers` - The documents' readers, in the order given.
///
/// # Returns
///
/// Each reader with its name, as the readers' functions take them.
pub fn numbered<I: IntoIterator>(
    readers: I,
) -> impl Iterator<Item = (DocumentName, I::Item)> {
    readers
        .into_iter()
        .enumerate()
        .map(|(i, r)| (DocumentName::numbered(i), r))
}

/// A line and column in a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    /// The line, from 1.
    pub line: usize,
    /// The column, from 1, counted in characters, as
    /// [`crate::xml::Lines::at`] counts them; 0 where only the line is
    /// known, as for some places refused by OMG's schema.
    pub column: usize,
}

/// Where in the documents an issue is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Location {
    /// The document, by its place in the order given, from 0.
    pub document: usize,
    /// The name of the file the place is in: the document's own, or, for a
    /// place in a file an `xi:include` put in place, that file's.
    pub name: DocumentName,
    /// The line and column, or `None` for an issue about the document as
    /// a whole, such as one that can't be read.
    pub position: Option<Position>,
}

impl std::fmt::Display for Location {
    /// Writes the place as messages give it: `NAME: LINE:COLUMN`,
    /// `NAME: LINE` where only the line is known, or `NAME` alone with no
    /// line and column.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.position {
            Some(p) if p.column == 0 => {
                write!(f, "{}: {}", self.name, p.line)
            }
            Some(p) => write!(f, "{}: {}:{}", self.name, p.line, p.column),
            None => write!(f, "{}", self.name),
        }
    }
}

/// One thing an error says is wrong, and where it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    /// Where it is, or `None` where that isn't known or it is about the
    /// mission as a whole.
    pub location: Option<Location>,
    /// What is wrong, without where. Each setting it names, such as one
    /// that would relax a refusal, is marked (see [`crate::setting`]):
    /// [`Issue::message_as`] gives it as text, and [`Issue::settings`] as
    /// structured values.
    pub message: String,
}

impl Issue {
    /// Makes an issue whose place isn't known.
    ///
    /// # Arguments
    ///
    /// * `message` - What is wrong.
    ///
    /// # Returns
    ///
    /// The issue.
    pub fn new(message: impl Into<String>) -> Issue {
        Issue {
            location: None,
            message: message.into(),
        }
    }

    /// Makes an issue at a place, if the place is known.
    ///
    /// # Arguments
    ///
    /// * `location` - Where it is, or `None`.
    /// * `message`  - What is wrong.
    ///
    /// # Returns
    ///
    /// The issue.
    pub fn at(location: Option<Location>, message: impl Into<String>) -> Issue {
        Issue {
            location,
            message: message.into(),
        }
    }

    /// Says that the issue is at a place, before what it says. One that
    /// already says where it is keeps that in its message, after the new
    /// place, so that the message reads as it did.
    ///
    /// # Arguments
    ///
    /// * `location` - Where it is, or `None` to leave it as it is.
    ///
    /// # Returns
    ///
    /// The issue.
    pub fn located(self, location: Option<Location>) -> Issue {
        let Some(new) = location else {
            return self;
        };
        let message = match self.location {
            Some(old) => format!("{old}: {}", self.message),
            None => self.message,
        };
        Issue {
            location: Some(new),
            message,
        }
    }

    /// Puts text before what the issue says, after where it is.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, such as `type /Sat/S: `.
    ///
    /// # Returns
    ///
    /// The issue.
    pub fn prefixed(self, text: &str) -> Issue {
        Issue {
            location: self.location,
            message: format!("{text}{}", self.message),
        }
    }
}

impl Issue {
    /// Gives the settings the issue names: the one that would relax a
    /// refusal, such as `--allow-behaviour alarms`, or the one whose
    /// reading in force led to it, as structured values, so that a caller
    /// needs no text to act on them.
    ///
    /// # Returns
    ///
    /// Each setting named, in the order the message names them.
    pub fn settings(&self) -> impl Iterator<Item = Mention<'_>> {
        crate::setting::mentions(&self.message)
    }

    /// Gives what is wrong, without where, naming each setting in a
    /// front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`Spelling::Library`] for this crate's API.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn message_as(&self, spelling: Spelling) -> String {
        crate::setting::render(&self.message, spelling)
    }

    /// Writes the issue as messages give it, `NAME: LINE:COLUMN:
    /// MESSAGE`, with as much of the place as is known, naming each
    /// setting in a front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`Spelling::CommandLine`] for `--resolve-open`.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn render(&self, spelling: Spelling) -> String {
        self.write(Some(spelling))
    }

    /// Writes the issue as [`Issue::render`] does, but with each setting
    /// still marked, for a message that holds this one:
    /// [`crate::setting::render`] makes its text.
    ///
    /// # Returns
    ///
    /// The text, with its marks.
    pub fn marked(&self) -> String {
        self.write(None)
    }

    /// Writes the issue with as much of its place as is known.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms to name settings in, or
    ///                `None` to leave them marked.
    ///
    /// # Returns
    ///
    /// The text.
    fn write(&self, spelling: Option<Spelling>) -> String {
        let message = match spelling {
            Some(s) => self.message_as(s),
            None => self.message.clone(),
        };
        match &self.location {
            Some(l) => format!("{l}: {message}"),
            None => message,
        }
    }
}

impl std::fmt::Display for Issue {
    /// Writes the issue as messages give it: `NAME: LINE:COLUMN: MESSAGE`,
    /// with as much of the place as is known, and each setting named in
    /// this crate's terms ([`Spelling::Library`]).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render(Spelling::Library))
    }
}

impl ToTree for Issue {
    fn tree(&self, _: &mut Cx<'_>) -> Tree {
        Tree::Str(self.to_string())
    }
}

/// What an [`Error`] says: one issue, or a list of them under a heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    /// The heading of a list, such as `issues in the XTCE documents:`;
    /// `None` for one issue alone.
    heading: Option<String>,
    /// The issues, in the order found; one, for one alone.
    issues: Vec<Issue>,
    /// What it says, as [`Reason::render`] writes it in this crate's
    /// terms.
    text: String,
}

impl Reason {
    /// Makes a reason that lists issues under a heading, each on a line of
    /// its own, indented.
    ///
    /// # Arguments
    ///
    /// * `heading` - The heading, such as `issues in the XTCE documents:`.
    /// * `issues`  - The issues.
    ///
    /// # Returns
    ///
    /// The reason.
    pub fn list(heading: &str, issues: Vec<Issue>) -> Reason {
        Reason::of(Some(heading.to_string()), issues)
    }

    /// Makes a reason of one issue.
    ///
    /// # Arguments
    ///
    /// * `issue` - The issue.
    ///
    /// # Returns
    ///
    /// The reason.
    pub fn one(issue: Issue) -> Reason {
        Reason::of(None, vec![issue])
    }

    /// Makes a reason, writing what it says.
    ///
    /// # Arguments
    ///
    /// * `heading` - The heading of a list, or `None` for one issue.
    /// * `issues`  - The issues.
    ///
    /// # Returns
    ///
    /// The reason.
    fn of(heading: Option<String>, issues: Vec<Issue>) -> Reason {
        let mut r = Reason {
            heading,
            issues,
            text: String::new(),
        };
        r.refresh();
        r
    }

    /// Writes what the reason says from its heading and issues, naming
    /// settings in this crate's terms.
    fn refresh(&mut self) {
        self.text = self.render(Spelling::Library);
    }

    /// Writes what the reason says, each issue on a line of its own under
    /// any heading, naming each setting in a front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms, such as
    ///                [`Spelling::CommandLine`] for `--resolve-open`.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn render(&self, spelling: Spelling) -> String {
        self.write(Some(spelling))
    }

    /// Writes what the reason says, as [`Reason::render`] does, but
    /// with each setting still marked, for a message that holds this one:
    /// [`crate::setting::render`] makes its text.
    ///
    /// # Returns
    ///
    /// The text, with its marks.
    pub fn marked(&self) -> String {
        self.write(None)
    }

    /// Writes what the reason says, each issue on a line of its own under
    /// any heading.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms to name settings in, or
    ///                `None` to leave them marked.
    ///
    /// # Returns
    ///
    /// The text.
    fn write(&self, spelling: Option<Spelling>) -> String {
        let issue = |i: &Issue| i.write(spelling);
        let words = |t: &str| match spelling {
            Some(s) => crate::setting::render(t, s),
            None => t.to_string(),
        };
        match &self.heading {
            None => {
                self.issues.iter().map(issue).collect::<Vec<_>>().join("\n")
            }
            Some(h) => {
                let mut t = words(h);
                for i in &self.issues {
                    t.push_str("\n  ");
                    t.push_str(&issue(i));
                }
                t
            }
        }
    }

    /// Gives what it says.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Gives the issues it lists, or its one issue.
    ///
    /// # Returns
    ///
    /// The issues, in the order found.
    pub fn issues(&self) -> &[Issue] {
        &self.issues
    }

    /// Gives the heading of a list.
    ///
    /// # Returns
    ///
    /// The heading, or `None` for one issue alone.
    pub fn heading(&self) -> Option<&str> {
        self.heading.as_deref()
    }

    /// Takes the issues out.
    ///
    /// # Returns
    ///
    /// The issues, in the order found.
    pub fn into_issues(self) -> Vec<Issue> {
        self.issues
    }

    /// Says where each issue is, before what it says, as
    /// [`Issue::located`] does.
    ///
    /// # Arguments
    ///
    /// * `location` - Where it is, or `None` to leave it as it is.
    ///
    /// # Returns
    ///
    /// The reason.
    pub fn located(mut self, location: Option<Location>) -> Reason {
        if location.is_none() {
            return self;
        }
        self.issues = self
            .issues
            .into_iter()
            .map(|i| i.located(location.clone()))
            .collect();
        self.refresh();
        self
    }

    /// Puts text before what each issue says, after where it is.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, such as `type /Sat/S: `.
    ///
    /// # Returns
    ///
    /// The reason.
    pub fn prefixed(mut self, text: &str) -> Reason {
        self.issues =
            self.issues.into_iter().map(|i| i.prefixed(text)).collect();
        self.refresh();
        self
    }
}

impl From<Issue> for Reason {
    fn from(issue: Issue) -> Self {
        Reason::one(issue)
    }
}

impl From<String> for Reason {
    fn from(text: String) -> Self {
        Reason::one(Issue::new(text))
    }
}

impl From<&str> for Reason {
    fn from(text: &str) -> Self {
        Reason::from(text.to_string())
    }
}

impl From<Reason> for String {
    fn from(r: Reason) -> Self {
        r.text
    }
}

impl std::ops::Deref for Reason {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl Error {
    /// Gives what the error says.
    ///
    /// # Returns
    ///
    /// Its message.
    pub fn message(&self) -> &str {
        self.reason().as_str()
    }

    /// Gives what the error says, naming each setting in a front end's
    /// terms, as [`Reason::render`] writes it.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The text.
    pub fn render(&self, spelling: Spelling) -> String {
        self.reason().render(spelling)
    }

    /// Gives what the error says with each setting still marked, as
    /// [`Reason::marked`] does, for a message that holds this one.
    ///
    /// # Returns
    ///
    /// The text, with its marks.
    pub fn marked(&self) -> String {
        self.reason().marked()
    }

    /// Gives what the error says, with where each issue is.
    ///
    /// # Returns
    ///
    /// Its reason.
    pub fn reason(&self) -> &Reason {
        match self {
            Error::Unsupported(r) | Error::Invalid(r) | Error::Cycle(r) => r,
        }
    }

    /// Gives the issues the error lists, or its one issue.
    ///
    /// # Returns
    ///
    /// The issues, in the order found.
    pub fn issues(&self) -> &[Issue] {
        self.reason().issues()
    }

    /// Changes what the error says, keeping its kind.
    ///
    /// # Arguments
    ///
    /// * `f` - What makes the new reason from the old.
    ///
    /// # Returns
    ///
    /// The error.
    pub fn map_reason(self, f: impl FnOnce(Reason) -> Reason) -> Self {
        match self {
            Error::Unsupported(r) => Error::Unsupported(f(r)),
            Error::Invalid(r) => Error::Invalid(f(r)),
            Error::Cycle(r) => Error::Cycle(f(r)),
        }
    }

    /// Puts what an error is about before its message.
    ///
    /// # Arguments
    ///
    /// * `where_` - What it is about, such as `type /Sat/S`.
    ///
    /// # Returns
    ///
    /// The error, of the same kind, its message `where_: message`, after
    /// where in the documents it is.
    pub fn prefixed(self, where_: &str) -> Self {
        self.map_reason(|r| r.prefixed(&format!("{where_}: ")))
    }

    /// Gives the name of the Python exception the error is.
    ///
    /// # Returns
    ///
    /// `Unsupported`, `Invalid` or `Cycle`.
    pub fn class(&self) -> &'static str {
        match self {
            Error::Unsupported(_) => "Unsupported",
            Error::Invalid(_) => "Invalid",
            Error::Cycle(_) => "Cycle",
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for Error {}

/// What the parser's functions return.
pub type Result<T> = std::result::Result<T, Error>;

/// Makes an [`Error::Unsupported`].
///
/// # Arguments
///
/// * `msg` - What it says.
///
/// # Returns
///
/// The error, to return.
pub fn unsupported<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Unsupported(Reason::from(msg.into())))
}

/// Makes an [`Error::Invalid`].
///
/// # Arguments
///
/// * `msg` - What it says is wrong.
///
/// # Returns
///
/// The error, to return.
pub fn invalid<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Invalid(Reason::from(msg.into())))
}

/// A number that Python holds as either an int or a float, which the text
/// writes differently (`5` and `5.0`).
#[derive(Debug, Clone, PartialEq)]
pub enum Num {
    /// An int.
    Int(Int),
    /// A float.
    Float(f64),
}

impl Num {
    /// Gives the number as a float.
    ///
    /// # Returns
    ///
    /// It, rounded to the nearest float if it is an int too large.
    pub fn as_f64(&self) -> f64 {
        match self {
            Num::Int(i) => {
                num_traits::ToPrimitive::to_f64(i).unwrap_or(f64::INFINITY)
            }
            Num::Float(x) => *x,
        }
    }
}

/// Compares a float with an integer exactly, as numbers, without rounding
/// the integer to a float: 2^53 is less than 2^53 + 1, which a double
/// can't hold, and an infinity is beyond every integer.
///
/// # Arguments
///
/// * `a` - The float.
/// * `b` - The integer.
///
/// # Returns
///
/// How the float compares with the integer, or `None` if it is NaN.
pub fn cmp_float_int(a: f64, b: &BigInt) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::{Equal, Greater, Less};
    if a.is_nan() {
        return None;
    }
    if a.is_infinite() {
        return Some(if a > 0.0 { Greater } else { Less });
    }
    // The whole part decides, unless it is the integer; then the fraction
    // does.
    let whole = a.trunc();
    let w = num_traits::FromPrimitive::from_f64(whole)
        .map(|w: BigInt| w.cmp(b))
        .expect("a finite float is an integer once truncated");
    match w {
        Equal => a.partial_cmp(&whole),
        o => Some(o),
    }
}

impl ToTree for Num {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Num::Int(i) => i.tree(cx),
            Num::Float(x) => x.tree(cx),
        }
    }
}

// --- encodings ----------------------------------------------------------

/// How the groups of 8 bits of a field combine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    /// The first group is the most significant: `"be"`.
    Be,
    /// The first group is the least significant: `"le"`.
    Le,
    /// Each whole byte's significance, from an XTCE byte order list.
    List(Vec<i64>),
    /// Little endian as Yamcs lays it out, for `--match-implementation
    /// partial-byte-order:yamcs` and `--resolve-open
    /// partial-byte-order:lsb-first-fill`: bit `i` of the value is bit
    /// `p + i` of the packet, counted from the least significant end of
    /// each byte, as C bit fields are on a little-endian machine:
    /// `"le-yamcs"`.
    LeYamcs,
    /// Little endian, for a value of more than a byte that isn't whole
    /// bytes, as space_packet_parser reads it, for `--resolve-open
    /// partial-byte-order:padded-bytes-reversed`: the field read as a
    /// big-endian bit string, then its bytes, padded to whole bytes, reversed:
    /// `"le-spp"`.
    LeSpp,
}

impl ToTree for TagUnit {
    fn tree(&self, _cx: &mut Cx<'_>) -> Tree {
        Tree::Str(
            match self {
                TagUnit::Bytes => "bytes",
                TagUnit::Bits => "bits",
                TagUnit::Characters => "characters",
            }
            .into(),
        )
    }
}

impl ToTree for Order {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Order::Be => Tree::Str("be".into()),
            Order::Le => Tree::Str("le".into()),
            Order::List(v) => v.tree(cx),
            Order::LeYamcs => Tree::Str("le-yamcs".into()),
            Order::LeSpp => Tree::Str("le-spp".into()),
        }
    }
}

/// An integer on the wire.
#[derive(Debug, Clone, PartialEq)]
pub struct IntEnc {
    /// Its size in bits.
    pub bits: i64,
    /// `unsigned`, `twosComplement`, `signMagnitude`, `onesComplement`,
    /// `BCD` or `packedBCD`.
    pub encoding: String,
    /// Its byte order.
    pub order: Order,
    /// Whether its least significant bit is first.
    pub lsb: bool,
}
value_record!(IntEnc, "IntEnc", [bits, encoding, order, lsb]);

impl IntEnc {
    /// Says whether the encoding is of signed values.
    ///
    /// # Returns
    ///
    /// True for two's complement, sign-magnitude and ones' complement.
    pub fn signed(&self) -> bool {
        matches!(
            self.encoding.as_str(),
            "twosComplement" | "signMagnitude" | "onesComplement"
        )
    }

    /// Says whether the encoding is of decimal digits.
    ///
    /// # Returns
    ///
    /// True for BCD and packed BCD.
    pub fn bcd(&self) -> bool {
        matches!(self.encoding.as_str(), "BCD" | "packedBCD")
    }

    /// Says whether the encoding is packed BCD, two digits a byte.
    ///
    /// # Returns
    ///
    /// True for packed BCD.
    pub fn packed(&self) -> bool {
        self.encoding == "packedBCD"
    }

    /// Says whether the encoding is little endian in whole bytes.
    ///
    /// # Returns
    ///
    /// True when its order is `le`.
    pub fn little_endian(&self) -> bool {
        self.order == Order::Le
    }
}

/// A float on the wire.
#[derive(Debug, Clone, PartialEq)]
pub struct FloatEnc {
    /// Its size in bits, one its format allows.
    pub bits: i64,
    /// `IEEE754`, `MILSTD_1750A`, `DEC`, `IBM` or `TI`.
    pub fmt: String,
    /// Its byte order.
    pub order: Order,
    /// Whether its least significant bit is first.
    pub lsb: bool,
}
value_record!(FloatEnc, "FloatEnc", [bits, fmt, order, lsb]);

impl FloatEnc {
    /// Says whether the runtimes convert the encoding with the machine's
    /// own floats.
    ///
    /// # Returns
    ///
    /// True for 32- and 64-bit IEEE 754.
    pub fn native(&self) -> bool {
        self.fmt == "IEEE754" && matches!(self.bits, 32 | 64)
    }

    /// Says whether the encoding is little endian in whole bytes.
    ///
    /// # Returns
    ///
    /// True when its order is `le`.
    pub fn little_endian(&self) -> bool {
        self.order == Order::Le
    }
}

/// One step of a reference into a value, as written: a member name, or an
/// index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// `.member`.
    Name(String),
    /// `[index]`.
    Index(i64),
}

impl ToTree for Step {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Step::Name(s) => s.tree(cx),
            Step::Index(i) => i.tree(cx),
        }
    }
}

/// A step into element `i` of a one-dimensional array of `count`
/// elements, in a reference such as `P[2]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    /// The element, counted from 0.
    pub i: i64,
    /// The elements, or `None` when another value gives them, so that the
    /// element may be missing.
    pub count: Option<i64>,
    /// For an array whose count varies in a dimension after the first:
    /// the element is at `i + stride * d`, `d` that dimension's size.
    pub stride: i64,
    /// What the length is divided by to give `d`.
    pub per: i64,
    /// The least `d` for which the element is there.
    pub need: i64,
}
value_record!(Index, "Index", [i, count, stride, per, need]);

/// A step of a resolved path into a value: a field name, or an [`Index`].
#[derive(Debug, Clone, PartialEq)]
pub enum PathStep {
    /// A member's field name.
    Field(String),
    /// An element.
    Index(Index),
}

impl ToTree for PathStep {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            PathStep::Field(s) => s.tree(cx),
            PathStep::Index(i) => i.tree(cx),
        }
    }
}

/// A DiscreteLookupList of the document, which a packet binds.
#[derive(Debug, Clone)]
pub enum LookupList {
    /// A parameter's.
    Param(Elem<x::DiscreteLookupListType>),
    /// An argument's.
    Arg(Elem<x::ArgumentDiscreteLookupListType>),
}

impl ToTree for LookupList {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            LookupList::Param(e) => e.tree(cx),
            LookupList::Arg(e) => e.tree(cx),
        }
    }
}

/// A size or count that another value of the packet gives (an XTCE
/// `DynamicValue`): `factor * (slope * value + intercept)`.
#[derive(Debug, Clone)]
pub struct DynSize {
    /// The qualified name of the parameter whose value it uses, unbound.
    pub key: Option<String>,
    /// The argument whose value it uses, unbound.
    pub arg: Option<String>,
    /// The reference as written.
    pub name: String,
    /// The field name of the earlier member of an aggregate it uses.
    pub member: Option<String>,
    /// Unbound, a DiscreteLookupList that gives the value: the SpaceSystem
    /// it is in, and it.
    pub table: Option<(Key, LookupList)>,
    /// Bound, the lookup's (criteria, value) pairs, the first match
    /// winning.
    pub lookup: Option<Vec<(Vec<Term>, i64)>>,
    /// The lookup's value when none matches.
    pub default: i64,
    /// The member and index steps into the value, as written.
    pub members: Vec<Step>,
    /// The steps, bound to field names and indexes.
    pub path: Vec<PathStep>,
    /// The LinearAdjustment's slope.
    pub slope: f64,
    /// The LinearAdjustment's intercept.
    pub intercept: f64,
    /// The size of the other dimensions of an array, multiplied in.
    pub factor: i64,
    /// 8 when the value is a size in bits, used in whole bytes; else 1.
    pub unit: i64,
    /// Which instance of the value: 0 the last decoded, -1 the one
    /// before.
    pub instance: i64,
    /// Bound, the value it uses.
    pub local: Option<Shared<Local>>,
    /// Bound, the largest value of `(slope * value + intercept) / unit`
    /// that the packet can hold.
    pub max: i64,
    /// Bound to an integer of more than 64 bits, or under `--resolve-open
    /// size-value:whole-number` to a float or an enumeration: its type, which
    /// says how the value is made a double.
    pub wide_type: Option<Arc<VType>>,
    /// A RepeatEntry Count, which XTCE says "must be positive": 0 fails
    /// with BadSize.
    pub positive: bool,
    /// An array dimension's StartingIndex, when another value gives it
    /// and another its EndingIndex: the count is then `slope * value +
    /// intercept` less this one's `slope * value + intercept`.
    pub minus: Option<Box<DynSize>>,
    /// For a DynSize that is another's `minus`, bound: the least its
    /// `slope * value + intercept` can be.
    pub low: f64,
    /// The sizes of an array's other dimensions that other values give,
    /// outermost first, multiplied in.
    pub times: Vec<DynSize>,
    /// The reference's `useCalibratedValue`: false where it asks for the
    /// raw value.
    pub calibrated: bool,
    /// For a size from a member (`member`), how many aggregates out from
    /// the one the sized value is a member of that member is: 0 for the
    /// same aggregate (`--match-implementation member-reference:yamcs`).
    pub up: i64,
    /// For an argument's size in an aggregate type, the aggregate one of
    /// whose members has the argument's name, which only
    /// `--match-implementation member-reference:yamcs` reads it as; empty
    /// for none. Only error messages use it.
    pub names_member: String,
}
value_record!(
    DynSize,
    "DynSize",
    [
        key,
        arg,
        name,
        member,
        table,
        lookup,
        default,
        members,
        path,
        slope,
        intercept,
        factor,
        unit,
        instance,
        local,
        max,
        wide_type,
        positive,
        minus,
        low,
        times,
        calibrated,
        up,
        names_member
    ]
);

impl Default for DynSize {
    fn default() -> Self {
        DynSize {
            key: None,
            arg: None,
            name: String::new(),
            member: None,
            table: None,
            lookup: None,
            default: 0,
            members: Vec::new(),
            path: Vec::new(),
            slope: 1.0,
            intercept: 0.0,
            factor: 1,
            unit: 1,
            instance: 0,
            local: None,
            max: 0,
            wide_type: None,
            positive: false,
            minus: None,
            low: 0.0,
            times: Vec::new(),
            calibrated: true,
            up: 0,
            names_member: String::new(),
        }
    }
}

impl DynSize {
    /// Gives a size in bits that binary data takes bit by bit, from one
    /// that is used in whole bytes (`unit` 8): the same value, in bits,
    /// at most the bits of its most bytes. Binary data whose size another
    /// value gives keeps the size in whole bytes for all else -- the most
    /// it holds, the size an encoder works out from the data's bytes --
    /// and reads and writes this one (binary-partial:right-aligned,
    /// undefined 5; binary-span, incomplete 6).
    ///
    /// # Returns
    ///
    /// The size in bits.
    pub fn in_bits(&self) -> DynSize {
        DynSize {
            unit: 1,
            max: self.max.saturating_mul(8),
            ..self.clone()
        }
    }

    /// Gives the most the size or count can be.
    ///
    /// # Returns
    ///
    /// `factor * max`, times the most of each of `times`.
    pub fn max_total(&self) -> i64 {
        self.times
            .iter()
            .fold(self.factor * self.max, |n, t| n * t.max_total())
    }

    /// Gives it and each DynSize in it: the StartingIndex it subtracts and
    /// the other dimensions' sizes, and theirs.
    ///
    /// # Returns
    ///
    /// The DynSizes, itself first.
    pub fn parts(&self) -> Vec<&DynSize> {
        let mut out = vec![self];
        for p in self.minus.as_deref().into_iter().chain(&self.times) {
            out.extend(p.parts());
        }
        out
    }

    /// Says whether it is more than one value: a StartingIndex taken from
    /// an EndingIndex, or several dimensions' sizes.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn compound(&self) -> bool {
        self.minus.is_some() || !self.times.is_empty()
    }

    /// Names the value that gives the size, for messages and reports.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// `a DiscreteLookupList` for a lookup, the bound value's reference
    /// with its member steps, or else the unbound name.
    pub fn source(&self, recs: &Records) -> String {
        if self.lookup.is_some() {
            return "a DiscreteLookupList".into();
        }
        match &self.local {
            Some(l) => ref_text(&l.get(recs).name, &self.members),
            None => self.name.clone(),
        }
    }
}

/// A byte string on the wire.
#[derive(Debug, Clone)]
pub struct StringEnc {
    /// The bits it always occupies, for a fixed size.
    pub fixed_bits: Option<i64>,
    /// The most bits the whole field takes.
    pub max_bits: i64,
    /// The bytes that end the content, if any.
    pub terminator: Option<Vec<u8>>,
    /// The bits of the size tag before the content, if it has one.
    pub size_tag_bits: Option<i64>,
    /// The bits another value gives it, at most `max_bits`.
    pub dyn_: Option<DynSize>,
    /// Its character set.
    pub charset: String,
    /// Whether each byte's least significant bit is first.
    pub lsb: bool,
    /// Whether a size tag of more than a byte, least significant bit
    /// first, has its 8-bit groups combined least significant first, as
    /// `--resolve-open partial-bit-order:whole-value` reads one that isn't
    /// whole bytes and `bit-order-scope:whole-value` one that is, rather
    /// than most significant first.
    pub tag_little: bool,
    /// What the size tag counts: bytes, bits or characters
    /// (`--resolve-open size-tag-unit`).
    pub tag_unit: TagUnit,
    /// Whether a fixed size with neither a terminator nor a size tag is
    /// the value whole, so that encoding refuses a shorter one
    /// (`--resolve-open string-fixed-padding:keep-padding`).
    pub must_fill: bool,
    /// Whether a terminator always follows the characters, even where
    /// they fill the size given: one that counts them alone
    /// (`--resolve-open string-size-includes:counted-apart`), or one a
    /// DynamicValue or DiscreteLookupList gives, which must hold the
    /// terminator (`--resolve-open missing-terminator:runtime-error`).
    pub always_terminated: bool,
}
value_record!(
    StringEnc,
    "StringEnc",
    [
        fixed_bits,
        max_bits,
        terminator,
        size_tag_bits,
        dyn_ as "dyn",
        charset,
        lsb,
        tag_little,
        tag_unit,
        must_fill,
        always_terminated
    ]
);

/// Bytes on the wire.
#[derive(Debug, Clone)]
pub struct BinaryEnc {
    /// Its size in bits, or the most it may be.
    pub bits: i64,
    /// The bits another value gives it, at most `bits`.
    pub dyn_: Option<DynSize>,
    /// Whether it takes the rest of the packet, at most `bits` (the
    /// Yamcs reading of a SizeInBits of -1, `negative-size:rest-of-packet`).
    pub rest: bool,
    /// Whether each byte's least significant bit is first.
    pub lsb: bool,
    /// The names of its from-binary and to-binary transform algorithms.
    pub transform: Option<(Option<String>, Option<String>)>,
    /// The bits after a fixed-size value that isn't whole bytes that it
    /// occupies too, up to a whole byte, under `--resolve-open
    /// binary-span:whole-bytes` (incomplete 6): zeros when encoding,
    /// skipped as unused bits when decoding. 0 otherwise.
    pub pad: i64,
    /// Whether the size `dyn_` gives need not be whole bytes: the value is
    /// then read and written by its bits, the size that
    /// [`DynSize::in_bits`] gives, and held right-aligned, under
    /// `--resolve-open binary-partial:right-aligned` (undefined 5).
    /// Otherwise a size that isn't whole bytes fails with BadSize. `dyn_`
    /// itself is in whole bytes either way.
    pub dyn_bits: bool,
    /// Where `dyn_bits` holds, how the value occupies the packet when its
    /// size isn't whole bytes, as `--resolve-open binary-span` says
    /// (incomplete 6): one of the runtime's `SPAN_EXACT`, `SPAN_WHOLE`,
    /// `SPAN_REJECT` and `SPAN_REJECT_NOW`, the last where more of the
    /// value it is in follows it, or it is transformed, so that the
    /// readings always differ.
    pub dyn_span: i64,
}
value_record!(
    BinaryEnc,
    "BinaryEnc",
    [
        bits,
        dyn_ as "dyn",
        rest,
        lsb,
        transform,
        pad,
        dyn_bits,
        dyn_span
    ]
);

impl BinaryEnc {
    /// Makes a binary encoding of a fixed size, or the most it may be.
    ///
    /// # Arguments
    ///
    /// * `bits` - The size in bits.
    ///
    /// # Returns
    ///
    /// The encoding, with nothing else set.
    pub fn new(bits: i64) -> Self {
        BinaryEnc {
            bits,
            dyn_: None,
            rest: false,
            lsb: false,
            transform: None,
            pad: 0,
            dyn_bits: false,
            dyn_span: 0,
        }
    }

    /// Gives the bits the value occupies on the wire: its size and the
    /// padding after it.
    ///
    /// # Returns
    ///
    /// The bits, or the most it may take.
    pub fn span(&self) -> i64 {
        self.bits + self.pad
    }

    /// Says whether the number of bytes varies from packet to packet.
    ///
    /// # Returns
    ///
    /// True when another value gives the size, or it takes the rest of
    /// the packet.
    pub fn variable(&self) -> bool {
        self.dyn_.is_some() || self.rest
    }

    /// Gives the bytes that hold the value, or the most it may take: a
    /// value that isn't whole bytes is held right-aligned in one more
    /// byte (tcs-xtce's reading of undefined 5).
    ///
    /// # Returns
    ///
    /// The bytes.
    pub fn bytes(&self) -> i64 {
        (self.bits.max(0) + 7) / 8
    }

    /// Says whether the value isn't whole bytes.
    ///
    /// # Returns
    ///
    /// True when its fixed size isn't a multiple of 8 bits.
    pub fn partial(&self) -> bool {
        !self.variable() && self.bits % 8 != 0
    }
}

/// A count or gap: a number, or a size another value gives.
#[derive(Debug, Clone)]
pub enum Count {
    /// A number.
    Int(i64),
    /// Another value gives it.
    Dyn(Box<DynSize>),
}

impl ToTree for Count {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Count::Int(i) => i.tree(cx),
            Count::Dyn(d) => d.tree(cx),
        }
    }
}

impl Count {
    /// Gives the most it can be.
    ///
    /// # Returns
    ///
    /// The number, or the DynSize's `max_total`.
    pub fn max_total(&self) -> i64 {
        match self {
            Count::Int(i) => *i,
            Count::Dyn(d) => d.max_total(),
        }
    }
}

/// `count` values of type `elem` one after another, with `gap` bits
/// between them.
#[derive(Debug, Clone)]
pub struct ArrayEnc {
    /// The elements' type.
    pub elem: Arc<VType>,
    /// How many there are.
    pub count: Count,
    /// The bits between each two.
    pub gap: Count,
    /// The dimensions of an array type, flattened into `count`.
    pub dims: i64,
    /// Each dimension's first index.
    pub starts: Vec<i64>,
    /// Each dimension's size when every size is fixed; empty otherwise.
    pub shape: Vec<i64>,
    /// Each dimension's size, `None` for one another value gives.
    pub sizes: Vec<Option<i64>>,
    /// Whether another value gives a StartingIndex, or more than one
    /// dimension's size: the elements are then numbered as one dimension,
    /// from 0, the last dimension's index changing fastest, as XTCE
    /// flattens arrays.
    pub irregular: bool,
    /// Whether the document's first dimension varies fastest, as
    /// `--resolve-open array-order:column-major` lays out an array of
    /// more than one dimension: `starts`, `shape` and `sizes` then list
    /// the dimensions last first, so that laying the elements out with
    /// the last of those fastest lays them out in the document's column
    /// order, and indices the document gives, or that name an element,
    /// are reversed to match ([`ArrayEnc::doc_dims`]).
    pub column_major: bool,
    /// Whether encoding writes one value into every element: the copies
    /// of an entry with a RepeatEntry, as `--resolve-open
    /// repeat-encode:same-value` reads them. The value to encode then
    /// holds that one element, and the count is the fixed count or the
    /// value that gives it, never the value's length. Decoding gives
    /// every copy, as it does for any array.
    pub same: bool,
}
value_record!(
    ArrayEnc,
    "ArrayEnc",
    [
        elem,
        count,
        gap,
        dims,
        starts,
        shape,
        sizes,
        irregular,
        column_major,
        same
    ]
);

impl ArrayEnc {
    /// Gives the size and StartingIndex of each dimension, as alarms'
    /// indices take them ([`tcsxtce::packet::alarm_index`]).
    ///
    /// # Returns
    ///
    /// The sizes, 0 for the one that varies and for a single dimension,
    /// whose size is the array's length; the starts; and how many
    /// dimensions there are, at most [`MAX_ALARM_RANK`].
    pub fn index_dims(
        &self,
    ) -> ([u32; MAX_ALARM_RANK], [u32; MAX_ALARM_RANK], usize) {
        // An irregular array's elements are numbered as one dimension.
        let dims = if self.irregular {
            1
        } else {
            (self.dims.max(1) as usize).min(MAX_ALARM_RANK)
        };
        let mut sizes = [0u32; MAX_ALARM_RANK];
        let mut starts = [0u32; MAX_ALARM_RANK];
        for k in 0..dims {
            let size = match self.sizes.get(k) {
                Some(Some(n)) => *n,
                _ => self.shape.get(k).copied().unwrap_or(0),
            };
            sizes[k] = u32::try_from(size).unwrap_or(0);
            let start = if self.irregular {
                0
            } else {
                self.starts.get(k).copied().unwrap_or(0)
            };
            starts[k] = u32::try_from(start).unwrap_or(0);
        }
        if dims == 1 {
            // A single dimension's size is the array's length.
            sizes[0] = 0;
        }
        (sizes, starts, dims)
    }

    /// Gives the dimensions in the order the document lists them, as
    /// indices into `starts`, `shape` and `sizes` and as the `k` of
    /// [`ArrayEnc::xtce_index`]: reversed for an array laid out in column
    /// order.
    ///
    /// # Returns
    ///
    /// The dimensions, from the document's first.
    pub fn doc_dims(&self) -> impl Iterator<Item = usize> {
        let (rank, column) = (self.rank(), self.column_major);
        (0..rank).map(move |k| if column { rank - 1 - k } else { k })
    }

    /// Gives the most elements the array can have.
    ///
    /// # Returns
    ///
    /// Its count, or the most its DynSize allows.
    pub fn max_count(&self) -> i64 {
        self.count.max_total()
    }

    /// Gives how many dimensions the elements are laid out in: those of
    /// an array type of more than one, else one, as for an irregular
    /// array.
    ///
    /// # Returns
    ///
    /// The number.
    pub fn rank(&self) -> usize {
        if self.irregular {
            1
        } else {
            self.sizes.len().max(1)
        }
    }

    /// Gives the size of a dimension when the dimension another value
    /// gives, if any, has a size.
    ///
    /// # Arguments
    ///
    /// * `k` - The dimension, from 0, the outermost.
    /// * `n` - The size of the dimension another value gives.
    ///
    /// # Returns
    ///
    /// The size.
    pub fn dim_size(&self, k: usize, n: i64) -> i64 {
        match (&self.count, self.rank() > 1) {
            (_, true) => self.sizes.get(k).copied().flatten().unwrap_or(n),
            // A single dimension's size is the array's count.
            (Count::Int(c), false) => *c,
            (Count::Dyn(_), false) => n,
        }
    }

    /// Gives the largest size the dimension another value gives can
    /// have.
    ///
    /// # Returns
    ///
    /// The size, 0 for an array whose size is fixed; for an irregular
    /// one, the most elements it can have.
    pub fn max_varying(&self) -> i64 {
        match &self.count {
            Count::Dyn(_) if self.irregular => self.max_count().max(0),
            Count::Dyn(d) => d.max.max(0),
            Count::Int(_) => 0,
        }
    }

    /// Says whether the dimension another value gives is inside another,
    /// so that the place of an element among the elements of the largest
    /// array of the type isn't its place in the array.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn varies_inside(&self) -> bool {
        matches!(self.count, Count::Dyn(_))
            && self.rank() > 1
            && self.sizes[0].is_some()
    }

    /// Gives one index of an element, from 0, from its place in the
    /// array, the last index fastest, as XTCE flattens arrays.
    ///
    /// # Arguments
    ///
    /// * `place` - The element's place.
    /// * `k`     - The dimension whose index to give.
    /// * `n`     - The size of the dimension another value gives.
    ///
    /// # Returns
    ///
    /// The index.
    pub fn index_at(&self, place: usize, k: usize, n: i64) -> i64 {
        let after: i64 =
            (k + 1..self.rank()).map(|d| self.dim_size(d, n)).product();
        if after <= 0 {
            return 0;
        }
        let q = place as i64 / after;
        match self.dim_size(k, n) {
            _ if k == 0 => q,
            s if s > 0 => q % s,
            _ => 0,
        }
    }

    /// Gives one of the indices XTCE gives an element of the largest
    /// array of the type, each dimension's from its StartingIndex.
    ///
    /// # Arguments
    ///
    /// * `place` - The element's place among the largest array's, the
    ///             last index fastest.
    /// * `k`     - The dimension whose index to give.
    ///
    /// # Returns
    ///
    /// The index.
    pub fn xtce_index(&self, place: usize, k: usize) -> i64 {
        // An irregular array's elements are numbered from 0.
        let start = if self.irregular {
            0
        } else {
            self.starts.get(k).copied().unwrap_or(0)
        };
        start + self.index_at(place, k, self.max_varying())
    }

    /// Gives the place of an element of the array, among the elements
    /// of the largest array of its type, in which the dimension another
    /// value gives has its largest size.
    ///
    /// # Arguments
    ///
    /// * `place` - The element's place in the array.
    /// * `n`     - The size, in the array, of the dimension another value
    ///             gives.
    ///
    /// # Returns
    ///
    /// The place.
    pub fn max_place(&self, place: usize, n: i64) -> usize {
        if !self.varies_inside() {
            return place;
        }
        let most = self.max_varying();
        let (mut at, mut stride) = (0i64, 1i64);
        for k in (0..self.rank()).rev() {
            at += self.index_at(place, k, n) * stride;
            stride *= self.dim_size(k, most);
        }
        at as usize
    }

    /// Gives the most bits there can be between two elements.
    ///
    /// # Returns
    ///
    /// Its gap, or the most its DynSize allows.
    pub fn max_gap(&self) -> i64 {
        self.gap.max_total()
    }
}

/// One member of an aggregate.
#[derive(Debug, Clone)]
pub struct Member {
    /// Its XTCE name.
    pub name: String,
    /// Its field name in generated code.
    pub ident: String,
    /// Its type.
    pub vtype: Arc<VType>,
    /// The value it starts with (its initialValue, else its type's).
    pub initial: Option<Lit>,
    /// For a value of a container that a repeated container includes,
    /// the includes that copy it there, as [`Local::copy`] gives them.
    /// Not part of the model the parsers compare: only the run-time
    /// codec's slot names use it.
    pub copy: Vec<(String, i64)>,
    /// For a member of a repeated container's copy that an argument
    /// assignment or `==` criterion fixes, with `--resolve-open
    /// included-assignment:fixed`: its value, which encoding writes and
    /// decoding checks; it is then no field of the copy.
    pub fixed: Option<MemberFix>,
    /// The key of the parameter it holds, for a member made from an
    /// included container's entry; empty for others.
    pub key: String,
    /// Whether a copy of a repeated container may lack it: an entry an
    /// IncludeCondition leaves out when it doesn't hold; or, with `fill`,
    /// whether the application may leave it out.
    pub optional: bool,
    /// For a member that counts an array member of the same aggregate,
    /// with `--match-implementation member-reference:yamcs`: how encoding
    /// fills it in from the array's length when the application leaves it
    /// out, as Yamcs does.
    pub fill: Option<MemberFill>,
}
value_record!(
    Member,
    "Member",
    [name, ident, vtype, initial, key, fixed, optional, fill]
);

/// How encoding fills in a member that counts an array member of the same
/// aggregate from the array's length, when the application leaves it out.
#[derive(Debug, Clone)]
pub struct MemberFill {
    /// The array member's field name.
    pub array: String,
    /// The array's count, which the member's value gives.
    pub size: DynSize,
}
value_record!(MemberFill, "MemberFill", [array, size]);

/// The value a member of a repeated container's copy is fixed at, and
/// what checks it when decoding.
#[derive(Debug, Clone)]
pub struct MemberFix {
    /// The value.
    pub value: Lit,
    /// The criterion that fixes it, on the member's value itself: its
    /// Criterion's `local` is the copy's aggregate and its `path` empty,
    /// so the member's own value stands in for it.
    pub check: Require,
}
value_record!(MemberFix, "MemberFix", [value, check]);

/// The members of an aggregate, encoded one after another in order; for
/// a copy of a repeated container, by the copy's entries in `body`.
#[derive(Debug, Clone)]
pub struct AggregateEnc {
    /// The members.
    pub members: Vec<Member>,
    /// Requires on the aggregate's own members, on `this`.
    pub checks: Vec<Require>,
    /// The aggregate value itself, which the checks are on.
    pub this: Option<Shared<Local>>,
    /// For one copy of a repeated container: its entries, which codecs
    /// decode and encode the copy by.
    pub body: Option<Arc<CopyBody>>,
}
value_record!(AggregateEnc, "AggregateEnc", [members, checks, this, body]);

/// The entries of one copy of a repeated container, which codecs decode
/// and encode each copy by, as they do a container's, and where each of
/// its aggregate's members is among their values.
#[derive(Debug, Clone)]
pub struct CopyBody {
    /// The entries.
    pub items: Vec<Item>,
    /// Where each member of the aggregate is, in order.
    pub fields: Vec<CopyField>,
    /// The id of the Mark at the start of each copy, which its entries'
    /// locations and size may be relative to.
    pub start: i64,
    /// The bits of each copy, or `None` if they depend on the data.
    pub bits: Option<i64>,
    /// The most bits a copy may occupy.
    pub most: i64,
    /// The most bytes after a copy that encoding it may use while
    /// transforming data in it.
    pub work: i64,
    /// Whether a copy must start on a byte boundary, as transformed data
    /// in it then does.
    pub aligned: bool,
    /// Where a copy that starts on a byte boundary ends, in bits after
    /// one, or `None` if that depends on the data.
    pub end8: Option<i64>,
}
value_record!(
    CopyBody,
    "CopyBody",
    [items, fields, start, bits, most, work, aligned, end8]
);

/// Gives the parts of a list of copies of a repeated container that
/// codecs decode and encode by the copy's entries.
///
/// # Arguments
///
/// * `vt` - The list's type.
///
/// # Returns
///
/// Its array encoding, its element's aggregate encoding and the copy's
/// entries, or `None` if it is no such list.
pub fn copy_parts(vt: &VType) -> Option<(&ArrayEnc, &AggregateEnc, &CopyBody)> {
    let Encoding::Array(e) = &vt.enc else {
        return None;
    };
    let Encoding::Aggregate(a) = &e.elem.enc else {
        return None;
    };
    Some((e, a, a.body.as_deref()?))
}

/// Where a member of a repeated container's copy is among the values its
/// entries decode.
#[derive(Debug, Clone)]
pub enum CopyField {
    /// A value of the entries.
    Value(Shared<Local>),
    /// An aggregate of them: an included container's entries,
    /// transformed on the wire, its members in order.
    Members(Vec<CopyField>),
}

impl ToTree for CopyField {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            CopyField::Value(l) => l.tree(cx),
            CopyField::Members(m) => m.tree(cx),
        }
    }
}

/// A value that algorithms the application supplies make from its bits on
/// the wire and back.
#[derive(Debug, Clone)]
pub struct XformEnc {
    /// The bytes on the wire: the most, when `dyn_` gives them.
    pub raw: i64,
    /// The bytes on the wire, when another value gives them.
    pub dyn_: Option<DynSize>,
    /// The decoding algorithm.
    pub decode: Option<Shared<Hook>>,
    /// The encoding algorithm.
    pub encode: Option<Shared<Hook>>,
    /// The most bytes of the value.
    pub cap: i64,
    /// Whether the value is a time in seconds rather than bytes.
    pub time: bool,
    /// Whether the decoding algorithm is offered the rest of the packet,
    /// at most `raw` bytes, and says how many it took (the Yamcs reading
    /// of a SizeInBits of -1, `negative-size:rest-of-packet`).
    pub rest: bool,
    /// For a time, what the seconds the decoding algorithm gives are
    /// multiplied by, its units' seconds times its scale
    /// (`time-scale-order:after-transform`); 1 otherwise.
    pub scale: f64,
    /// For a time, the seconds added after `scale`, its units' seconds
    /// times its offset; 0 otherwise.
    pub offset: f64,
    /// The InputSets of its decoding and encoding algorithms, as the
    /// document gives them, which each value of the type binds to the
    /// values decoded before it; `None` for an algorithm without one.
    pub sets: (Option<InputSetDef>, Option<InputSetDef>),
    /// The inputs of the decoding algorithm's hook, bound to the values
    /// decoded before the value; empty when it has none.
    pub decode_inputs: Vec<Input>,
    /// The inputs of the encoding algorithm's hook, bound likewise.
    pub encode_inputs: Vec<Input>,
}
value_record!(
    XformEnc,
    "XformEnc",
    [
        raw,
        dyn_,
        decode,
        encode,
        cap,
        time,
        rest,
        scale,
        offset,
        sets,
        decode_inputs,
        encode_inputs
    ]
);

/// An algorithm's InputSet as the document gives it, which a packet binds
/// to its values: the key of the SpaceSystem it is written in, and the
/// set.
#[derive(Debug, Clone)]
pub struct InputSetDef {
    /// The key of the SpaceSystem the algorithm is written in.
    pub path: Vec<String>,
    /// The set.
    pub set: InputSetElem,
}

impl ToTree for InputSetDef {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        self.set.tree(cx)
    }
}

/// An InputSet of the document.
#[derive(Debug, Clone)]
pub enum InputSetElem {
    /// A telemetry algorithm's: parameters and Constants.
    Param(Elem<x::InputSetType>),
    /// A command algorithm's: arguments too.
    Arg(Elem<x::ArgumentInputSetType>),
}

impl ToTree for InputSetElem {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            InputSetElem::Param(e) => e.tree(cx),
            InputSetElem::Arg(e) => e.tree(cx),
        }
    }
}

impl XformEnc {
    /// Gives the most bits it takes on the wire.
    ///
    /// # Returns
    ///
    /// 8 times `raw`.
    pub fn bits(&self) -> i64 {
        8 * self.raw
    }

    /// Says whether the number of bytes varies from packet to packet,
    /// which it always may.
    ///
    /// # Returns
    ///
    /// True.
    pub fn variable(&self) -> bool {
        true
    }
}

/// How a value is encoded.
#[derive(Debug, Clone)]
pub enum Encoding {
    /// An integer.
    Int(IntEnc),
    /// A float.
    Float(FloatEnc),
    /// A string.
    String(StringEnc),
    /// Bytes.
    Binary(BinaryEnc),
    /// An array.
    Array(Box<ArrayEnc>),
    /// An aggregate.
    Aggregate(AggregateEnc),
    /// Transformed bytes or time.
    Xform(XformEnc),
}

impl ToTree for Encoding {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Encoding::Int(e) => e.tree(cx),
            Encoding::Float(e) => e.tree(cx),
            Encoding::String(e) => e.tree(cx),
            Encoding::Binary(e) => e.tree(cx),
            Encoding::Array(e) => e.tree(cx),
            Encoding::Aggregate(e) => e.tree(cx),
            Encoding::Xform(e) => e.tree(cx),
        }
    }
}

impl Encoding {
    /// Gives the bytes that hold a binary value, as
    /// [`BinaryEnc::bytes`] does, or a transformed one's raw bytes.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Panics
    ///
    /// As [`Encoding::bits`] does.
    pub fn bytes(&self) -> i64 {
        match self {
            Encoding::Binary(e) => e.bytes(),
            e => e.bits() / 8,
        }
    }

    /// Gives the bits of the encoding, as the Python's `enc.bits` does:
    /// for binary data, the bits it occupies on the wire, its padding
    /// under `binary-span:whole-bytes` included.
    ///
    /// # Returns
    ///
    /// Its bits.
    ///
    /// # Panics
    ///
    /// For an encoding with no `bits` (strings, arrays and aggregates),
    /// where the Python would fail too.
    pub fn bits(&self) -> i64 {
        match self {
            Encoding::Int(e) => e.bits,
            Encoding::Float(e) => e.bits,
            Encoding::Binary(e) => e.span(),
            Encoding::Xform(e) => e.bits(),
            _ => panic!("the encoding has no bits"),
        }
    }

    /// Says whether it is binary data that takes the rest of the packet
    /// (`negative-size:rest-of-packet`), not what a decoding algorithm takes.
    ///
    /// # Returns
    ///
    /// Whether it does.
    pub fn takes_rest(&self) -> bool {
        matches!(self, Encoding::Binary(e) if e.rest)
    }

    /// Gives the size another value gives the encoding, if it has one.
    ///
    /// # Returns
    ///
    /// A string's, binary data's or transformed data's DynSize.
    pub fn dyn_size(&self) -> Option<&DynSize> {
        match self {
            Encoding::String(e) => e.dyn_.as_ref(),
            Encoding::Binary(e) => e.dyn_.as_ref(),
            Encoding::Xform(e) => e.dyn_.as_ref(),
            _ => None,
        }
    }
}

/// The most bits a field whose size or count another value gives may
/// take on the wire.
pub const MAX_FIELD_BITS: i64 = 65536 * 8;

/// The most bits an integer encoding may have: tcs-xtce's limit, though
/// XTCE sets none, so that every integer fits two 64-bit words and is
/// read, written and computed on with fixed-width code. A documented
/// implementation limitation; no known format needs more.
pub const MAX_INT_BITS: i64 = 128;

/// The documentation of the aggregate type that holds one copy of a
/// repeated container, which marks a field as the copies of one.
pub const CONTAINER_COPY_DOC: &str = "one copy of a repeated container";
/// The most bytes a packet can take and still count its bits in a 32-bit
/// `size_t` or `usize`: the generated C and Rust refuse to build on such
/// targets for larger packets.
pub const NARROW_MAX_BYTES: i64 = ((1 << 32) - 1) / 8;

// --- calibrators --------------------------------------------------------

/// A polynomial calibrator.
#[derive(Debug, Clone)]
pub struct Polynomial {
    /// Its terms, each (coefficient, exponent).
    pub terms: Vec<(f64, i64)>,
}
value_record!(Polynomial, "Polynomial", [terms]);

impl Polynomial {
    /// Gives the coefficient of the linear term.
    ///
    /// # Returns
    ///
    /// The sum of the coefficients of exponent 1.
    pub fn slope(&self) -> f64 {
        self.terms
            .iter()
            .filter(|t| t.1 == 1)
            .fold(0.0, |a, t| a + t.0)
    }

    /// Gives the constant term.
    ///
    /// # Returns
    ///
    /// The sum of the coefficients of exponent 0.
    pub fn intercept(&self) -> f64 {
        self.terms
            .iter()
            .filter(|t| t.1 == 0)
            .fold(0.0, |a, t| a + t.0)
    }

    /// Says whether the polynomial can be inverted for encoding.
    ///
    /// # Returns
    ///
    /// True when it is linear with a slope that is not zero.
    pub fn invertible(&self) -> bool {
        self.terms.iter().all(|t| t.1 <= 1) && self.slope() != 0.0
    }
}

/// A spline calibrator.
#[derive(Debug, Clone)]
pub struct Spline {
    /// Its points, each (raw, calibrated), sorted stably by raw; under
    /// `--resolve-open spline-point-order:step` or `step-above` two may
    /// share a raw value, as `earlier_at_shared` says.
    pub points: Vec<(f64, f64)>,
    /// Whether, of points that share a raw value, the earliest gives the
    /// value at that raw value, and the latest applies only above it
    /// (`--resolve-open spline-point-order:step-above`); when false, the
    /// latest applies from that raw value on (`step`).
    pub earlier_at_shared: bool,
    /// The order of every segment, when `orders` is empty.
    pub order: i64,
    /// Whether a raw value outside its points extends the interpolation
    /// of the segment at that end (`--resolve-open
    /// spline-extrapolate:end-segment`); when this and `clamp` are both
    /// false, such a value fails with `Calibration`.
    pub extrapolate: bool,
    /// Whether a raw value outside its points takes the calibrated value
    /// of the nearer end point: under `--resolve-open
    /// spline-extrapolate:clamp` where it extrapolates, and under
    /// `spline-outside:clamp` where it doesn't; `extrapolate` is then
    /// false.
    pub clamp: bool,
    /// The order of the segment from each point, when they differ.
    pub orders: Vec<i64>,
}
value_record!(
    Spline,
    "Spline",
    [points, earlier_at_shared, order, extrapolate, clamp, orders]
);

impl Spline {
    /// Says whether the spline can be inverted for encoding.
    ///
    /// # Returns
    ///
    /// True when it is linear throughout (order 1, no per-segment orders),
    /// its raw values strictly increase, so that it has no step, and its
    /// calibrated values strictly increase or strictly decrease.
    pub fn invertible(&self) -> bool {
        if self.order != 1 || !self.orders.is_empty() {
            return false;
        }
        if self.points.windows(2).any(|p| p[0].0 >= p[1].0) {
            return false;
        }
        let mut w = self.points.windows(2);
        w.clone().all(|p| p[0].1 < p[1].1) || w.all(|p| p[0].1 > p[1].1)
    }

    /// Gives the raw values a value is clamped to before the spline is
    /// evaluated, under `--resolve-open spline-extrapolate:clamp`.
    ///
    /// # Returns
    ///
    /// The first and last points' raw values, or `None` if the spline
    /// doesn't clamp.
    pub fn clamp_range(&self) -> Option<(f64, f64)> {
        let (first, last) = (self.points.first()?, self.points.last()?);
        self.clamp.then_some((first.0, last.0))
    }
}

/// Another value of the packet that a calibrator uses (a
/// ParameterInstanceRefOperand).
#[derive(Debug, Clone)]
pub struct ValueRef {
    /// Unbound, the XTCE reference.
    pub ref_: Elem<x::ParameterInstanceRefType>,
    /// The SpaceSystem it is in.
    pub path: Key,
    /// Bound, the value.
    pub local: Option<Shared<Local>>,
    /// Bound, the path into it.
    pub member: Vec<PathStep>,
    /// Bound, the type there: the raw value's type where `raw`.
    pub vtype: Option<Arc<VType>>,
    /// Bound, whether it reads the raw value that decoding and encoding
    /// keep beside the value (see [`Local::raw`]), as a
    /// `useCalibratedValue` false asks of a value whose raw value differs
    /// from it, rather than the value itself.
    pub raw: bool,
}
shared_record!(
    ValueRef,
    "ValueRef",
    [ref_ as "ref", path, local, member, vtype, raw]
);

/// A node of a MathOperationCalibrator's expression tree, written as the
/// Python's tuples are.
#[derive(Debug, Clone)]
pub enum Expr {
    /// `("const", x)`.
    Const(f64),
    /// `("raw",)`: the value being calibrated.
    Raw,
    /// `("value", ValueRef)`: another value of the packet.
    Value(Shared<ValueRef>),
    /// `(operator, operand, ...)`.
    Op(String, Vec<Expr>),
}

impl ToTree for Expr {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Expr::Const(x) => {
                Tree::List(vec![Tree::Str("const".into()), x.tree(cx)])
            }
            Expr::Raw => Tree::List(vec![Tree::Str("raw".into())]),
            Expr::Value(v) => {
                Tree::List(vec![Tree::Str("value".into()), v.tree(cx)])
            }
            Expr::Op(op, args) => {
                let mut out = vec![Tree::Str(op.clone())];
                out.extend(args.iter().map(|a| a.tree(cx)));
                Tree::List(out)
            }
        }
    }
}

/// A MathOperationCalibrator as an expression tree.
#[derive(Debug, Clone)]
pub struct MathOp {
    /// The expression.
    pub expr: Expr,
}
value_record!(MathOp, "MathOp", [expr]);

impl MathOp {
    /// Lists the other values of the packet the expression uses.
    ///
    /// # Returns
    ///
    /// Its ValueRefs, in the order the expression tree holds them.
    pub fn refs(&self) -> Vec<Shared<ValueRef>> {
        let mut out = Vec::new();
        crate::compile::bind::expr_refs(&self.expr, &mut out);
        out
    }
}

/// One case of a ContextCalibratorList.
#[derive(Debug, Clone)]
pub enum CalCase {
    /// Unbound: the SpaceSystem it is in, its ContextMatch and its
    /// calibrator.
    Unbound(Key, Box<Elem<x::ContextMatchType>>, Calibrator),
    /// Bound: its criteria and its calibrator.
    Bound(Vec<Term>, Calibrator),
}

impl ToTree for CalCase {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            CalCase::Unbound(p, m, c) => {
                Tree::List(vec![p.tree(cx), m.tree(cx), c.tree(cx)])
            }
            CalCase::Bound(t, c) => Tree::List(vec![t.tree(cx), c.tree(cx)]),
        }
    }
}

/// A ContextCalibratorList and the default calibrator: the first case
/// whose criteria hold picks its calibrator.
#[derive(Debug, Clone)]
pub struct ContextCal {
    /// The cases, in order.
    pub cases: Vec<CalCase>,
    /// The calibrator when no case holds.
    pub default: Option<Box<Calibrator>>,
    /// Whether the cases are bound to a packet's values.
    pub bound: bool,
    /// Whether a value no case holds for fails with `Calibration`, as
    /// `--resolve-open context-no-match:runtime-error` asks where the
    /// document gives no default (undefined 94); `default` is then
    /// `None`.
    pub refuse_unmatched: bool,
    /// Whether the document gives no DefaultCalibrator, though `default`
    /// may hold one made for a time's scale and offset.
    pub no_default: bool,
    /// Under `--resolve-open validity-effect:withhold-calibration`, the
    /// ValidityConditions, bound to the values decoded before the value
    /// calibrated, of the values the cases read that a false condition
    /// withholds, and of those these conditions read in turn: the cases
    /// see a value whose condition doesn't hold as absent. Empty
    /// otherwise. Not part of the canonical text.
    pub held: Vec<Validity>,
}
value_record!(
    ContextCal,
    "ContextCal",
    [cases, default, bound, refuse_unmatched, no_default]
);

impl ContextCal {
    /// Says whether a calibrator this one picks is one the document
    /// gives: a case's, or the default unless it was made only for a
    /// time's scale and offset (see `no_default`).
    ///
    /// # Arguments
    ///
    /// * `picked` - The calibrator picked, one of this one's own, or
    ///              `None` for none.
    ///
    /// # Returns
    ///
    /// Whether it is; false for none.
    pub fn given(&self, picked: Option<&Calibrator>) -> bool {
        let Some(picked) = picked else {
            return false;
        };
        // The default is told from the cases by where it is held, as a
        // case may have a calibrator equal to it.
        let made = self
            .default
            .as_deref()
            .is_some_and(|d| self.no_default && std::ptr::eq(d, picked));
        !made
    }
}

/// A command calibrator read as the Element Description reads it
/// (`--resolve-open command-calibrator:direct`): its curve gives the raw
/// value from the engineering value, so decoding inverts the curve and
/// encoding evaluates it.
#[derive(Debug, Clone)]
pub struct Direct {
    /// The curve as the document writes it: a polynomial, a spline or a
    /// math operation.
    pub curve: Box<Calibrator>,
}
value_record!(Direct, "Direct", [curve]);

/// A calibrator.
#[derive(Debug, Clone)]
pub enum Calibrator {
    /// A polynomial.
    Poly(Polynomial),
    /// A spline.
    Spline(Spline),
    /// A math operation.
    Math(MathOp),
    /// Context calibrators.
    Context(ContextCal),
    /// A command's polynomial, spline or math operation that gives the raw
    /// value from the engineering value.
    Direct(Direct),
}

impl Calibrator {
    /// Says whether the calibrator can be inverted for encoding: a math
    /// operation can't, and a context calibrator says so of the
    /// calibrator its criteria pick only when encoding. A direct one is
    /// evaluated to encode, so it always can; decoding then inverts its
    /// curve, which fails as encoding does here.
    ///
    /// # Returns
    ///
    /// Whether it can.
    pub fn invertible(&self) -> bool {
        match self {
            Calibrator::Poly(p) => p.invertible(),
            Calibrator::Spline(s) => s.invertible(),
            Calibrator::Math(_) => false,
            Calibrator::Context(_) => true,
            Calibrator::Direct(_) => true,
        }
    }
}

impl ToTree for Calibrator {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Calibrator::Poly(c) => c.tree(cx),
            Calibrator::Spline(c) => c.tree(cx),
            Calibrator::Math(c) => c.tree(cx),
            Calibrator::Context(c) => c.tree(cx),
            Calibrator::Direct(c) => c.tree(cx),
        }
    }
}

// --- value types --------------------------------------------------------

/// One label of an enumeration.
#[derive(Debug, Clone)]
pub struct EnumLabel {
    /// The label.
    pub label: String,
    /// Its identifier in generated code.
    pub ident: String,
    /// Its value.
    pub value: i64,
    /// The last value of its range.
    pub max_value: i64,
}
value_record!(EnumLabel, "EnumLabel", [label, ident, value, max_value]);

/// How a value is shown as text: an XTCE NumberFormat, owned, each
/// attribute with the schema's default where the document leaves it out,
/// and the readings of what XTCE leaves open about it.
/// [`NumberFormat::view`] gives it as the runtime shows values with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberFormat {
    /// `numberBase`.
    pub number_base: crate::packet::Radix,
    /// `minimumFractionDigits`.
    pub minimum_fraction_digits: u64,
    /// `maximumFractionDigits`; `None` for no upper bound.
    pub maximum_fraction_digits: Option<u64>,
    /// `minimumIntegerDigits`.
    pub minimum_integer_digits: u64,
    /// `maximumIntegerDigits`; `None` for no upper bound.
    pub maximum_integer_digits: Option<u64>,
    /// `negativeSuffix`.
    pub negative_suffix: String,
    /// `positiveSuffix`.
    pub positive_suffix: String,
    /// `negativePrefix`.
    pub negative_prefix: String,
    /// `positivePrefix`.
    pub positive_prefix: String,
    /// `showThousandsGrouping`.
    pub show_thousands_grouping: bool,
    /// `notation`.
    pub notation: crate::packet::Notation,
    /// `--resolve-open number-format-rounding`'s reading.
    pub rounding: crate::packet::FractionRounding,
    /// `--resolve-open number-format-negative`'s reading.
    pub negative: crate::packet::NegativeBase,
    /// `--resolve-open number-format-symbols`'s reading.
    pub symbols: crate::packet::Symbols,
    /// `--resolve-open number-format-exponent`'s reading.
    pub exponent: crate::packet::ExponentForm,
    /// `--resolve-open number-format-unbounded`'s reading.
    pub unbounded: crate::packet::UnboundedFraction,
    /// `--resolve-open number-format-zero`'s reading.
    pub zero: crate::packet::ZeroSign,
    /// `--resolve-open number-format-overflow`'s reading.
    pub overflow: crate::packet::IntegerOverflow,
    /// `--resolve-open number-format-no-integer`'s reading.
    pub no_integer: crate::packet::NoInteger,
    /// `--resolve-open number-format-twos-affixes`'s reading.
    pub twos_affixes: crate::packet::TwosAffixes,
    /// The size a two's complement is taken at: the type's integer
    /// encoding's, or under `--resolve-open
    /// number-format-twos-size:type-size` the type's own `sizeInBits`;
    /// 0 where it has none.
    pub size_in_bits: u32,
    /// The size of the float a value of the type is, whose shortest
    /// digits `number-format-unbounded:shortest` shows: 32 for a single
    /// precision value, 64 otherwise.
    pub float_bits: u32,
}

impl NumberFormat {
    /// Borrows the format as the runtime shows values with it.
    ///
    /// # Returns
    ///
    /// The runtime's format.
    pub fn view(&self) -> crate::packet::NumberFormat<'_> {
        crate::packet::NumberFormat {
            number_base: self.number_base,
            minimum_fraction_digits: self.minimum_fraction_digits,
            maximum_fraction_digits: self.maximum_fraction_digits,
            minimum_integer_digits: self.minimum_integer_digits,
            maximum_integer_digits: self.maximum_integer_digits,
            negative_suffix: &self.negative_suffix,
            positive_suffix: &self.positive_suffix,
            negative_prefix: &self.negative_prefix,
            positive_prefix: &self.positive_prefix,
            show_thousands_grouping: self.show_thousands_grouping,
            notation: self.notation,
            rounding: self.rounding,
            negative: self.negative,
            symbols: self.symbols,
            exponent: self.exponent,
            unbounded: self.unbounded,
            zero: self.zero,
            overflow: self.overflow,
            no_integer: self.no_integer,
            twos_affixes: self.twos_affixes,
            size_in_bits: self.size_in_bits,
            float_bits: self.float_bits,
        }
    }
}

impl tcsxtce::scan::LabelEntry for EnumLabel {
    fn lo(&self) -> i64 {
        self.value
    }

    fn hi(&self) -> i64 {
        self.max_value
    }

    fn name(&self) -> &[u8] {
        self.label.as_bytes()
    }
}

/// Which value of a parameter or argument a Unit applies to: XTCE's
/// UnitFormType (the `form` attribute of a Unit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnitForm {
    /// `calibrated`: the engineering value, after calibration; the
    /// schema's default.
    Calibrated,
    /// `uncalibrated`: the raw value as a number, before calibration.
    Uncalibrated,
    /// `raw`: the raw value as it is encoded.
    Raw,
}

/// One Unit of a parameter or argument type's UnitSet, with the defaults
/// the XTCE 1.2 and 1.3 schemas give its attributes (UnitType) filled in.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Unit {
    /// The Unit's text content, as the document gives it, such as `m`.
    pub text: String,
    /// The `power` attribute, the exponent of the unit: 1 when left
    /// out.
    pub power: f64,
    /// The `factor` attribute, as the document gives it: `"1"` when
    /// left out. XTCE types it as a string and gives it no further form,
    /// so it is kept as text.
    pub factor: String,
    /// The `form` attribute: [`UnitForm::Calibrated`] when left out.
    pub form: UnitForm,
    /// The `description` attribute, if given.
    pub description: Option<String>,
}

impl Unit {
    /// Makes a Unit from one the parser read, with the schema's defaults
    /// for the attributes it leaves out.
    ///
    /// # Arguments
    ///
    /// * `u`    - The Unit as read.
    /// * `trim` - Whether to drop the XML white space (space, tab, CR,
    ///            LF) at either end of its text, as `--resolve-open
    ///            unit-text-space:trim` does; its text is kept as
    ///            written otherwise.
    ///
    /// # Returns
    ///
    /// The Unit.
    pub fn from_xtce(u: &x::UnitType, trim: bool) -> Self {
        use x::UnitFormType as F;
        Unit {
            text: if trim {
                u.value.trim_matches(XML_SPACE).to_string()
            } else {
                u.value.clone()
            },
            power: u.power.unwrap_or(1.0),
            factor: u.factor.clone().unwrap_or_else(|| "1".into()),
            form: match u.form {
                None | Some(F::Calibrated) => UnitForm::Calibrated,
                Some(F::Uncalibrated) => UnitForm::Uncalibrated,
                Some(F::Raw) => UnitForm::Raw,
            },
            description: u.description.clone(),
        }
    }
}

/// XML's white space characters (XML 1.0, production 3, `S`): space,
/// tab, carriage return and line feed.
pub const XML_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// What kind of SpaceSystem one is: XTCE 1.3's SystemTypeType (the
/// `systemType` attribute of a SpaceSystem).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SystemType {
    /// `asset`: a whole asset, such as a spacecraft or a ground station.
    Asset,
    /// `assetGroup`: a group of assets, such as a constellation.
    AssetGroup,
    /// `assetComponent`: a part of an asset, such as a subsystem.
    AssetComponent,
    /// `unknown`: not said; the schema's default.
    Unknown,
}

/// What a SpaceSystem says of itself beyond what it holds, with the
/// defaults the XTCE 1.3 schema gives its attributes filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpaceSystemInfo {
    /// Its Header's `classification`: `"NotClassified"`, the schema's
    /// default, where the Header leaves it out; `None` where the
    /// SpaceSystem has no Header, which the default belongs to.
    pub classification: Option<String>,
    /// Its `systemType`: [`SystemType::Unknown`] when left out.
    pub system_type: SystemType,
    /// Its `assetType`, as written: `"unknown"` when left out.
    pub asset_type: String,
}

impl SpaceSystemInfo {
    /// Makes a SpaceSystem's information from the SpaceSystem as read,
    /// with the schema's defaults for the attributes it leaves out.
    ///
    /// # Arguments
    ///
    /// * `ss` - The SpaceSystem as read.
    ///
    /// # Returns
    ///
    /// The information.
    pub fn from_xtce(ss: &x::SpaceSystemType) -> Self {
        use x::SystemTypeType as S;
        SpaceSystemInfo {
            classification: ss.header.as_ref().map(|h| {
                h.classification
                    .clone()
                    .unwrap_or_else(|| "NotClassified".into())
            }),
            system_type: match ss.system_type {
                Some(S::Asset) => SystemType::Asset,
                Some(S::AssetGroup) => SystemType::AssetGroup,
                Some(S::AssetComponent) => SystemType::AssetComponent,
                None | Some(S::Unknown) => SystemType::Unknown,
            },
            asset_type: ss
                .asset_type
                .clone()
                .unwrap_or_else(|| "unknown".into()),
        }
    }
}

/// One AncillaryData of an item's AncillaryDataSet, with the default the
/// XTCE 1.2 and 1.3 schemas give its `mimeType` filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AncillaryData {
    /// Its `name`, as written.
    pub name: String,
    /// Its text content, as written, white space and all.
    pub value: String,
    /// Its `mimeType`, as written: `"text/plain"` when left out.
    pub mime_type: String,
    /// Its `href`, as written, if given.
    pub href: Option<String>,
}

impl AncillaryData {
    /// Makes an AncillaryData from one the parser read, with the
    /// schema's default for a `mimeType` it leaves out.
    ///
    /// # Arguments
    ///
    /// * `a` - The AncillaryData as read.
    ///
    /// # Returns
    ///
    /// The AncillaryData.
    pub fn from_xtce(a: &x::AncillaryDataType) -> Self {
        AncillaryData {
            name: a.name.clone(),
            value: a.value.clone(),
            mime_type: a
                .mime_type
                .clone()
                .unwrap_or_else(|| "text/plain".into()),
            href: a.href.clone(),
        }
    }

    /// Makes the AncillaryData of an AncillaryDataSet, in document order.
    ///
    /// # Arguments
    ///
    /// * `set` - The AncillaryDataSet, if the item has one.
    ///
    /// # Returns
    ///
    /// Each AncillaryData; none without a set.
    pub fn all_of(set: Option<&x::AncillaryDataSetType>) -> Vec<Self> {
        set.map(|s| s.ancillary_data.iter().map(Self::from_xtce).collect())
            .unwrap_or_default()
    }
}

/// Where a parameter's value comes from: XTCE's TelemetryDataSourceType
/// (the `dataSource` attribute of ParameterProperties).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DataSource {
    /// `telemetered`: sent down in telemetry.
    Telemetered,
    /// `derived`: computed from other values.
    Derived,
    /// `constant`: never changes.
    Constant,
    /// `local`: kept where the documents are used, such as a ground
    /// system.
    Local,
    /// `ground`: made on the ground.
    Ground,
}

/// A parameter's ParameterProperties: the attributes, with the defaults
/// the XTCE 1.2 and 1.3 schemas give them filled in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParameterProperties {
    /// Its `dataSource`, if given; the schema gives it no default.
    pub data_source: Option<DataSource>,
    /// Its `readOnly`: false when left out.
    pub read_only: bool,
    /// Its `persistence`: true when left out.
    pub persistence: bool,
}

impl ParameterProperties {
    /// Makes a parameter's ParameterProperties from those the parser
    /// read, with the schema's defaults for the attributes they leave
    /// out.
    ///
    /// # Arguments
    ///
    /// * `p` - The ParameterProperties as read.
    ///
    /// # Returns
    ///
    /// The ParameterProperties.
    pub fn from_xtce(p: &x::ParameterPropertiesType) -> Self {
        use x::TelemetryDataSourceType as T;
        ParameterProperties {
            data_source: p.data_source.map(|d| match d {
                T::Telemetered => DataSource::Telemetered,
                T::Derived => DataSource::Derived,
                T::Constant => DataSource::Constant,
                T::Local => DataSource::Local,
                T::Ground => DataSource::Ground,
            }),
            read_only: p.read_only.unwrap_or(false),
            persistence: p.persistence.unwrap_or(true),
        }
    }
}

/// An algorithm's AlgorithmText, with the default the XTCE 1.2 and 1.3
/// schemas give its `language` filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AlgorithmText {
    /// Its `language`, as written: `"pseudo"` when left out.
    pub language: String,
    /// Its text content, as written, white space and all.
    pub text: String,
}

/// What an algorithm of an AlgorithmSet says of itself beyond what it
/// computes, with the schemas' defaults filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AlgorithmInfo {
    /// Its `thread`, false when left out; `None` for a MathAlgorithm,
    /// whose type has no such attribute.
    pub thread: Option<bool>,
    /// Its AlgorithmText, if it gives one; `None` too for a
    /// MathAlgorithm, whose type has none.
    pub text: Option<AlgorithmText>,
}

impl AlgorithmInfo {
    /// Makes an algorithm's information from the algorithm as read.
    ///
    /// # Arguments
    ///
    /// * `a` - The algorithm as read.
    ///
    /// # Returns
    ///
    /// The information.
    pub fn from_xtce(a: &x::AlgorithmSetChoice) -> Self {
        match a {
            x::AlgorithmSetChoice::CustomAlgorithm(c) => AlgorithmInfo {
                thread: Some(c.thread.unwrap_or(false)),
                text: c.algorithm_text.as_ref().map(|t| AlgorithmText {
                    language: t
                        .language
                        .clone()
                        .unwrap_or_else(|| "pseudo".into()),
                    text: t.value.clone(),
                }),
            },
            x::AlgorithmSetChoice::MathAlgorithm(_) => AlgorithmInfo {
                thread: None,
                text: None,
            },
        }
    }
}

/// A kind of named item of a mission's documents that may have an
/// AncillaryDataSet, as [`crate::dynxtce::Mission::item`] looks one up.
/// In alphabetical order, as the C bridge numbers them; a new kind is
/// added after the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ItemKind {
    /// An algorithm of an AlgorithmSet: a CustomAlgorithm or a
    /// MathAlgorithm.
    Algorithm,
    /// An argument of a meta-command's own ArgumentList, its path the
    /// meta-command's followed by the argument's name.
    Argument,
    /// An argument type.
    ArgumentType,
    /// A BlockMetaCommand.
    BlockMetaCommand,
    /// A container of a CommandContainerSet.
    CommandContainer,
    /// A SequenceContainer of a ContainerSet.
    Container,
    /// A member of an aggregate type's MemberList, its path the type's
    /// followed by the member's name.
    Member,
    /// A Message of a MessageSet.
    Message,
    /// A meta-command.
    MetaCommand,
    /// A parameter.
    Parameter,
    /// A parameter type.
    ParameterType,
    /// A service of a ServiceSet.
    Service,
    /// A SpaceSystem.
    SpaceSystem,
    /// A stream of a StreamSet.
    Stream,
}

impl ItemKind {
    /// Every kind, in order.
    pub const ALL: [ItemKind; 14] = [
        ItemKind::Algorithm,
        ItemKind::Argument,
        ItemKind::ArgumentType,
        ItemKind::BlockMetaCommand,
        ItemKind::CommandContainer,
        ItemKind::Container,
        ItemKind::Member,
        ItemKind::Message,
        ItemKind::MetaCommand,
        ItemKind::Parameter,
        ItemKind::ParameterType,
        ItemKind::Service,
        ItemKind::SpaceSystem,
        ItemKind::Stream,
    ];

    /// Names the kind as a lookup's error does (see
    /// [`crate::dynxtce::LookupError::WHATS`]).
    ///
    /// # Returns
    ///
    /// The name, such as `parameter type`.
    pub fn what(self) -> &'static str {
        match self {
            ItemKind::Algorithm => "algorithm",
            ItemKind::Argument => "argument",
            ItemKind::ArgumentType => "argument type",
            ItemKind::BlockMetaCommand => "BlockMetaCommand",
            ItemKind::CommandContainer => "command container",
            ItemKind::Container => "container",
            ItemKind::Member => "member",
            ItemKind::Message => "message",
            ItemKind::MetaCommand => "meta-command",
            ItemKind::Parameter => "parameter",
            ItemKind::ParameterType => "parameter type",
            ItemKind::Service => "service",
            ItemKind::SpaceSystem => "SpaceSystem",
            ItemKind::Stream => "stream",
        }
    }
}

/// A string type's characterWidth, as a query reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CharacterWidth {
    /// The width the type gives, in bits: 8, 16 or 32.
    Bits(u32),
    /// The type, and every type it inherits from, gives none, so it
    /// holds every character of Unicode, as the Green Book says of such a
    /// type (660.1-G-2, 4.3.2.4.2.5; incomplete 32).
    Unicode,
}

/// Why a string type's characterWidth can't be given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CharacterWidthError {
    /// The slot's type isn't a string type, the only kind with a
    /// characterWidth.
    NotString,
}

impl CharacterWidthError {
    /// Says what went wrong and how to go on, with the settings it names
    /// marked (see [`crate::setting`]), so that each front end can name
    /// them in its own terms. It is a fixed text, so giving it allocates
    /// nothing.
    ///
    /// # Returns
    ///
    /// The marked text.
    pub fn marked(&self) -> &'static str {
        match self {
            CharacterWidthError::NotString => {
                "the slot's type isn't a string type, so it has no \
                 characterWidth: ask only of a string parameter or \
                 argument, or of a string member or element of one"
            }
        }
    }

    /// Says what went wrong and how to go on, naming settings in a front
    /// end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The message.
    pub fn render(&self, spelling: Spelling) -> String {
        crate::setting::render(self.marked(), spelling)
    }
}

impl std::fmt::Display for CharacterWidthError {
    /// Writes the message in the library's terms, without allocating.
    ///
    /// # Arguments
    ///
    /// * `f` - Where it goes.
    ///
    /// # Returns
    ///
    /// Whether it could be written.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::setting::write(self.marked(), Spelling::Library, f)
    }
}

impl std::error::Error for CharacterWidthError {}

/// The engineering type of a parameter or argument, with its encoding.
#[derive(Debug, Clone)]
pub struct VType {
    /// Its qualified name.
    pub key: String,
    /// Its name.
    pub name: String,
    /// `int`, `float`, `enum`, `bool`, `string`, `binary`, `array` or
    /// `aggregate`.
    pub kind: String,
    /// Its encoding.
    pub enc: Encoding,
    /// Its calibrator.
    pub calibrator: Option<Calibrator>,
    /// An enumeration's labels.
    pub labels: Vec<EnumLabel>,
    /// A boolean's string for true.
    pub one_string: String,
    /// A boolean's string for false.
    pub zero_string: String,
    /// The generated type name of an enumeration or aggregate, or the
    /// name of the constant holding an integer or float type's
    /// NumberFormat, which the mission gives once it knows which types the
    /// code uses.
    pub ident: std::sync::OnceLock<String>,
    /// More for its generated documentation.
    pub doc: String,
    /// An integer's smallest and largest valid values.
    pub valid_range: Option<(i64, i64)>,
    /// A calibrated integer's own size and signedness.
    pub eng: Option<(i64, bool)>,
    /// Its alarms.
    pub alarm: Option<Alarm>,
    /// The bands its value must lie in when it is encoded.
    pub valid: Vec<Band>,
    /// The bands a calibrated type's raw value must lie in, under
    /// `--resolve-open valid-range-domain:raw`, where its ValidRange
    /// applies to the raw value instead (`valid` is then empty); checked
    /// where `valid` would be, on the raw value decoded, and on the raw
    /// value encoded, rounded as its encoding rounds it.
    pub valid_raw: Vec<Band>,
    /// The aggregate type a bound copy copies.
    pub origin: Option<Arc<VType>>,
    /// The type's initialValue.
    pub initial: Option<Lit>,
    /// A string's least and most characters (Unicode code points), from
    /// its SizeRangeInCharacters under `--resolve-open
    /// size-range:characters`; `i64::MAX` where it gives no most.
    pub chars: Option<(i64, i64)>,
    /// The automaton a string's value must match, from its
    /// restrictionPattern under `--resolve-open restriction-pattern:whole`
    /// or `restriction-pattern:search`.
    pub pattern: Option<Arc<Dfa>>,
    /// Whether it is an absolute time, whose value is seconds since its
    /// reference time. Not in the dump: `doc` already says so.
    pub absolute_time: bool,
    /// Whether it is a relative time, whose value is seconds. Not in the
    /// dump: `doc` already says so.
    pub relative_time: bool,
    /// Whether it is a boolean whose engineering value is the text of
    /// its `one_string` or `zero_string`, as `--resolve-open
    /// boolean-value:string` asks (ambiguous 22), rather than true or
    /// false. Not in the dump: the mission's resolutions say so.
    pub bool_text: bool,
    /// Whether it is a boolean held in an integer of more than one bit
    /// whose raw values other than 0 and 1 the run-time codec keeps, as
    /// `--resolve-open unlisted-enum:accept` asks (undefined 13): such a
    /// value is that integer, decoded and encoded unchanged. Not in the
    /// dump: the mission's resolutions say so.
    pub bool_raw: bool,
    /// Whether encoding refuses to take its engineering value back
    /// through the calibrator the document gives it, as `--resolve-open
    /// calibrator-inverse:reject` asks of a telemetry type's (undefined
    /// 158): packing such a value from its engineering value fails with
    /// NotInvertible, and its raw value must be set instead. A time's
    /// scale and offset, which aren't a calibrator, are still inverted.
    /// Not in the dump: the mission's resolutions say so.
    pub refuse_inverse: bool,
    /// Whether it is a float whose value is held at single precision, as
    /// `--resolve-open float-type-size:type-size` reads a sizeInBits of
    /// 32, written or left to its default (ambiguous 25): a value decoded
    /// or encoded is rounded to the nearest 32-bit IEEE 754 value, and a
    /// finite one beyond that format's range is refused as out of range.
    /// Not in the dump: the mission's resolutions say so.
    pub single: bool,
    /// How an integer or float type's value is shown as text: its
    /// ToString's NumberFormat, with the readings in force; `None`
    /// for a type without one. Not in the dump: it changes no bit of a
    /// packet.
    pub format: Option<NumberFormat>,
    /// The Units of its UnitSet, in document order, as inherited from
    /// its base type, with the schema's defaults for the attributes left
    /// out; empty for a type without a UnitSet, and for the kinds whose
    /// XTCE type has none (times, arrays and aggregates). Not in the
    /// dump: it changes no bit of a packet.
    pub units: Vec<Unit>,
    /// An integer type's own `sizeInBits`, as inherited from its base
    /// type: 32, the schema's default, when left out. It is the type's
    /// size, not its encoding's, which may differ. `None` for the
    /// other kinds. Not in the dump: it changes no bit of a packet.
    pub size_in_bits: Option<i64>,
    /// A string type's `characterWidth`, in bits, as inherited from its
    /// base type: `Some(None)` where it gives none (which a query reports
    /// as all of Unicode, as the Green Book says; incomplete 32), `None`
    /// for the other kinds. Not in the dump: it changes no bit of a
    /// packet.
    pub character_width: Option<Option<u32>>,
}
value_record!(
    VType,
    "VType",
    [
        key,
        name,
        kind,
        enc,
        calibrator,
        labels,
        one_string,
        zero_string,
        ident,
        doc,
        valid_range,
        eng,
        alarm,
        valid,
        valid_raw,
        origin,
        initial,
        chars,
        pattern
    ]
);

impl VType {
    /// Makes a type with nothing but its names, kind and encoding.
    ///
    /// # Arguments
    ///
    /// * `key`  - Its qualified name.
    /// * `name` - Its name.
    /// * `kind` - Its kind.
    /// * `enc`  - Its encoding.
    ///
    /// # Returns
    ///
    /// The type, with every other field defaulted as the Python's are.
    pub fn new(key: &str, name: &str, kind: &str, enc: Encoding) -> Self {
        VType {
            key: key.into(),
            name: name.into(),
            kind: kind.into(),
            enc,
            calibrator: None,
            labels: Vec::new(),
            one_string: "True".into(),
            zero_string: "False".into(),
            ident: std::sync::OnceLock::new(),
            doc: String::new(),
            valid_range: None,
            eng: None,
            alarm: None,
            valid: Vec::new(),
            valid_raw: Vec::new(),
            origin: None,
            initial: None,
            chars: None,
            pattern: None,
            absolute_time: false,
            relative_time: false,
            bool_text: false,
            bool_raw: false,
            refuse_inverse: false,
            single: false,
            format: None,
            units: Vec::new(),
            size_in_bits: None,
            character_width: None,
        }
    }

    /// Gives the bits of the generated field.
    ///
    /// # Returns
    ///
    /// 8, 16, 32, 64 or 128, or the whole bytes of a wider value.
    pub fn width(&self) -> i64 {
        let bits = self.width_bits();
        [8, 16, 32, 64, 128]
            .into_iter()
            .find(|w| bits <= *w)
            .unwrap_or((bits + 7) / 8 * 8)
    }

    /// Gives the size in bits of an integer's own values: a calibrated
    /// integer's or one held as text's own size, or else its encoding's.
    ///
    /// # Returns
    ///
    /// The bits.
    pub fn width_bits(&self) -> i64 {
        match self.eng {
            Some((b, _)) => b,
            None => self.enc.bits(),
        }
    }

    /// Says whether the value is held as an integer of more than 64 bits.
    ///
    /// # Returns
    ///
    /// True for such an integer, or an enumeration on such an encoding.
    pub fn wide(&self) -> bool {
        if self.kind == "enum" {
            return matches!(&self.enc, Encoding::Int(e) if e.bits > 64);
        }
        self.kind == "int" && self.width() > 64
    }

    /// Says whether the value is signed.
    ///
    /// # Returns
    ///
    /// A calibrated integer's own signedness, or its encoding's.
    pub fn signed(&self) -> bool {
        if let Some((_, s)) = self.eng {
            return s;
        }
        matches!(&self.enc, Encoding::Int(e) if e.signed())
    }

    /// Gives the size or count another value gives this type.
    ///
    /// # Returns
    ///
    /// An array's DynSize count, or the encoding's; `None` if neither.
    pub fn dyn_size(&self) -> Option<&DynSize> {
        match &self.enc {
            Encoding::Array(a) => match &a.count {
                Count::Dyn(d) => Some(d),
                Count::Int(_) => None,
            },
            e => e.dyn_size(),
        }
    }

    /// Gives the element type of an array.
    ///
    /// # Returns
    ///
    /// The elements' type, or for any other type the type itself.
    pub fn elem(&self) -> &VType {
        match &self.enc {
            Encoding::Array(a) => &a.elem,
            _ => self,
        }
    }

    /// Makes the type of the value's raw value, the one a comparison with
    /// `useCalibratedValue` false reads: what its integer or float
    /// encoding holds, before any calibrator, with nothing else of the
    /// type (labels, ranges, alarms).
    ///
    /// # Returns
    ///
    /// An `int` type with the integer encoding, of any size, or a `float`
    /// type with the float encoding; for data a transform algorithm
    /// decodes, a `binary` type of the bytes on the wire, which the
    /// BinaryDataEncoding holds (its encoding the transform's, with no
    /// algorithms and room for those bytes); `None` for any other
    /// encoding.
    pub fn raw_type(&self) -> Option<VType> {
        let key = format!("{} (raw)", self.key);
        let (kind, enc) = match &self.enc {
            Encoding::Int(_) => ("int", self.enc.clone()),
            Encoding::Float(_) => ("float", self.enc.clone()),
            Encoding::Xform(e) => (
                "binary",
                Encoding::Xform(XformEnc {
                    decode: None,
                    encode: None,
                    cap: e.raw,
                    time: false,
                    ..e.clone()
                }),
            ),
            _ => return None,
        };
        Some(VType::new(&key, &self.name, kind, enc))
    }
}

// --- alarms -------------------------------------------------------------

/// XTCE's concern levels, least to most; a level is an index into this.
pub const LEVELS: [&str; 6] = [
    "normal", "watch", "warning", "distress", "critical", "severe",
];

/// An alarm range: values inside it (`inside`), or else outside it, raise
/// `level`. A missing bound is infinite.
#[derive(Debug, Clone, PartialEq)]
pub struct Band {
    /// The level, an index into [`LEVELS`].
    pub level: i64,
    /// The lower bound.
    pub lo: Option<Num>,
    /// Whether the lower bound is in the range.
    pub lo_incl: bool,
    /// The upper bound.
    pub hi: Option<Num>,
    /// Whether the upper bound is in the range.
    pub hi_incl: bool,
    /// Whether a value inside raises the level, rather than one outside.
    pub inside: bool,
}
value_record!(Band, "Band", [level, lo, lo_incl, hi, hi_incl, inside]);

/// A deterministic automaton over UTF-8 bytes that tells whether a string
/// matches a pattern.
#[derive(Debug, Clone)]
pub struct Dfa {
    /// The pattern.
    pub pattern: String,
    /// Where each state's transitions start in `trans`, and where the
    /// last's end, as the runtime's [`crate::packet::Dfa`] has them.
    pub starts: Vec<u16>,
    /// The transitions, each (first byte, last byte, next state).
    pub trans: Vec<(u8, u8, u16)>,
    /// Whether each state accepts.
    pub accept: Vec<bool>,
}
value_record!(Dfa, "Dfa", [pattern, starts, trans, accept]);

/// ChangeAlarmRanges: bands on how much the value changed.
#[derive(Debug, Clone)]
pub struct Change {
    /// The bands.
    pub bands: Vec<Band>,
    /// Whether the change is per second.
    pub per_second: bool,
    /// Whether it is a percentage of the earlier sample.
    pub percent: bool,
    /// The samples back the earlier value is.
    pub samples: i64,
    /// Whether the bands are compared with the change's absolute value,
    /// as `--resolve-open change-sign:absolute` reads ChangeAlarmRanges,
    /// rather than with the signed change.
    pub absolute: bool,
    /// Whether a sample with too few samples before it to judge has no
    /// level at all, as `--resolve-open change-too-few:no-level` reads
    /// it, rather than the change ranges raising nothing.
    pub no_level: bool,
    /// Whether each sample's change since the one `samples` before it is
    /// divided by `samples`, as `--resolve-open
    /// change-sample-span:per-sample` reads a spanOfInterestInSamples
    /// above 1, rather than taken whole.
    pub per_sample: bool,
    /// Whether only every `samples`th sample is judged, as
    /// `--resolve-open change-sample-span:decimate` reads a
    /// spanOfInterestInSamples above 1, rather than each sample.
    pub decimate: bool,
    /// Under `decimate`, whether a sample between those judged has no
    /// level at all, as `--resolve-open change-unjudged:no-level` reads
    /// it.
    pub unjudged_none: bool,
    /// Under `decimate`, whether a sample between those judged keeps
    /// the level last reported, as `--resolve-open
    /// change-unjudged:carry-previous` reads it. Neither this nor
    /// `unjudged_none` is `change-unjudged:normal`: the change ranges
    /// raise nothing.
    pub unjudged_carry: bool,
    /// For a percentage, whether an earlier sample of 0 lets the change
    /// ranges raise nothing, as `--resolve-open
    /// percent-change-baseline-zero:no-alarm` reads it.
    pub zero_no_alarm: bool,
    /// For a percentage, whether the change from an earlier sample of 0
    /// is infinite (0 for no change), as `--resolve-open
    /// percent-change-baseline-zero:infinite` reads it. Neither this nor
    /// `zero_no_alarm` is `percent-change-baseline-zero:error`: the
    /// monitor reports `PercentOfZero`.
    pub zero_infinite: bool,
    /// For a percentage, whether the change from a negative earlier
    /// sample is divided by the signed sample, as `--resolve-open
    /// percent-change-baseline-negative:signed` reads it, rather than by
    /// its absolute value (`absolute`).
    pub negative_signed: bool,
}
value_record!(
    Change,
    "Change",
    [
        bands,
        per_second,
        percent,
        samples,
        absolute,
        no_level,
        per_sample,
        decimate,
        unjudged_none,
        unjudged_carry,
        zero_no_alarm,
        zero_infinite,
        negative_signed
    ]
);

impl Change {
    /// Gives the flags C and Python give the runtime's [`ChangeRule`]
    /// for the change.
    ///
    /// [`ChangeRule`]: crate::packet::ChangeRule
    ///
    /// # Returns
    ///
    /// The `CHANGE_*` flags, or'ed.
    pub fn flags(&self) -> u32 {
        use tcsxtce::flat::algorithm as al;
        let mut f = 0;
        if self.per_second {
            f |= al::CHANGE_PER_SECOND;
        }
        if self.percent {
            f |= al::CHANGE_PERCENT;
        }
        if self.per_sample {
            f |= al::CHANGE_PER_SAMPLE;
        }
        if self.decimate {
            f |= al::CHANGE_DECIMATE;
        }
        if self.zero_no_alarm {
            f |= al::CHANGE_ZERO_NO_ALARM;
        }
        if self.zero_infinite {
            f |= al::CHANGE_ZERO_INFINITE;
        }
        if self.negative_signed {
            f |= al::CHANGE_NEGATIVE_SIGNED;
        }
        f
    }

    /// Gives the runtime's rule for working out the change.
    ///
    /// # Returns
    ///
    /// The rule.
    pub fn rule(&self) -> crate::packet::ChangeRule {
        let span = self.samples.max(0) as usize;
        crate::packet::ChangeRule::from_flags(span, self.flags())
    }
}

/// The criteria of an AlarmConditions level.
#[derive(Debug, Clone)]
pub enum AlarmCriteria {
    /// Unbound: the document's.
    Unbound(Box<Elem<x::MatchCriteriaType>>),
    /// Bound to a packet's values.
    Bound(Vec<Term>),
}

impl ToTree for AlarmCriteria {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            AlarmCriteria::Unbound(e) => e.tree(cx),
            AlarmCriteria::Bound(t) => t.tree(cx),
        }
    }
}

/// One alarm definition (a DefaultAlarm, or a ContextAlarm's).
#[derive(Debug, Clone)]
pub struct AlarmDef {
    /// The ranges a value must lie in.
    pub bands: Vec<Band>,
    /// An enumeration's (first value, last value, level) for each label.
    pub labels: Vec<(i64, i64, i64)>,
    /// A string's patterns and their levels. Each automaton is shared by
    /// the copies of the definition, as the Python's are, so that a
    /// generator writes it once.
    pub patterns: Vec<(Arc<Dfa>, i64)>,
    /// The level when no label or pattern matches.
    pub default: i64,
    /// The AlarmConditions: each (level, criteria).
    pub conditions: Vec<(i64, AlarmCriteria)>,
    /// The violations in a row before the alarm is raised.
    pub min_violations: i64,
    /// The conforming samples in a row before it is cleared.
    pub min_conformance: i64,
    /// Its change ranges.
    pub change: Option<Change>,
    /// A CustomAlarm: its hook and its InputAlgorithm, or in a packet's
    /// alarms the inputs bound.
    pub custom: Option<CustomAlarm>,
    /// Whether the definition is disabled (`disabled="true"`): then it
    /// raises nothing, and where it applies it ends the search of the
    /// alarm's contexts and default with no alarm active, as the XTCE
    /// 1.3 schema's annotation of `disabled` says.
    pub disabled: bool,
}

/// A CustomAlarm: its hook, with its InputAlgorithm or, bound to a
/// packet's values, its inputs; written as the Python's pair.
#[derive(Debug, Clone)]
pub enum CustomAlarm {
    /// In a type: the hook and the document's InputAlgorithm.
    Unbound(Shared<Hook>, Box<Elem<x::InputAlgorithmType>>),
    /// In a packet's alarms: the hook and the inputs, as Custom's.
    Bound(Shared<Hook>, Vec<Input>),
}

impl ToTree for CustomAlarm {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            CustomAlarm::Unbound(h, e) => {
                Tree::List(vec![h.tree(cx), e.tree(cx)])
            }
            CustomAlarm::Bound(h, i) => {
                Tree::List(vec![h.tree(cx), i.tree(cx)])
            }
        }
    }
}
impl AlarmDef {
    /// Says whether the definition's level depends on earlier samples.
    ///
    /// # Returns
    ///
    /// Whether it has change ranges, or needs more than one violation or
    /// conforming sample in a row.
    pub fn stateful(&self) -> bool {
        self.change.is_some()
            || self.min_violations > 1
            || self.min_conformance > 1
    }

    /// Tells whether an enumeration's labels give a level.
    ///
    /// # Returns
    ///
    /// Whether it has labels or a default level other than 0.
    pub fn labelled(&self) -> bool {
        !self.labels.is_empty() || self.default != 0
    }

    /// Tells whether a string's patterns give a level.
    ///
    /// # Returns
    ///
    /// Whether it has patterns or a default level other than 0.
    pub fn patterned(&self) -> bool {
        !self.patterns.is_empty() || self.default != 0
    }
}

value_record!(
    AlarmDef,
    "AlarmDef",
    [
        bands,
        labels,
        patterns,
        default,
        conditions,
        min_violations,
        min_conformance,
        change,
        custom,
        disabled
    ]
);

/// One context of a ContextAlarmList: its ContextMatch, unbound, or its
/// criteria, bound.
#[derive(Debug, Clone)]
pub enum AlarmContext {
    /// The document's ContextMatch.
    Unbound(Box<Elem<x::ContextMatchType>>),
    /// Bound to a packet's values.
    Bound(Vec<Term>),
}

impl ToTree for AlarmContext {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            AlarmContext::Unbound(e) => e.tree(cx),
            AlarmContext::Bound(t) => t.tree(cx),
        }
    }
}

/// The alarms of a type.
#[derive(Debug, Clone)]
pub struct Alarm {
    /// The SpaceSystem the type is in.
    pub path: Key,
    /// The definition when no context holds.
    pub default: Option<AlarmDef>,
    /// The contexts, each with its definition.
    pub contexts: Vec<(AlarmContext, AlarmDef)>,
    /// Why it can't be evaluated, if it can't.
    pub note: String,
    /// Bound: the key of its value, as [`Watched::key`] gives it.
    pub key: String,
    /// Whether the type is a parameter type a CommandMetaData defines,
    /// whose alarm on a value set rather than decoded `--resolve-open
    /// command-alarm-check` reads (undefined 153). Not part of the
    /// canonical text.
    pub command: bool,
}
value_record!(Alarm, "Alarm", [path, default, contexts, note, key]);

impl Alarm {
    /// Lists the alarm's definitions.
    ///
    /// # Returns
    ///
    /// Its contexts' definitions, then its default.
    pub fn defs(&self) -> Vec<&AlarmDef> {
        self.contexts
            .iter()
            .map(|c| &c.1)
            .chain(self.default.iter())
            .collect()
    }

    /// Says whether the alarm's level depends on earlier samples.
    ///
    /// # Returns
    ///
    /// Whether any of its definitions' does.
    pub fn stateful(&self) -> bool {
        self.defs().iter().any(|d| d.stateful())
    }

    /// Says whether a sample may have no level, as its change ranges
    /// have too few samples before it to judge it, under
    /// `--resolve-open change-too-few:no-level`, or it falls between the
    /// samples judged, under `change-unjudged:no-level`.
    ///
    /// # Returns
    ///
    /// Whether any of its definitions' change ranges give no level then.
    pub fn waits(&self) -> bool {
        self.defs().iter().any(|d| {
            d.change
                .as_ref()
                .is_some_and(|c| c.no_level || c.unjudged_none)
        })
    }

    /// Says whether a sample may keep the level last reported, as it
    /// falls between the samples its change ranges judge, under
    /// `--resolve-open change-unjudged:carry-previous`.
    ///
    /// # Returns
    ///
    /// Whether any of its definitions' change ranges carry it then.
    pub fn carries(&self) -> bool {
        self.defs()
            .iter()
            .any(|d| d.change.as_ref().is_some_and(|c| c.unjudged_carry))
    }

    /// Says whether any of its definitions has change ranges, whose
    /// change may be a percentage of a sample of 0, which can't be judged
    /// under `--resolve-open percent-change-baseline-zero:error`.
    ///
    /// # Returns
    ///
    /// Whether any has.
    pub fn changes(&self) -> bool {
        self.defs().iter().any(|d| d.change.is_some())
    }

    /// Gives the samples of the value that its change ranges look back at.
    ///
    /// # Returns
    ///
    /// The most samples any of its change ranges needs, or 0.
    pub fn history(&self) -> i64 {
        self.defs()
            .iter()
            .filter_map(|d| d.change.as_ref().map(|c| c.samples))
            .max()
            .unwrap_or(0)
    }
}

/// The most indices an alarm's entry has, one for each dimension of the
/// arrays its value is in: values in arrays nested deeper have their
/// alarms refused as unsupported.
pub const MAX_ALARM_RANK: usize = 8;

/// A step from a field's value toward a value inside it that has an
/// alarm.
#[derive(Debug, Clone, PartialEq)]
pub enum SiteStep {
    /// Into the member at this place among the aggregate's members.
    Member(i64),
    /// Into each element of the array, its dimensions each giving an
    /// index.
    Elements,
}

impl ToTree for SiteStep {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            SiteStep::Member(i) => i.tree(cx),
            SiteStep::Elements => "[]".to_string().tree(cx),
        }
    }
}

/// A value of a packet with an alarm: a field, or a member or element
/// of one. Its entries are named by a fixed pattern with `[]` where each
/// index goes, which XTCE names can't hold.
#[derive(Debug, Clone)]
pub struct AlarmSite {
    /// The name its generated methods are made from, unique in the
    /// packet.
    pub name: String,
    /// The field it is in.
    pub local: Shared<Local>,
    /// The steps from the field's value to it.
    pub steps: Vec<SiteStep>,
    /// Its name in generated code, from field and member names: `grid[][]`,
    /// `attitude.roll`.
    pub pattern: String,
    /// Its name from XTCE names, as the run-time codec gives it:
    /// `Grid[][]`, `Attitude.Roll`.
    pub xtce: String,
    /// The number of indices, one for each dimension of the arrays it is
    /// in.
    pub rank: i64,
    /// The most entries it gives: the product of the largest counts of
    /// the arrays it is in, or 1.
    pub room: i64,
    /// Its alarm, bound to the packet's values.
    pub alarm: Alarm,
    /// Whether a value whose ValidityCondition doesn't hold has no level
    /// and isn't counted or recorded by the monitor, as under
    /// `--resolve-open validity-effect:no-alarm`; under
    /// `validity-effect:mark-only` its level is given as for any value.
    pub mute_invalid: bool,
}
value_record!(
    AlarmSite,
    "AlarmSite",
    [
        name,
        local,
        steps,
        pattern,
        xtce,
        rank,
        room,
        alarm,
        mute_invalid
    ]
);

impl AlarmSite {
    /// Finds every raw value its alarm's context and alarm conditions
    /// compare.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    /// * `out`  - Given each value with the member and element steps into
    ///            it whose raw value is compared, but for those it holds
    ///            already.
    pub fn raw_paths(
        &self,
        recs: &Records,
        out: &mut Vec<(Shared<Local>, Vec<PathStep>)>,
    ) {
        let a = &self.alarm;
        for (c, _) in &a.contexts {
            if let AlarmContext::Bound(ts) = c {
                for t in ts {
                    t.raw_paths(recs, out);
                }
            }
        }
        for d in a.defs() {
            for (_, c) in &d.conditions {
                if let AlarmCriteria::Bound(ts) = c {
                    for t in ts {
                        t.raw_paths(recs, out);
                    }
                }
            }
            if let Some(CustomAlarm::Bound(_, inputs)) = &d.custom {
                input_raw_paths(inputs, out);
            }
        }
    }

    /// Says whether the value is in an array, so gives an entry for each
    /// element decoded rather than exactly one.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn in_array(&self) -> bool {
        self.steps.contains(&SiteStep::Elements)
    }
}

/// A value whose alarm depends on earlier samples, whose state an alarm
/// monitor keeps.
#[derive(Debug, Clone)]
pub struct Watched {
    /// Its key: its parameter's qualified name, then the XTCE names and
    /// `[]` of the steps into it, as `/Demo/Recs[].Temp`.
    pub key: String,
    /// Its field name in the generated monitor.
    pub ident: String,
    /// The samples of history its change ranges look back at.
    pub history: i64,
    /// The elements it keeps a state for, or 0 for a value in no array,
    /// which keeps one.
    pub elements: i64,
}
value_record!(Watched, "Watched", [key, ident, history, elements]);

// --- what packets hold --------------------------------------------------

/// A CustomAlgorithm that the application supplies as a function.
#[derive(Debug, Clone)]
pub struct Hook {
    /// What it computes, such as `checksum` or `binary_from`.
    pub kind: String,
    /// The algorithm's qualified name.
    pub name: String,
    /// Its name in the generated code.
    pub ident: String,
    /// How many values it gives.
    pub outputs: i64,
    /// What it is given, in its InputSet's order: empty for an algorithm
    /// without one. A criterion's, a CustomAlgorithm's and a
    /// CustomAlarm's function is always given its inputs; a checksum's or
    /// a transform's is given them only when there are some, so that
    /// one without keeps the signature it had before inputs were passed.
    pub inputs: Vec<HookInput>,
}
shared_record!(Hook, "Hook", [kind, name, ident, outputs, inputs]);

/// One input of a custom algorithm, as every use of it has it: what the
/// field of the inputs given its function is.
#[derive(Debug, Clone, Default)]
pub struct HookInput {
    /// Its name: the `inputName`, else the name of the parameter or
    /// argument it reads, else the Constant's `constantName`.
    pub name: String,
    /// Its field name in the generated code, from `name`.
    pub ident: String,
    /// The type of the value it reads (the raw value's, for a kept raw
    /// value); `None` for a Constant, which is text.
    pub vtype: Option<Arc<VType>>,
    /// How it reads a raw value, if it does: as text for a boolean held
    /// as text, as bytes for a string held as binary data.
    pub raw: Option<RawInput>,
    /// Whether some use of it may find the value absent, as one with an
    /// IncludeCondition is.
    pub optional: bool,
}
value_record!(HookInput, "HookInput", [name, ident, vtype, raw, optional]);

/// One value read from or written to a packet (a parameter or argument).
#[derive(Debug, Clone)]
pub struct Local {
    /// Its number, unique in the mission.
    pub id: i64,
    /// Its XTCE name.
    pub name: String,
    /// The qualified name of the parameter or argument.
    pub key: String,
    /// Its type.
    pub vtype: Option<Arc<VType>>,
    /// Whether it is inside an IncludeCondition.
    pub optional: bool,
    /// Whether it holds a checksum.
    pub checksum: bool,
    /// Whether, though it holds a checksum, encoding writes the value the
    /// program gives rather than computing it, under `--resolve-open
    /// check-encode:caller-value` (undefined 93): the generated struct
    /// then has a field for it. Decoding verifies the checksum either way.
    /// Not part of the model the parsers compare: `checksum` and the
    /// readings in force give it.
    pub caller_value: bool,
    /// The value it starts with (the parameter's or argument's
    /// initialValue, else its type's).
    pub initial: Option<Lit>,
    /// What fitting, as the document is compiled, fills `initial` out
    /// with where another value gives its count and `initial` holds
    /// fewer elements. Not part of the model the parsers compare:
    /// `initial` holds the value fitted.
    pub fill: InitialFill,
    /// For a value of a container a meta-command's container includes,
    /// the includes that copy it there, outermost first: each included
    /// container's name and its place among that container's inclusions
    /// in the entry list holding it. Not part of the model the parsers
    /// compare: only the run-time codec's slot names use it.
    pub copy: Vec<(String, i64)>,
    /// The type of its raw value, which decoding and encoding keep beside
    /// the value itself because a comparison with `useCalibratedValue`
    /// false reads it (see [`VType::raw_type`]); `None` when nothing
    /// does.
    pub raw: Option<Arc<VType>>,
    /// For an aggregate or array, the members and elements whose raw
    /// values decoding and encoding keep, each by its path into the value
    /// and with the type of its raw value, because a comparison with
    /// `useCalibratedValue` false reads it; at most [`RAW_MEMBERS`].
    pub raw_members: Vec<(Vec<PathStep>, Arc<VType>)>,
    /// For an ArrayArgumentRefEntry whose DimensionList gives part of its
    /// argument, both of a fixed size: the whole argument, which the
    /// generated command's field holds while the packet holds only the
    /// part `vtype` gives. `None` for every other value, whose field
    /// holds what the packet holds. Not part of the model the parsers
    /// compare: only the generators use it.
    pub whole: Option<Arc<WholeArgument>>,
    /// Whether it is a field whose parameter's ValidityCondition, when it
    /// doesn't hold, makes the field absent to the algorithms and the
    /// conditions evaluated after decoding (and, under `withhold-
    /// calibration`, to context calibrators' matches), as `--resolve-open
    /// validity-effect:withhold` and `withhold-calibration` read it. Not
    /// part of the canonical text.
    pub withheld: bool,
    /// Whether it is an argument whose generated field starts with zero,
    /// or empty, in every part the document gives no starting value, an
    /// array of a fixed size full of such elements, so that encoding sends
    /// zero where the program sets nothing, as `--resolve-open
    /// argument-no-value:zero` reads undefined 37. Not part of the
    /// canonical text: the readings in force give it.
    pub zero_fill: bool,
    /// For the value of a parameter whose ParameterProperties give
    /// dataSource `constant`, under `--resolve-open
    /// constant-changed:runtime-error` (undefined 176): the checks
    /// decoding makes that the packet's value is its current value, its
    /// initialValue, each comparing the text every runtime's describe
    /// writes of the value, or of a member the initialValue gives, with
    /// the text of the initialValue's, failing with Changed where they
    /// differ. Empty for every other value, and for a constant
    /// `--resolve-open constant-no-initial:unchecked` leaves unchecked.
    /// Not part of the model the parsers compare: the readings in force
    /// give it.
    pub constant: Vec<ConstantCheck>,
    /// For a value that a condition reads from the current value table
    /// (CVT) rather than from its packet -- a parameter that no entry of
    /// the packet holds before the condition, which the Green Book reads
    /// as the parameter's last recorded value (undefined 168) -- where it
    /// is in the parameter and what a comparison of it gives while the
    /// table has no value of it. `None` for every other value, which a
    /// packet decodes or a program gives. Only a mission read for the
    /// run-time codec has such values ([`TableRead`]). Not part of the
    /// model the parsers compare.
    pub table: Option<TableRef>,
}

/// How a condition reads a value from the current value table (see
/// [`Local::table`]).
#[derive(Debug, Clone, PartialEq)]
pub struct TableRef {
    /// The path from the parameter to the scalar read, empty for the
    /// parameter itself.
    pub path: Vec<PathStep>,
    /// What a comparison of the value gives while the table has none.
    pub unset: Unset,
    /// How many values before the latest it reads: 0 for the latest, the
    /// table's entry, or more for an earlier one, from the slot's ring of
    /// earlier values (a negative `instance`).
    pub back: u32,
    /// Whether a value its ValidityCondition found invalid reads as no
    /// value, which `unset` decides: under `--resolve-open
    /// validity-effect:withhold` or `withhold-calibration` with
    /// `withheld-across-packets:no-value` (undefined 119;
    /// `docs/cvt-design.rst`, O3).
    pub withheld: bool,
    /// Whether the condition reads the value's raw value, one kept apart
    /// from the value (useCalibratedValue false), so that a value with no
    /// raw value, one no packet gave, reads as no value, which `unset`
    /// decides: `--resolve-open raw-of-unencoded:no-value` (incomplete
    /// 35; `docs/cvt-design.rst`, O5).
    pub raw: bool,
    /// Whether the condition is an alarm's or a ValidityCondition judged
    /// with its own packet's values alone, under `--resolve-open
    /// alarm-reevaluation:same-packet` (incomplete 17), the parameter
    /// coming in a packet without the value judged: the table is never
    /// read, the value is always absent, and `unset` decides. Such a
    /// value is no [`TableRead`].
    pub own_packet: bool,
}

/// What a comparison of a value read from the current value table gives
/// while the table has no value of it (undefined 129), as the
/// `--resolve-open` point of the condition's context reads it:
/// `no-value-yet-decode`, `no-value-yet-context` or
/// `no-value-yet-validity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unset {
    /// The value is absent, as a value its packet left out is: the
    /// condition that reads it is not evaluated (`not-evaluated`). Also
    /// for a value the table always has, one with an initialValue.
    Absent,
    /// The comparison doesn't hold (`false`).
    False,
    /// The comparison holds (`true`).
    True,
    /// The packet fails, naming the parameter (`packet-error`).
    Error,
}

/// A check decoding makes of a parameter whose ParameterProperties give
/// dataSource `constant` (undefined 176): that the packet's value, or a
/// member of it, is what the parameter's current value, its
/// initialValue, gives it. An aggregate initialValue that gives only
/// some members is checked member by member, each it gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantCheck {
    /// The path from the value to the part checked, each step a member's
    /// place in its aggregate's MemberList; empty for the whole value.
    pub members: Vec<usize>,
    /// What an error names: the parameter's name, then each member's
    /// name on the path after a `.`, such as `KA.Hi`.
    pub name: String,
    /// The canonical text the part must have: what every runtime's
    /// describe writes of the initialValue's part, a float rounded to
    /// what its encoding holds.
    pub expected: String,
}

impl ConstantCheck {
    /// Gives the type of the part a check compares.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type of the whole value.
    ///
    /// # Returns
    ///
    /// The type of the member the path leads to, or `vt` for an empty
    /// path.
    ///
    /// # Panics
    ///
    /// If the path leads through something other than an aggregate's
    /// members, which the compiler never makes.
    pub fn part_type<'a>(&self, vt: &'a VType) -> &'a VType {
        self.members.iter().fold(vt, |t, &j| match &t.enc {
            Encoding::Aggregate(e) => &e.members[j].vtype,
            _ => panic!("a constant's member path through a non-aggregate"),
        })
    }

    /// Gives the identifiers of the members on the path, as the
    /// generated code names the fields that hold them.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type of the whole value.
    ///
    /// # Returns
    ///
    /// Each member's identifier, outermost first.
    ///
    /// # Panics
    ///
    /// As [`ConstantCheck::part_type`].
    pub fn idents<'a>(&self, vt: &'a VType) -> Vec<&'a str> {
        let mut t = vt;
        let mut out = Vec::new();
        for &j in &self.members {
            let Encoding::Aggregate(e) = &t.enc else {
                panic!("a constant's member path through a non-aggregate")
            };
            out.push(e.members[j].ident.as_str());
            t = &e.members[j].vtype;
        }
        out
    }
}
shared_record!(
    Local,
    "Local",
    [
        id,
        name,
        key,
        vtype,
        optional,
        checksum,
        initial,
        raw,
        raw_members
    ]
);

/// The whole argument that a generated command's field holds where the
/// command's packet holds only part of it, by an ArrayArgumentRefEntry
/// with a DimensionList: the program gives the argument whole, as it
/// gives any argument, and encoding gathers the part from it, decoding
/// scatters the part back into it.
#[derive(Debug, Clone)]
pub struct WholeArgument {
    /// The argument's own type: an array of a fixed size.
    pub vtype: Arc<VType>,
    /// The value the argument starts with: its initialValue, else its
    /// type's; decoding gives the elements the packet doesn't hold this
    /// value's.
    pub initial: Option<Lit>,
    /// For each element of the part, in the order the packet holds them,
    /// its place among the whole argument's elements, both counted from
    /// 0 in the order the elements are laid out.
    pub at: Vec<usize>,
}

impl WholeArgument {
    /// Gives how many elements the whole argument has.
    ///
    /// # Returns
    ///
    /// The count.
    ///
    /// # Panics
    ///
    /// If its type isn't an array, which [`WholeArgument::vtype`] always
    /// is.
    pub fn count(&self) -> i64 {
        match &self.vtype.enc {
            Encoding::Array(a) => a.max_count(),
            _ => panic!("a whole argument that isn't an array"),
        }
    }
}

/// The most members and elements of one value whose raw values are kept.
pub const RAW_MEMBERS: usize = 64;

/// What fitting fills a value's initial value out with where another
/// value gives its count and the initial value holds fewer elements.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum InitialFill {
    /// Its element type's initialValue, as `--resolve-open
    /// initial-array-count:current` says.
    #[default]
    Element,
    /// The value each copy of a repeated value starts with, under
    /// `--resolve-open repeat-initial:each`.
    Copy(Lit),
    /// Nothing: the value holds part of an array, under `--resolve-open
    /// subset-initial:indices`, and its initial value holds every
    /// element from the part's first index to the array's end; a count
    /// beyond them is refused.
    Within,
}

/// A literal value of the document, as the Python holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum Lit {
    /// An int.
    Int(Int),
    /// A float.
    Float(f64),
    /// A boolean.
    Bool(bool),
    /// A string.
    Str(String),
    /// Bytes.
    Bytes(Vec<u8>),
    /// An array's elements, one for each, the last index fastest, as
    /// XTCE lays arrays out: an initialValue XTCE gives in JSON.
    Array(Vec<Lit>),
    /// An aggregate's members, one for each of its type's, in order;
    /// `None` for one that starts with no value: an initialValue XTCE
    /// gives in JSON.
    Aggregate(Vec<Option<Lit>>),
}

impl ToTree for Lit {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Lit::Int(i) => i.tree(cx),
            Lit::Float(x) => x.tree(cx),
            Lit::Bool(b) => b.tree(cx),
            Lit::Str(s) => s.tree(cx),
            Lit::Bytes(b) => b.tree(cx),
            Lit::Array(v) => v.tree(cx),
            Lit::Aggregate(v) => v.tree(cx),
        }
    }
}

/// `local <op> value`, or a comparison of two values of the packet.
#[derive(Debug)]
pub struct Criterion {
    /// The value compared.
    pub local: Shared<Local>,
    /// The comparison operator.
    pub op: String,
    /// The engineering value it is compared with, `None` for a
    /// comparison of two values.
    pub value: Option<Lit>,
    /// As written in the document, for error messages.
    pub text: String,
    /// The path into `local`.
    pub path: Vec<PathStep>,
    /// The type there.
    pub target: Option<Arc<VType>>,
    /// The other value, for a comparison of two.
    pub other: Option<Shared<Local>>,
    /// The path into it.
    pub other_path: Vec<PathStep>,
    /// The type there.
    pub other_target: Option<Arc<VType>>,
    /// Whether it compares the raw value `local` keeps (its `raw`), not
    /// the value it holds; `target` is then the raw value's type.
    pub raw: bool,
    /// Whether it compares the raw value `other` keeps; `other_target` is
    /// then the raw value's type.
    pub other_raw: bool,
    /// The earlier values of `local`'s parameter or argument that the
    /// reference reads in its place, in order, where `local` is absent
    /// from the packet: `local` is one the packet may leave out (an
    /// entry with an IncludeCondition, or a parameter an
    /// IndirectParameterRefEntry can choose), and the reference names
    /// the value decoded last, or first, of those the packet holds
    /// (XTCE 1.3 schema, ParameterInstanceRefType, instance 0 being the
    /// current value; Element Description 5.3.4). The comparison reads
    /// the first of `local` and these that the packet holds; where it
    /// holds none, it compares the last as absent. Empty where `local`
    /// is always the value read.
    pub fallback: Vec<Shared<Local>>,
    /// The same for `other`.
    pub other_fallback: Vec<Shared<Local>>,
    /// The values among the fallbacks of either side that are read at
    /// another path than their side's `path` or `other_path`, each with
    /// its own: a repeated entry's copies of a parameter, of which a
    /// comparison reads the one copy that instance 0 names, as
    /// `--resolve-open instance-zero` places it (contradictory 28), where
    /// another of the side's values is the parameter laid out once. Empty
    /// where every value of a side is read at its side's path. Not part of
    /// the canonical text.
    pub copy_paths: Vec<(Shared<Local>, Vec<PathStep>)>,
}
shared_record!(
    Criterion,
    "Criterion",
    [
        local,
        op,
        value,
        text,
        path,
        target,
        other,
        other_path,
        other_target,
        raw,
        other_raw,
        fallback,
        other_fallback
    ]
);

impl Criterion {
    /// Gives the values a side of the criterion may read, in the order
    /// they are tried: the value itself, then its fallbacks.
    ///
    /// # Arguments
    ///
    /// * `other` - Whether the side is the other value's, rather than
    ///             `local`'s.
    ///
    /// # Returns
    ///
    /// The values; none for the other side of a comparison with a
    /// constant.
    pub fn tried(
        &self,
        other: bool,
    ) -> impl Iterator<Item = Shared<Local>> + '_ {
        let (first, rest) = if other {
            (self.other, &self.other_fallback)
        } else {
            (Some(self.local), &self.fallback)
        };
        first.into_iter().chain(rest.iter().copied())
    }

    /// Gives the path into one of the values a side of the criterion may
    /// read: its own, where [`Criterion::copy_paths`] gives one, else the
    /// side's.
    ///
    /// # Arguments
    ///
    /// * `l`     - The value, one of those [`Criterion::tried`] gives.
    /// * `other` - Whether it is the other value's side.
    ///
    /// # Returns
    ///
    /// The path.
    pub fn path_of(&self, l: Shared<Local>, other: bool) -> &[PathStep] {
        if let Some((_, p)) = self.copy_paths.iter().find(|(c, _)| c.same(&l)) {
            return p;
        }
        if other {
            &self.other_path
        } else {
            &self.path
        }
    }

    /// Says whether which value the criterion reads depends on what the
    /// packet holds, as its fallbacks make it.
    ///
    /// # Returns
    ///
    /// True if either side has fallbacks.
    pub fn picks(&self) -> bool {
        !self.fallback.is_empty() || !self.other_fallback.is_empty()
    }

    /// Makes the criterion that compares particular values of its sides,
    /// with no fallbacks: the one that reads them once the packet says
    /// which it holds.
    ///
    /// # Arguments
    ///
    /// * `local` - The value of its first side.
    /// * `other` - The value of its other side, for a comparison of two.
    ///
    /// # Returns
    ///
    /// The criterion.
    pub fn reading(
        &self,
        local: Shared<Local>,
        other: Option<Shared<Local>>,
    ) -> Criterion {
        Criterion {
            local,
            op: self.op.clone(),
            value: self.value.clone(),
            text: self.text.clone(),
            path: self.path_of(local, false).to_vec(),
            target: self.target.clone(),
            other,
            other_path: other
                .map_or(&self.other_path[..], |o| self.path_of(o, true))
                .to_vec(),
            other_target: self.other_target.clone(),
            raw: self.raw,
            other_raw: self.other_raw,
            fallback: Vec::new(),
            other_fallback: Vec::new(),
            copy_paths: Vec::new(),
        }
    }
}

/// Holds when every term does (ANDedConditions).
#[derive(Debug)]
pub struct AllOf {
    /// The terms.
    pub terms: Vec<Term>,
    /// As written, for messages.
    pub text: String,
}
shared_record!(AllOf, "AllOf", [terms, text]);

/// Holds when any term does (ORedConditions).
#[derive(Debug)]
pub struct AnyOf {
    /// The terms.
    pub terms: Vec<Term>,
    /// As written, for messages.
    pub text: String,
}
shared_record!(AnyOf, "AnyOf", [terms, text]);

/// How an input of a custom algorithm with `useCalibratedValue` false
/// reads a value whose raw value isn't the value itself, as a comparison
/// does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawInput {
    /// The raw value decoding and encoding keep beside the value (the
    /// Local's `raw`, or its `raw_members` entry for the path): of a
    /// calibrated integer or float, a float on an integer encoding, or a
    /// boolean on one.
    Kept,
    /// A boolean held as text: its `oneStringValue` when true and its
    /// `zeroStringValue` when false.
    Text,
    /// A string held as binary data: its UTF-8 bytes.
    Bytes,
}

impl ToTree for RawInput {
    fn tree(&self, _: &mut Cx<'_>) -> Tree {
        Tree::Str(
            match self {
                RawInput::Kept => "kept",
                RawInput::Text => "text",
                RawInput::Bytes => "bytes",
            }
            .into(),
        )
    }
}

/// One input of a custom algorithm, as one use of it binds it.
#[derive(Debug, Clone)]
pub enum Input {
    /// `("value", local, path, vtype, raw)`: a value of the packet, the
    /// path to the member or element read, its type (the raw value's,
    /// for a kept raw value), and how its raw value is read, if it is.
    Value(Shared<Local>, Vec<PathStep>, Arc<VType>, Option<RawInput>),
    /// `("const", text)`: a Constant's value, as text, as written.
    Const(String),
}

impl ToTree for Input {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Input::Value(l, p, t, raw) => Tree::List(vec![
                Tree::Str("value".into()),
                l.tree(cx),
                p.tree(cx),
                t.tree(cx),
                raw.tree(cx),
            ]),
            Input::Const(x) => {
                Tree::List(vec![Tree::Str("const".into()), x.tree(cx)])
            }
        }
    }
}

/// A CustomAlgorithm criterion: it holds when its hook says so.
#[derive(Debug)]
pub struct Custom {
    /// The hook.
    pub hook: Shared<Hook>,
    /// Its inputs.
    pub inputs: Vec<Input>,
    /// As written, for messages.
    pub text: String,
}
shared_record!(Custom, "Custom", [hook, inputs, text]);

/// A criterion, or a tree of them.
#[derive(Debug, Clone)]
pub enum Term {
    /// A comparison.
    Criterion(Shared<Criterion>),
    /// A custom algorithm's.
    Custom(Shared<Custom>),
    /// All of some terms.
    AllOf(Shared<AllOf>),
    /// Any of some terms.
    AnyOf(Shared<AnyOf>),
}

impl ToTree for Term {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Term::Criterion(t) => t.tree(cx),
            Term::Custom(t) => t.tree(cx),
            Term::AllOf(t) => t.tree(cx),
            Term::AnyOf(t) => t.tree(cx),
        }
    }
}

/// A field's ValidityCondition: (field name, the field's value, the
/// condition's criteria, bound to the packet's values).
pub type Validity = (String, Shared<Local>, Vec<Term>);

// --- containers ---------------------------------------------------------

/// The bits of an entry located from an end whose size values decoded
/// before it give: `count` pieces of `each` bits, `gap` bits between each
/// two.
#[derive(Debug, Clone)]
pub struct Span {
    /// How many pieces.
    pub count: Count,
    /// The bits of each.
    pub each: i64,
    /// The bits between each two.
    pub gap: Count,
    /// Whether its bits are rounded up to whole bytes: binary data whose
    /// size another value gives in bits, under `--resolve-open
    /// binary-span:whole-bytes` (incomplete 6), which occupies the rest of
    /// its last byte too.
    pub whole: bool,
}
value_record!(Span, "Span", [count, each, gap, whole]);

impl Span {
    /// Gives the DynSizes the span uses.
    ///
    /// # Returns
    ///
    /// Its count's and its gap's, where they are DynSizes.
    pub fn dyns(&self) -> Vec<&DynSize> {
        [&self.count, &self.gap]
            .into_iter()
            .filter_map(|c| match c {
                Count::Dyn(d) => Some(&**d),
                Count::Int(_) => None,
            })
            .collect()
    }
}

/// Move the bit position before the next entry.
#[derive(Debug, Clone)]
pub struct Seek {
    /// The Mark it moves from, or `None` for the previous entry's end.
    pub from_start: Option<i64>,
    /// The bits it moves.
    pub offset: Count,
    /// The bits it goes back.
    pub back: i64,
    /// Whether a position before the current one fails.
    pub ahead: bool,
    /// The bits of entries whose sizes values give, which it goes back.
    pub spans: Vec<Span>,
    /// The bits it goes back that values give: an entry's distance from
    /// the end of its container or from the entry after it, or the size
    /// of a container or a gap that it goes back over.
    pub dists: Vec<DynSize>,
    /// Whether it places an entry located from the next entry back from
    /// where the next entry's place puts that entry, by the entry's size
    /// and a distance that can't be negative, where values give the size
    /// or the distance: the entry then ends no further on than the next
    /// place from the same Mark, the next entry's, which so can't lie
    /// over it. Checking for overlap uses it; decoding and encoding
    /// don't.
    pub before_next: bool,
}
value_record!(
    Seek,
    "Seek",
    [from_start, offset, back, ahead, spans, dists, before_next]
);

impl Seek {
    /// Makes a Seek of a number of bits from a Mark or the last entry.
    ///
    /// # Arguments
    ///
    /// * `from_start` - The Mark, or `None`.
    /// * `offset`     - The bits.
    ///
    /// # Returns
    ///
    /// The Seek.
    pub fn new(from_start: Option<i64>, offset: Count) -> Self {
        Seek {
            from_start,
            offset,
            back: 0,
            ahead: false,
            spans: Vec::new(),
            dists: Vec::new(),
            before_next: false,
        }
    }

    /// Says whether where it moves to depends on the data.
    ///
    /// # Returns
    ///
    /// True if its offset, span or distance is given by other values.
    pub fn varies(&self) -> bool {
        matches!(self.offset, Count::Dyn(_))
            || !self.spans.is_empty()
            || !self.dists.is_empty()
    }

    /// Gives the most bits it moves.
    ///
    /// # Returns
    ///
    /// Its offset, or the most its DynSize allows.
    pub fn max_offset(&self) -> i64 {
        self.offset.max_total()
    }
}

/// While compiling: the copies of an entry with a RepeatEntry that is
/// located back from an end, under `--resolve-open
/// repeat-back-location:first-copy` (undefined 177), where the location
/// gives the end of the first copy and the others follow it.
#[derive(Debug, Clone)]
pub struct FirstCopy {
    /// How many copies: the RepeatEntry's Count, as repeat-count reads it.
    pub count: Count,
    /// The bits between each two copies: the RepeatEntry's Offset.
    pub gap: Count,
}

/// While compiling: an entry whose end is `offset` bits before the end of
/// the container that starts at Mark `start`.
#[derive(Debug, Clone)]
pub struct EndSeek {
    /// The container's Mark.
    pub start: i64,
    /// The bits before its end: a number, or what a value gives.
    pub offset: Count,
    /// Under `repeat-back-location:first-copy`, the entry's copies, whose
    /// first ends there; `None` where the entry's end, that of its last
    /// copy, does.
    pub first_copy: Option<FirstCopy>,
}
value_record!(EndSeek, "EndSeek", [start, offset]);

/// Where the last entry of a packet whose size varies goes, when it is
/// located from the packet's end.
#[derive(Debug, Clone)]
pub struct TailSeek {
    /// The bits before the end.
    pub back: i64,
    /// Whether decoding fails with `BadPosition` where the place is
    /// before the current position, rather than reading the bits there
    /// again: where a value gives the distance or the entry's size, which
    /// `--resolve-open overlap` doesn't cover (the user's decision Q-333-1,
    /// 2026-12-27), under `overlap:runtime-error`, and where the place is
    /// only a check that an entry already read ended in time.
    pub ahead: bool,
    /// The bits of entries before the end, when values give them.
    pub spans: Vec<Span>,
    /// The bits before the end that values give.
    pub dists: Vec<DynSize>,
}
value_record!(TailSeek, "TailSeek", [back, ahead, spans, dists]);

/// The zero bits encoding writes after an entry placed by a TailSeek.
#[derive(Debug, Clone)]
pub struct TailPad {
    /// The bits: a number, or what a value gives.
    pub bits: Count,
}
value_record!(TailPad, "TailPad", [bits]);

/// Items whose bits are transformed on the wire.
#[derive(Debug, Clone)]
pub struct Transform {
    /// The items.
    pub items: Vec<Item>,
    /// The decoding algorithm.
    pub decode: Option<Shared<Hook>>,
    /// The encoding algorithm.
    pub encode: Option<Shared<Hook>>,
    /// The bytes on the wire; `None` for the rest of the packet, or when
    /// `dyn_` gives them.
    pub raw: Option<i64>,
    /// The bytes on the wire, when a value before it gives them.
    pub dyn_: Option<DynSize>,
    /// The most bytes of the items.
    pub cap: i64,
    /// The most bytes the encoding algorithm gives.
    pub out_cap: i64,
    /// The container's name.
    pub name: String,
    /// The Mark it starts at.
    pub start: i64,
    /// Checks of bits outside it whose fields are in it.
    pub patches: Vec<Shared<Check>>,
    /// Whether encoding keeps its bytes before the transform.
    pub keeps: bool,
    /// The inputs of the decoding algorithm's hook, bound to the values
    /// decoded before the container; empty when it has none.
    pub decode_inputs: Vec<Input>,
    /// The inputs of the encoding algorithm's hook, bound likewise.
    pub encode_inputs: Vec<Input>,
}
value_record!(
    Transform,
    "Transform",
    [
        items,
        decode,
        encode,
        raw,
        dyn_,
        cap,
        out_cap,
        name,
        start,
        patches,
        keeps,
        decode_inputs,
        encode_inputs
    ]
);

impl Transform {
    /// Gives the most bits it takes on the wire.
    ///
    /// # Returns
    ///
    /// 8 times `raw`, or `out_cap` when `raw` is not given.
    pub fn bits(&self) -> i64 {
        8 * self.raw.unwrap_or(self.out_cap)
    }

    /// Says whether it takes the rest of the packet.
    ///
    /// # Returns
    ///
    /// True if neither `raw` nor `dyn_` gives its size.
    pub fn rest(&self) -> bool {
        self.raw.is_none() && self.dyn_.is_none()
    }
}

/// While compiling: an entry whose end is `offset` bits before the start
/// of the entry after it.
#[derive(Debug, Clone)]
pub struct NextSeek {
    /// The bits: a number, or what a value gives.
    pub offset: Count,
    /// Under `repeat-back-location:first-copy`, the entry's copies, whose
    /// first ends there; `None` where the entry's end, that of its last
    /// copy, does.
    pub first_copy: Option<FirstCopy>,
    /// The entries after it with an IncludeCondition that it counts from
    /// only when they are there, nearest first, until one without an
    /// IncludeCondition is compiled; empty for none.
    pub skipped: Vec<Skipped>,
}
value_record!(NextSeek, "NextSeek", [offset]);

/// While compiling: an entry with an IncludeCondition, placed at a fixed
/// address, that an entry located from the next entry counts from when it
/// is there: one left out is "as if the entry does not exist" (the XTCE
/// schema's annotation of SequenceEntryType's IncludeCondition,
/// xtce-1.3.xsd line 689).
#[derive(Debug, Clone)]
pub struct Skipped {
    /// Its IncludeCondition's criteria, bound.
    pub criteria: Vec<Term>,
    /// The Mark it is placed from.
    pub mark: i64,
    /// Its bits from the Mark.
    pub offset: i64,
    /// Its name, for messages.
    pub name: String,
}

/// Remember the current position as the start of an included container.
#[derive(Debug, Clone)]
pub struct Mark {
    /// Its number.
    pub id: i64,
}
value_record!(Mark, "Mark", [id]);

/// A value on the wire.
#[derive(Debug, Clone)]
pub struct Value {
    /// The value.
    pub local: Shared<Local>,
    /// For a value read from its segments, the bits of its encoding.
    pub assembled: i64,
}
value_record!(Value, "Value", [local, assembled]);

/// Some bits of a value's encoding (a ParameterSegmentRefEntry).
#[derive(Debug, Clone)]
pub struct Segment {
    /// The value.
    pub local: Shared<Local>,
    /// The bits of this segment.
    pub bits: i64,
    /// The bits of the whole encoding.
    pub total: i64,
    /// How far above the end of the encoding this one lies.
    pub shift: i64,
    /// Whether it is the first in the document.
    pub first: bool,
}
value_record!(Segment, "Segment", [local, bits, total, shift, first]);

/// Zero bits, ignored when decoding but required to be there.
#[derive(Debug, Clone)]
pub struct Pad {
    /// The bits.
    pub bits: i64,
}
value_record!(Pad, "Pad", [bits]);

/// A constant bit pattern (a FixedValueEntry), repeated as many times
/// as another value says when its RepeatEntry varies; a fixed repeat is
/// one Fixed for each.
#[derive(Debug, Clone)]
pub struct Fixed {
    /// Its bits: at most 64 unless it is repeated as another value says.
    pub bits: i64,
    /// Its value.
    pub value: Int,
    /// How many times it is there, one after another: 1 unless another
    /// value gives it.
    pub count: Count,
    /// The bits between one time and the next.
    pub gap: Count,
}
value_record!(Fixed, "Fixed", [bits, value, count, gap]);

impl Fixed {
    /// Makes a Fixed that is there once.
    ///
    /// # Arguments
    ///
    /// * `bits`  - Its bits, at most 64.
    /// * `value` - Its value.
    ///
    /// # Returns
    ///
    /// The Fixed.
    pub fn once(bits: i64, value: Int) -> Fixed {
        Fixed {
            bits,
            value,
            count: Count::Int(1),
            gap: Count::Int(0),
        }
    }

    /// Gives whether another value says how many times it is there, or the
    /// bits between them.
    ///
    /// # Returns
    ///
    /// True if so.
    pub fn varies(&self) -> bool {
        matches!(self.count, Count::Dyn(_)) || matches!(self.gap, Count::Dyn(_))
    }

    /// Gives its value in parts of at most 64 bits, without allocating.
    ///
    /// # Returns
    ///
    /// (bits, value) of each part, most significant first: a short first
    /// part, then 64 bits each.
    pub fn parts(&self) -> impl Iterator<Item = (i64, u64)> + '_ {
        let first = if self.bits % 64 == 0 {
            64
        } else {
            self.bits % 64
        };
        let n = (self.bits - first) / 64 + 1;
        (0..n).map(move |k| {
            let width = if k == 0 { first } else { 64 };
            (width, self.bits_at(self.bits - first - 64 * k, width))
        })
    }

    /// Gives some bits of its value.
    ///
    /// # Arguments
    ///
    /// * `lo`    - The place of the lowest of them, from 0.
    /// * `width` - How many, at most 64.
    ///
    /// # Returns
    ///
    /// Them.
    fn bits_at(&self, lo: i64, width: i64) -> u64 {
        let digit = |i: i64| -> u64 {
            self.value.iter_u64_digits().nth(i as usize).unwrap_or(0)
        };
        let (i, s) = (lo / 64, lo % 64);
        let mut v = digit(i) >> s;
        if s != 0 && width > 64 - s {
            v |= digit(i + 1) << (64 - s);
        }
        if width < 64 {
            v &= (1u64 << width) - 1;
        }
        v
    }

    /// Gives the most bits it can take.
    ///
    /// # Returns
    ///
    /// Its bits times the most times it can be there, and the gaps between.
    pub fn max_bits(&self) -> i64 {
        let n = self.count.max_total();
        n * self.bits + (n - 1).max(0) * self.gap.max_total()
    }
}

/// Entries present only when all of some criteria hold.
#[derive(Debug, Clone)]
pub struct Cond {
    /// The criteria.
    pub criteria: Vec<Term>,
    /// The entries.
    pub items: Vec<Item>,
    /// A nonzero group for alternatives, the Conds of one run with the
    /// same group.
    pub group: i64,
    /// How its group's alternatives are taken.
    pub choice: Choice,
    /// What it stands for, for an error about a value it leaves out.
    pub alt: Alt,
    /// Whether its criteria compare an argument whose entry comes after
    /// it in the command, as `--resolve-open
    /// forward-condition:given-value` reads them (contradictory 79):
    /// encoding tests the value the program gives, and decoding, which
    /// hasn't read that value yet, fails with Undecodable. Not part of
    /// the canonical text.
    pub forward: bool,
}
value_record!(Cond, "Cond", [criteria, items, group, choice, alt]);

/// What a Cond stands for, for an error about a value given for an entry
/// it leaves out when encoding (`--resolve-open excluded-value`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Alt {
    /// An entry's IncludeCondition (undefined 97).
    #[default]
    Entry,
    /// One of the parameters an IndirectParameterRefEntry can hold.
    Parameter {
        /// The qualified name of the value that chooses it.
        selector: String,
        /// The parameter's qualified name.
        parameter: String,
    },
    /// One of the containers derived from an abstract container that
    /// another includes.
    Container {
        /// The abstract container's qualified name.
        base: String,
        /// The derived container's qualified name.
        container: String,
    },
}

impl ToTree for Alt {
    fn tree(&self, _cx: &mut Cx<'_>) -> Tree {
        Tree::Str(match self {
            Alt::Entry => "entry".into(),
            Alt::Parameter { parameter, .. } => {
                format!("parameter {parameter}")
            }
            Alt::Container { container, .. } => {
                format!("container {container}")
            }
        })
    }
}

impl Cond {
    /// Says why a value given is left out of the packet, for an error
    /// about it, whose message puts it after `as`: for an entry's include
    /// condition, a value inside it when the condition doesn't hold; for
    /// an alternative of a group, a value of the others when this one is
    /// the first taken.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The reason, which names what was chosen and by what criteria.
    pub fn chosen_reason(&self, recs: &Records) -> String {
        let crit = and_text(&self.criteria, recs);
        match &self.alt {
            Alt::Entry => format!("its include condition {crit} doesn't hold"),
            Alt::Parameter { parameter, .. } => format!(
                "{crit} chose parameter {parameter} for the \
                 IndirectParameterRefEntry that could hold it"
            ),
            Alt::Container { base, container } if crit.is_empty() => format!(
                "container {container}, derived from abstract container \
                 {base}, was chosen instead of the one holding it, having no \
                 restriction criteria"
            ),
            Alt::Container { base, container } => format!(
                "container {container}, derived from abstract container \
                 {base}, was chosen instead of the one holding it, as its \
                 restriction criteria {crit} hold"
            ),
        }
    }

    /// Says why a value given for an entry of a group of alternatives is
    /// left out of the packet when none of them is taken, as
    /// [`Cond::chosen_reason`] does when one is.
    ///
    /// # Returns
    ///
    /// The reason, or `None` for a Cond of no such group.
    pub fn none_reason(&self) -> Option<String> {
        match &self.alt {
            Alt::Entry => None,
            Alt::Parameter { selector, .. } => Some(format!(
                "{selector} chose none of the parameters of the \
                 IndirectParameterRefEntry that could hold it"
            )),
            Alt::Container { base, .. } => Some(format!(
                "no container derived from abstract container {base} was \
                 chosen, as the restriction criteria of none of them hold"
            )),
        }
    }
}

/// How the alternatives of a group of Conds are taken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Choice {
    /// Their criteria exclude one another, so that at most one holds;
    /// also a Cond in no group.
    #[default]
    Exclusive,
    /// Their criteria may hold together: they are tried in order, and the
    /// first whose criteria hold is taken (`--resolve-open
    /// dynamic-match:first`).
    First,
    /// Their criteria may hold together: each whose criteria hold is
    /// taken, from where the group starts, laid over the others taken, and
    /// the group ends where the furthest of them does (`--resolve-open
    /// dynamic-match:overlay`).
    Overlay,
}

impl ToTree for Choice {
    fn tree(&self, _cx: &mut Cx<'_>) -> Tree {
        Tree::Str(
            match self {
                Choice::Exclusive => "exclusive",
                Choice::First => "first",
                Choice::Overlay => "overlay",
            }
            .into(),
        )
    }
}

/// An ErrorDetectCorrect algorithm, as the runtimes take it.
#[derive(Debug, Clone)]
pub enum Spec {
    /// `("crc", width, polynomial, init, final xor, reflect data,
    /// reflect remainder, swap remainder[, word, tail])`, the last two
    /// for data taken as little-endian words (`--resolve-open
    /// data-reflect:little-endian`, incomplete 23), and left out for data
    /// whose bytes are taken in order.
    Crc(
        i64,
        u64,
        u64,
        u64,
        bool,
        bool,
        bool,
        Option<tcsxtce::packet::LittleEndian>,
    ),
    /// `("custom", hook)`.
    Custom(Shared<Hook>),
    /// A named checksum: `(name, bits)`, or `(name,)` without bits. The
    /// name is the runtimes' (`sum_ones`, `unix_sum`, `unix_sum_sysv`,
    /// `sum`, `fletcher`, `fletcher_a_first`, `fletcher_le`, `adler32`,
    /// and the older `luhn`, `verhoeff` and `damm`, which no reading
    /// gives), which the readings of `--resolve-open` give for XTCE's.
    Named(String, Option<i64>),
    /// `("xor", bits)`.
    Xor(i64),
    /// `("parity", odd)`.
    Parity(bool),
}

impl ToTree for Spec {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        let s = |t: &str| Tree::Str(t.into());
        Tree::List(match self {
            Spec::Crc(w, p, i, x, rd, rr, sr, le) => {
                let mut out = vec![
                    s("crc"),
                    w.tree(cx),
                    Tree::Int(p.to_string()),
                    Tree::Int(i.to_string()),
                    Tree::Int(x.to_string()),
                    rd.tree(cx),
                    rr.tree(cx),
                    sr.tree(cx),
                ];
                if let Some(le) = le {
                    out.extend([s(le.word.name()), s(le.tail.name())]);
                }
                out
            }
            Spec::Custom(h) => vec![s("custom"), h.tree(cx)],
            Spec::Named(n, Some(b)) => vec![s(n), b.tree(cx)],
            Spec::Named(n, None) => vec![s(n)],
            Spec::Xor(b) => vec![s("xor"), b.tree(cx)],
            Spec::Parity(o) => vec![s("parity"), o.tree(cx)],
        })
    }
}

/// An ErrorDetectCorrect algorithm of a container.
#[derive(Debug)]
pub struct Check {
    /// The algorithm.
    pub spec: Spec,
    /// The field that holds the value.
    pub local: Shared<Local>,
    /// The Mark at the start of what it covers, 0 for the packet's.
    pub start: i64,
    /// The Mark at the end, or `None` for the packet's end.
    pub end: Option<i64>,
    /// The bits skipped from the reference point.
    pub skip: i64,
    /// Whether it covers to the end, skipping `skip` bits before it.
    pub from_end: bool,
    /// Whether the bits run to the end and leave out the field's own,
    /// under `--resolve-open check-span:exclude-field` where that and
    /// `to-field` differ: from `skip` bits after the start, or from the
    /// start when `from_end`.
    pub exclude: bool,
    /// The container it belongs to.
    pub container: String,
    /// The Mark where the outermost transformed container holding the
    /// field starts, when the bits end before it.
    pub stop: Option<i64>,
    /// The bits before that Mark the bits end.
    pub stop_back: i64,
    /// The transformed container it is computed after, when it is late.
    pub late: Option<Mut<Transform>>,
    /// Whether it is a Verify's.
    pub verified: bool,
    /// The segments its field is split into, in the order of the packet,
    /// under `--resolve-open segmented-check:first-segment`: the bits end
    /// at the first, and encoding writes the value's bits into each.
    /// Empty for a field that is whole.
    pub parts: Vec<CheckPart>,
    /// The inputs of a custom checksum's hook that has some, bound to the
    /// packet's values; empty otherwise.
    pub inputs: Vec<Input>,
}
shared_record!(
    Check,
    "Check",
    [
        spec, local, start, end, skip, from_end, exclude, container, stop,
        stop_back, late, verified, parts, inputs
    ]
);

/// One segment of a checksum field split into segments: where it is, and
/// which bits of the field's encoding it holds.
#[derive(Debug, Clone)]
pub struct CheckPart {
    /// The Mark just before the segment.
    pub mark: i64,
    /// The segment's bits.
    pub bits: i64,
    /// How far above the end of the field's encoding its bits lie.
    pub shift: i64,
    /// The bits of the field's whole encoding.
    pub total: i64,
}
value_record!(CheckPart, "CheckPart", [mark, bits, shift, total]);

/// A Check of a container included only when its condition holds.
#[derive(Debug, Clone)]
pub struct Verify {
    /// The check.
    pub check: Shared<Check>,
}
value_record!(Verify, "Verify", [check]);

/// Criteria that must hold where it stands.
#[derive(Debug, Clone)]
pub struct Require {
    /// The criteria.
    pub criteria: Vec<Term>,
    /// The container, for the message.
    pub container: String,
    /// The criteria as written.
    pub text: String,
    /// Whether the values they assign are fixed.
    pub fixes: bool,
    /// Whether they are checked once the packet's checks are: after they
    /// are verified on decoding, and computed on encoding, as the criteria
    /// read a checksum field (`--resolve-open check-criteria:computed`).
    pub late: bool,
    /// Whether they are a RestrictionCriteria in CommandMetaData, which
    /// the Element Description says are assertions whose values the
    /// system finds (660.1-G-2, 4.4.5.2.4.8, p. 4-168), so that encoding
    /// fills in a value they fix that the program leaves unset, under
    /// every reading of `--resolve-open restriction-encode` (incomplete
    /// 7). Not part of the canonical text.
    pub in_command_metadata: bool,
    /// For a Require made from an included meta-command's
    /// ArgumentAssignments, each criterion's argumentValue as the document
    /// writes it, in the order of `criteria`; empty for any other. Not
    /// part of the canonical text.
    pub assigned: Vec<String>,
}
value_record!(Require, "Require", [criteria, container, text, fixes, late]);

/// Padding up to a size after a Mark, where a container with a size
/// ends.
#[derive(Debug, Clone)]
pub struct Fill {
    /// The Mark.
    pub start: i64,
    /// The size.
    pub size: Count,
    /// The container, for the message.
    pub container: String,
    /// What it does where the entries end before the size and after it.
    pub fit: Fit,
}
value_record!(Fill, "Fill", [start, size, container, fit]);

/// What a [`Fill`] does where its container's entries end before its size
/// and where they run past it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Fit {
    /// The size is the container's: entries that end before it are
    /// padded up to it, and entries that run past it fail with BadSize.
    #[default]
    Exact,
    /// The size is only the least the container takes: entries that end
    /// before it are padded up to it, and entries that run past it end
    /// the container where they end, with no padding (`--resolve-open
    /// size-overrun:entries-win`, incomplete 36).
    Floor,
    /// The size of a container laid over others under `--resolve-open
    /// dynamic-match:overlay` (`union-size:declared-size`, incomplete
    /// 41): entries that run past it fail with BadSize, and nothing is
    /// padded, so that the padding lies under no other container's
    /// fields. A [`Fit::Floor`] after the overlay pads it.
    Check,
}

impl Fit {
    /// Tells whether entries that run past the size fail with BadSize.
    ///
    /// # Returns
    ///
    /// True for [`Fit::Exact`] and [`Fit::Check`].
    pub fn bounds(self) -> bool {
        self != Fit::Floor
    }

    /// Tells whether entries that end before the size are padded up to
    /// it.
    ///
    /// # Returns
    ///
    /// True for [`Fit::Exact`] and [`Fit::Floor`].
    pub fn pads(self) -> bool {
        self != Fit::Check
    }
}

impl ToTree for Fit {
    fn tree(&self, _cx: &mut Cx<'_>) -> Tree {
        Tree::Str(
            match self {
                Fit::Exact => "exact",
                Fit::Floor => "floor",
                Fit::Check => "check",
            }
            .into(),
        )
    }
}

impl Fill {
    /// Gives the most the size can be.
    ///
    /// # Returns
    ///
    /// It.
    pub fn max_size(&self) -> i64 {
        self.size.max_total()
    }
}

/// One item of a packet's layout.
#[derive(Debug, Clone)]
pub enum Item {
    /// A move.
    Seek(Box<Seek>),
    /// A Mark.
    Mark(Mark),
    /// A value.
    Value(Value),
    /// A segment of a value, which it shares while it is assembled.
    Segment(Mut<Segment>),
    /// A constant.
    Fixed(Fixed),
    /// Padding.
    Pad(Pad),
    /// Conditional entries.
    Cond(Cond),
    /// Criteria that must hold.
    Require(Require),
    /// Padding to a size.
    Fill(Fill),
    /// A check computed where its container ends.
    Verify(Verify),
    /// Transformed items, which checks may point at.
    Transform(Mut<Transform>),
    /// While compiling: a place from the container's end.
    EndSeek(EndSeek),
    /// While compiling: a place from the next entry.
    NextSeek(NextSeek),
    /// The last entry, placed from the packet's end.
    TailSeek(Box<TailSeek>),
    /// The bits after it.
    TailPad(TailPad),
}

impl ToTree for Item {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            Item::Seek(i) => i.tree(cx),
            Item::Mark(i) => i.tree(cx),
            Item::Value(i) => i.tree(cx),
            Item::Segment(i) => i.tree(cx),
            Item::Fixed(i) => i.tree(cx),
            Item::Pad(i) => i.tree(cx),
            Item::Cond(i) => i.tree(cx),
            Item::Require(i) => i.tree(cx),
            Item::Fill(i) => i.tree(cx),
            Item::Verify(i) => i.tree(cx),
            Item::Transform(i) => i.tree(cx),
            Item::EndSeek(i) => i.tree(cx),
            Item::NextSeek(i) => i.tree(cx),
            Item::TailSeek(i) => i.tree(cx),
            Item::TailPad(i) => i.tree(cx),
        }
    }
}

/// What an algorithm's output becomes of the double it gives: the double
/// itself, or, under `--resolve-open algorithm-output:typed`, a value of
/// its parameter's type (undefined 48).
#[derive(Debug, Clone)]
pub enum OutForm {
    /// The double, as every output was before `algorithm-output` and is
    /// under its `double` reading, and as a float parameter's is.
    Double,
    /// An integer: rounded, then refused at run time unless it lies from
    /// `lo` to `hi`.
    Int {
        /// The least integer of the type, as the least double that isn't
        /// below it.
        lo: f64,
        /// The greatest, as the greatest double that isn't above it.
        hi: f64,
        /// How it is rounded, as `--resolve-open calibrated-rounding`
        /// says: towards zero under `half-up`, as that reading rounds a
        /// value that no calibrator gives, and as the reading's name says
        /// under the others.
        rounding: crate::packet::Rounding,
    },
    /// An enumeration's value: rounded, then named by the first label that
    /// lists it, and refused at run time if none does.
    Enum {
        /// The enumeration's labels, in the order it lists them.
        labels: Vec<EnumLabel>,
        /// How it is rounded, as for `Int`.
        rounding: crate::packet::Rounding,
    },
    /// A boolean: true for any value but 0, and failing for NaN.
    Bool,
}

impl ToTree for OutForm {
    fn tree(&self, cx: &mut Cx<'_>) -> Tree {
        match self {
            OutForm::Double => Tree::List(vec![Tree::Str("double".into())]),
            OutForm::Int { lo, hi, rounding } => Tree::List(vec![
                Tree::Str("int".into()),
                lo.tree(cx),
                hi.tree(cx),
                Tree::Str(format!("{rounding:?}")),
            ]),
            OutForm::Enum { labels, rounding } => Tree::List(vec![
                Tree::Str("enum".into()),
                labels.tree(cx),
                Tree::Str(format!("{rounding:?}")),
            ]),
            OutForm::Bool => Tree::List(vec![Tree::Str("bool".into())]),
        }
    }
}

/// A MathAlgorithm or CustomAlgorithm output a packet evaluates.
#[derive(Debug, Clone)]
pub struct Algorithm {
    /// Its output parameter's qualified name.
    pub key: String,
    /// The identifier generated code gives its output: the parameter's
    /// name in snake case, kept clear of reserved words and of the
    /// packet's other outputs. Never reported as the output's name, which
    /// [`Algorithm::output_name`] gives.
    pub name: String,
    /// A MathAlgorithm's expression, bound to the packet's values.
    pub expr: Option<Expr>,
    /// A CustomAlgorithm's hook.
    pub hook: Option<Shared<Hook>>,
    /// Its inputs.
    pub inputs: Vec<Input>,
    /// Which of the hook's outputs this is.
    pub index: i64,
    /// What its output becomes of the double the algorithm gives.
    pub form: OutForm,
    /// The calibrator the double goes through before `form` makes it the
    /// output, bound to the packet's values: its output parameter type's,
    /// under `--resolve-open algorithm-output-value:raw`, which takes the
    /// double as the raw value (undefined 100); `None` otherwise.
    pub cal: Option<Calibrator>,
}
value_record!(
    Algorithm,
    "Algorithm",
    [key, name, expr, hook, inputs, index, form, cal]
);

impl Algorithm {
    /// Gives its output parameter's name, as the document gives it: the
    /// last step of `key`, the name the run-time codec reports the output
    /// by, as it reports alarms and validity by their fields' XTCE names.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn output_name(&self) -> &str {
        self.key.rsplit('/').next().unwrap_or(&self.key)
    }

    /// Lists the kept raw values an algorithm reads, which its packet's
    /// record keeps when it is decoded: those a custom algorithm's inputs
    /// with `useCalibratedValue` false read, those a MathAlgorithm's
    /// operands with `useCalibratedValue` false name (see
    /// [`ValueRef::raw`]), and those the MathOperationCalibrators of its
    /// output's calibrator name.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    /// * `out`  - Gets each Local and path whose kept raw value it reads,
    ///            once each.
    pub fn raw_paths(
        &self,
        recs: &Records,
        out: &mut Vec<(Shared<Local>, Vec<PathStep>)>,
    ) {
        input_raw_paths(&self.inputs, out);
        if let Some(e) = &self.expr {
            expr_raw_paths(e, recs, out);
        }
        if let Some(c) = &self.cal {
            cal_raw_paths(c, recs, out);
        }
    }
}

/// Lists the kept raw values an expression reads (see [`ValueRef::raw`]):
/// those its operands with `useCalibratedValue` false name.
///
/// # Arguments
///
/// * `e`    - The expression, bound.
/// * `recs` - The records of the model.
/// * `out`  - Gets each Local and path whose kept raw value it reads, once
///            each.
pub fn expr_raw_paths(
    e: &Expr,
    recs: &Records,
    out: &mut Vec<(Shared<Local>, Vec<PathStep>)>,
) {
    let mut refs = Vec::new();
    crate::compile::bind::expr_refs(e, &mut refs);
    for r in refs {
        let r = r.get(recs);
        let (true, Some(l)) = (r.raw, r.local) else {
            continue;
        };
        let x = (l, r.member.clone());
        if !out.contains(&x) {
            out.push(x);
        }
    }
}

/// Lists the kept raw values the MathOperationCalibrators of a
/// calibrator read, at any depth, as [`expr_raw_paths`] does for one
/// expression.
///
/// # Arguments
///
/// * `c`    - The calibrator, bound.
/// * `recs` - The records of the model.
/// * `out`  - Gets each Local and path whose kept raw value it reads, once
///            each.
pub fn cal_raw_paths(
    c: &Calibrator,
    recs: &Records,
    out: &mut Vec<(Shared<Local>, Vec<PathStep>)>,
) {
    match c {
        Calibrator::Math(m) => expr_raw_paths(&m.expr, recs, out),
        Calibrator::Context(x) => {
            for case in &x.cases {
                let (CalCase::Bound(_, k) | CalCase::Unbound(_, _, k)) = case;
                cal_raw_paths(k, recs, out);
            }
            if let Some(d) = &x.default {
                cal_raw_paths(d, recs, out);
            }
        }
        Calibrator::Direct(d) => cal_raw_paths(&d.curve, recs, out),
        Calibrator::Poly(_) | Calibrator::Spline(_) => {}
    }
}

// --- commanding data ------------------------------------------------------

/// A parameter that a verifier's or a significance's condition reads, as
/// the document names it: reported, not evaluated.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamRef {
    /// The parameter's qualified name.
    pub parameter: String,
    /// The members and indexes after its name, as `.Member[2]`, or empty
    /// for the whole value.
    pub path: String,
    /// Which instance: 0 the latest, -1 the one before, and so on.
    pub instance: i64,
    /// Whether its calibrated value is read, rather than its raw value.
    pub calibrated: bool,
}

/// What a comparison compares its parameter with.
#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    /// A value, as written, checked to be one of the parameter's type
    /// (of its raw value, when the raw value is compared).
    Value(String),
    /// Another parameter's value.
    Parameter(ParamRef),
}

/// A condition that a verifier or a context significance gives, as data:
/// tcs-xtce reports it and doesn't evaluate it.
#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    /// A parameter compared with a value or another parameter, by one of
    /// `==`, `!=`, `<`, `<=`, `>` and `>=`.
    Compare {
        /// The parameter compared.
        left: ParamRef,
        /// The operator.
        op: String,
        /// What it is compared with.
        right: Operand,
    },
    /// Holds when all of its conditions do (a ComparisonList, or
    /// ANDedConditions).
    All(Vec<Condition>),
    /// Holds when any of its conditions does (ORedConditions).
    Any(Vec<Condition>),
    /// A verifier's ContainerRef: the container's qualified name. Whether
    /// its arrival passes the verifier or starts its check is left to the
    /// application (contradictory 68).
    Container(String),
    /// A verifier's ParameterValueChange: the parameter, and the change
    /// in its value that passes the verifier.
    Change {
        /// The parameter.
        parameter: ParamRef,
        /// The change.
        delta: f64,
    },
    /// A CustomAlgorithm, which the application evaluates.
    Algorithm {
        /// Its name.
        name: String,
        /// What its InputSet gives it, in order; empty without one.
        inputs: Vec<AlgorithmInput>,
    },
}

/// One input of a custom algorithm that a verifier, a significance's
/// context or a transmission constraint names, as its InputSet gives it:
/// reported, not evaluated.
#[derive(Debug, Clone, PartialEq)]
pub enum AlgorithmInput {
    /// An InputParameterInstanceRef.
    Parameter {
        /// Its name: its `inputName`, else the name of the parameter it
        /// reads, as a hook's input is named.
        name: String,
        /// The parameter, its instance and whether its calibrated value
        /// is read.
        parameter: ParamRef,
    },
    /// A Constant.
    Constant {
        /// Its `constantName`.
        name: String,
        /// Its value, as written.
        value: String,
    },
}

/// A length of time an XTCE document gives as an `xs:duration`, such as
/// a CheckWindow's times, a transmission constraint's timeOut or an
/// alarm suspension's suspenseTime: its parts, as written, read exactly.
///
/// Its years, months and days are kept apart, as XTCE leaves how long
/// each is to the system (incomplete 4); [`Duration::fixed_nanoseconds`]
/// gives its length only where it has none of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duration {
    /// The duration as written.
    pub text: String,
    /// Whether it is negative: written with a leading `-`.
    pub negative: bool,
    /// Its years, 0 when not given.
    pub years: u64,
    /// Its months, 0 when not given.
    pub months: u64,
    /// Its days, 0 when not given.
    pub days: u64,
    /// Its hours, 0 when not given.
    pub hours: u64,
    /// Its minutes, 0 when not given.
    pub minutes: u64,
    /// Its whole seconds, 0 when not given.
    pub seconds: u64,
    /// The fraction of its seconds, in nanoseconds, below 1,000,000,000.
    pub nanoseconds: u32,
}

impl Duration {
    /// Gives the duration's length in nanoseconds, where it is fixed: it
    /// has no years, months or days, whose length XTCE leaves open.
    ///
    /// # Returns
    ///
    /// Its length, negative for a negative duration, or `None` where it
    /// has years, months or days. Its hours, minutes and seconds come to
    /// less than 2^63 seconds, which reading it checks.
    pub fn fixed_nanoseconds(&self) -> Option<i128> {
        if self.years != 0 || self.months != 0 || self.days != 0 {
            return None;
        }
        let secs = i128::from(self.hours) * 3600
            + i128::from(self.minutes) * 60
            + i128::from(self.seconds);
        let ns = secs * 1_000_000_000 + i128::from(self.nanoseconds);
        Some(if self.negative { -ns } else { ns })
    }
}

/// When a verifier checks its condition.
#[derive(Debug, Clone, PartialEq)]
pub enum Window {
    /// A CheckWindow: its times, read from their `xs:duration`s.
    Times {
        /// When checking starts: its timeToStartChecking, or `PT0S`,
        /// the window's origin, where it has none, under `--resolve-open
        /// check-window-start:window-origin` (undefined 144). Never
        /// `None` since that reading came, as a window without one is
        /// otherwise refused; an `Option` still for the programs written
        /// before.
        start: Option<Duration>,
        /// When checking stops.
        stop: Duration,
        /// What the times count from: `commandRelease` or
        /// `timeLastVerifierPassed`.
        relative_to: String,
    },
    /// CheckWindowAlgorithms: the algorithms that give when checking
    /// starts and when it stops.
    Algorithms {
        /// The name of the start's algorithm, its StartCheck.
        start: String,
        /// The name of the stop's algorithm, its StopTime.
        stop: String,
        /// What the start's InputSet gives it, in order.
        start_inputs: Vec<AlgorithmInput>,
        /// What the stop's InputSet gives it, in order.
        stop_inputs: Vec<AlgorithmInput>,
    },
}

/// How far an execution verifier says a command has got.
#[derive(Debug, Clone, PartialEq)]
pub enum Percent {
    /// A fixed percentage.
    Fixed(f64),
    /// A parameter's value, times `slope`, plus `intercept`.
    Parameter {
        /// The parameter.
        parameter: ParamRef,
        /// The slope, 1 when not given.
        slope: f64,
        /// The intercept, 0 when not given.
        intercept: f64,
    },
}

/// One verifier of a meta-command, as data.
#[derive(Debug, Clone, PartialEq)]
pub struct Verifier {
    /// Its stage, the element's name without `Verifier`:
    /// `TransferredToRange`, `SentFromRange`, `Received`, `Accepted`,
    /// `Queued`, `Execution`, `Complete` or `Failed`.
    pub stage: String,
    /// Its name, or empty.
    pub name: String,
    /// The qualified name of the meta-command that gives it.
    pub by: String,
    /// What passes it.
    pub condition: Condition,
    /// When it is checked.
    pub window: Window,
    /// Its ArgumentRestrictionList: the argument values for which it
    /// applies, as (argument, value as written); empty for every value.
    pub arguments: Vec<(String, String)>,
    /// A complete or failed verifier's ReturnParmRef: the parameter that
    /// gives what the command returns.
    pub returns: Option<ParamRef>,
    /// An execution verifier's PercentComplete.
    pub percent: Option<Percent>,
}

/// One significance of a meta-command, as data: its DefaultSignificance or
/// one of its ContextSignificances.
#[derive(Debug, Clone, PartialEq)]
pub struct Significance {
    /// The qualified name of the meta-command that gives it.
    pub by: String,
    /// The context in which it holds, or None for a default.
    pub context: Option<Condition>,
    /// Its reasonForWarning, as written: None when not given (the schemas
    /// give it no default), `Some("")` when given empty.
    pub reason: Option<String>,
    /// Its consequenceLevel, as the schema names it: `normal` (when not
    /// given), `vital`, `critical`, `forbidden`, `user1` or `user2`. No
    /// meaning is attached to it (contradictory 63).
    pub level: String,
    /// The qualified name of the SpaceSystem at risk.
    pub at_risk: String,
    /// Whether the commanding system must have it confirmed before it
    /// sends the command: true under `--resolve-open
    /// significance-confirm:confirm-required`, as the Element
    /// Description says; false under `confirm-optional`, as the
    /// specification leaves it to the system (contradictory 91).
    pub confirm_required: bool,
}

/// One of a meta-command's transmission constraints, as data: a
/// condition that holds the command back, either while it is true or
/// until it is, as [`Constraint::send_when_true`] says.
#[derive(Debug, Clone, PartialEq)]
pub struct Constraint {
    /// The qualified name of the meta-command that gives it.
    pub by: String,
    /// The condition.
    pub condition: Condition,
    /// Its ArgumentRestrictionList: (argument, value) pairs, the values
    /// as written; empty when it applies whatever the arguments.
    pub arguments: Vec<(String, String)>,
    /// Its timeOut, read from its `xs:duration`, if given.
    pub time_out: Option<Duration>,
    /// Whether it may be suspended.
    pub suspendable: bool,
    /// Whether the command is held until the condition is true, under
    /// `--resolve-open constraint-sense:send-when-true`, rather than while
    /// it is true, under `constraint-sense:block-when-true`
    /// (contradictory 64): which an application that sends commands is
    /// to apply.
    pub send_when_true: bool,
}

/// A meta-command's Interlock, as data: it holds back the next command
/// until this one reaches a stage of verification.
#[derive(Debug, Clone, PartialEq)]
pub struct Interlock {
    /// The qualified name of the meta-command that gives it.
    pub by: String,
    /// The qualified name of the SpaceSystem whose next command it holds
    /// back.
    pub scope: String,
    /// Its verificationToWaitFor, as the schema names it (`complete` when
    /// not given).
    pub wait_for: String,
    /// Its verificationProgressPercentage, if given.
    pub percent: Option<f64>,
    /// Whether it may be suspended.
    pub suspendable: bool,
}

/// One item of a postfix expression reported as data.
#[derive(Debug, Clone, PartialEq)]
pub enum Postfix {
    /// A ValueOperand, as written.
    Value(String),
    /// A ThisParameterOperand: the value of the parameter being set.
    This,
    /// An Operator, as the schema names it.
    Operator(String),
    /// A ParameterInstanceRefOperand.
    Parameter(ParamRef),
    /// An ArgumentInstanceRefOperand: the argument's name.
    Argument(String),
}

/// The value a ParameterToSet gives its parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum SetValue {
    /// A NewValue, as written; it fits the parameter's type.
    Value(String),
    /// A Derivation: its postfix expression, in order.
    Derivation(Vec<Postfix>),
}

/// One of a meta-command's parameters to set, as data.
#[derive(Debug, Clone, PartialEq)]
pub struct ParameterToSet {
    /// The qualified name of the meta-command that gives it.
    pub by: String,
    /// The parameter.
    pub parameter: ParamRef,
    /// Its value.
    pub value: SetValue,
    /// Its setOnVerification, as the schema names it (`complete` when not
    /// given).
    pub set_on: String,
    /// When it is made, for a setOnVerification of `failed`, as
    /// `--resolve-open set-on-failed` (undefined 154) and
    /// `set-on-failed-unverified` (undefined 155) read it; `None` for any
    /// other setOnVerification, where it doesn't apply. Under every
    /// reading a parameter to set is made at most once for one command.
    pub failed_when: Option<FailedWhen>,
    /// Whether the application is to check the parameter's alarm each
    /// time it sets the value, as it would a decoded value's: true under
    /// `--resolve-open command-alarm-check:on-set` for a parameter whose
    /// type is one a CommandMetaData defines with an alarm, and false
    /// under `command-alarm-check:decode-only` (undefined 153). False for
    /// any other parameter, which the issue doesn't reach.
    pub check_alarm: bool,
}

/// When a ParameterToSet whose setOnVerification is `failed` is made, as
/// the `--resolve-open` readings of `set-on-failed` (undefined 154) and
/// `set-on-failed-unverified` (undefined 155) say: which an application
/// that sends commands is to apply. More may be added.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailedWhen {
    /// When the command's FailedVerifier passes, under
    /// `set-on-failed:failed-verifier`, for a command that has one.
    FailedVerifier,
    /// Whenever the command's verification ends failed, under
    /// `set-on-failed:any-failure`. Reserved: tcs-xtce doesn't build that
    /// reading yet, and gives this value nowhere.
    AnyFailure,
    /// Never, under `set-on-failed-unverified:never`, for a command that
    /// has no FailedVerifier, its bases' included.
    Never,
    /// At the command's release, and not again if it then fails, under
    /// `set-on-failed-unverified:assumed`, for a command that has no
    /// FailedVerifier, its bases' included.
    AtRelease,
}

impl FailedWhen {
    /// Gives the value's name, as the C, C++ and Python bridges and the
    /// manual name it.
    ///
    /// # Returns
    ///
    /// `failed-verifier`, `any-failure`, `never` or `at-release`.
    pub fn as_str(self) -> &'static str {
        match self {
            FailedWhen::FailedVerifier => "failed-verifier",
            FailedWhen::AnyFailure => "any-failure",
            FailedWhen::Never => "never",
            FailedWhen::AtRelease => "at-release",
        }
    }
}

/// One of a meta-command's parameters whose alarms it suspends, as data.
#[derive(Debug, Clone, PartialEq)]
pub struct AlarmSuspension {
    /// The qualified name of the meta-command that gives it.
    pub by: String,
    /// The parameter.
    pub parameter: ParamRef,
    /// Its suspenseTime, read from its `xs:duration`.
    pub time: Duration,
    /// Its verifierToTriggerOn, as the schema names it (`release` when
    /// not given).
    pub trigger_on: String,
}

/// A sequence container or meta-command, with its inheritance links.
#[derive(Debug, Default)]
pub struct Node {
    /// `tm` or `tc`.
    pub kind: String,
    /// Its qualified name.
    pub key: String,
    /// Its name.
    pub name: String,
    /// Whether it is abstract: no packet is it. Under `--resolve-open
    /// abstract-packet:pack` (contradictory 61) none is, as each is a
    /// packet of its own entries.
    pub abstract_: bool,
    /// Whether the document marks it abstract and `--resolve-open
    /// abstract-packet:pack` makes it a packet all the same: the run-time
    /// codec still unpacks it by classifying a packet as one of those
    /// derived from it, as it does an abstract one, and the packet may be
    /// it. Not part of the canonical text.
    pub abstract_packet: bool,
    /// Its base.
    pub base: Option<Shared<Node>>,
    /// Its restriction criteria, or a meta-command's assignments.
    pub criteria: Vec<Term>,
    /// A concrete meta-command's argument assignments that hold for it
    /// but not for every command derived from it: one replaces them, or
    /// they fix a value of its own entries. They are checked once its
    /// entries and its children have been tried, and only when it is the
    /// packet.
    pub own_criteria: Vec<Term>,
    /// Its own items.
    pub items: Vec<Item>,
    /// The items read and written only when it is the packet, after its
    /// children have been tried: the padding up to the SizeInBits that
    /// its packet shares with those of the containers derived from it,
    /// under `--resolve-open inherited-size:shared` (ambiguous 9).
    pub own_items: Vec<Item>,
    /// The nodes that inherit from it.
    pub children: Vec<Shared<Node>>,
    /// Its generated struct's name.
    pub ident: String,
    /// A concrete node's fields: (field name, value).
    pub fields: Vec<(String, Shared<Local>)>,
    /// A meta-command's arguments that no entry places but an entry's
    /// IncludeCondition compares, under `--resolve-open
    /// condition-unplaced-argument:argument-value` (undefined 171): the
    /// program gives each a value, as it does a field, which the
    /// condition compares when the command is built; nothing of it is in
    /// the packet. Those of its bases hold for it too.
    pub given: Vec<Shared<Local>>,
    /// A concrete meta-command's array arguments whose size is known only
    /// when the command is sent and of which an ArgumentAssignment that
    /// holds for it assigns an element, under `--resolve-open
    /// assignment-variable-element:refuse-if-short` (undefined 175): each
    /// the array's value, as the packet places it, and the place of the
    /// element, counted from 0, least first. Encoding fails with
    /// ShortArray, naming the array, the place and its length, where the
    /// array the program gives is too short to hold the element; the
    /// assignment's criterion then checks the element's value. Not part
    /// of the canonical text.
    pub assigned_elements: Vec<(Shared<Local>, usize)>,
    /// The values fixed by assignments.
    pub fixed: Dict<Shared<Local>, Lit>,
    /// The values that only give another's size or count.
    pub derived: Dict<Shared<Local>, (Shared<Local>, DynSize)>,
    /// Its checks, in the order they are computed.
    pub checks: Vec<Shared<Check>>,
    /// The container that must follow it in a stream.
    pub next_container: Option<String>,
    /// The most bytes it takes.
    pub max_bytes: i64,
    /// Why it can't be compiled, if it can't, with each setting it names
    /// marked, as an [`Issue`]'s message holds it.
    pub error: Option<String>,
    /// Each value with an alarm, in the order their entries are given.
    pub alarms: Vec<AlarmSite>,
    /// Each field whose parameter has a ValidityCondition: (field name,
    /// value, the condition's criteria, bound to the packet's values).
    pub validity: Vec<Validity>,
    /// Why the alarms, alarm contexts and ValidityConditions it can't
    /// evaluate were dropped: compiling refuses them unless
    /// `skip_unsupported` is set.
    pub dropped: Vec<Issue>,
    /// The algorithms it triggers and can evaluate.
    pub algorithms: Vec<Algorithm>,
    /// The hooks decoding or encoding it calls.
    pub hooks: Vec<Shared<Hook>>,
    /// A meta-command's significances in force (Table 4-20 of the
    /// Element Description): its DefaultSignificance, else its nearest
    /// base's, then each ContextSignificance, its own and then each
    /// base's in turn, each marked with the meta-command that gives it.
    /// Not part of the canonical text.
    pub significance: Vec<Significance>,
    /// A meta-command's verifiers, its bases' combined with its own as
    /// `--resolve-open verifier-inheritance` reads them. Not part of the
    /// canonical text.
    pub verifiers: Vec<Verifier>,
    /// A meta-command's transmission constraints, in the order
    /// `--resolve-open sending-inheritance` reads (contradictory 90). Not
    /// part of the canonical text.
    pub constraints: Vec<Constraint>,
    /// A meta-command's Interlock, its own or its nearest base's. Not
    /// part of the canonical text.
    pub interlock: Option<Interlock>,
    /// A meta-command's parameters to set, its bases' combined with its
    /// own as `--resolve-open parameter-to-set-inheritance` reads them.
    /// Not part of the canonical text.
    pub to_set: Vec<ParameterToSet>,
    /// A meta-command's parameters whose alarms it suspends, its own
    /// first, each replacing a base's for the same parameter. Not part of
    /// the canonical text.
    pub suspensions: Vec<AlarmSuspension>,
    /// Under `--resolve-open checksum-input:received`, a checksum field
    /// of the packet that a transform algorithm or checksum is given as
    /// an input, the first found: it has no value until the packet is
    /// written, after the algorithm has run, so encoding the packet fails
    /// with `Missing`, naming it, and decoding gives the value received.
    /// Not part of the canonical text.
    pub encode_missing: Option<Shared<Local>>,
    /// While compiling: whether it is being built, to find loops.
    pub building: bool,
    /// Whether it is a Message, which is tried after the containers
    /// derived from its container, rather than a container or
    /// meta-command derived from its base. Not part of the canonical
    /// text.
    pub message: bool,
    /// Whether its criteria compare its own entries, and so are tested
    /// once those are decoded, as `--resolve-open
    /// forward-condition:decode-then-test` reads them (contradictory 17),
    /// rather than before. Not part of the canonical text.
    pub criteria_after: bool,
    /// Whether an algorithm one of whose inputs a false ValidityCondition
    /// withholds doesn't run, its outputs absent, as `--resolve-open
    /// withheld-input:skip` asks, rather than running without it
    /// (`absent`). Not part of the canonical text.
    pub skip_withheld: bool,
    /// Whether it is a container of a CommandContainerSet or a
    /// meta-command, both in CommandMetaData, whose RestrictionCriteria the
    /// Element Description says are assertions whose values the system
    /// finds (660.1-G-2, 4.4.5.2.4.8, p. 4-168; incomplete 7). Not part of
    /// the canonical text.
    pub in_command_metadata: bool,
}
shared_record!(
    Node,
    "Node",
    [
        kind,
        key,
        name,
        abstract_ as "abstract",
        base,
        criteria,
        own_criteria,
        items,
        own_items,
        children,
        ident,
        fields,
        fixed,
        derived,
        checks,
        next_container,
        max_bytes,
        error,
        alarms,
        validity,
        dropped,
        algorithms,
        hooks
    ]
);

/// How decoding picks the packet among the containers or meta-commands
/// derived from one whose criteria hold, as `--resolve-open
/// derived-match` reads it (undefined 24 and 36).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivedPick {
    /// The first in document order, as `first` reads it, and `reject`,
    /// under which no two may both hold.
    First,
    /// The first in document order, failing with Ambiguous first where
    /// the criteria of more than one hold, as `runtime-error` reads it.
    RuntimeError,
    /// The one reached through the most derivations, each tried with its
    /// own entries decoded, failing with Ambiguous where two are equally
    /// deep, as `most-derived` reads it.
    MostDerived,
}

impl DerivedPick {
    /// Gives the pick a `derived-match` resolution makes.
    ///
    /// # Arguments
    ///
    /// * `resolution` - The resolution's name.
    ///
    /// # Returns
    ///
    /// The pick: `First` for `reject` and `first`.
    pub fn of(resolution: &str) -> Self {
        match resolution {
            "runtime-error" => Self::RuntimeError,
            "most-derived" => Self::MostDerived,
            _ => Self::First,
        }
    }
}

/// What decoding does when reading the entries of a container or
/// meta-command fails (Truncated and the like) while it is tried as the
/// packet, before its criteria are known to hold: under `--resolve-open
/// forward-condition:decode-then-test`, or `derived-match:most-derived`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrialError {
    /// The packet fails with that error: the restrictive choice.
    FailsPacket,
    /// The one tried counts as not matching, and the next is tried.
    CountsAsNoMatch,
}

/// What decoding does when reading a candidate's entries fails while it
/// is tried. Which of the two is meant is not yet decided; this one
/// constant chooses it for the run-time codec and for the generators,
/// which write only [`TrialError::FailsPacket`].
pub const TRIAL_ERROR: TrialError = TrialError::FailsPacket;

/// Writes a reference as XTCE does.
///
/// # Arguments
///
/// * `name`  - The value's name.
/// * `steps` - The steps into it.
///
/// # Returns
///
/// `name` followed by a `.member` or `[index]` for each step.
pub fn ref_text(name: &str, steps: &[Step]) -> String {
    let mut out = name.to_string();
    for s in steps {
        match s {
            Step::Name(n) => {
                out.push('.');
                out.push_str(n);
            }
            Step::Index(i) => out.push_str(&format!("[{i}]")),
        }
    }
    out
}

/// Flattens a list of items.
///
/// # Arguments
///
/// * `items` - The items.
/// * `inner` - Whether to put the contents of each Transform after it; false
///             for finding where items are on the wire.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The items, with the contents of conditional blocks spliced in,
/// recursively; each shares what the item it copies shares.
pub fn walk(items: &[Item], inner: bool, recs: &Records) -> Vec<Item> {
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::Cond(c) => out.extend(walk(&c.items, inner, recs)),
            Item::Transform(t) => {
                out.push(it.clone());
                if inner {
                    out.extend(walk(&t.get(recs).items, inner, recs));
                }
            }
            _ => out.push(it.clone()),
        }
    }
    out
}

/// Flattens items as [`walk`] does with `inner`, and goes on into the
/// entries of the copies of repeated containers among them, which codecs
/// decode and encode by those entries.
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The items, each list of copies followed by its copy's entries.
pub fn walk_copies(items: &[Item], recs: &Records) -> Vec<Item> {
    let mut out = Vec::new();
    for it in walk(items, true, recs) {
        let body = match &it {
            Item::Value(v) => {
                let l = v.local.get(recs);
                l.vtype.as_deref().and_then(copy_parts).map(|p| p.2)
            }
            _ => None,
        };
        let inner = body.map(|b| walk_copies(&b.items, recs));
        out.push(it);
        out.extend(inner.into_iter().flatten());
    }
    out
}

/// Gives the text of a set of criteria, as a Require or an error about
/// an include condition writes it.
///
/// # Arguments
///
/// * `terms` - The criteria.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Each one's text, joined by `and`.
pub fn and_text(terms: &[Term], recs: &Records) -> String {
    let t: Vec<String> = terms.iter().map(|t| t.text(recs)).collect();
    t.join(" and ")
}

impl Term {
    /// Gives the term as written, for messages.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// Its text.
    pub fn text(&self, recs: &Records) -> String {
        match self {
            Term::Criterion(t) => t.get(recs).text.clone(),
            Term::Custom(t) => t.get(recs).text.clone(),
            Term::AllOf(t) => t.get(recs).text.clone(),
            Term::AnyOf(t) => t.get(recs).text.clone(),
        }
    }

    /// Lists the comparisons of a term that holds when each of them
    /// does: a Criterion itself, or those of an AllOf, through any AllOf
    /// inside it, as an argument assignment to parts of an argument
    /// makes (see `compile::commands::Assignment`).
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The comparisons, in the term's order; none for a term that is, or
    /// holds, a Custom or AnyOf, which no list of comparisons each
    /// holding stands for.
    pub fn all_criteria(&self, recs: &Records) -> Vec<Shared<Criterion>> {
        match self {
            Term::Criterion(c) => vec![*c],
            Term::AllOf(a) => {
                let mut out = Vec::new();
                for t in &a.get(recs).terms {
                    let more = t.all_criteria(recs);
                    if more.is_empty() {
                        return Vec::new();
                    }
                    out.extend(more);
                }
                out
            }
            Term::Custom(_) | Term::AnyOf(_) => Vec::new(),
        }
    }

    /// Finds the values the term reads.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The Locals, in the term's order, repeats included.
    pub fn locals(&self, recs: &Records) -> Vec<Shared<Local>> {
        self.reads(recs).into_iter().map(|(l, _)| l).collect()
    }

    /// Finds the values the term reads, each with the path into it.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// Each Local and the path into it, in the term's order, repeats
    /// included.
    pub fn reads(&self, recs: &Records) -> Vec<(Shared<Local>, Vec<PathStep>)> {
        match self {
            Term::Criterion(t) => {
                let c = t.get(recs);
                let mut out: Vec<_> = c
                    .tried(false)
                    .map(|l| (l, c.path_of(l, false).to_vec()))
                    .collect();
                out.extend(
                    c.tried(true).map(|o| (o, c.path_of(o, true).to_vec())),
                );
                out
            }
            Term::Custom(t) => input_paths(&t.get(recs).inputs),
            Term::AllOf(t) => t
                .get(recs)
                .terms
                .iter()
                .flat_map(|x| x.reads(recs))
                .collect(),
            Term::AnyOf(t) => t
                .get(recs)
                .terms
                .iter()
                .flat_map(|x| x.reads(recs))
                .collect(),
        }
    }

    /// Finds the values that the custom criteria in the term give their
    /// functions.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// Their Locals, in the term's order, repeats included.
    pub fn custom_reads(&self, recs: &Records) -> Vec<Shared<Local>> {
        match self {
            Term::Criterion(_) => Vec::new(),
            Term::Custom(_) => self.locals(recs),
            Term::AllOf(t) => t
                .get(recs)
                .terms
                .iter()
                .flat_map(|x| x.custom_reads(recs))
                .collect(),
            Term::AnyOf(t) => t
                .get(recs)
                .terms
                .iter()
                .flat_map(|x| x.custom_reads(recs))
                .collect(),
        }
    }
}

impl Criterion {
    /// Gives the type of the value the criterion compares.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The type at its path, or its Local's.
    pub fn vtype<'r>(&'r self, recs: &'r Records) -> &'r Arc<VType> {
        match &self.target {
            Some(t) => t,
            None => self.local.get(recs).vt(),
        }
    }
}

impl Term {
    /// Finds a comparison in the term of a raw value that a value keeps
    /// beside the one it holds.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The first such comparison as written, or `None` if there is none.
    pub fn raw_read(&self, recs: &Records) -> Option<String> {
        self.raw_term(recs).map(str::to_string)
    }

    /// Says whether the term reads a checksum field, and so is checked
    /// once the packet's checks are: after they are verified on decoding,
    /// and written on encoding (`--resolve-open check-criteria:computed`).
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// True if it reads one.
    pub fn reads_check(&self, recs: &Records) -> bool {
        // Without allocating: decoding and encoding ask.
        let computed = |l: &Shared<Local>| l.get(recs).computed();
        match self {
            Term::Criterion(t) => {
                let c = t.get(recs);
                computed(&c.local) || c.other.as_ref().is_some_and(computed)
            }
            Term::Custom(t) => t
                .get(recs)
                .inputs
                .iter()
                .any(|i| matches!(i, Input::Value(l, ..) if computed(l))),
            Term::AllOf(t) => {
                t.get(recs).terms.iter().any(|x| x.reads_check(recs))
            }
            Term::AnyOf(t) => {
                t.get(recs).terms.iter().any(|x| x.reads_check(recs))
            }
        }
    }

    /// Says whether encoding checks the term, a packet's criterion, only
    /// once the packet's values are written, not before: one that reads
    /// a raw value, which a value has only once encoding has written it.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// True if it is checked after.
    pub fn checked_after(&self, recs: &Records) -> bool {
        self.raw_term(recs).is_some()
    }

    /// Finds the first comparison of a raw value in the term.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The comparison as written, or `None` if there is none.
    fn raw_term<'r>(&self, recs: &'r Records) -> Option<&'r str> {
        match self {
            Term::Criterion(t) => {
                let c = t.get(recs);
                (c.raw || c.other_raw).then_some(c.text.as_str())
            }
            Term::Custom(_) => None,
            Term::AllOf(t) => {
                t.get(recs).terms.iter().find_map(|x| x.raw_term(recs))
            }
            Term::AnyOf(t) => {
                t.get(recs).terms.iter().find_map(|x| x.raw_term(recs))
            }
        }
    }

    /// Finds every value the term reads.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// Each value with the member and element steps into it, in the
    /// term's order, as [`Term::reads`] gives them.
    pub fn paths(&self, recs: &Records) -> Vec<(Shared<Local>, Vec<PathStep>)> {
        self.reads(recs)
    }

    /// Finds every raw value the term compares.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    /// * `out`  - Given each value with the member and element steps into
    ///            it whose raw value is compared, in the term's order, but
    ///            for those it holds already.
    pub fn raw_paths(
        &self,
        recs: &Records,
        out: &mut Vec<(Shared<Local>, Vec<PathStep>)>,
    ) {
        let mut add = |x: (Shared<Local>, Vec<PathStep>)| {
            if !out.contains(&x) {
                out.push(x);
            }
        };
        match self {
            Term::Criterion(t) => {
                let c = t.get(recs);
                if c.raw {
                    add((c.local, c.path.clone()));
                }
                if let (Some(o), true) = (c.other, c.other_raw) {
                    add((o, c.other_path.clone()));
                }
            }
            Term::Custom(t) => input_raw_paths(&t.get(recs).inputs, out),
            Term::AllOf(t) => {
                for x in &t.get(recs).terms {
                    x.raw_paths(recs, out);
                }
            }
            Term::AnyOf(t) => {
                for x in &t.get(recs).terms {
                    x.raw_paths(recs, out);
                }
            }
        }
    }

    /// Finds the array elements the term reads, so that encoding can check
    /// those arrays' lengths before it indexes them.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// (value, path before the step, count) for each Index step with a
    /// count in the paths the term reads.
    pub fn indexes(
        &self,
        recs: &Records,
    ) -> Vec<(Shared<Local>, Vec<PathStep>, i64)> {
        let mut out = Vec::new();
        for (lc, path) in self.paths(recs) {
            for (k, s) in path.iter().enumerate() {
                if let PathStep::Index(Index { count: Some(n), .. }) = s {
                    out.push((lc, path[..k].to_vec(), *n));
                }
            }
        }
        out
    }
}

/// Lists the kept raw values a custom algorithm's inputs read.
///
/// # Arguments
///
/// * `inputs` - The inputs.
/// * `out`    - Gets each Local and path whose kept raw value an input
///              reads, once each.
pub fn input_raw_paths(
    inputs: &[Input],
    out: &mut Vec<(Shared<Local>, Vec<PathStep>)>,
) {
    for i in inputs {
        if let Input::Value(l, p, _, Some(RawInput::Kept)) = i {
            let x = (*l, p.clone());
            if !out.contains(&x) {
                out.push(x);
            }
        }
    }
}

/// Lists the values a custom algorithm's inputs read.
///
/// # Arguments
///
/// * `inputs` - The inputs.
///
/// # Returns
///
/// Each value input's Local and its path, in order.
fn input_paths(inputs: &[Input]) -> Vec<(Shared<Local>, Vec<PathStep>)> {
    inputs
        .iter()
        .filter_map(|i| match i {
            Input::Value(l, p, ..) => Some((*l, p.clone())),
            Input::Const(_) => None,
        })
        .collect()
}

impl Local {
    /// Finds a member or element whose raw value the value keeps.
    ///
    /// # Arguments
    ///
    /// * `path` - Its path into the value.
    ///
    /// # Returns
    ///
    /// Its place in [`Local::raw_members`], if the value keeps it.
    pub fn raw_member(&self, path: &[PathStep]) -> Option<usize> {
        self.raw_members.iter().position(|(p, _)| p == path)
    }

    /// Says whether encoding computes the value: it is not a field of the
    /// generated struct, and the run-time codec fills it in.
    ///
    /// # Returns
    ///
    /// True for a checksum field, unless encoding writes the value the
    /// program gives (`check-encode:caller-value`).
    pub fn computed(&self) -> bool {
        self.checksum && !self.caller_value
    }

    /// Gives the value's type.
    ///
    /// # Returns
    ///
    /// It.
    ///
    /// # Panics
    ///
    /// For a value with none yet, which only an aggregate's own value is
    /// while it is made.
    pub fn vt(&self) -> &Arc<VType> {
        self.vtype.as_ref().expect("a value with a type")
    }

    /// Gives the type of the generated packet's field for the value: the
    /// whole argument's where the packet holds part of it (see
    /// [`Local::whole`]), else the value's own.
    ///
    /// # Returns
    ///
    /// The type.
    ///
    /// # Panics
    ///
    /// For a value with no type yet, as [`Local::vt`] does.
    pub fn field_vt(&self) -> &Arc<VType> {
        match &self.whole {
            Some(w) => &w.vtype,
            None => self.vt(),
        }
    }

    /// Gives the value the generated packet's field for the value starts
    /// with: the whole argument's where the packet holds part of it (see
    /// [`Local::whole`]), else the value's own.
    ///
    /// # Returns
    ///
    /// The value, if it has one.
    pub fn field_initial(&self) -> Option<&Lit> {
        match &self.whole {
            Some(w) => w.initial.as_ref(),
            None => self.initial.as_ref(),
        }
    }
}

impl Node {
    /// Says whether the document marks the node abstract, whether or not
    /// `--resolve-open abstract-packet:pack` makes it a packet all the
    /// same (contradictory 61): unpacking or measuring it classifies a
    /// packet as one of the nodes derived from it, and it is never a
    /// concrete base (ambiguous 24).
    ///
    /// # Returns
    ///
    /// Whether it does.
    pub fn declared_abstract(&self) -> bool {
        self.abstract_ || self.abstract_packet
    }

    /// Lists the raw values that the packet's alarm and validity
    /// conditions compare and its algorithms read, which its record keeps
    /// when it is decoded.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// Each value with the member and element steps into it whose raw
    /// value is compared or read, once each: those of the alarms in order,
    /// then those of the validity conditions, then those of the
    /// algorithms.
    pub fn record_raws(
        &self,
        recs: &Records,
    ) -> Vec<(Shared<Local>, Vec<PathStep>)> {
        let n = self;
        let mut out = Vec::new();
        for site in &n.alarms {
            site.raw_paths(recs, &mut out);
        }
        for (_, _, ts) in &n.validity {
            for t in ts {
                t.raw_paths(recs, &mut out);
            }
        }
        for alg in &n.algorithms {
            alg.raw_paths(recs, &mut out);
        }
        out
    }
}

impl Shared<Node> {
    /// Lists this node and its bases.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The nodes, the root of the inheritance first and this one last.
    pub fn chain(&self, recs: &Records) -> Vec<Shared<Node>> {
        let mut out = vec![*self];
        let mut n = self.get(recs).base;
        while let Some(b) = n {
            n = b.get(recs).base;
            out.push(b);
        }
        out.reverse();
        out
    }

    /// Lists the items of this node and its bases.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The items, the root's first.
    pub fn all_items(&self, recs: &Records) -> Vec<Item> {
        self.chain(recs)
            .iter()
            .flat_map(|n| n.get(recs).items.clone())
            .collect()
    }

    /// Lists the items of this node's packet: those of its bases, its
    /// own, and those it has only as the packet (its `own_items`).
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The items, the root's first.
    pub fn packet_items(&self, recs: &Records) -> Vec<Item> {
        let mut out = self.all_items(recs);
        out.extend(self.get(recs).own_items.iter().cloned());
        out
    }

    /// Lists the criteria that hold for this node's packet.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// Those of its bases and its own, the root's first, then its
    /// own_criteria.
    pub fn all_criteria(&self, recs: &Records) -> Vec<Term> {
        let mut out: Vec<Term> = self
            .chain(recs)
            .iter()
            .flat_map(|n| n.get(recs).criteria.clone())
            .collect();
        out.extend(self.get(recs).own_criteria.clone());
        out
    }

    /// Lists the values of this node and its bases, which what follows
    /// them may use.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The Locals of their Values, in order.
    pub fn scope(&self, recs: &Records) -> Vec<Shared<Local>> {
        walk(&self.all_items(recs), true, recs)
            .into_iter()
            .filter_map(|i| match i {
                Item::Value(v) => Some(v.local),
                _ => None,
            })
            .collect()
    }

    /// Lists the arguments the program gives a meta-command that no entry
    /// of its packet places but an IncludeCondition compares, under
    /// `--resolve-open condition-unplaced-argument:argument-value`
    /// (undefined 171): its own and its bases' [`Node::given`], each
    /// once. One that a derived meta-command places, which
    /// `--resolve-open forward-condition:given-value` reads as an
    /// argument whose entry comes later (contradictory 79), is held by
    /// the packet, and left out. A decoder never holds the values listed,
    /// and so fails with Undecodable.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The arguments' values, bases' first.
    pub fn never_held(&self, recs: &Records) -> Vec<Shared<Local>> {
        let placed = self.scope(recs);
        let mut out: Vec<Shared<Local>> = Vec::new();
        for b in self.chain(recs) {
            for lc in &b.get(recs).given {
                let held = placed.iter().any(|p| p.same(lc));
                if !held && !out.iter().any(|g| g.same(lc)) {
                    out.push(*lc);
                }
            }
        }
        out
    }

    /// Lists every node that inherits from this one.
    ///
    /// # Arguments
    ///
    /// * `recs` - The records of the model.
    ///
    /// # Returns
    ///
    /// The children and their descendants, depth first, each child before
    /// its own descendants.
    pub fn descendants(&self, recs: &Records) -> Vec<Shared<Node>> {
        let mut out = Vec::new();
        for c in &self.get(recs).children {
            out.push(*c);
            out.extend(c.descendants(recs));
        }
        out
    }
}

/// How to find a FixedFrameStream's or VariableFrameStream's frames in a
/// stream of bits, and the container each frame is; or a CustomStream.
#[derive(Debug, Clone, Default)]
pub struct Stream {
    /// Its qualified name.
    pub key: String,
    /// Its generated type name.
    pub ident: String,
    /// The qualified name of each frame's container, or of its service.
    pub container: String,
    /// Whether its frames are of a fixed length.
    pub fixed: bool,
    /// Its PCM type.
    pub pcm: String,
    /// Whether its bits are inverted.
    pub inverted: bool,
    /// A fixed stream's frame length.
    pub frame_bits: i64,
    /// The sync pattern.
    pub pattern: Int,
    /// Where the pattern is compared.
    pub mask: Int,
    /// The pattern's length.
    pub pattern_bits: i64,
    /// The pattern's bit location in each frame.
    pub location: i64,
    /// The most bits of the pattern that may be wrong.
    pub max_errors: i64,
    /// How far the next frame's pattern may slip either way.
    pub aperture: i64,
    /// The frames with good patterns in a row it takes to lock.
    pub verify: i64,
    /// The frames it takes to lock again after a missed pattern.
    pub check: i64,
    /// With a `check` of 0, whether Check goes back to Lock at the time of
    /// the miss that took the stream there, under `--resolve-open
    /// check-zero:relock-at-once` (incomplete 40); false under
    /// `search-at-once`, where it goes on to Search then, and for any
    /// other `check`.
    pub check_relock: bool,
    /// Which frames are given, the reading of `--resolve-open
    /// frames-given` (undefined 188): `reject`, `locked-only` or
    /// `from-locking-frame`; empty where the stream has no sync states.
    pub frames_given: String,
    /// The bits searched in vain after which the bits are inverted, 0
    /// for never, under `--resolve-open auto-invert-count:bits-searched`.
    pub invert_after: i64,
    /// The failed Verify attempts after which the bits are inverted, 0
    /// for never, under `--resolve-open auto-invert-count:failed-verify`.
    pub invert_fails: i64,
    /// Whether losing the lock undoes AutoInvert's inversion, under
    /// `--resolve-open auto-invert-lock-loss:revert`.
    pub invert_revert: bool,
    /// What `inverted` and AutoInvert invert, under `--resolve-open
    /// invert-target` (undefined 29): the decoded bits when true
    /// (`decoded-bits`), the levels before decoding when false
    /// (`levels`).
    pub invert_bits: bool,
    /// Whether inverting the levels of an NRZ-M or NRZ-S stream inverts
    /// its starting level too, under `--resolve-open
    /// start-level:before-inversion` (undefined 184); false under
    /// `after-inversion`, where it is the level after the inversion, and
    /// where no level is inverted.
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1, under
    /// `--resolve-open start-level-value:one` (undefined 29); false under
    /// `zero`, and for another line code.
    pub start_one: bool,
    /// A variable stream's flag length.
    pub flag_bits: i64,
    /// Whether its flags are ones.
    pub flag_ones: bool,
    /// The most bits a variable stream's frame holds.
    pub max_bits: i64,
    /// What a variable stream does with a frame of more than `max_bits`,
    /// the reading of `--resolve-open frame-too-long` (undefined 193):
    /// `truncate` or `reject`; empty for another kind of stream.
    pub frame_too_long: String,
    /// The qualified names of a service's containers.
    pub service: Vec<String>,
    /// Whether it is a CustomStream.
    pub custom: bool,
    /// A CustomStream's DecodingAlgorithm.
    pub decoder: String,
    /// The stream whose output is its input, if any.
    pub feeder: Option<Mut<Stream>>,
    /// An InvertAlgorithm's name.
    pub inverter: String,
    /// The Constants of a CustomStream's DecodingAlgorithm's InputSet, in
    /// order, as its function is given them: each named, with no type.
    pub decoder_inputs: Vec<HookInput>,
    /// The Constants of an InvertAlgorithm's InputSet, in order.
    pub inverter_inputs: Vec<HookInput>,
    /// The text of each of `decoder_inputs`, as written.
    pub decoder_values: Vec<String>,
    /// The text of each of `inverter_inputs`, as written.
    pub inverter_values: Vec<String>,
}

impl Stream {
    /// Sizes the buffers of the stream's synchronizer, as the runtime's
    /// [`frame_sync_bits`](crate::packet::frame_sync_bits) and
    /// [`flag_sync_bits`](crate::packet::flag_sync_bits) say: what the
    /// generated stream types and the run-time codec's both hold.
    ///
    /// # Returns
    ///
    /// The most bits the synchronizer keeps, and the most bytes of one of
    /// the stream's frames; a negative field counts as 0.
    pub fn sync_capacity(&self) -> (usize, usize) {
        let u = |v: i64| usize::try_from(v).unwrap_or(0);
        if self.fixed {
            let bits = crate::packet::frame_sync_bits(
                u(self.frame_bits),
                u(self.pattern_bits),
                u(self.location),
                u(self.aperture),
                u(self.verify),
            );
            (bits, u(self.frame_bits).div_ceil(8))
        } else {
            let bits = crate::packet::flag_sync_bits(
                u(self.max_bits),
                u(self.flag_bits),
            );
            (bits, (u(self.max_bits) + 8) / 8)
        }
    }
}

value_record!(
    Stream,
    "Stream",
    [
        key,
        ident,
        container,
        fixed,
        pcm,
        inverted,
        frame_bits,
        pattern,
        mask,
        pattern_bits,
        location,
        max_errors,
        aperture,
        verify,
        check,
        check_relock,
        frames_given,
        invert_after,
        invert_fails,
        invert_revert,
        invert_bits,
        invert_start,
        start_one,
        flag_bits,
        flag_ones,
        max_bits,
        frame_too_long,
        service,
        custom,
        decoder,
        feeder,
        inverter,
        decoder_inputs,
        inverter_inputs,
        decoder_values,
        inverter_values
    ]
);

/// Says which streams feed one another in a loop.
///
/// # Arguments
///
/// * `lp`   - The streams in the loop, each fed by the next and the last by
///            the first.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The message, naming each stream, with `<-` for "is fed by".
pub fn stream_loop(lp: &[Mut<Stream>], recs: &Records) -> String {
    let names: Vec<String> = lp
        .iter()
        .chain(lp.first())
        .map(|s| s.get(recs).key.clone())
        .collect();
    format!("streams feed one another in a loop: {}", names.join(" <- "))
}

/// Lists a stream and the streams that feed it.
///
/// # Arguments
///
/// * `st`   - The stream.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The stream, then each feeder in turn.
///
/// # Errors
///
/// Cycle, if the streams feed one another in a loop.
pub fn stream_chain(
    st: &Mut<Stream>,
    recs: &Records,
) -> Result<Vec<Mut<Stream>>> {
    let mut out: Vec<Mut<Stream>> = Vec::new();
    let mut s = Some(*st);
    while let Some(x) = s {
        if let Some(i) = out.iter().position(|o| o.same(&x)) {
            return Err(Error::Cycle(stream_loop(&out[i..], recs).into()));
        }
        s = x.get(recs).feeder;
        out.push(x);
    }
    Ok(out)
}

/// Lists the functions the application gives a stream's type, through
/// its chain of feeders.
///
/// # Arguments
///
/// * `st`   - The stream.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// `("decode", s)` for each CustomStream `s` of the chain, then
/// `("invert", s)` for each stream with an InvertAlgorithm.
///
/// # Errors
///
/// Cycle, if the streams feed one another in a loop.
pub fn stream_functions(
    st: &Mut<Stream>,
    recs: &Records,
) -> Result<Vec<(&'static str, Mut<Stream>)>> {
    let chain = stream_chain(st, recs)?;
    let decode = chain
        .iter()
        .filter(|s| s.get(recs).custom)
        .map(|s| ("decode", *s));
    let invert = chain
        .iter()
        .filter(|s| !s.get(recs).inverter.is_empty())
        .map(|s| ("invert", *s));
    Ok(decode.chain(invert).collect())
}

/// Dispatch over every concrete node in one inheritance tree.
#[derive(Debug, Clone)]
pub struct Kind {
    /// Its generated type name.
    pub ident: String,
    /// The tree's root.
    pub root: Shared<Node>,
    /// Its concrete nodes.
    pub members: Vec<Shared<Node>>,
    /// The largest packet of any of them.
    pub max_bytes: i64,
}
shared_record!(Kind, "Kind", [ident, root, members, max_bytes]);

/// One step of a BlockMetaCommand: a meta-command to send, with the
/// argument values the step gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockStep {
    /// The meta-command's key, its SpaceSystems' names and then its own;
    /// a MetaCommandRef named in the step is followed to the meta-command
    /// it imports.
    pub command: Vec<String>,
    /// The step's own argument values, as `(argument, value)` in the
    /// order written; the meta-command's ArgumentAssignments and initial
    /// values give the others. Under `--resolve-open
    /// block-step-override:step`, one may be for an argument an
    /// ArgumentAssignment fixes, and takes the assignment's place.
    pub arguments: Vec<(String, String)>,
}

/// A BlockMetaCommand: meta-commands to be sent as one unit, in order,
/// reported as data; sending them is the application's.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// Its key, its SpaceSystems' names and then its own.
    pub key: Vec<String>,
    /// Its path, from the top SpaceSystem, such as `/Sat/Valve`.
    pub path: String,
    /// Its steps, in order; a meta-command may appear in more than one.
    pub steps: Vec<BlockStep>,
}

/// A mission's resolved model, which the code is generated from.
#[derive(Debug)]
pub struct Mission {
    /// The mission's name: its last document's root SpaceSystem's.
    pub name: String,
    /// The root SpaceSystem of each document, in the order given.
    pub spaces: Vec<String>,
    /// The documents, as the generated header names them.
    pub source: String,
    /// The enumerations the generated code uses.
    pub types: Vec<Arc<VType>>,
    /// The aggregates the generated code uses, inner ones first.
    pub aggregates: Vec<Arc<VType>>,
    /// The integer and float types with a ToString the generated code
    /// uses, each named for the constant holding its NumberFormat.
    pub formats: Vec<Arc<VType>>,
    /// The supported concrete nodes, in document order.
    pub nodes: Vec<Shared<Node>>,
    /// The dispatch over each inheritance tree.
    pub kinds: Vec<Shared<Kind>>,
    /// The roots of the trees behind `kinds`.
    pub roots: Vec<Shared<Node>>,
    /// What was left out, and why, each setting it names marked as
    /// [`crate::setting`] describes: [`crate::setting::render`] gives
    /// the text a front end shows.
    pub skipped: Vec<String>,
    /// What the documents allow that generated code can only guess at.
    /// A setting a warning names, such as `--leap-seconds`, is marked, as
    /// an [`Issue`]'s message holds it: [`crate::setting::render`] names
    /// it in a front end's terms.
    pub warnings: Vec<String>,
    /// The values whose alarms depend on earlier samples.
    pub monitored: Vec<Watched>,
    /// The streams.
    pub streams: Vec<Mut<Stream>>,
    /// The hooks, in the order made.
    pub hooks: Vec<Shared<Hook>>,
    /// The records that the model's handles are indices into.
    pub recs: Records,
    /// The resolutions of what XTCE leaves open that differ from the
    /// defaults, as `issue:resolution`: not part of the model the canonical
    /// text writes, but the generated code's header names them.
    pub resolve_open: Vec<String>,
    /// The resolutions the generated code's header names: those that
    /// differ from the defaults and those a `tcsxtce-<major>` chose, each
    /// as `issue:resolution` or `issue:tcsxtce-<major> (resolution)`.
    pub resolve_named: Vec<String>,
    /// The departures from XTCE that `--match-implementation` copies, as
    /// `departure:implementation`, which the generated code's header
    /// names.
    pub match_named: Vec<String>,
    /// The automata of the restrictionPatterns of the strings the
    /// generated code holds, each once, in the order first used: the
    /// generated code names each by its place here. Not in the dump: each
    /// type's `pattern` is.
    pub patterns: Vec<Arc<Dfa>>,
    /// The BlockMetaCommands, in document order.
    pub blocks: Vec<Block>,
    /// The names MetaCommandRefs give meta-commands, as `(name, key)`:
    /// the key a MetaCommandRef has in its SpaceSystem, and that of the
    /// meta-command it imports, which is compiled only where defined.
    pub command_refs: Vec<(Vec<String>, Vec<String>)>,
    /// The values that conditions read from the current value table (CVT),
    /// each with the packet whose decoding, encoding or alarms read it;
    /// empty unless the mission was read for the run-time codec. Not part
    /// of the model the parsers compare.
    pub table_reads: Vec<TableRead>,
}
value_record!(
    Mission,
    "Mission",
    [
        name, spaces, source, types, aggregates, nodes, kinds, roots, skipped,
        warnings, monitored, streams, hooks
    ]
);

/// A value that a condition reads from the current value table (CVT):
/// a parameter its packet doesn't hold before the condition (undefined
/// 168). The run-time codec binds it to the parameter's slot when the
/// mission is read and copies the table's value into it before the packet
/// is decoded or encoded.
#[derive(Debug, Clone)]
pub struct TableRead {
    /// The value the condition reads: its key is the parameter's, its
    /// type the scalar's, and its [`Local::table`] the path to the scalar.
    pub local: Shared<Local>,
    /// The packet being compiled when the condition was: the container or
    /// meta-command whose entries, criteria or alarms hold it. Decoding
    /// or encoding the packet, or a packet derived from it, reads the
    /// table.
    pub node: Shared<Node>,
}

/// Every shared record of a model, each kind in a table of its own, which
/// the records' handles ([`Shared`] and [`Mut`]) are indices into. The
/// parser adds to and changes the tables while it builds the model;
/// once built they are only read, so a model may be shared between
/// threads, and it holds no cycles of references: dropping the tables
/// frees it.
#[derive(Debug, Default)]
pub struct Records {
    /// The values a node's fields and items hold.
    pub locals: Vec<Local>,
    /// The containers, meta-commands and messages.
    pub nodes: Vec<Node>,
    /// The functions an application supplies.
    pub hooks: Vec<Hook>,
    /// The references to values that a dynamic size or input reads.
    pub value_refs: Vec<ValueRef>,
    /// The comparisons of criteria.
    pub criteria: Vec<Criterion>,
    /// The criteria that all must hold.
    pub all_ofs: Vec<AllOf>,
    /// The criteria of which one must hold.
    pub any_ofs: Vec<AnyOf>,
    /// The custom algorithms of criteria.
    pub customs: Vec<Custom>,
    /// The transformed containers.
    pub transforms: Vec<Transform>,
    /// The values read in segments.
    pub segments: Vec<Segment>,
    /// The checksums and other checks.
    pub checks: Vec<Check>,
    /// The streams.
    pub streams: Vec<Stream>,
    /// The dispatches over inheritance trees.
    pub kinds: Vec<Kind>,
}

impl Records {
    /// No records, for a model with none.
    pub const EMPTY: Records = Records {
        locals: Vec::new(),
        nodes: Vec::new(),
        hooks: Vec::new(),
        value_refs: Vec::new(),
        criteria: Vec::new(),
        all_ofs: Vec::new(),
        any_ofs: Vec::new(),
        customs: Vec::new(),
        transforms: Vec::new(),
        segments: Vec::new(),
        checks: Vec::new(),
        streams: Vec::new(),
        kinds: Vec::new(),
    };
}

/// Says which of [`Records`]' tables holds each kind of record.
macro_rules! holds {
    ($($t:ty => $f:ident),* $(,)?) => {
        $(
            impl crate::dump::Holds<$t> for Records {
                #[inline]
                fn records(&self) -> &Vec<$t> {
                    &self.$f
                }

                #[inline]
                fn records_mut(&mut self) -> &mut Vec<$t> {
                    &mut self.$f
                }
            }
        )*
    };
}

holds!(
    Local => locals,
    Node => nodes,
    Hook => hooks,
    ValueRef => value_refs,
    Criterion => criteria,
    AllOf => all_ofs,
    AnyOf => any_ofs,
    Custom => customs,
    Transform => transforms,
    Segment => segments,
    Check => checks,
    Stream => streams,
    Kind => kinds,
);
