//! Python's tokens, as Python's `tokenize` module gives them, made from
//! the tokens of Ruff's Python parser.

use ruff_python_ast::token::TokenKind;
use ruff_python_parser::{parse_unchecked, Mode, ParseErrorType, ParseOptions};
use ruff_text_size::Ranged;

/// What kind of token an atom is: the `tokenize` type names pyalign uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `NAME`: a name or a keyword.
    Name,
    /// `NUMBER`.
    Number,
    /// `STRING`: a string literal, or a whole f-string.
    Str,
    /// `OP`: an operator or a bracket.
    Op,
    /// `COMMENT`.
    Comment,
    /// `NEWLINE`: the end of a logical line.
    Newline,
    /// `NL`: a line end inside a logical line, or of a blank line.
    Nl,
    /// `INDENT`.
    Indent,
    /// `DEDENT`.
    Dedent,
    /// `ENDMARKER`.
    EndMarker,
    /// A piece of a t-string, which `tokenize` gives in pieces.
    TString,
}

/// A token, or a whole f-string, with where it was.
#[derive(Debug, Clone)]
pub struct Atom {
    /// The token's kind.
    pub kind: Kind,
    /// Its text.
    pub text: String,
    /// The line it starts on, from 1.
    pub row: usize,
    /// The column it starts at, from 0, in characters.
    pub col: usize,
    /// The line it ends on.
    pub erow: usize,
    /// The column just past its end.
    pub ecol: usize,
    /// Which atom of its statement it is, standing in for the Python's
    /// object identity.
    pub id: usize,
}

impl Atom {
    /// Makes an operator atom that the source doesn't hold: a bracket put
    /// in.
    ///
    /// # Arguments
    ///
    /// * `text` - The operator.
    /// * `row`  - The line it is on.
    /// * `col`  - The column it starts and ends at.
    ///
    /// # Returns
    ///
    /// The atom.
    pub fn op(text: &str, row: usize, col: usize) -> Atom {
        Atom {
            kind: Kind::Op,
            text: text.to_string(),
            row,
            col,
            erow: row,
            ecol: col,
            id: 0,
        }
    }

    /// Says whether the atom's text is one of some strings.
    ///
    /// # Arguments
    ///
    /// * `set` - The strings.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn is(&self, set: &[&str]) -> bool {
        set.contains(&self.text.as_str())
    }
}

/// Tokenizing failed, as `tokenize.TokenError` says.
#[derive(Debug, Clone, Copy)]
pub struct TokenError;

/// Maps byte offsets of a source to the rows and columns `tokenize` gives.
struct Positions<'a> {
    /// The source.
    src: &'a str,
    /// The byte offset at which each line starts.
    starts: Vec<usize>,
}

impl<'a> Positions<'a> {
    /// Finds where the source's lines start: after `\n`, `\r\n` or `\r`.
    ///
    /// # Arguments
    ///
    /// * `src` - The source.
    ///
    /// # Returns
    ///
    /// The map.
    fn new(src: &'a str) -> Self {
        let b = src.as_bytes();
        let mut starts = vec![0];
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'\n' => starts.push(i + 1),
                b'\r' if b.get(i + 1) != Some(&b'\n') => starts.push(i + 1),
                _ => {}
            }
            i += 1;
        }
        Positions { src, starts }
    }

    /// Gives the row and column of a byte offset.
    ///
    /// # Arguments
    ///
    /// * `off` - The offset.
    ///
    /// # Returns
    ///
    /// The row, from 1, and the column in characters, from 0.
    fn at(&self, off: usize) -> (usize, usize) {
        let row = self.starts.partition_point(|&s| s <= off);
        let start = self.starts[row - 1];
        (row, self.src[start..off].chars().count())
    }
}

/// Gives the `tokenize` kind of a Ruff token.
///
/// # Arguments
///
/// * `k` - The Ruff token kind.
///
/// # Returns
///
/// The kind.
fn kind_of(k: TokenKind) -> Kind {
    match k {
        TokenKind::Identifier => Kind::Name,
        TokenKind::Int | TokenKind::Float | TokenKind::Complex => Kind::Number,
        TokenKind::String => Kind::Str,
        TokenKind::Comment => Kind::Comment,
        TokenKind::Newline => Kind::Newline,
        TokenKind::NonLogicalNewline => Kind::Nl,
        TokenKind::Indent => Kind::Indent,
        TokenKind::Dedent => Kind::Dedent,
        TokenKind::EndOfFile => Kind::EndMarker,
        TokenKind::TStringStart
        | TokenKind::TStringMiddle
        | TokenKind::TStringEnd => Kind::TString,
        k if k.is_keyword() || k.is_soft_keyword() => Kind::Name,
        _ => Kind::Op,
    }
}

/// Tokenizes Python source, as `tokenize.generate_tokens` does.
///
/// # Arguments
///
/// * `src` - The source.
///
/// # Returns
///
/// Its tokens as atoms, with each f-string as one `STRING` atom.
///
/// # Errors
///
/// Fails if the source can't be tokenized.
pub fn atoms_of(src: &str) -> Result<Vec<Atom>, TokenError> {
    let parsed = parse_unchecked(src, ParseOptions::from(Mode::Module));
    if parsed
        .errors()
        .iter()
        .any(|e| matches!(e.error, ParseErrorType::Lexical(_)))
    {
        return Err(TokenError);
    }
    let pos = Positions::new(src);
    let toks: &[ruff_python_ast::token::Token] = parsed.tokens();
    let mut atoms = Vec::with_capacity(toks.len());
    let mut i = 0;
    while i < toks.len() {
        let t = &toks[i];
        let start = t.start().to_usize();
        let mut end = t.end().to_usize();
        let kind = if t.kind() == TokenKind::FStringStart {
            let mut nest = 0;
            let mut j = i;
            loop {
                let Some(tj) = toks.get(j) else {
                    return Err(TokenError);
                };
                match tj.kind() {
                    TokenKind::FStringStart => nest += 1,
                    TokenKind::FStringEnd => {
                        nest -= 1;
                        if nest == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            end = toks[j].end().to_usize();
            i = j;
            Kind::Str
        } else {
            kind_of(t.kind())
        };
        let (row, col) = pos.at(start);
        let (erow, ecol) = pos.at(end);
        atoms.push(Atom {
            kind,
            text: src[start..end].to_string(),
            row,
            col,
            erow,
            ecol,
            id: 0,
        });
        i += 1;
    }
    Ok(atoms)
}
