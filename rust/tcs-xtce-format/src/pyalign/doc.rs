//! The layout engine: a pretty-printer in the style of Wadler's "prettier
//! printer", with Prettier's `fill` and two additions: `align`, which
//! indents to the current column, and `choose`, which tries an aligned and
//! a hanging layout and keeps the better.

use super::WIDTH;
use crate::pystr;

/// The brackets that open.
const OPEN: &str = "([{";

/// A document: text with places it may break.
#[derive(Debug, Clone)]
pub enum Doc {
    /// Text, which breaks only where it holds a newline.
    Text(String),
    /// Documents one after the other.
    Cat(Vec<Doc>),
    /// A place to break: `flat` when the line doesn't break, otherwise
    /// `pre`, a newline, the indentation and `post`.
    Line {
        /// What it is when the line doesn't break.
        flat: String,
        /// What ends the line when it breaks.
        pre: String,
        /// What starts the next line when it breaks.
        post: String,
    },
    /// A newline that always breaks.
    Hard,
    /// A document laid out flat if it fits, otherwise broken.
    Group(Box<Doc>),
    /// A document whose lines are indented to the column it starts at.
    Align(Box<Doc>),
    /// A document whose lines are indented some columns past the column
    /// it starts at.
    AlignPlus(usize, Box<Doc>),
    /// A document whose lines are indented some columns further.
    Nest(usize, Box<Doc>),
    /// Content, separator, content, ...: each separator breaks only if
    /// the content after it doesn't fit.
    Fill(Vec<Doc>),
    /// An aligned layout, if there is one, and a hanging one; the better
    /// is kept.
    Choose(Option<Box<Doc>>, Box<Doc>),
    /// A layout, kept unless it is too wide and another is narrower.
    Prefer(Box<Doc>, Box<Doc>),
}

/// Makes a place to break.
///
/// # Arguments
///
/// * `flat` - What it is when the line doesn't break.
/// * `pre`  - What ends the line when it does.
/// * `post` - What starts the next line when it does.
///
/// # Returns
///
/// The document.
pub fn line(flat: &str, pre: &str, post: &str) -> Doc {
    Doc::Line {
        flat: flat.to_string(),
        pre: pre.to_string(),
        post: post.to_string(),
    }
}

/// Concatenates documents, dropping empty text.
///
/// # Arguments
///
/// * `ds` - The documents.
///
/// # Returns
///
/// The document.
pub fn cat(ds: Vec<Doc>) -> Doc {
    Doc::Cat(
        ds.into_iter()
            .filter(|d| !matches!(d, Doc::Text(t) if t.is_empty()))
            .collect(),
    )
}

/// Makes a text document.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The document.
pub fn text(s: &str) -> Doc {
    Doc::Text(s.to_string())
}

/// Whether a document is laid out flat or broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// On one line.
    Flat,
    /// Broken where it may break.
    Break,
}

/// What an entry of the layout stack holds.
#[derive(Debug, Clone, Copy)]
enum Node<'a> {
    /// A document.
    Doc(&'a Doc),
    /// Text.
    Str(&'a str),
    /// The rest of a fill, from a separator on, decided once the content
    /// before it is placed.
    Rest(&'a [Doc]),
}

/// An entry of the layout stack.
#[derive(Debug, Clone, Copy)]
struct Item<'a> {
    /// The indentation of its lines.
    ind: usize,
    /// Whether it is laid out flat or broken.
    mode: Mode,
    /// What it holds.
    node: Node<'a>,
}

/// Makes a stack entry of a document.
///
/// # Arguments
///
/// * `ind`  - The indentation of its lines.
/// * `mode` - Whether it is flat or broken.
/// * `d`    - The document.
///
/// # Returns
///
/// The entry.
fn item(ind: usize, mode: Mode, d: &Doc) -> Item<'_> {
    Item {
        ind,
        mode,
        node: Node::Doc(d),
    }
}

/// Pushes the documents of a cat or fill, so that the first is popped
/// first.
///
/// # Arguments
///
/// * `stack` - The stack.
/// * `ind`   - Their indentation.
/// * `mode`  - Their mode.
/// * `ds`    - The documents.
fn push_all<'a>(
    stack: &mut Vec<Item<'a>>,
    ind: usize,
    mode: Mode,
    ds: &'a [Doc],
) {
    stack.extend(ds.iter().rev().map(|d| item(ind, mode, d)));
}

/// Says what a break at `parts[i]` leaves at the end of the line before
/// it: the break's `pre` text, or nothing.
///
/// # Arguments
///
/// * `parts` - A fill's parts.
/// * `i`     - The index of the break.
///
/// # Returns
///
/// The text.
fn closing(parts: &[Doc], i: usize) -> &str {
    match parts.get(i) {
        Some(Doc::Line { pre, .. }) => pre,
        _ => "",
    }
}

/// Says whether documents fit in the room left on the line.
///
/// # Arguments
///
/// * `items` - The entries to lay out from here, the first last.
/// * `rest`  - The stack of what follows; its entries count up to its
///             next break.
/// * `rem`   - The columns left on the line.
///
/// # Returns
///
/// Whether `items`, then what follows up to its next break, take at most
/// `rem` columns.
fn fits(items: Vec<Item<'_>>, rest: &[Item<'_>], rem: isize) -> bool {
    let mut items = items;
    let mut rem = rem;
    let mut ri = rest.len();
    while rem >= 0 {
        if items.is_empty() {
            if ri == 0 {
                return true;
            }
            ri -= 1;
            items.push(rest[ri]);
        }
        let Item { ind, mode, node } = items.pop().expect("an item is left");
        let d = match node {
            Node::Str(s) => {
                rem = fits_str(s, rem);
                continue;
            }
            Node::Rest(parts) => {
                push_all(&mut items, ind, mode, parts);
                continue;
            }
            Node::Doc(d) => d,
        };
        match d {
            Doc::Text(s) => rem = fits_str(s, rem),
            Doc::Cat(v) | Doc::Fill(v) => push_all(&mut items, ind, mode, v),
            Doc::Line { flat, .. } => {
                if mode == Mode::Break {
                    return true;
                }
                rem -= pystr::len(flat) as isize;
            }
            Doc::Hard => return mode == Mode::Break,
            Doc::Group(x) | Doc::Align(x) | Doc::Prefer(x, _) => {
                items.push(item(ind, mode, x));
            }
            Doc::Nest(_, x) | Doc::AlignPlus(_, x) => {
                items.push(item(ind, mode, x));
            }
            // What follows can break right after a parenthesis that
            // opens, as its hanging layout does, so in break mode that is
            // its next break; a subscript's or a display's bracket is
            // looked through aligned, as it is rarely broken after.
            Doc::Choose(a, h) => {
                let d = if mode == Mode::Break && opens_paren(h) {
                    h
                } else {
                    a.as_deref().unwrap_or(h)
                };
                items.push(item(ind, mode, d));
            }
        }
    }
    false
}

/// Says whether a bracket's layout opens with a parenthesis.
///
/// # Arguments
///
/// * `d` - The layout, starting with the bracket's opener.
///
/// # Returns
///
/// Whether its opener is `(`.
fn opens_paren(d: &Doc) -> bool {
    let Doc::Cat(v) = d else {
        return false;
    };
    matches!(v.first(), Some(Doc::Text(t)) if t == "(")
}

/// Takes text from the room left on a line, for [`fits`].
///
/// # Arguments
///
/// * `s`   - The text.
/// * `rem` - The columns left.
///
/// # Returns
///
/// The columns left after it; -1 if a multi-line text's first line
/// doesn't fit, and otherwise what its last line leaves.
fn fits_str(s: &str, rem: isize) -> isize {
    if let Some(first) = s.split('\n').next().filter(|_| s.contains('\n')) {
        // A triple-quoted string's lines end where they end.
        if rem < pystr::len(first) as isize {
            return -1;
        }
        let last = s.rsplit('\n').next().unwrap_or("");
        return WIDTH as isize - pystr::len(last) as isize;
    }
    rem - pystr::len(s) as isize
}

/// Lays out a document.
///
/// # Arguments
///
/// * `doc` - The document.
/// * `col` - The column it starts at.
/// * `ind` - The indentation of its lines.
///
/// # Returns
///
/// Its text.
pub fn render(doc: &Doc, col: usize, ind: usize) -> String {
    render_stack(vec![item(ind, Mode::Break, doc)], col)
}

/// Lays out the entries of a stack.
///
/// # Arguments
///
/// * `stack` - The entries, the first last.
/// * `col`   - The column they start at.
///
/// # Returns
///
/// Their text.
fn render_stack(mut stack: Vec<Item<'_>>, col: usize) -> String {
    let mut out = String::new();
    let mut col = col;
    let room = |col: usize| WIDTH as isize - col as isize;
    while let Some(Item { ind, mode, node }) = stack.pop() {
        let d = match node {
            Node::Str(s) => {
                col = put_str(&mut out, s, col);
                continue;
            }
            Node::Rest(parts) => {
                fill_rest(&mut stack, parts, ind, col);
                continue;
            }
            Node::Doc(d) => d,
        };
        match d {
            Doc::Text(s) => col = put_str(&mut out, s, col),
            Doc::Cat(v) => push_all(&mut stack, ind, mode, v),
            Doc::Line { flat, pre, post } => {
                if mode == Mode::Flat {
                    out.push_str(flat);
                    col += pystr::len(flat);
                } else {
                    out.push_str(pre);
                    out.push('\n');
                    out.push_str(&" ".repeat(ind));
                    out.push_str(post);
                    col = ind + pystr::len(post);
                }
            }
            Doc::Hard => {
                out.push('\n');
                out.push_str(&" ".repeat(ind));
                col = ind;
            }
            Doc::Group(x) => {
                let flat = mode == Mode::Flat
                    || fits(vec![item(ind, Mode::Flat, x)], &stack, room(col));
                let m = if flat { Mode::Flat } else { Mode::Break };
                stack.push(item(ind, m, x));
            }
            Doc::Align(x) => stack.push(item(col, mode, x)),
            Doc::AlignPlus(n, x) => stack.push(item(col + n, mode, x)),
            Doc::Nest(n, x) => stack.push(item(ind + n, mode, x)),
            Doc::Fill(parts) => {
                if mode == Mode::Flat {
                    push_all(&mut stack, ind, Mode::Flat, parts);
                    continue;
                }
                let last = parts.len() == 1;
                let first = vec![
                    Item {
                        ind,
                        mode: Mode::Flat,
                        node: Node::Str(closing(parts, 1)),
                    },
                    item(ind, Mode::Flat, &parts[0]),
                ];
                let rest: &[Item<'_>] = if last { &stack } else { &[] };
                let cf = fits(first, rest, room(col));
                if !last {
                    stack.push(Item {
                        ind,
                        mode: Mode::Break,
                        node: Node::Rest(&parts[1..]),
                    });
                }
                let m = if cf { Mode::Flat } else { Mode::Break };
                stack.push(item(ind, m, &parts[0]));
            }
            Doc::Prefer(a, b) => {
                if mode == Mode::Flat {
                    stack.push(item(ind, Mode::Flat, a));
                } else {
                    let tail = tail_len(&stack);
                    let wa = measure(a, col, ind, tail).1;
                    let wb = measure(b, col, ind, tail).1;
                    let use_a = wa <= WIDTH || wa <= wb;
                    stack.push(item(
                        ind,
                        Mode::Break,
                        if use_a { a } else { b },
                    ));
                }
            }
            Doc::Choose(a, h) => {
                if mode == Mode::Flat {
                    stack.push(item(
                        ind,
                        Mode::Flat,
                        a.as_deref().unwrap_or(h),
                    ));
                } else {
                    let d = pick(a.as_deref(), h, col, ind, &stack);
                    stack.push(item(ind, Mode::Break, d));
                }
            }
        }
    }
    out
}

/// Places the rest of a fill, from a separator on: the separator breaks
/// unless the content after it fits, and that content breaks unless it
/// fits on a line of its own.
///
/// # Arguments
///
/// * `stack` - The layout stack.
/// * `parts` - The separator, the content after it, and what follows.
/// * `ind`   - The fill's indentation.
/// * `col`   - The column the separator starts at.
fn fill_rest<'a>(
    stack: &mut Vec<Item<'a>>,
    parts: &'a [Doc],
    ind: usize,
    col: usize,
) {
    let (sep, second) = (&parts[0], &parts[1]);
    let last = parts.len() == 2;
    let close = closing(parts, 2);
    let flat = |d: &'a Doc| item(ind, Mode::Flat, d);
    let close_item = Item {
        ind,
        mode: Mode::Flat,
        node: Node::Str(close),
    };
    let (sm, cm) = {
        let rest: &[Item<'_>] = if last { stack } else { &[] };
        let all = vec![close_item, flat(second), flat(sep)];
        if !matches!(sep, Doc::Hard)
            && fits(all, rest, WIDTH as isize - col as isize)
        {
            (Mode::Flat, Mode::Flat)
        } else {
            let post = match sep {
                Doc::Line { post, .. } => pystr::len(post),
                _ => 0,
            };
            let room = WIDTH as isize - ind as isize - post as isize;
            let own = fits(vec![close_item, flat(second)], rest, room);
            (Mode::Break, if own { Mode::Flat } else { Mode::Break })
        }
    };
    if !last {
        stack.push(Item {
            ind,
            mode: Mode::Break,
            node: Node::Rest(&parts[2..]),
        });
    }
    stack.push(item(ind, cm, second));
    stack.push(item(ind, sm, sep));
}

/// Puts text out, for [`render_stack`].
///
/// # Arguments
///
/// * `out` - The text so far.
/// * `s`   - The text.
/// * `col` - The column it starts at.
///
/// # Returns
///
/// The column after it.
fn put_str(out: &mut String, s: &str, col: usize) -> usize {
    out.push_str(s);
    match s.rfind('\n') {
        Some(i) => pystr::len(&s[i + 1..]),
        None => col + pystr::len(s),
    }
}

/// Measures how far what follows on the stack runs before it can break.
///
/// # Arguments
///
/// * `stack` - The layout stack.
///
/// # Returns
///
/// The number of columns.
fn tail_len(stack: &[Item<'_>]) -> usize {
    let mut n = 0;
    let mut items: Vec<Item<'_>> = Vec::new();
    let mut ri = stack.len();
    loop {
        if items.is_empty() {
            if ri == 0 {
                return n;
            }
            ri -= 1;
            items.push(stack[ri]);
        }
        let Item { ind, mode, node } = items.pop().expect("an item is left");
        let d = match node {
            Node::Str(s) => {
                if let Some(i) = s.find('\n') {
                    return n + pystr::len(&s[..i]);
                }
                n += pystr::len(s);
                continue;
            }
            Node::Rest(parts) => {
                push_all(&mut items, ind, mode, parts);
                continue;
            }
            Node::Doc(d) => d,
        };
        match d {
            Doc::Text(s) => {
                if let Some(i) = s.find('\n') {
                    return n + pystr::len(&s[..i]);
                }
                n += pystr::len(s);
            }
            Doc::Cat(v) | Doc::Fill(v) => push_all(&mut items, ind, mode, v),
            Doc::Line { flat, pre, .. } => {
                if mode == Mode::Break {
                    return n + pystr::len(pre);
                }
                n += pystr::len(flat);
            }
            Doc::Hard => return n,
            Doc::Group(x) | Doc::Align(x) | Doc::Prefer(x, _) => {
                items.push(item(ind, mode, x));
            }
            Doc::Nest(_, x) | Doc::AlignPlus(_, x) => {
                items.push(item(ind, mode, x));
            }
            Doc::Choose(a, h) => {
                items.push(item(ind, mode, a.as_deref().unwrap_or(h)));
            }
        }
    }
}

/// Says whether a line ends by opening a bracket: a hanging break. A
/// blank line counts, as it does in the Python.
///
/// # Arguments
///
/// * `line` - The line.
///
/// # Returns
///
/// Whether it does.
pub fn hangs(line: &str) -> bool {
    match line.trim_end_matches(pystr::is_space).chars().last() {
        Some(c) => OPEN.contains(c),
        None => true,
    }
}

/// What [`measure`] finds of a layout.
type Measure = (usize, usize, usize, usize);

/// Lays out a document to compare it with another layout.
///
/// # Arguments
///
/// * `doc`  - The document.
/// * `col`  - The column it starts at.
/// * `ind`  - The indentation of its lines.
/// * `tail` - The columns that follow it and can't break.
///
/// # Returns
///
/// The number of lines, the width of the widest, the number of hanging
/// breaks (lines that end by opening a bracket), and 1 if the first break
/// is inside an inner bracket (a staircase), else 0.
fn measure(doc: &Doc, col: usize, ind: usize, tail: usize) -> Measure {
    let pad = " ".repeat(tail);
    let stack = vec![
        Item {
            ind,
            mode: Mode::Break,
            node: Node::Str(&pad),
        },
        item(ind, Mode::Break, doc),
    ];
    let text = format!("{}{}", " ".repeat(col), render_stack(stack, col));
    let lines: Vec<&str> = text.split('\n').collect();
    let hung = lines[..lines.len() - 1].iter().filter(|x| hangs(x)).count();
    // A first continuation line that starts right of a later one, or
    // right of the column just past the layout's own opening bracket:
    // the first break is inside an inner bracket, a staircase.
    let cols: Vec<usize> = lines[1..]
        .iter()
        .map(|x| x.len() - x.trim_start_matches(' ').len())
        .collect();
    let deep = usize::from(cols.first().is_some_and(|&c| {
        c > col + 1 || cols[1..].iter().any(|&later| later < c)
    }));
    let widest = lines.iter().map(|x| pystr::len(x)).max().unwrap_or(0);
    (lines.len(), widest, hung, deep)
}

/// Chooses the layout of a `choose`: aligned, unless hanging fits where
/// aligned doesn't or takes fewer lines without a staircase.
///
/// # Arguments
///
/// * `al`    - The aligned layout, if there is one.
/// * `hg`    - The hanging layout.
/// * `col`   - The column it starts at.
/// * `ind`   - The indentation of its lines.
/// * `stack` - The layout stack of what follows it.
///
/// # Returns
///
/// The document of the layout chosen.
fn pick<'a>(
    al: Option<&'a Doc>,
    hg: &'a Doc,
    col: usize,
    ind: usize,
    stack: &[Item<'_>],
) -> &'a Doc {
    let Some(al) = al else {
        return hg;
    };
    let tail = tail_len(stack);
    let (na, wa, ha, da) = measure(al, col, ind, tail);
    let (nh, wh, hh, _) = measure(hg, col, ind, tail);
    let (a_ok, h_ok) = (wa <= WIDTH, wh <= WIDTH);
    // A hanging break nested in an aligned layout makes a staircase, and
    // a first break inside an inner bracket a smaller one. The hanging
    // layout's own break doesn't count against it, and its lines step
    // back to its indent by design.
    let a_score = (na + 2 * ha + da) as isize;
    let h_score = nh as isize + 2 * (hh as isize - 1);
    if a_ok && (!h_ok || a_score <= h_score) {
        return al;
    }
    if h_ok {
        return hg;
    }
    if wa <= wh {
        al
    } else {
        hg
    }
}
