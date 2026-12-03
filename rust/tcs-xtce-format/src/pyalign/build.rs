//! A statement's atoms nested into brackets, and the document that lays
//! them out.

use super::atoms::{Atom, Kind};
use super::doc::{cat, line, text, Doc};
use super::strings::{
    merge, mergeable, newline_end, parse_str, quotes_for, string_breaks, Quotes,
};

/// The brackets that open.
pub const OPEN: &str = "([{";

/// The brackets that close.
pub const CLOSE: &str = ")]}";

/// The keywords an element may break before, which bind loosest.
const BREAK_BEFORE: [&str; 5] = ["and", "or", "if", "else", "for"];

/// The binary operators an element may break before.
const BINOPS: [&str; 8] = ["+", "-", "*", "/", "//", "%", "|", "&"];

/// Python's keywords, as `keyword.iskeyword` knows them.
const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break",
    "class", "continue", "def", "del", "elif", "else", "except", "finally",
    "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// Says whether text is a substring of another, as Python's `in` on
/// strings does: the empty string is in every string.
///
/// # Arguments
///
/// * `s`   - The text.
/// * `set` - The string it may be in.
///
/// # Returns
///
/// Whether it is.
pub fn within(s: &str, set: &str) -> bool {
    set.contains(s)
}

/// A bracket and the elements between its commas.
#[derive(Debug, Clone)]
pub struct Group {
    /// The opening bracket.
    pub open: Atom,
    /// The elements, each a list of parts.
    pub elems: Vec<Vec<Part>>,
    /// The closing bracket.
    pub close: Option<Atom>,
    /// Whether a comma ends the last element.
    pub trailing: bool,
    /// What a comma inside doesn't separate: inside `for ... in` or
    /// `lambda ...:`.
    pub binding: Option<&'static str>,
    /// A comment on the opening bracket's line.
    pub open_comment: Option<Atom>,
}

/// A part of a statement: an atom or a bracket.
#[derive(Debug, Clone)]
pub enum Part {
    /// An atom.
    Atom(Atom),
    /// A bracket and what it holds.
    Group(Group),
}

impl Part {
    /// Gives the part's first atom.
    ///
    /// # Returns
    ///
    /// The atom, or the opening bracket.
    fn first(&self) -> &Atom {
        match self {
            Part::Atom(a) => a,
            Part::Group(g) => &g.open,
        }
    }

    /// Gives the part's last atom.
    ///
    /// # Returns
    ///
    /// The atom, or the closing bracket.
    fn last(&self) -> &Atom {
        match self {
            Part::Atom(a) => a,
            Part::Group(g) => g.close.as_ref().expect("the bracket closes"),
        }
    }

    /// Says whether the part is a comment.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn is_comment(&self) -> bool {
        matches!(self, Part::Atom(a) if a.kind == Kind::Comment)
    }
}

/// Gives the list the next part of a statement goes in: the last
/// element of the innermost open bracket, or the top level.
///
/// # Arguments
///
/// * `top`   - The top level.
/// * `stack` - The open brackets.
///
/// # Returns
///
/// The list.
fn current<'a>(
    top: &'a mut Vec<Part>,
    stack: &'a mut [Group],
) -> &'a mut Vec<Part> {
    match stack.last_mut() {
        Some(g) => g.elems.last_mut().expect("a group has an element"),
        None => top,
    }
}

/// Nests atoms into groups.
///
/// # Arguments
///
/// * `atoms` - A statement's atoms.
///
/// # Returns
///
/// The top-level list of parts: atoms and groups.
pub fn tree_of(atoms: &[Atom]) -> Vec<Part> {
    let mut top: Vec<Part> = Vec::new();
    let mut stack: Vec<Group> = Vec::new();
    let mut prev: Option<&Atom> = None;
    for a in atoms {
        let op = a.kind == Kind::Op;
        if op && within(&a.text, OPEN) {
            stack.push(Group {
                open: a.clone(),
                elems: vec![Vec::new()],
                close: None,
                trailing: false,
                binding: None,
                open_comment: None,
            });
        } else if op && within(&a.text, CLOSE) {
            let mut g = stack.pop().expect("brackets match");
            if g.elems.last().is_some_and(Vec::is_empty) {
                g.elems.pop();
                if !g.elems.is_empty() {
                    g.trailing = true;
                }
            }
            g.close = Some(a.clone());
            current(&mut top, &mut stack).push(Part::Group(g));
        } else if !stack.is_empty()
            && ((a.kind == Kind::Name && a.is(&["for", "lambda", "in"]))
                || (op && a.text == ":"))
        {
            let g = stack.last_mut().expect("a bracket is open");
            if a.is(&["for", "lambda"]) {
                g.binding =
                    Some(if a.text == "for" { "for" } else { "lambda" });
            } else if matches!(
                (a.text.as_str(), g.binding),
                ("in", Some("for")) | (":", Some("lambda"))
            ) {
                g.binding = None;
            }
            current(&mut top, &mut stack).push(Part::Atom(a.clone()));
        } else if op
            && a.text == ","
            && stack.last().is_some_and(|g| g.binding.is_none())
        {
            let g = stack.last_mut().expect("a bracket is open");
            g.elems.push(Vec::new());
        } else if a.kind == Kind::Comment
            && stack.last().is_some_and(|g| {
                g.open_comment.is_none()
                    && (a.row == g.open.row
                        || (g.elems.last().is_some_and(Vec::is_empty)
                            && g.elems.len() == 1
                            && a.text.starts_with("# noqa")))
            })
        {
            // A comment on the opener's line stays on it.
            let g = stack.last_mut().expect("a bracket is open");
            g.open_comment = Some(a.clone());
        } else if a.kind == Kind::Comment
            && stack
                .last()
                .is_some_and(|g| g.elems.last().is_some_and(Vec::is_empty))
            && prev.is_some_and(|p| p.text == "," && p.row == a.row)
        {
            // A comment after a comma belongs to the element before it.
            let g = stack.last_mut().expect("a bracket is open");
            let n = g.elems.len();
            g.elems[n - 2].push(Part::Atom(a.clone()));
        } else {
            current(&mut top, &mut stack).push(Part::Atom(a.clone()));
        }
        prev = Some(a);
    }
    top
}

/// Gives the space between two parts: as written when they were on one
/// line, otherwise what Python style puts there.
///
/// # Arguments
///
/// * `a` - The last atom of the first part.
/// * `b` - The first atom of the part after it.
///
/// # Returns
///
/// The space, possibly empty.
fn gap(a: &Atom, b: &Atom) -> String {
    if b.kind == Kind::Comment {
        return "  ".to_string();
    }
    if a.erow == b.row {
        return " ".repeat(b.col.saturating_sub(a.ecol));
    }
    if within(&a.text, OPEN)
        || within(&b.text, CLOSE)
        || b.is(&[",", ".", ":"])
        || a.text == "."
    {
        return String::new();
    }
    " ".to_string()
}

/// Says whether a part can end a value, so that a bracket after it is a
/// call or subscript and an operator after it is binary.
///
/// # Arguments
///
/// * `a` - The part's last atom.
///
/// # Returns
///
/// Whether it is a name (not a keyword other than None, True or False), a
/// number, a string or a closed bracket.
fn is_value_end(a: &Atom) -> bool {
    if a.kind == Kind::Name {
        return !KEYWORDS.contains(&a.text.as_str())
            || a.is(&["None", "True", "False"]);
    }
    matches!(a.kind, Kind::Number | Kind::Str) || within(&a.text, CLOSE)
}

/// Says whether, and how loosely, an element may break before a part.
///
/// # Arguments
///
/// * `parts` - The element's parts.
/// * `i`     - The index of the part.
///
/// # Returns
///
/// 0 if the element can't break before `parts[i]`; 1 before a keyword
/// (comprehension, conditional or boolean), which binds loosest; 2 before
/// a binary operator.
fn breaks_before(parts: &[Part], i: usize) -> u8 {
    let Part::Atom(p) = &parts[i] else {
        return 0;
    };
    if i == 0 {
        return 0;
    }
    let q = &parts[i - 1];
    if p.kind == Kind::Name && p.is(&BREAK_BEFORE) {
        let after_async = matches!(q, Part::Atom(q) if q.text == "async");
        return if after_async { 0 } else { 1 };
    }
    if p.kind == Kind::Name && p.text == "async" {
        return 1;
    }
    if p.kind == Kind::Op && p.is(&BINOPS) && is_value_end(q.last()) {
        2
    } else {
        0
    }
}

/// Builds a statement's document.
pub struct Builder {
    /// The hanging indent for top-level brackets.
    pub hang: usize,
    /// The bracket of `if (`, whose contents line up with the body unless
    /// continuation lines go in further, if there is one: its atom's id.
    pub plus: Option<usize>,
}

impl Builder {
    /// Makes the document of a bracket and its elements.
    ///
    /// # Arguments
    ///
    /// * `g`    - The group.
    /// * `top`  - Whether it is at the statement's top level, where it
    ///            hangs by the statement's indent.
    /// * `call` - Whether it is a call or subscript.
    ///
    /// # Returns
    ///
    /// The document: a choice of the aligned and hanging layouts, or only
    /// hanging when comments are inside.
    fn group_doc(&self, g: Group, top: bool, call: bool) -> Doc {
        let n = g.elems.len();
        let close = g.close.clone().expect("the bracket closes");
        if n == 0 {
            return text(&format!("{}{}", g.open.text, close.text));
        }
        let only_commented = n == 1
            && g.elems[0].len() == 1
            && !g.trailing
            && match &g.elems[0][0] {
                Part::Group(o) => {
                    o.open_comment.is_some()
                        || o.elems.iter().flatten().any(Part::is_comment)
                }
                Part::Atom(_) => false,
            };
        if only_commented {
            // f({ with comments inside: the inner bracket hangs from the
            // line, not from the outer bracket.
            let Some(Part::Group(only)) = g.elems.into_iter().flatten().next()
            else {
                unreachable!("the element is a group");
            };
            return cat(vec![
                text(&g.open.text),
                self.group_doc(only, top, false),
                text(&close.text),
            ]);
        }
        // A one-element tuple needs its comma.
        let keep = g.trailing && g.open.text == "(" && n == 1 && !call;
        let commented = g.elems.iter().flatten().any(Part::is_comment);
        let mut contents = Vec::new();
        let mut tail_comment = false;
        for (i, mut e) in g.elems.into_iter().enumerate() {
            let mut trail = Vec::new();
            while e.last().is_some_and(Part::is_comment) {
                trail.insert(0, e.pop().expect("a part is left"));
            }
            let mut d = self.elem_doc(e);
            if Some(g.open.id) == self.plus {
                if let Doc::Align(x) = d {
                    d = Doc::AlignPlus(4, x);
                }
            }
            if i < n - 1 || keep {
                d = cat(vec![d, text(",")]);
            }
            for c in &trail {
                d = cat(vec![d, text(&format!("  {}", c.first().text))]);
            }
            contents.push(d);
            if i < n - 1 {
                contents.push(if commented {
                    Doc::Hard
                } else {
                    line(" ", "", "")
                });
            } else if !trail.is_empty() {
                tail_comment = true;
            }
        }
        let body = Doc::Fill(contents);
        let nest = if top { self.hang } else { 4 };
        let end = if tail_comment { Doc::Hard } else { text("") };
        if let Some(oc) = &g.open_comment {
            return cat(vec![
                text(&g.open.text),
                text(&format!("  {}", oc.text)),
                Doc::Nest(nest, Box::new(cat(vec![Doc::Hard, body]))),
                end,
                text(&close.text),
            ]);
        }
        let al = (!commented).then(|| {
            Box::new(cat(vec![
                text(&g.open.text),
                Doc::Align(Box::new(body.clone())),
                text(&close.text),
            ]))
        });
        let hg = cat(vec![
            text(&g.open.text),
            Doc::Nest(nest, Box::new(cat(vec![line("", "", ""), body]))),
            end,
            text(&close.text),
        ]);
        Doc::Group(Box::new(Doc::Choose(al, Box::new(hg))))
    }

    /// Makes the document of parts on one line; brackets inside may
    /// break.
    ///
    /// # Arguments
    ///
    /// * `parts` - The parts.
    /// * `top`   - Whether they are the statement's top level.
    ///
    /// # Returns
    ///
    /// The document.
    pub fn seq_doc(&self, parts: Vec<Part>, top: bool) -> Doc {
        let mut out = Vec::new();
        let mut prev: Option<Atom> = None;
        let mut it = parts.into_iter().peekable();
        while let Some(p) = it.next() {
            if let Some(a) = &prev {
                out.push(text(&gap(a, p.first())));
            }
            match p {
                Part::Group(g) => {
                    let call = prev.as_ref().is_some_and(is_value_end);
                    prev = g.close.clone();
                    out.push(self.group_doc(g, top, call));
                }
                Part::Atom(a) if a.kind == Kind::Str => {
                    let mut run = vec![a];
                    while let Some(Part::Atom(b)) = it.peek() {
                        if b.kind != Kind::Str {
                            break;
                        }
                        let Some(Part::Atom(b)) = it.next() else {
                            unreachable!("peeked an atom");
                        };
                        run.push(b);
                    }
                    out.push(self.strings_doc(&run, !top));
                    prev = run.pop();
                }
                Part::Atom(a) => {
                    out.push(text(&a.text));
                    prev = Some(a);
                }
            }
        }
        cat(out)
    }

    /// Makes the document of adjacent string literals.
    ///
    /// # Arguments
    ///
    /// * `atoms`     - The literals.
    /// * `breakable` - Whether they are inside brackets, so may break.
    ///
    /// # Returns
    ///
    /// The document: mergeable literals joined and broken at word and tag
    /// boundaries, a literal that ends a line of text ending the source
    /// line.
    fn strings_doc(&self, atoms: &[Atom], breakable: bool) -> Doc {
        let texts: Vec<String> = atoms.iter().map(|a| a.text.clone()).collect();
        if !breakable {
            return text(&texts.join(" "));
        }
        let quotes = |t: &str| {
            if parse_str(t).is_some() {
                quotes_for(t)
            } else {
                Quotes::NONE
            }
        };
        let mut runs: Vec<Vec<String>> = vec![vec![texts[0].clone()]];
        let mut qs = quotes(&texts[0]);
        for t in &texts[1..] {
            let tq = quotes(t);
            let last = runs.last().and_then(|r| r.last()).expect("a run");
            if mergeable(last, t) && !qs.and(tq).is_empty() {
                runs.last_mut().expect("a run").push(t.clone());
                qs = qs.and(tq);
            } else {
                runs.push(vec![t.clone()]);
                qs = tq;
            }
        }
        let mut docs = Vec::new();
        let mut ends = Vec::new();
        for r in &runs {
            ends.push(newline_end(r.last().expect("a run has a literal")));
            if parse_str(&r[0]).is_none() {
                docs.push(text(&r.join(" ")));
            } else {
                docs.push(string_breaks(&merge(r)));
            }
        }
        if docs.len() == 1 {
            let d = docs.pop().expect("a document");
            return match d {
                Doc::Text(_) => d,
                _ => Doc::Align(Box::new(d)),
            };
        }
        let mut parts = Vec::new();
        for (i, d) in docs.into_iter().enumerate() {
            if i > 0 {
                // A literal that ends a line of text ends the source line.
                parts.push(if ends[i - 1] {
                    Doc::Hard
                } else {
                    line(" ", "", "")
                });
            }
            parts.push(d);
        }
        Doc::Align(Box::new(Doc::Fill(parts)))
    }

    /// Makes the document of an element of a bracket: it may break before
    /// boolean, conditional and binary operators, and between string
    /// literals.
    ///
    /// # Arguments
    ///
    /// * `parts` - The element's parts.
    ///
    /// # Returns
    ///
    /// The document.
    fn elem_doc(&self, parts: Vec<Part>) -> Doc {
        let lead_n = parts.iter().take_while(|p| p.is_comment()).count();
        let mut parts = parts;
        let rest = parts.split_off(lead_n);
        let lead = parts;
        let kinds: Vec<u8> =
            (0..rest.len()).map(|i| breaks_before(&rest, i)).collect();
        let mut runs: Vec<Vec<Part>> = vec![Vec::new()];
        let mut seps: Vec<Doc> = Vec::new();
        for (i, p) in rest.into_iter().enumerate() {
            if p.is_comment() {
                runs.last_mut().expect("a run").push(p);
                runs.push(Vec::new());
                seps.push(Doc::Hard);
                continue;
            }
            if !runs.last().expect("a run").is_empty() && kinds[i] == 1 {
                runs.push(Vec::new());
                seps.push(line(" ", "", ""));
            }
            runs.last_mut().expect("a run").push(p);
        }
        if runs.last().is_some_and(Vec::is_empty) && runs.len() > 1 {
            runs.pop();
            seps.pop();
        }
        let mut doc = if runs.len() == 1 {
            self.terms_doc(runs.pop().expect("a run"))
        } else {
            let mut runs = runs.into_iter();
            let mut contents =
                vec![self.terms_doc(runs.next().expect("a run"))];
            for (s, r) in seps.into_iter().zip(runs) {
                contents.push(s);
                contents.push(self.terms_doc(r));
            }
            Doc::Align(Box::new(Doc::Fill(contents)))
        };
        for c in lead.iter().rev() {
            doc = cat(vec![text(&c.first().text), Doc::Hard, doc]);
        }
        doc
    }

    /// Makes the document of parts that may break before binary
    /// operators, which bind more tightly than the keywords `elem_doc`
    /// breaks before.
    ///
    /// # Arguments
    ///
    /// * `parts` - The parts.
    ///
    /// # Returns
    ///
    /// The document.
    fn terms_doc(&self, parts: Vec<Part>) -> Doc {
        let kinds: Vec<u8> =
            (0..parts.len()).map(|i| breaks_before(&parts, i)).collect();
        let mut runs: Vec<Vec<Part>> = vec![Vec::new()];
        for (i, p) in parts.into_iter().enumerate() {
            if !runs.last().expect("a run").is_empty()
                && !p.is_comment()
                && kinds[i] == 2
            {
                runs.push(Vec::new());
            }
            runs.last_mut().expect("a run").push(p);
        }
        let mut runs = runs.into_iter();
        let first = self.seq_doc(runs.next().expect("a run"), false);
        let rest: Vec<Vec<Part>> = runs.collect();
        if rest.is_empty() {
            return first;
        }
        let mut contents = vec![first];
        for r in rest {
            contents.push(line(" ", "", ""));
            contents.push(self.seq_doc(r, false));
        }
        Doc::Align(Box::new(Doc::Fill(contents)))
    }
}
