//! Wraps generated code to a maximum line width, as the Python binding
//! generator's `wrap`, which this replaced, did.
//!
//! The generators build each statement on one line and call [`wrap`] on
//! the finished text, so that every line fits in [`WIDTH`] columns where it
//! can:
//!
//! - comments and docstrings are rewrapped at spaces, and a comment after
//!   code moves to its own lines above the code;
//! - a code line is broken after a comma, a semicolon or an opening
//!   bracket, or before `&&`, `||` (C and C++) or `and`, `or`, `if`,
//!   `else`, `for` (Python), with continuation lines indented 8 columns
//!   past the line's own indentation;
//! - Python breaks only inside brackets, so a Python assignment or
//!   `return` that can't break otherwise has its value put in parentheses;
//! - a string literal too long to fit is split into adjacent literals,
//!   which C, C++ and Python join back together.
//!
//! For Rust, rustfmt lays out the code; [`wrap`] rewraps the comments and
//! breaks only code lines that rustfmt left too long.
//!
//! A line that can't be broken, such as one holding a single long word, is
//! left as it is. Python is then laid out in the compact aligned style of
//! the hand-written code (see [`crate::pyalign`]).
//!
//! Lengths and indices count characters, as Python's do.

use crate::pyalign;
use crate::pystr::{
    self, chars, find, indent_len, lstrip, rfind, rstrip, slice,
    starts_with_at, strip, text,
};

/// The project's line width.
pub const WIDTH: usize = 80;

/// What continuation lines add to the indentation of the line they
/// continue.
const CONTINUATION: usize = 8;

/// The brackets that open.
const OPEN: &str = "([{";

/// The brackets that close.
const CLOSE: &str = ")]}";

/// The C and C++ operators a line may break before.
const C_OPERATORS: [&str; 2] = ["&&", "||"];

/// The Python keywords a line may break before.
const PY_KEYWORDS: [&str; 5] = ["and", "or", "if", "else", "for"];

/// The longest piece of a long Rust string literal that
/// [`split_rust_strings`] leaves on one line.
const RUST_PIECE: usize = 40;

/// The language of the code being wrapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// C and C++.
    C,
    /// Python.
    Python,
    /// Rust.
    Rust,
}

/// Wraps the lines of `text` that are wider than `width`.
///
/// # Arguments
///
/// * `text`  - The code.
/// * `lang`  - Its language.
/// * `width` - The widest a line may be.
///
/// # Returns
///
/// The code, wrapped; Python is also laid out in the aligned style when
/// `width` is pyalign's.
///
/// # Panics
///
/// Panics if laying out Python would change what it means, which would be
/// a bug in [`crate::pyalign`]; the Python raises `ValueError` there.
pub fn wrap(text: &str, lang: Lang, width: usize) -> String {
    let mut w = Wrapper::new(lang, width);
    let mut out: Vec<String> = Vec::new();
    for line in text.split('\n') {
        out.extend(w.line(&chars(line)));
    }
    let text = out.join("\n");
    if lang == Lang::Python && width == pyalign::WIDTH {
        // Lay out the statements that now span lines as hand-written
        // Python is: continuation lines under the brackets they continue.
        return pyalign::align(&text).unwrap_or_else(|e| panic!("{e}"));
    }
    text
}

/// Indents C with tabs: turns each line's leading spaces into tabs, eight
/// columns each, with any spaces left over kept after them, as
/// clang-format's `UseTab: ForContinuationAndIndentation` does. Whitespace
/// within a line is alignment, and is left as it is; a line of nothing but
/// spaces is left empty. Run after [`wrap`], which measures a line's
/// indentation column for column, so that each line ends where it did.
///
/// # Arguments
///
/// * `text` - The code, indented with spaces.
///
/// # Returns
///
/// The code, indented with tabs.
pub fn tabify(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let body = line.trim_start_matches(' ');
            if body.is_empty() {
                return String::new();
            }
            let n = line.len() - body.len();
            format!("{}{}{body}", "\t".repeat(n / 8), " ".repeat(n % 8))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A string literal a line holds.
#[derive(Debug, Clone)]
struct StrLit {
    /// Where it starts.
    start: usize,
    /// Just past its end.
    end: usize,
    /// Its prefix, such as `f`.
    prefix: String,
    /// Its quote.
    quote: &'static str,
}

/// What one line of code holds, as far as wrapping it is concerned.
#[derive(Debug, Default)]
struct Scan {
    /// Where each piece of the line may start on a new line: (index,
    /// bracket depth there).
    breaks: Vec<(usize, usize)>,
    /// Other places it may start, used only when none of the above fit.
    fallbacks: Vec<(usize, usize)>,
    /// Breaks before the statement of an `if (...)` and the like, which
    /// win over later breaks.
    statements: Vec<usize>,
    /// The string literals.
    strings: Vec<StrLit>,
    /// Where a comment after the code starts, if one does.
    comment: Option<usize>,
}

/// Wraps a file line by line, carrying what each line leaves open.
struct Wrapper {
    /// The file's language.
    lang: Lang,
    /// The widest a line may be.
    width: usize,
    /// The brackets open.
    depth: usize,
    /// Whether a C block comment is open.
    block: bool,
    /// The quotes of the Python triple-quoted string open, if one is.
    triple: Option<&'static str>,
    /// The indentation for the next line of a Rust string literal that
    /// continues after a backslash, if one does.
    rust_string: Option<Vec<char>>,
    /// Whether the language joins adjacent string literals, so that a long
    /// one may be split into two: not when Rust code is broken as C.
    join_strings: bool,
}

/// Makes a run of spaces.
///
/// # Arguments
///
/// * `n` - How many.
///
/// # Returns
///
/// The spaces.
fn spaces(n: usize) -> String {
    " ".repeat(n)
}

/// Joins pieces of text into a line.
///
/// # Arguments
///
/// * `parts` - The pieces.
///
/// # Returns
///
/// The line.
fn join(parts: &[&[char]]) -> Vec<char> {
    parts.concat()
}

impl Wrapper {
    /// Starts wrapping a file.
    ///
    /// # Arguments
    ///
    /// * `lang`  - Its language.
    /// * `width` - The widest a line may be.
    ///
    /// # Returns
    ///
    /// The wrapper.
    fn new(lang: Lang, width: usize) -> Self {
        Wrapper {
            lang,
            width,
            depth: 0,
            block: false,
            triple: None,
            rust_string: None,
            join_strings: true,
        }
    }

    /// Says whether the file is Python.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn py(&self) -> bool {
        self.lang == Lang::Python
    }

    // -- lines --

    /// Wraps one line, given what the lines before it left open.
    ///
    /// # Arguments
    ///
    /// * `line` - The line, without its newline.
    ///
    /// # Returns
    ///
    /// The lines it becomes.
    fn line(&mut self, line: &[char]) -> Vec<String> {
        if self.lang == Lang::Rust {
            return self.rust(line);
        }
        if self.lang == Lang::C && self.block {
            return self.c_block(line);
        }
        if self.py() && self.triple.is_some() {
            return self.docstring_body(line);
        }
        let stripped = strip(line);
        let indent = &line[..indent_len(line)];
        if self.lang == Lang::C {
            if starts_with_at(stripped, 0, "//") {
                return self.comment(line, indent, "// ", &stripped[2..]);
            }
            if starts_with_at(stripped, 0, "/*") {
                return self.c_block_start(line, indent, stripped);
            }
            if starts_with_at(stripped, 0, "#") {
                // Preprocessor lines would need a backslash at each break.
                self.scan(line);
                return vec![text(line)];
            }
        } else {
            if starts_with_at(stripped, 0, "#") {
                return self.comment(line, indent, "# ", &stripped[1..]);
            }
            if let Some((quote, end)) = docstring_opening(stripped) {
                return self
                    .docstring_start(line, indent, stripped, quote, end);
            }
        }
        self.code(line, indent)
    }

    /// Wraps one line of Rust that rustfmt has laid out: rewraps a comment
    /// that is too long and breaks code rustfmt left too long.
    ///
    /// # Arguments
    ///
    /// * `line` - The line.
    ///
    /// # Returns
    ///
    /// The lines it becomes; the line itself if it fits or holds a char
    /// literal, a lifetime or a continued string.
    fn rust(&mut self, line: &[char]) -> Vec<String> {
        let mut line = line.to_vec();
        if let Some(lead) = self.rust_string.take() {
            // Rust skips the whitespace that starts a continued string line.
            line = join(&[&lead, lstrip(&line)]);
        }
        let line = &line[..];
        let stripped = strip(line);
        if !starts_with_at(stripped, 0, "//") && rust_continues(line) {
            let mut lead = line[..indent_len(line)].to_vec();
            lead.extend(std::iter::repeat_n(' ', CONTINUATION));
            self.rust_string = Some(lead);
        }
        let marker = rust_comment_marker(stripped);
        if line.len() <= self.width {
            return vec![text(line)];
        }
        let indent = &line[..indent_len(line)];
        match marker {
            None => {
                // Code rustfmt couldn't lay out. Rust allows a newline
                // between any two tokens, so break it as C would, unless it
                // holds a char literal or a lifetime, which the C scanner
                // would misread, or continues a string.
                if line.contains(&'\'') || self.rust_string.is_some() {
                    return vec![text(line)];
                }
                let mut c = Wrapper::new(Lang::C, self.width);
                c.join_strings = false;
                c.code(line, indent)
            }
            Some((m, end)) => {
                let marker = format!("{m} ");
                self.comment(line, indent, &marker, &stripped[end..])
            }
        }
    }

    // -- comments --

    /// Rewraps a `//` or `#` comment line that is too long.
    ///
    /// # Arguments
    ///
    /// * `line`   - The line.
    /// * `indent` - Its indentation.
    /// * `marker` - The comment marker and its space, repeated on each
    ///              line.
    /// * `body`   - The comment's text.
    ///
    /// # Returns
    ///
    /// The lines it becomes.
    fn comment(
        &self,
        line: &[char],
        indent: &[char],
        marker: &str,
        body: &[char],
    ) -> Vec<String> {
        if line.len() <= self.width {
            return vec![text(line)];
        }
        let lead = format!("{}{marker}", text(indent));
        fill(strip(body), &lead, &lead, self.width)
    }

    /// Wraps a line that starts a block comment: `/* ... */` or `/* ...`.
    ///
    /// # Arguments
    ///
    /// * `line`     - The line.
    /// * `indent`   - Its indentation.
    /// * `stripped` - The line without its indentation.
    ///
    /// # Returns
    ///
    /// The lines it becomes; the line itself if it fits or code follows
    /// the comment.
    fn c_block_start(
        &mut self,
        line: &[char],
        indent: &[char],
        stripped: &[char],
    ) -> Vec<String> {
        let end = find(stripped, "*/", 2);
        if let Some(e) = end {
            if !strip(slice(stripped, e + 2, stripped.len())).is_empty() {
                // Code follows the comment; leave it alone.
                self.scan(line);
                return vec![text(line)];
            }
        }
        self.block = end.is_none();
        if line.len() <= self.width {
            return vec![text(line)];
        }
        let body = match end {
            Some(e) => slice(stripped, 2, e),
            None => &stripped[2..],
        };
        let ind = text(indent);
        let lines = fill(
            strip(body),
            &format!("{ind}/* "),
            &format!("{ind} * "),
            self.width,
        );
        match end {
            Some(_) => close(lines, " */", &format!("{ind} "), self.width),
            None => lines,
        }
    }

    /// Wraps a line inside a block comment.
    ///
    /// # Arguments
    ///
    /// * `line` - The line.
    ///
    /// # Returns
    ///
    /// The lines it becomes; the line itself if it fits or doesn't start
    /// with `*`.
    fn c_block(&mut self, line: &[char]) -> Vec<String> {
        let stripped = strip(line);
        let closed = pystr::contains(stripped, "*/");
        if closed {
            self.block = false;
        }
        if line.len() <= self.width || !starts_with_at(stripped, 0, "*") {
            return vec![text(line)];
        }
        let indent = text(&line[..indent_len(line)]);
        let mut body = &stripped[1..];
        if closed {
            body = &body[..py_end(body.len(), rfind(body, "*/"))];
        }
        let lead = format!("{indent}* ");
        let lines = fill(strip(body), &lead, &lead, self.width);
        if closed {
            return close(lines, " */", &indent, self.width);
        }
        lines
    }

    /// Wraps a line that starts a Python triple-quoted string.
    ///
    /// # Arguments
    ///
    /// * `line`     - The line.
    /// * `indent`   - Its indentation.
    /// * `stripped` - The line without its indentation.
    /// * `quote`    - The string's quotes.
    /// * `open_end` - Where its prefix and opening quotes end.
    ///
    /// # Returns
    ///
    /// The lines it becomes; the line itself if it fits or code follows
    /// the string.
    fn docstring_start(
        &mut self,
        line: &[char],
        indent: &[char],
        stripped: &[char],
        quote: &'static str,
        open_end: usize,
    ) -> Vec<String> {
        let rest = &stripped[open_end..];
        let end = find(rest, quote, 0);
        if let Some(e) = end {
            if !strip(slice(rest, e + 3, rest.len())).is_empty() {
                return vec![text(line)]; // code follows the string
            }
        }
        if end.is_none() {
            self.triple = Some(quote);
        }
        if line.len() <= self.width {
            return vec![text(line)];
        }
        let ind = text(indent);
        let opening = format!("{ind}{}", text(&stripped[..open_end]));
        let body = match end {
            Some(e) => &rest[..e],
            None => rest,
        };
        let lines = fill(strip(body), &opening, &ind, self.width);
        match end {
            Some(_) => close(lines, quote, &ind, self.width),
            None => lines,
        }
    }

    /// Wraps a line inside a Python triple-quoted string.
    ///
    /// # Arguments
    ///
    /// * `line` - The line.
    ///
    /// # Returns
    ///
    /// The lines it becomes; the line itself if it fits, is blank or has
    /// code after the closing quotes.
    fn docstring_body(&mut self, line: &[char]) -> Vec<String> {
        let quote = self.triple.expect("a triple-quoted string is open");
        let end = find(line, quote, 0);
        if let Some(e) = end {
            self.triple = None;
            if !strip(slice(line, e + 3, line.len())).is_empty() {
                return vec![text(line)];
            }
        }
        if line.len() <= self.width || strip(line).is_empty() {
            return vec![text(line)];
        }
        let indent = text(&line[..indent_len(line)]);
        let body = match end {
            Some(e) => &line[..e],
            None => line,
        };
        let lines = fill(strip(body), &indent, &indent, self.width);
        match end {
            Some(_) => close(lines, quote, &indent, self.width),
            None => lines,
        }
    }

    // -- code --

    /// Wraps a line of code, moving a comment after the code to its own
    /// lines above it.
    ///
    /// # Arguments
    ///
    /// * `line`   - The line.
    /// * `indent` - Its indentation.
    ///
    /// # Returns
    ///
    /// The lines it becomes.
    fn code(&mut self, line: &[char], indent: &[char]) -> Vec<String> {
        let start_depth = self.depth;
        let mut scan = self.scan(line);
        if line.len() <= self.width {
            return vec![text(line)];
        }
        let mut lines: Vec<String> = Vec::new();
        let mut line = line;
        if let Some(at) = scan.comment {
            // Move the comment above the code.
            let code = rstrip(&line[..at]);
            let comment = &line[at..];
            let ind = text(indent);
            if self.lang == Lang::C && starts_with_at(comment, 0, "/*") {
                let e = py_end(comment.len(), rfind(comment, "*/"));
                let body = strip(slice(comment, 2, e));
                let first = format!("{ind}/* ");
                let rest = format!("{ind} * ");
                let filled = fill(body, &first, &rest, self.width);
                lines.extend(close(
                    filled,
                    " */",
                    &format!("{ind} "),
                    self.width,
                ));
            } else {
                let (marker, body) = if self.lang == Lang::C {
                    ("// ", slice(comment, 2, comment.len()))
                } else {
                    ("# ", slice(comment, 1, comment.len()))
                };
                let lead = format!("{ind}{marker}");
                lines.extend(fill(strip(body), &lead, &lead, self.width));
            }
            line = code;
            self.depth = start_depth;
            scan = self.scan(line);
            if line.len() <= self.width {
                lines.push(text(line));
                return lines;
            }
        }
        let end_depth = self.depth;
        let mut broken = self.brk(line, indent, start_depth, scan);
        if self.py() && widest(&broken) > self.width {
            if let Some(wrapped) = self.parenthesize(line, indent, start_depth)
            {
                if widest(&wrapped) < widest(&broken) {
                    broken = wrapped;
                }
            }
        }
        self.depth = end_depth;
        lines.extend(broken);
        lines
    }

    /// Breaks a code line into pieces that fit, where it can.
    ///
    /// # Arguments
    ///
    /// * `line`        - The line.
    /// * `indent`      - Its indentation.
    /// * `start_depth` - The bracket depth at its start.
    /// * `scan`        - What [`Wrapper::scan`] found in it.
    ///
    /// # Returns
    ///
    /// The pieces, continuation lines indented [`CONTINUATION`] columns
    /// further; a piece that can't be broken is left too long.
    fn brk(
        &mut self,
        line: &[char],
        indent: &[char],
        start_depth: usize,
        scan: Scan,
    ) -> Vec<String> {
        let mut line = line.to_vec();
        let mut scan = scan;
        let cont = indent.len() + CONTINUATION;
        let need_depth = usize::from(self.py());
        let select = |v: &[(usize, usize)]| -> Vec<usize> {
            v.iter()
                .filter(|&&(_, d)| d >= need_depth)
                .map(|&(p, _)| p)
                .collect()
        };
        let mut breaks = select(&scan.breaks);
        let mut fallbacks = select(&scan.fallbacks);
        let mut out: Vec<String> = Vec::new();
        let mut s = 0; // where the current piece starts
        let width = self.width;
        loop {
            let lead = if s == 0 { 0 } else { cont };
            let tail = rstrip(slice(&line, s, line.len()));
            if lead + tail.len() <= width {
                out.push(format!("{}{}", spaces(lead), text(tail)));
                return out;
            }
            let fits = |ps: &[usize], line: &[char]| -> Vec<usize> {
                ps.iter()
                    .copied()
                    .filter(|&p| {
                        p > s && lead + rstrip(slice(line, s, p)).len() <= width
                    })
                    .collect()
            };
            let mut fit = fits(&breaks, &line);
            if fit.is_empty() {
                fit = fits(&fallbacks, &line);
            }
            let preferred =
                fit.iter().copied().rfind(|p| scan.statements.contains(p));
            let p = if let Some(p) = preferred {
                p
            } else if let Some(&p) = fit.last() {
                p
            } else {
                let split =
                    self.split_string(&line, s, lead, &scan, need_depth);
                if let Some(k) = split {
                    // Split a long string literal and start over on the
                    // rest of the line.
                    self.depth = start_depth;
                    let lit = string_at(&scan, k);
                    let quote = chars(lit.quote);
                    let resume =
                        chars(&format!(" {}{}", lit.prefix, lit.quote));
                    line = join(&[&line[..k], &quote, &resume, &line[k..]]);
                    scan = self.rescan(&line, start_depth);
                    breaks = select(&scan.breaks);
                    fallbacks = select(&scan.fallbacks);
                    continue;
                }
                let later =
                    breaks.iter().chain(&fallbacks).filter(|&&b| b > s).min();
                match later {
                    None => {
                        let piece = rstrip(slice(&line, s, line.len()));
                        out.push(self.piece(piece, lead, indent));
                        return out;
                    }
                    Some(&p) => p,
                }
            };
            out.push(self.piece(rstrip(slice(&line, s, p)), lead, indent));
            s = p;
            while s < line.len() && line[s] == ' ' {
                s += 1;
            }
        }
    }

    /// Indents a continuation piece, less than usual if that makes it fit,
    /// but never less than the line it continues.
    ///
    /// # Arguments
    ///
    /// * `piece`  - The piece.
    /// * `lead`   - The usual indentation.
    /// * `indent` - The indentation of the line it continues.
    ///
    /// # Returns
    ///
    /// The indented piece.
    fn piece(&self, piece: &[char], lead: usize, indent: &[char]) -> String {
        let mut lead = lead;
        if lead > indent.len() && lead + piece.len() > self.width {
            let room = self.width as isize - piece.len() as isize;
            lead = (indent.len() as isize).max(room) as usize;
        }
        format!("{}{}", spaces(lead), text(piece))
    }

    /// Scans a line again from the bracket depth at its start.
    ///
    /// # Arguments
    ///
    /// * `line`        - The line.
    /// * `start_depth` - The bracket depth at its start.
    ///
    /// # Returns
    ///
    /// What [`Wrapper::scan`] finds in it.
    fn rescan(&mut self, line: &[char], start_depth: usize) -> Scan {
        self.depth = start_depth;
        self.scan(line)
    }

    /// Finds where to split a string literal that runs past the width in
    /// the piece starting at `s`.
    ///
    /// # Arguments
    ///
    /// * `line`       - The line.
    /// * `s`          - Where the piece starts.
    /// * `lead`       - The piece's indentation.
    /// * `scan`       - What [`Wrapper::scan`] found in the line.
    /// * `need_depth` - The bracket depth a break needs (1 in Python).
    ///
    /// # Returns
    ///
    /// The index to split at, after a space or a separator if there is
    /// one, never inside an escape or an f-string field; None if no literal
    /// there can be split.
    fn split_string(
        &self,
        line: &[char],
        s: usize,
        lead: usize,
        scan: &Scan,
        need_depth: usize,
    ) -> Option<usize> {
        // Rust doesn't join adjacent literals: its long ones are split
        // with backslash-newlines instead, by split_rust_strings and
        // split_wide_rust_strings.
        if !self.join_strings {
            return None;
        }
        // Room for the closing quote.
        let limit = s as isize + self.width as isize - lead as isize - 1;
        for lit in &scan.strings {
            let start = lit.start;
            if start < s || start as isize >= limit {
                continue;
            }
            let limit = limit as usize;
            // The literal, with what follows it up to the next break, must
            // overflow.
            let nxt = scan
                .breaks
                .iter()
                .chain(&scan.fallbacks)
                .map(|&(p, _)| p)
                .filter(|&p| p > lit.end)
                .chain([line.len()])
                .min()
                .unwrap_or(line.len());
            if lead + rstrip(slice(line, s, nxt)).len() <= self.width {
                continue;
            }
            if lit.quote.len() == 3
                || (self.py() && depth_at(scan, start) < need_depth)
            {
                return None;
            }
            let content = start + pystr::len(&lit.prefix) + lit.quote.len();
            if (limit as isize) - (content as isize) < 8 {
                return None; // too little would stay on this line
            }
            // Prefer splitting after a space or a separator.
            let mut k = limit;
            let mut j = limit;
            while j > content + 8 {
                let before = line.get(j - 1).copied().unwrap_or('\0');
                let at = line.get(j).copied().unwrap_or('\0');
                if " |,;./".contains(before) && at != ' ' {
                    k = j;
                    break;
                }
                j -= 1;
            }
            let k_max = lit.end as isize - lit.quote.len() as isize - 1;
            let mut k = (k as isize).min(k_max);
            let is_f = lit.prefix.to_lowercase().contains('f');
            while k > content as isize
                && (in_escape(line, content, k as usize)
                    || (is_f && in_field(line, content, k as usize)))
            {
                k -= 1;
            }
            if k - (content as isize) < 8 {
                return None;
            }
            return Some(k as usize);
        }
        None
    }

    /// Puts the value of a Python assignment or return in parentheses, so
    /// that it can break.
    ///
    /// # Arguments
    ///
    /// * `line`        - The line.
    /// * `indent`      - Its indentation.
    /// * `start_depth` - The bracket depth at its start.
    ///
    /// # Returns
    ///
    /// The lines it becomes, or None if it is neither an assignment nor a
    /// return, or starts inside brackets.
    fn parenthesize(
        &mut self,
        line: &[char],
        indent: &[char],
        start_depth: usize,
    ) -> Option<Vec<String>> {
        if start_depth != 0 {
            return None;
        }
        let body = strip(line);
        let (head, value): (String, &[char]) =
            if starts_with_at(body, 0, "return ") && body.len() > 7 {
                ("return".to_string(), &body[7..])
            } else {
                let eq = top_level_assignment(body)?;
                (
                    format!("{} =", text(rstrip(&body[..eq]))),
                    strip(&body[eq + 1..]),
                )
            };
        let inner_indent = chars(&spaces(indent.len() + CONTINUATION));
        let inner = join(&[&inner_indent, value]);
        self.depth = 1;
        let scan = self.scan(&inner);
        let broken = self.brk(&inner, &inner_indent, 1, scan);
        self.depth = 0;
        let ind = text(indent);
        let mut out = vec![format!("{ind}{head} (")];
        out.extend(broken);
        out.push(format!("{ind})"));
        Some(out)
    }

    /// Finds the break points, string literals and any trailing comment of
    /// a code line, and updates the bracket depth.
    ///
    /// # Arguments
    ///
    /// * `line` - The line.
    ///
    /// # Returns
    ///
    /// What it holds.
    fn scan(&mut self, line: &[char]) -> Scan {
        let mut scan = Scan::default();
        let n = line.len();
        let py = self.py();
        let at = |i: usize| line.get(i).copied();
        let mut i = 0;
        while i < n {
            let c = line[i];
            if py && c == '#' {
                scan.comment = Some(i);
                break;
            }
            if !py && starts_with_at(line, i, "//") {
                scan.comment = Some(i);
                break;
            }
            if !py && starts_with_at(line, i, "/*") {
                match find(line, "*/", i + 2) {
                    None => {
                        self.block = true;
                        scan.comment = Some(i);
                        break;
                    }
                    Some(end) => {
                        if strip(slice(line, end + 2, n)).is_empty() {
                            scan.comment = Some(i);
                            break;
                        }
                        i = end + 2;
                        continue;
                    }
                }
            }
            if let Some((prefix, quote)) = string_start(line, i, py) {
                let from = i + prefix.len() + quote.len();
                let Some(end) = string_end(line, from, quote) else {
                    if py && quote.len() == 3 {
                        self.triple = Some(quote);
                    }
                    break;
                };
                scan.strings.push(StrLit {
                    start: i,
                    end,
                    prefix: text(&prefix),
                    quote,
                });
                // Adjacent string literals may break between them.
                let mut j = end;
                while j < n && line[j] == ' ' {
                    j += 1;
                }
                if j > end && string_start(line, j, py).is_some() {
                    scan.breaks.push((j, self.depth));
                }
                i = end;
                continue;
            }
            if !py && (c == '{' || c == '}') {
                // In C, braces mostly open and close blocks, which don't
                // change where a line may break.
                if c == '{' && !matches!(at(i + 1), None | Some('}' | ' ')) {
                    scan.breaks.push((i + 1, self.depth));
                }
            } else if OPEN.contains(c) {
                self.depth += 1;
                if i + 1 < n
                    && !CLOSE.contains(line[i + 1])
                    && line[i + 1] != ' '
                {
                    scan.breaks.push((i + 1, self.depth));
                }
            } else if CLOSE.contains(c) {
                if py && self.depth > 0 && i > 0 && line[i - 1] != ' ' {
                    // Python may break before a closing bracket, as in
                    // `def f(...\n) -> T:`.
                    scan.fallbacks.push((i, self.depth));
                }
                self.depth = self.depth.saturating_sub(1);
                // The statement after `if (...)` and the like.
                if !py
                    && self.depth == 0
                    && at(i + 1) == Some(' ')
                    && !matches!(at(i + 2), None | Some('{' | ';'))
                {
                    scan.breaks.push((i + 2, 0));
                    scan.statements.push(i + 2);
                }
            } else if c == ',' || (c == ';' && self.depth > 0) {
                if at(i + 1) == Some(' ') {
                    scan.breaks.push((i + 2, self.depth));
                }
            } else if c == ' ' {
                if operator_at(line, i + 1, py) {
                    scan.breaks.push((i + 1, self.depth));
                } else if !py && starts_with_at(line, i, " = ") && i + 3 < n {
                    scan.breaks.push((i + 3, self.depth));
                } else if !py
                    && i > 0
                    && line[i - 1] != ' '
                    && i + 1 < n
                    && line[i + 1] != ' '
                {
                    scan.fallbacks.push((i + 1, self.depth));
                }
            } else if py && c == ':' && at(i + 1) == Some(' ') && self.depth > 0
            {
                scan.fallbacks.push((i + 2, self.depth));
            } else if !py
                && (c == '.' || starts_with_at(line, i, "->"))
                && i > 0
                && (pystr::is_alnum(line[i - 1]) || "_)]".contains(line[i - 1]))
                && member_follows(line, i, c)
            {
                // A member access, as a last resort.
                scan.fallbacks.push((i, self.depth));
            }
            i += 1;
        }
        scan
    }
}

/// Says whether a member name follows a `.` or `->` at an index.
///
/// # Arguments
///
/// * `line` - The line.
/// * `i`    - Where the `.` or `->` is.
/// * `c`    - Its first character.
///
/// # Returns
///
/// Whether the character after it can start an identifier.
fn member_follows(line: &[char], i: usize, c: char) -> bool {
    let at = if c == '-' { i + 2 } else { i + 1 };
    line.get(at).is_some_and(|&c| pystr::is_identifier_start(c))
}

/// Measures the widest of some lines.
///
/// # Arguments
///
/// * `lines` - The lines.
///
/// # Returns
///
/// The length of the longest, 0 if there are none.
fn widest(lines: &[String]) -> usize {
    lines.iter().map(|l| pystr::len(l)).max().unwrap_or(0)
}

/// Turns the result of a Python `find` used as a slice's end into an index:
/// -1, when nothing was found, cuts the last character.
///
/// # Arguments
///
/// * `len`   - The length of the text.
/// * `found` - What was found.
///
/// # Returns
///
/// The slice's end.
fn py_end(len: usize, found: Option<usize>) -> usize {
    found.unwrap_or(len.saturating_sub(1))
}

/// Matches the start of a Python triple-quoted string, as
/// `re.match(r'[rRuU]?("""|\'\'\')', stripped)` does.
///
/// # Arguments
///
/// * `stripped` - The line without its indentation.
///
/// # Returns
///
/// The quotes and where the match ends, or None.
fn docstring_opening(stripped: &[char]) -> Option<(&'static str, usize)> {
    for skip in [1, 0] {
        if skip == 1 && !stripped.first().is_some_and(|c| "rRuU".contains(*c)) {
            continue;
        }
        for q in ["\"\"\"", "'''"] {
            if starts_with_at(stripped, skip, q) {
                return Some((q, skip + 3));
            }
        }
    }
    None
}

/// Matches a Rust comment marker and the white space after it, as
/// `re.match(r"(///|//!|//)\s?", stripped)` does.
///
/// # Arguments
///
/// * `stripped` - The line without its indentation.
///
/// # Returns
///
/// The marker and where the match ends, or None.
fn rust_comment_marker(stripped: &[char]) -> Option<(&'static str, usize)> {
    let m = ["///", "//!", "//"]
        .into_iter()
        .find(|m| starts_with_at(stripped, 0, m))?;
    let end = m.len();
    let space = stripped.get(end).is_some_and(|&c| pystr::is_space(c));
    Some((m, end + usize::from(space)))
}

/// Says whether a line of Rust ends inside a string literal, after a
/// backslash that continues it on the next line.
///
/// # Arguments
///
/// * `line` - The line.
///
/// # Returns
///
/// Whether it does.
fn rust_continues(line: &[char]) -> bool {
    if line.last() != Some(&'\\') {
        return false;
    }
    let n = line.len();
    let mut i = 0;
    let mut inside = false;
    while i < n {
        let c = line[i];
        if inside {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == '"' {
                inside = false;
            }
        } else if starts_with_at(line, i, "//") {
            return false;
        } else if c == '\'' && i + 2 < n && line[i + 2] == '\'' {
            i += 3;
            continue;
        } else if c == '\'' && line.get(i + 1) == Some(&'\\') {
            i = match find(line, "'", i + 2) {
                Some(end) if end > 0 => end + 1,
                _ => n,
            };
            continue;
        } else if c == '"' {
            inside = true;
        }
        i += 1;
    }
    inside
}

/// Finds the string literal starting at a position, if one does.
///
/// # Arguments
///
/// * `line` - The line.
/// * `i`    - The position.
/// * `py`   - Whether the line is Python, whose literals may have prefixes
///            and triple quotes.
///
/// # Returns
///
/// The literal's prefix and quote, or None if none starts there.
fn string_start(
    line: &[char],
    i: usize,
    py: bool,
) -> Option<(Vec<char>, &'static str)> {
    if py {
        // ([rRbBuUfF]{0,2})("""|'''|"|'), greedy, then backtracking.
        let letters = line[i..]
            .iter()
            .take(2)
            .take_while(|c| "rRbBuUfF".contains(**c))
            .count();
        for plen in (0..=letters).rev() {
            let at = i + plen;
            let quote = ["\"\"\"", "'''", "\"", "'"]
                .into_iter()
                .find(|q| starts_with_at(line, at, q));
            if let Some(q) = quote {
                if plen > 0
                    && i > 0
                    && (pystr::is_alnum(line[i - 1]) || line[i - 1] == '_')
                {
                    return None; // the end of a name, not a prefix
                }
                return Some((line[i..at].to_vec(), q));
            }
        }
        return None;
    }
    match line[i] {
        '"' => {
            if i > 0 && line[i - 1] == 'R' {
                return None; // a C++ raw string; leave it whole
            }
            Some((Vec::new(), "\""))
        }
        '\'' => Some((Vec::new(), "'")),
        _ => None,
    }
}

/// Finds the end of a string literal.
///
/// # Arguments
///
/// * `line`  - The line.
/// * `i`     - Where the literal's contents start.
/// * `quote` - Its quote.
///
/// # Returns
///
/// The index just past it, or None if it doesn't end on this line.
fn string_end(line: &[char], i: usize, quote: &str) -> Option<usize> {
    let n = line.len();
    let mut i = i;
    while i < n {
        if line[i] == '\\' {
            i += 2;
            continue;
        }
        if starts_with_at(line, i, quote) {
            return Some(i + quote.len());
        }
        i += 1;
    }
    None
}

/// Says whether an operator a line may break before starts at a position.
///
/// # Arguments
///
/// * `line` - The line.
/// * `i`    - The position.
/// * `py`   - Whether the line is Python, which breaks before keywords; C
///            and C++ break before `&&` and `||`.
///
/// # Returns
///
/// Whether one does.
fn operator_at(line: &[char], i: usize, py: bool) -> bool {
    let ops: &[&str] = if py { &PY_KEYWORDS } else { &C_OPERATORS };
    ops.iter()
        .any(|op| starts_with_at(line, i, &format!("{op} ")))
}

/// Says whether splitting a string at `k` would cut an escape sequence.
///
/// # Arguments
///
/// * `line`  - The line.
/// * `start` - Where the literal's contents start.
/// * `k`     - Where it would be split.
///
/// # Returns
///
/// Whether it would.
fn in_escape(line: &[char], start: usize, k: usize) -> bool {
    let slashes = line[start..k]
        .iter()
        .rev()
        .take_while(|&&c| c == '\\')
        .count();
    if slashes % 2 == 1 {
        return true;
    }
    // \x.., \u...., and octal escapes: don't split their digits.
    let s = slice(line, start, k);
    let escape = (0..s.len()).any(|p| {
        if s[p] != '\\' {
            return false;
        }
        let rest = &s[p + 1..];
        match rest.first() {
            Some('x' | 'u' | 'U') => {
                rest[1..].iter().all(|c| c.is_ascii_hexdigit())
            }
            Some(_) => {
                rest.len() <= 3 && rest.iter().all(|c| ('0'..='7').contains(c))
            }
            None => false,
        }
    });
    escape && line.get(k).is_some_and(|&c| pystr::is_alnum(c))
}

/// Says whether a position is inside a replacement field of an f-string.
///
/// # Arguments
///
/// * `line`  - The line.
/// * `start` - Where the f-string's contents start.
/// * `k`     - The position.
///
/// # Returns
///
/// Whether it is.
fn in_field(line: &[char], start: usize, k: usize) -> bool {
    let mut depth = 0isize;
    let mut i = start;
    while i < k {
        if starts_with_at(line, i, "{{") || starts_with_at(line, i, "}}") {
            i += 2;
            continue;
        }
        if line[i] == '{' {
            depth += 1;
        } else if line[i] == '}' {
            depth -= 1;
        }
        i += 1;
    }
    depth > 0
}

/// Finds the bracket depth at a position, as the breaks record it.
///
/// # Arguments
///
/// * `scan`  - What [`Wrapper::scan`] found in the line.
/// * `index` - The position.
///
/// # Returns
///
/// The depth of the last break at or before it, 0 if there is none.
fn depth_at(scan: &Scan, index: usize) -> usize {
    let mut depth = 0;
    for &(p, d) in &scan.breaks {
        if p > index {
            break;
        }
        depth = d;
    }
    depth
}

/// Finds the string literal a split at `k` cuts.
///
/// # Arguments
///
/// * `scan` - What [`Wrapper::scan`] found in the line.
/// * `k`    - Where the literal is split.
///
/// # Returns
///
/// The literal.
///
/// # Panics
///
/// Panics if no literal spans `k`, which [`Wrapper::split_string`] never
/// gives.
fn string_at(scan: &Scan, k: usize) -> &StrLit {
    scan.strings
        .iter()
        .find(|s| s.start < k && k < s.end)
        .expect("no string to split")
}

/// Finds the `=` of a Python assignment statement.
///
/// # Arguments
///
/// * `body` - The statement, without its indentation.
///
/// # Returns
///
/// The index of its `=`, or None if it isn't an assignment.
fn top_level_assignment(body: &[char]) -> Option<usize> {
    let mut depth = 0isize;
    let mut i = 0;
    while i < body.len() {
        if let Some((prefix, quote)) = string_start(body, i, true) {
            i = string_end(body, i + prefix.len() + quote.len(), quote)?;
            continue;
        }
        let c = body[i];
        if OPEN.contains(c) {
            depth += 1;
        } else if CLOSE.contains(c) {
            depth -= 1;
        } else if c == '=' && depth == 0 {
            // Python's `"" not in "=!..."` is False, so an `=` that starts
            // the statement is never one.
            let before_ok = i > 0 && !"=!<>:+-*/%&|^@".contains(body[i - 1]);
            let after = body.get(i + 1);
            if before_ok && after != Some(&'=') {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Fills text into lines at spaces.
///
/// # Arguments
///
/// * `body`  - The text.
/// * `first` - What the first line starts with.
/// * `rest`  - What the other lines start with.
/// * `width` - The widest a line may be.
///
/// # Returns
///
/// The lines; a word too long to fit gets a line of its own.
fn fill(body: &[char], first: &str, rest: &str, width: usize) -> Vec<String> {
    let body = text(body);
    let mut words = body.split(pystr::is_space).filter(|w| !w.is_empty());
    let Some(w0) = words.next() else {
        return vec![text(rstrip(&chars(first)))];
    };
    let mut lines = Vec::new();
    let mut cur = format!("{first}{w0}");
    let mut cur_len = pystr::len(&cur);
    for word in words {
        let wl = pystr::len(word);
        if cur_len + 1 + wl <= width {
            cur.push(' ');
            cur.push_str(word);
            cur_len += 1 + wl;
        } else {
            lines.push(std::mem::take(&mut cur));
            cur = format!("{rest}{word}");
            cur_len = pystr::len(&cur);
        }
    }
    lines.push(cur);
    lines
}

/// Appends a closer to the last line, or puts it on a line of its own if
/// it doesn't fit.
///
/// # Arguments
///
/// * `lines`  - The lines.
/// * `closer` - The closer, such as ` */`, with its leading space.
/// * `indent` - The indentation of a line of its own.
/// * `width`  - The widest a line may be.
///
/// # Returns
///
/// The lines.
fn close(
    mut lines: Vec<String>,
    closer: &str,
    indent: &str,
    width: usize,
) -> Vec<String> {
    let last = lines.last_mut().expect("fill gives a line");
    if pystr::len(last) + pystr::len(closer) <= width {
        last.push_str(closer);
    } else {
        lines.push(format!("{indent}{}", closer.trim_matches(pystr::is_space)));
    }
    lines
}

/// Splits long Rust string literals over lines, before rustfmt lays out
/// the code, which it can't do around a literal too long to fit.
///
/// A backslash at the end of a line inside a Rust string drops the newline
/// and the next line's leading whitespace, so each literal keeps its
/// value. Pieces end after a `|` or a space and never start with
/// whitespace.
///
/// # Arguments
///
/// * `text` - The Rust source.
///
/// # Returns
///
/// The source, its long literals split.
pub fn split_rust_strings(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let line = chars(line);
            if starts_with_at(lstrip(&line), 0, "//") {
                self::text(&line)
            } else {
                split_rust_line(&line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Splits the long string literals in one line of Rust.
///
/// # Arguments
///
/// * `line` - The line, not a comment.
///
/// # Returns
///
/// The line, with backslash-newlines inside each literal longer than
/// [`RUST_PIECE`].
fn split_rust_line(line: &[char]) -> String {
    let mut out = String::new();
    let n = line.len();
    let mut i = 0;
    let mut last = 0;
    while i < n {
        let c = line[i];
        if starts_with_at(line, i, "//") {
            break;
        }
        if c == '\''
            && i + 2 < n
            && (line[i + 2] == '\''
                || (line[i + 1] == '\\'
                    && slice(line, i + 3, i + 12).contains(&'\'')))
        {
            // A char literal, such as '"'.
            i = find(line, "'", i + 2).expect("the char literal ends") + 1;
            continue;
        }
        if c == '"'
            && !(i > 0
                && (pystr::is_alnum(line[i - 1]) || "#_".contains(line[i - 1])))
        {
            let Some(end) = string_end(line, i + 1, "\"") else {
                break;
            };
            let content = &line[i + 1..end - 1];
            if content.len() > RUST_PIECE {
                out.push_str(&text(&line[last..=i]));
                out.push_str(&rust_pieces(content));
                last = end - 1;
            }
            i = end;
            continue;
        }
        i += 1;
    }
    out.push_str(&text(&line[last..]));
    out
}

/// Breaks the contents of a long Rust string literal into pieces.
///
/// # Arguments
///
/// * `content` - The literal's contents.
///
/// # Returns
///
/// `content` with backslash-newlines between pieces of at most about
/// [`RUST_PIECE`] characters.
fn rust_pieces(content: &[char]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut start = 0;
    while content.len() - start > RUST_PIECE {
        let mut k = None;
        let mut j = start + RUST_PIECE;
        while j > start + 8 {
            if "| ".contains(content[j - 1])
                && !pystr::is_space(content[j])
                && !in_escape(content, start, j)
            {
                k = Some(j);
                break;
            }
            j -= 1;
        }
        let Some(k) = k else {
            break;
        };
        parts.push(text(&content[start..k]));
        start = k;
    }
    parts.push(text(&content[start..]));
    parts.join("\\\n")
}

/// Splits the Rust string literals that still run past `width` once
/// rustfmt has laid out the code, as a literal deep in the code can, with
/// backslash-newlines that keep each literal's value.
///
/// [`split_rust_strings`] splits only literals longer than [`RUST_PIECE`],
/// and only after a `|` or a space; this one splits where a line is too
/// wide, after a `|`, a space, a `/`, a `.`, a `_`, a `-` or a `:`, so that
/// a long path such as a container's name fits too. Lines that fit, and
/// literals with no such place, are left as they are.
///
/// # Arguments
///
/// * `text`  - The Rust source, laid out by rustfmt.
/// * `width` - The widest a line may be.
///
/// # Returns
///
/// The source, its wide literals split.
pub fn split_wide_rust_strings(text: &str, width: usize) -> String {
    text.split('\n')
        .map(|line| split_wide_rust_line(&chars(line), width))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Splits the string literals of one line of Rust that run past `width`.
///
/// # Arguments
///
/// * `line`  - The line.
/// * `width` - The widest a line may be.
///
/// # Returns
///
/// The line, split over as many lines as it takes to fit, where it can be.
fn split_wide_rust_line(line: &[char], width: usize) -> String {
    let indent: Vec<char> =
        line.iter().take_while(|&&c| c == ' ').copied().collect();
    let mut out = String::new();
    let mut line = line.to_vec();
    // Where the literal the line continues starts, after a split.
    let mut inside = None;
    while line.len() > width && !starts_with_at(lstrip(&line), 0, "//") {
        let Some(k) = wide_split(&line, width, inside) else {
            break;
        };
        out.push_str(&text(&line[..k]));
        out.push_str("\\\n");
        let mut rest = indent.clone();
        rest.extend("    ".chars());
        inside = Some(rest.len());
        rest.extend_from_slice(&line[k..]);
        line = rest;
    }
    out.push_str(&text(&line));
    out
}

/// Finds where to split the string literal that a too-wide line of Rust
/// runs past `width` in.
///
/// # Arguments
///
/// * `line`   - The line.
/// * `width`  - The widest a line may be.
/// * `inside` - Where the line's first literal's contents start, when the
///              line continues one split before.
///
/// # Returns
///
/// The index to split at, with room for the backslash before `width`;
/// None if the literal there has no place to split.
fn wide_split(
    line: &[char],
    width: usize,
    inside: Option<usize>,
) -> Option<usize> {
    let n = line.len();
    let mut i = 0;
    let mut cont = inside;
    while i < n {
        let (start, end) = if let Some(c) = cont.take() {
            (c, string_end(line, c, "\"")?)
        } else {
            let c = line[i];
            if starts_with_at(line, i, "//") {
                return None;
            }
            if c == '\''
                && i + 2 < n
                && (line[i + 2] == '\''
                    || (line[i + 1] == '\\'
                        && slice(line, i + 3, i + 12).contains(&'\'')))
            {
                // A char literal, such as '"'.
                i = find(line, "'", i + 2)? + 1;
                continue;
            }
            let raw = i > 0
                && (pystr::is_alnum(line[i - 1]) || "#_".contains(line[i - 1]));
            if c != '"' || raw {
                i += 1;
                continue;
            }
            (i + 1, string_end(line, i + 1, "\"")?)
        };
        // The contents run from start to end - 1, before the quote.
        if end - 1 > width {
            // Room for the backslash, and something left on each line.
            let mut j = (width - 1).min(end - 2);
            while j > start + 8 {
                if "| /._-:".contains(line[j - 1])
                    && !pystr::is_space(line[j])
                    && !in_escape(line, start, j)
                {
                    return Some(j);
                }
                j -= 1;
            }
            return None;
        }
        i = end;
    }
    None
}
