//! Python's `textwrap.wrap`: a port of CPython's `TextWrapper`, since no
//! crate lays text out as it does.
//!
//! The text's tabs are expanded to 8 columns and the rest of its white
//! space replaced by spaces; it is split into chunks with CPython's own
//! `wordsep_re` (words, runs of white space, and the pieces of hyphenated
//! words), or at white space alone without `break_on_hyphens`, and the
//! chunks are packed into lines greedily, white space dropped where a line
//! starts or ends. A word too long for any line is broken after its last
//! hyphen that fits, or else at the width; without `break_long_words` it
//! gets a line of its own.
//!
//! The arguments ported are `width`, `initial_indent`,
//! `subsequent_indent`, `break_long_words` and `break_on_hyphens`; the
//! rest are CPython's defaults (`expand_tabs`, `replace_whitespace` and
//! `drop_whitespace` true, `tabsize` 8, `fix_sentence_endings` false, no
//! `max_lines`).

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::pystr;

/// The white space `textwrap` replaces: Python's `string.whitespace`.
const WHITESPACE: &str = "\t\n\u{b}\u{c}\r ";

/// CPython's `TextWrapper.wordsep_re`, which splits text into chunks,
/// breaking hyphenated words after their hyphens.
static WORDSEP: LazyLock<Regex> = LazyLock::new(|| {
    let ws = r"[\t\n\x0b\x0c\r ]";
    let nws = r"[^\t\n\x0b\x0c\r ]";
    let wp = r#"[\w!"'&.,?]"#;
    let lt = r"[^\d\W]";
    let pattern = format!(
        "({ws}+\
		 |(?<={wp})-{{2,}}(?=\\w)\
		 |{nws}+?(?:\
		 -(?:(?<={lt}{{2}}-)|(?<={lt}-{lt}-))(?={lt}-?{lt})\
		 |(?={ws}|\\z)\
		 |(?<={wp})(?=-{{2,}}\\w)\
		 ))"
    );
    Regex::new(&pattern).expect("textwrap's word pattern is valid")
});

/// CPython's `TextWrapper.wordsep_simple_re`, which splits text at white
/// space alone.
static WORDSEP_SIMPLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\t\n\x0b\x0c\r ]+").expect("the pattern is valid")
});

/// How [`wrap_with`] fills text: the arguments of Python's `textwrap.wrap`
/// that are ported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options<'a> {
    /// What the first line starts with.
    pub initial_indent: &'a str,
    /// What every other line starts with.
    pub subsequent_indent: &'a str,
    /// Whether a word too long for a line is broken.
    pub break_long_words: bool,
    /// Whether words break after their hyphens.
    pub break_on_hyphens: bool,
}

impl Default for Options<'_> {
    /// Gives CPython's defaults: no indents, and both kinds of break.
    ///
    /// # Returns
    ///
    /// The options.
    fn default() -> Self {
        Options {
            initial_indent: "",
            subsequent_indent: "",
            break_long_words: true,
            break_on_hyphens: true,
        }
    }
}

/// Fills `text` into lines no wider than `width`, as Python's
/// `textwrap.wrap(text, width, initial_indent=..., subsequent_indent=...)`
/// does with its other arguments left at their defaults.
///
/// # Arguments
///
/// * `text`              - The text.
/// * `width`             - The widest a line may be.
/// * `initial_indent`    - What the first line starts with.
/// * `subsequent_indent` - What every other line starts with.
///
/// # Returns
///
/// The lines, without line ends.
///
/// # Panics
///
/// Panics if `width` is 0, where Python raises `ValueError`.
pub fn wrap(
    text: &str,
    width: usize,
    initial_indent: &str,
    subsequent_indent: &str,
) -> Vec<String> {
    let opts = Options {
        initial_indent,
        subsequent_indent,
        ..Options::default()
    };
    wrap_with(text, width, &opts)
}

/// Fills `text` into lines no wider than `width`, as Python's
/// `textwrap.wrap` does with the arguments `opts` gives and the others at
/// their defaults.
///
/// # Arguments
///
/// * `text`  - The text.
/// * `width` - The widest a line may be.
/// * `opts`  - The other arguments.
///
/// # Returns
///
/// The lines, without line ends.
///
/// # Panics
///
/// Panics if `width` is 0, where Python raises `ValueError`.
pub fn wrap_with(text: &str, width: usize, opts: &Options) -> Vec<String> {
    assert!(width > 0, "invalid width {width} (must be > 0)");
    let pattern = if opts.break_on_hyphens {
        &*WORDSEP
    } else {
        &*WORDSEP_SIMPLE
    };
    let chunks = split(pattern, &munge_whitespace(text));
    wrap_chunks(chunks, width, opts)
}

/// Expands tabs to 8 columns, as `str.expandtabs` does, and replaces the
/// rest of `string.whitespace` with spaces.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The text, its white space all spaces.
fn munge_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut col = 0;
    for c in text.chars() {
        match c {
            '\t' => {
                let n = 8 - col % 8;
                out.extend(std::iter::repeat_n(' ', n));
                col += n;
            }
            '\n' | '\r' => {
                out.push(' ');
                col = 0;
            }
            _ => {
                out.push(if WHITESPACE.contains(c) { ' ' } else { c });
                col += 1;
            }
        }
    }
    out
}

/// Splits text into chunks with a pattern, as `re.split` does with a
/// pattern that is one group, dropping empty chunks.
///
/// # Arguments
///
/// * `pattern` - The pattern that matches the chunks it splits at.
/// * `text`    - The text.
///
/// # Returns
///
/// The chunks: words, pieces of words and runs of spaces.
fn split(pattern: &Regex, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut last = 0;
    for m in pattern.find_iter(text) {
        let m = m.expect("textwrap's word pattern doesn't fail");
        out.push(&text[last..m.start()]);
        out.push(m.as_str());
        last = m.end();
    }
    out.push(&text[last..]);
    out.into_iter()
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect()
}

/// Says whether a chunk is all white space, as `chunk.strip() == ''`.
///
/// # Arguments
///
/// * `chunk` - The chunk.
///
/// # Returns
///
/// Whether it is.
fn blank(chunk: &str) -> bool {
    chunk.chars().all(pystr::is_space)
}

/// Packs chunks into lines: `TextWrapper._wrap_chunks`.
///
/// # Arguments
///
/// * `chunks` - The chunks.
/// * `full`   - The widest a line may be.
/// * `opts`   - The indents and how words break.
///
/// # Returns
///
/// The lines.
fn wrap_chunks(
    mut chunks: Vec<String>,
    full: usize,
    opts: &Options,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    chunks.reverse();
    while !chunks.is_empty() {
        let mut cur_line: Vec<String> = Vec::new();
        let mut cur_len: isize = 0;
        let indent = if lines.is_empty() {
            opts.initial_indent
        } else {
            opts.subsequent_indent
        };
        let width = full as isize - pystr::len(indent) as isize;
        if blank(&chunks[chunks.len() - 1]) && !lines.is_empty() {
            chunks.pop();
        }
        while let Some(last) = chunks.last() {
            let l = pystr::len(last) as isize;
            if cur_len + l <= width {
                cur_line.push(chunks.pop().unwrap());
                cur_len += l;
            } else {
                break;
            }
        }
        if let Some(last) = chunks.last() {
            if pystr::len(last) as isize > width {
                // The Python counts the line again here, but only for
                // max_lines, which is left at its default.
                handle_long_word(
                    &mut chunks,
                    &mut cur_line,
                    cur_len,
                    width,
                    opts,
                );
            }
        }
        if cur_line.last().is_some_and(|c| blank(c)) {
            cur_line.pop();
        }
        if !cur_line.is_empty() {
            lines.push(format!("{indent}{}", cur_line.concat()));
        }
    }
    lines
}

/// Puts as much of a chunk too long for any line on the current line as
/// fits, after its last hyphen there if it has one with something other
/// than hyphens before it, or without `break_long_words` puts it whole on
/// a line of its own: `TextWrapper._handle_long_word`.
///
/// # Arguments
///
/// * `chunks`   - The chunks left, reversed; the last is the long one.
/// * `cur_line` - The chunks of the current line.
/// * `cur_len`  - Their length.
/// * `width`    - The room on the line, after its indentation.
/// * `opts`     - How words break.
fn handle_long_word(
    chunks: &mut Vec<String>,
    cur_line: &mut Vec<String>,
    cur_len: isize,
    width: isize,
    opts: &Options,
) {
    let space_left = if width < 1 { 1 } else { width - cur_len };
    if !opts.break_long_words || space_left <= 0 {
        // Python keeps the word whole, on a line of its own.
        if cur_line.is_empty() {
            if let Some(word) = chunks.pop() {
                cur_line.push(word);
            }
        }
        return;
    }
    let space_left = space_left as usize;
    let last = chunks.len() - 1;
    let chunk = pystr::chars(&chunks[last]);
    let mut end = space_left;
    if opts.break_on_hyphens && chunk.len() > space_left {
        let hyphen = chunk[..space_left].iter().rposition(|&c| c == '-');
        if let Some(h) = hyphen {
            if h > 0 && chunk[..h].iter().any(|&c| c != '-') {
                end = h + 1;
            }
        }
    }
    let end = end.min(chunk.len());
    cur_line.push(pystr::text(&chunk[..end]));
    chunks[last] = pystr::text(&chunk[end..]);
}
