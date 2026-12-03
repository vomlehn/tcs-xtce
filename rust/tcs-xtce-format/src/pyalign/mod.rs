//! Lays out Python statements in the compact aligned style: a port of the
//! Python `tcs_xtce.binding.pyalign`, giving the same bytes.
//!
//! Continuation lines line up under the bracket they continue, items are
//! packed, and closers stay at the end of the last line. A bracket whose
//! contents would need more lines aligned than hung, or that holds
//! comments, uses a compact hanging indent instead. Long values after `=`
//! or `return`, and long `if` conditions, are put in parentheses so that
//! they can break, and long string literals are split at spaces and tags.
//!
//! [`align`] applies this to every statement that spans several lines. It
//! is how the generators lay out the Python they write, after
//! [`crate::wrap::wrap`] has broken lines that are too long, and it
//! matches the style of the hand-written Python.
//!
//! Python's tokens come from Ruff's Python parser (as the
//! `rustpython-ruff_python_parser` crate publishes it), and its check that
//! the layout leaves the code's meaning alone compares the syntax trees
//! that parser makes, as the Python compares `ast.dump`s.

mod atoms;
mod build;
mod doc;
mod strings;

use ruff_python_ast::comparable::ComparableModModule;
use ruff_python_parser::parse_module;

use self::atoms::{atoms_of, Atom, Kind, TokenError};
use self::build::{tree_of, within, Builder, CLOSE, OPEN};
use self::doc::{hangs, render};
use self::strings::{fields, parse_str};
use crate::pystr;
use crate::Error;

/// The widest a line may be.
pub const WIDTH: usize = 80;

/// The statements whose top-level brackets hang by 8 columns, so that
/// their contents stand apart from the body under them.
const COMPOUND: [&str; 9] = [
    "def", "class", "if", "elif", "while", "for", "with", "async", "except",
];

/// The operators that assign.
const ASSIGN: [&str; 14] = [
    "=", "+=", "-=", "*=", "/=", "//=", "%=", "|=", "&=", "^=", "<<=", ">>=",
    "@=", "**=",
];

/// What a value put in parentheses may break at.
const SPLITS: [&str; 21] = [
    "+", "-", "*", "/", "//", "%", "|", "&", ",", "if", "and", "or", "not",
    "in", "is", "==", "!=", "<", ">", "<=", ">=",
];

/// Lays out every statement that spans several lines in the compact
/// aligned style.
///
/// A statement that would come out wider than [`WIDTH`] when it fits now is
/// left as it is, and so is `src` if it isn't a whole module.
///
/// # Arguments
///
/// * `src` - The module's source.
///
/// # Returns
///
/// The laid-out source.
///
/// # Errors
///
/// Fails if the layout would change what the code means, which would be a
/// bug here.
pub fn align(src: &str) -> Result<String, Error> {
    let Ok(before) = parse_module(src) else {
        return Ok(src.to_string());
    };
    let Ok(atoms) = atoms_of(src) else {
        return Ok(src.to_string());
    };
    let mut lines = pystr::splitlines_keepends(src);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for (mut stmt, nl) in statements(atoms) {
        let (srow, erow) = (stmt[0].row, nl.row);
        if srow == erow || stmt.len() == 1 {
            continue;
        }
        let last = &stmt[stmt.len() - 1];
        let trailing = (last.kind == Kind::Comment && last.row == nl.row)
            .then(|| stmt.pop().expect("the statement has atoms"));
        let first = pystr::chars(&lines[srow - 1]);
        let indent = pystr::text(pystr::slice(&first, 0, stmt[0].col));
        let Ok(mut text) = lay_out(stmt, &indent) else {
            continue; // a statement this can't lay out stays as it is
        };
        if let Some(t) = trailing {
            text.push_str("  ");
            text.push_str(&t.text);
        }
        let old = &lines[srow - 1..erow.min(lines.len())];
        let widest_new = text.split('\n').map(pystr::len).max().unwrap_or(0);
        let widest_old = old
            .iter()
            .map(|x| pystr::len(x.trim_end_matches('\n')))
            .max()
            .unwrap_or(0);
        if widest_new > WIDTH && widest_old <= WIDTH {
            continue;
        }
        text.push('\n');
        edits.push((srow, erow, text));
    }
    for (srow, erow, text) in edits.into_iter().rev() {
        let end = erow.min(lines.len());
        lines.splice(srow - 1..end, [text]);
    }
    let new = lines.concat();
    let same = match parse_module(&new) {
        Ok(after) => {
            ComparableModModule::from(before.syntax())
                == ComparableModModule::from(after.syntax())
        }
        Err(_) => false,
    };
    if !same {
        return Err(Error {
            message: "aligning the code would change its meaning".to_string(),
        });
    }
    Ok(new)
}

/// Splits a file's atoms into logical lines.
///
/// # Arguments
///
/// * `atoms` - The file's atoms.
///
/// # Returns
///
/// Each logical line's atoms, without layout tokens or leading comments,
/// and its `NEWLINE` atom.
fn statements(atoms: Vec<Atom>) -> Vec<(Vec<Atom>, Atom)> {
    let mut out = Vec::new();
    let mut cur: Vec<Atom> = Vec::new();
    for a in atoms {
        match a.kind {
            Kind::Nl | Kind::Indent | Kind::Dedent | Kind::EndMarker => {}
            Kind::Comment if cur.is_empty() => {}
            Kind::Newline => {
                if !cur.is_empty() {
                    out.push((std::mem::take(&mut cur), a));
                }
            }
            _ => cur.push(a),
        }
    }
    out
}

/// Says whether an atom opens a bracket, as the Python's `text in OPEN`.
///
/// # Arguments
///
/// * `a` - The atom.
///
/// # Returns
///
/// Whether it does.
fn opens(a: &Atom) -> bool {
    within(&a.text, OPEN)
}

/// Says whether an atom closes a bracket, as the Python's `text in CLOSE`.
///
/// # Arguments
///
/// * `a` - The atom.
///
/// # Returns
///
/// Whether it does.
fn closes(a: &Atom) -> bool {
    within(&a.text, CLOSE)
}

/// Writes `with a, b:` as `with (a, b):`, which can break between items.
///
/// # Arguments
///
/// * `stmt` - The statement's atoms.
///
/// # Returns
///
/// The new atoms, or `stmt` if it has one item.
fn parenthesize_with(stmt: &[Atom]) -> Vec<Atom> {
    let mut depth = 0isize;
    let mut commas = false;
    let mut colon = None;
    for (i, a) in stmt.iter().enumerate().skip(1) {
        if opens(a) {
            depth += 1;
        } else if closes(a) {
            depth -= 1;
        } else if depth == 0 && a.text == "," {
            commas = true;
        } else if depth == 0 && a.text == ":" {
            colon = Some(i);
        }
    }
    let Some(ci) = colon.filter(|_| commas) else {
        return stmt.to_vec();
    };
    let w = &stmt[0];
    let c = &stmt[ci];
    let mut out = vec![w.clone(), Atom::op("(", w.row, w.ecol + 1)];
    out.extend_from_slice(&stmt[1..ci]);
    out.push(Atom::op(")", c.row, c.col));
    out.extend_from_slice(&stmt[ci..]);
    out
}

/// Writes `x = a + b` as `x = (a + b)`, which can break between terms.
///
/// # Arguments
///
/// * `stmt` - The statement's atoms.
///
/// # Returns
///
/// The new atoms, or None if it assigns, returns or yields no value with
/// an operator outside brackets to break at.
fn parenthesize_value(stmt: &[Atom]) -> Option<Vec<Atom>> {
    let mut depth = 0isize;
    let mut start = stmt[0].is(&["return", "yield"]).then_some(1);
    for (i, a) in stmt.iter().enumerate() {
        if opens(a) {
            depth += 1;
        } else if closes(a) {
            depth -= 1;
        } else if depth == 0 && a.kind == Kind::Op && a.is(&ASSIGN) {
            start = Some(i + 1);
        }
    }
    let start = start.filter(|&s| s < stmt.len())?;
    let mut depth = 0isize;
    let mut split = false;
    for a in &stmt[start..] {
        if opens(a) {
            depth += 1;
        } else if closes(a) {
            depth -= 1;
        } else if depth == 0 && a.is(&SPLITS) {
            split = true;
        } else if depth == 0 && a.kind == Kind::Comment {
            return None;
        }
    }
    if !split {
        return None;
    }
    let (first, last) = (&stmt[start], &stmt[stmt.len() - 1]);
    let mut out = stmt[..start].to_vec();
    out.push(Atom::op("(", first.row, first.col));
    out.extend_from_slice(&stmt[start..]);
    out.push(Atom::op(")", last.erow, last.ecol));
    Some(out)
}

/// Writes `if a and b:` as `if (a and b):`.
///
/// # Arguments
///
/// * `stmt` - The statement's atoms.
///
/// # Returns
///
/// The new atoms, or None if the condition is already one bracket or the
/// statement isn't if, elif or while.
fn parenthesize_condition(stmt: &[Atom]) -> Option<Vec<Atom>> {
    if !stmt[0].is(&["if", "elif", "while"]) {
        return None;
    }
    let mut depth = 0isize;
    let mut colon = None;
    for (i, a) in stmt.iter().enumerate() {
        if opens(a) {
            depth += 1;
        } else if closes(a) {
            depth -= 1;
        } else if depth == 0 && a.text == ":" {
            colon = Some(i);
            break;
        }
    }
    let colon = colon.filter(|&c| c >= 2)?;
    let body = &stmt[1..colon];
    if opens(&body[0]) && matching(body) == Some(body.len() - 1) {
        return None;
    }
    let (first, last) = (&body[0], &body[body.len() - 1]);
    let mut out = vec![stmt[0].clone(), Atom::op("(", first.row, first.col)];
    out.extend_from_slice(body);
    out.push(Atom::op(")", last.erow, last.ecol));
    out.extend_from_slice(&stmt[colon..]);
    Some(out)
}

/// Finds the bracket that closes `atoms[0]`.
///
/// # Arguments
///
/// * `atoms` - Atoms starting with an opening bracket.
///
/// # Returns
///
/// The index of the closing bracket, or None if there is none.
fn matching(atoms: &[Atom]) -> Option<usize> {
    let mut depth = 0isize;
    for (i, a) in atoms.iter().enumerate() {
        if opens(a) {
            depth += 1;
        } else if closes(a) {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Says whether every line of a statement's text fits in [`WIDTH`].
///
/// # Arguments
///
/// * `indent` - The statement's indentation.
/// * `text`   - Its text, without the first line's indentation.
///
/// # Returns
///
/// Whether they fit.
fn fits_width(indent: &str, text: &str) -> bool {
    format!("{indent}{text}")
        .split('\n')
        .all(|x| pystr::len(x) <= WIDTH)
}

/// Counts a layout's lines, with each hanging break counting as two more.
///
/// # Arguments
///
/// * `text` - The layout.
///
/// # Returns
///
/// The score; lower is better.
fn score(text: &str) -> usize {
    let lines: Vec<&str> = text.split('\n').collect();
    lines.len()
        + 2 * lines[..lines.len() - 1].iter().filter(|x| hangs(x)).count()
}

/// Lays out a statement's atoms.
///
/// # Arguments
///
/// * `stmt`   - The atoms.
/// * `hang`   - The hanging indent of its top-level brackets.
/// * `indent` - The width of its indentation.
///
/// # Returns
///
/// The text, without its first line's indentation.
fn run(stmt: &[Atom], hang: usize, indent: usize) -> String {
    let mut stmt = stmt.to_vec();
    for (i, a) in stmt.iter_mut().enumerate() {
        a.id = i + 1;
    }
    let plus = (stmt[0].text == "if"
        && stmt.get(1).is_some_and(|a| a.text == "("))
    .then(|| stmt[1].id);
    let b = Builder { hang, plus };
    render(&b.seq_doc(tree_of(&stmt), true), indent, indent)
}

/// Lays out one statement.
///
/// # Arguments
///
/// * `stmt`   - The statement's atoms.
/// * `indent` - Its indentation.
///
/// # Returns
///
/// Its text, indented, with brackets added around a value or condition
/// when that lays it out better.
///
/// # Errors
///
/// Fails if the text laid out can't be tokenized again.
fn lay_out(stmt: Vec<Atom>, indent: &str) -> Result<String, TokenError> {
    let hang = if stmt[0].is(&COMPOUND) { 8 } else { 4 };
    let n = pystr::len(indent);
    let mut text = run(&stmt, hang, n);
    // Brackets added around a value or condition can break, which helps
    // when it now spans lines or doesn't fit.
    let breaks = text.contains('\n') || !fits_width(indent, &text);
    if stmt[0].text == "with" && breaks {
        text = run(&parenthesize_with(&stmt), hang, n);
    } else if breaks {
        let alt =
            parenthesize_value(&stmt).or_else(|| parenthesize_condition(&stmt));
        if let Some(alt) = alt {
            let t2 = run(&alt, hang, n);
            if fits_width(indent, &t2)
                && (!fits_width(indent, &text) || score(&t2) <= score(&text))
            {
                text = t2;
            }
        }
    }
    drop_needless_f(&format!("{indent}{text}"))
}

/// Drops the f from pieces without fields in each run of adjacent literals
/// that is an f-string. The run's value and syntax tree are unchanged.
///
/// # Arguments
///
/// * `src` - The source.
///
/// # Returns
///
/// The source with those prefixes dropped.
///
/// # Errors
///
/// Fails if the source can't be tokenized.
fn drop_needless_f(src: &str) -> Result<String, TokenError> {
    let atoms = atoms_of(src)?;
    let mut runs: Vec<Vec<Atom>> = Vec::new();
    let mut cur: Vec<Atom> = Vec::new();
    for a in atoms {
        if matches!(a.kind, Kind::Nl | Kind::Comment) {
            continue;
        }
        if a.kind == Kind::Str && parse_str(&a.text).is_some() {
            cur.push(a);
        } else {
            if cur.len() > 1 {
                runs.push(std::mem::take(&mut cur));
            }
            cur.clear();
        }
    }
    let mut lines: Vec<Vec<char>> = src.split('\n').map(pystr::chars).collect();
    let mut edits: Vec<(Atom, String)> = Vec::new();
    for run in runs {
        let ps: Vec<_> = run
            .iter()
            .map(|a| parse_str(&a.text).expect("a single-line literal"))
            .collect();
        let has_f = |pre: &str| pre.to_lowercase().contains('f');
        if !ps.iter().any(|p| has_f(&p.pre) && fields(&p.body)) {
            continue;
        }
        for (a, p) in run.into_iter().zip(ps) {
            if has_f(&p.pre) && !fields(&p.body) {
                let body = p.body.replace("{{", "{").replace("}}", "}");
                let pre = p.pre.replace(['f', 'F'], "");
                let q = p.quote;
                edits.push((a, format!("{pre}{q}{body}{q}")));
            }
        }
    }
    edits.sort_by_key(|(a, _)| (a.row, std::cmp::Reverse(a.col)));
    for (a, new) in edits {
        let ln = &lines[a.row - 1];
        let mut out = pystr::slice(ln, 0, a.col).to_vec();
        out.extend(new.chars());
        out.extend_from_slice(pystr::slice(ln, a.ecol, ln.len()));
        lines[a.row - 1] = out;
    }
    Ok(lines
        .iter()
        .map(|l| pystr::text(l))
        .collect::<Vec<_>>()
        .join("\n"))
}
