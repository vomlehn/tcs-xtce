//! String literals: taking them apart, joining adjacent ones, and
//! breaking long ones into pieces.

use super::doc::{line, Doc};
use crate::pystr::{chars, text};

/// A string literal taken apart.
#[derive(Debug, Clone)]
pub struct Literal {
    /// Its prefix, such as `rb` or `f`.
    pub pre: String,
    /// Its quote character.
    pub quote: char,
    /// What is between its quotes.
    pub body: String,
}

/// Takes a string literal apart.
///
/// # Arguments
///
/// * `lit` - The literal.
///
/// # Returns
///
/// Its prefix, quote and body, or None if it is triple-quoted.
pub fn parse_str(lit: &str) -> Option<Literal> {
    let c = chars(lit);
    let i = c.iter().position(|&ch| ch == '"' || ch == '\'')?;
    let rest = text(&c[i..]);
    if rest.starts_with("\"\"\"") || rest.starts_with("'''") {
        return None;
    }
    let body = if c.len() >= i + 2 {
        text(&c[i + 1..c.len() - 1])
    } else {
        String::new()
    };
    Some(Literal {
        pre: text(&c[..i]),
        quote: c[i],
        body,
    })
}

/// Says whether an f-string body has replacement fields.
///
/// # Arguments
///
/// * `body` - The body.
///
/// # Returns
///
/// Whether a brace is left once doubled braces are taken out.
pub fn fields(body: &str) -> bool {
    body.replace("{{", "").replace("}}", "").contains('{')
}

/// Writes a string literal with the other quote character.
///
/// # Arguments
///
/// * `lit`   - The literal.
/// * `quote` - The quote character wanted.
///
/// # Returns
///
/// The literal with `quote`; None if it is triple-quoted or its body
/// holds `quote` or an escaped quote.
pub fn requote(lit: &str, quote: char) -> Option<String> {
    let p = parse_str(lit)?;
    if p.quote == quote {
        return Some(lit.to_string());
    }
    if p.body.contains(quote) || p.body.contains(&format!("\\{}", p.quote)) {
        return None;
    }
    Some(format!("{}{quote}{}{quote}", p.pre, p.body))
}

/// Says whether a body ends with a newline escape whose backslash isn't
/// itself escaped.
///
/// # Arguments
///
/// * `body` - The body.
///
/// # Returns
///
/// Whether it does.
fn ends_newline_escape(body: &str) -> bool {
    let Some(rest) = body.strip_suffix('n') else {
        return false;
    };
    rest.chars().rev().take_while(|&c| c == '\\').count() % 2 == 1
}

/// Says whether a literal ends with a newline escape.
///
/// # Arguments
///
/// * `lit` - The literal.
///
/// # Returns
///
/// Whether its body ends with a newline escape whose backslash isn't
/// itself escaped; false for a raw or triple-quoted literal.
pub fn newline_end(lit: &str) -> bool {
    match parse_str(lit) {
        Some(p) if !p.pre.to_lowercase().contains('r') => {
            ends_newline_escape(&p.body)
        }
        _ => false,
    }
}

/// Says whether literal `b` can join literal `a` as one literal.
///
/// # Arguments
///
/// * `a` - The first literal.
/// * `b` - The literal after it.
///
/// # Returns
///
/// Whether they have the same prefix, apart from f, that isn't bytes or
/// raw, `b` can take `a`'s quote, and `a` doesn't end a line of text with
/// a newline escape.
pub fn mergeable(a: &str, b: &str) -> bool {
    let (Some(pa), Some(pb)) = (parse_str(a), parse_str(b)) else {
        return false;
    };
    let fa = pa.pre.to_lowercase().replace('f', "");
    let fb = pb.pre.to_lowercase().replace('f', "");
    if fa != fb
        || fa.contains('b')
        || fa.contains('r')
        || requote(b, pa.quote).is_none()
    {
        return false;
    }
    // A piece ending in a newline escape ends a line of text on purpose.
    !ends_newline_escape(&pa.body)
}

/// A set of the two quote characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quotes {
    /// Whether `"` is in the set.
    pub double: bool,
    /// Whether `'` is in the set.
    pub single: bool,
}

impl Quotes {
    /// The set of neither quote.
    pub const NONE: Quotes = Quotes {
        double: false,
        single: false,
    };

    /// Intersects two sets.
    ///
    /// # Arguments
    ///
    /// * `other` - The other set.
    ///
    /// # Returns
    ///
    /// The quotes in both.
    pub fn and(self, other: Quotes) -> Quotes {
        Quotes {
            double: self.double && other.double,
            single: self.single && other.single,
        }
    }

    /// Says whether the set is empty.
    ///
    /// # Returns
    ///
    /// Whether it holds neither quote.
    pub fn is_empty(self) -> bool {
        !self.double && !self.single
    }
}

/// Gives the quote characters a literal can be written with.
///
/// # Arguments
///
/// * `lit` - The literal.
///
/// # Returns
///
/// The quotes.
pub fn quotes_for(lit: &str) -> Quotes {
    Quotes {
        double: requote(lit, '"').is_some(),
        single: requote(lit, '\'').is_some(),
    }
}

/// Joins adjacent string literals into one.
///
/// # Arguments
///
/// * `pieces` - The literals, which [`mergeable`] allows joining.
///
/// # Returns
///
/// The joined literal's prefix, quote and body; an f prefix if any piece
/// has one, with the braces of the others doubled.
pub fn merge(pieces: &[String]) -> Literal {
    let qs = pieces.iter().fold(
        Quotes {
            double: true,
            single: true,
        },
        |qs, p| qs.and(quotes_for(p)),
    );
    let quote = if qs.double { '"' } else { '\'' };
    let parsed: Vec<Literal> = pieces
        .iter()
        .map(|p| {
            let p = requote(p, quote).expect("the pieces share a quote");
            parse_str(&p).expect("a piece isn't triple-quoted")
        })
        .collect();
    let fs = parsed.iter().any(|p| p.pre.to_lowercase().contains('f'));
    let pre = parsed[0].pre.to_lowercase().replace('f', "");
    let mut body = String::new();
    for p in &parsed {
        if fs && !p.pre.to_lowercase().contains('f') {
            body.push_str(&p.body.replace('{', "{{").replace('}', "}}"));
        } else {
            body.push_str(&p.body);
        }
    }
    Literal {
        pre: if fs { format!("{pre}f") } else { pre },
        quote,
        body,
    }
}

/// Says whether some text ends inside an escape sequence whose digits or
/// name a cut would split, as the Python's
/// `\\(x[0-9a-fA-F]{0,1}|u[0-9a-fA-F]{0,3}|U[0-9a-fA-F]{0,7}|N\{[^}]*)$`.
///
/// # Arguments
///
/// * `tail` - The text before the cut.
///
/// # Returns
///
/// Whether it does.
fn open_escape(tail: &[char]) -> bool {
    (0..tail.len()).any(|p| {
        if tail[p] != '\\' {
            return false;
        }
        let rest = &tail[p + 1..];
        let hex = |n: usize| {
            rest.len() - 1 <= n && rest[1..].iter().all(char::is_ascii_hexdigit)
        };
        match rest.first() {
            Some('x') => hex(1),
            Some('u') => hex(3),
            Some('U') => hex(7),
            Some('N') => rest.get(1) == Some(&'{') && !rest[2..].contains(&'}'),
            _ => false,
        }
    })
}

/// Says whether a literal's body can be split before index `k`: not
/// inside an escape sequence or an f-string's replacement field.
///
/// # Arguments
///
/// * `body` - The literal's body.
/// * `k`    - Where it would be split.
/// * `raw`  - Whether the literal is raw.
/// * `is_f` - Whether it is an f-string.
///
/// # Returns
///
/// Whether it can.
fn cut_ok(body: &[char], k: usize, raw: bool, is_f: bool) -> bool {
    if k == 0 || k >= body.len() {
        return false;
    }
    let slashes = body[..k].iter().rev().take_while(|&&c| c == '\\').count();
    if slashes > 0 && (raw || slashes % 2 == 1) {
        return false;
    }
    if open_escape(&body[k.saturating_sub(10)..k]) {
        return false;
    }
    if is_f {
        let mut depth = 0isize;
        let mut i = 0;
        while i < k {
            if depth == 0
                && i + 1 < body.len()
                && ((body[i] == '{' && body[i + 1] == '{')
                    || (body[i] == '}' && body[i + 1] == '}'))
            {
                i += 2;
                continue;
            }
            if body[i] == '{' {
                depth += 1;
            } else if body[i] == '}' {
                depth -= 1;
            }
            i += 1;
        }
        if depth != 0 || i > k {
            return false;
        }
    }
    true
}

/// Makes a literal that breaks into adjacent literals at word and tag
/// boundaries.
///
/// Every piece keeps the prefix; f prefixes that pieces don't need are
/// dropped afterwards (see `drop_needless_f`).
///
/// # Arguments
///
/// * `lit` - The literal, taken apart.
///
/// # Returns
///
/// The document; for an f-string, one that prefers breaking at spaces to
/// breaking at replacement fields.
pub fn string_breaks(lit: &Literal) -> Doc {
    let raw = lit.pre.contains('r');
    let is_f = lit.pre.contains('f');
    let body = chars(&lit.body);
    let n = body.len();
    let good: Vec<usize> = (1..n.max(1))
        .filter(|&k| {
            ((body[k - 1] == ' ' && body[k] != ' ')
                || body[k] == '<'
                || body[k - 1] == '|')
                && cut_ok(&body, k, raw, is_f)
        })
        .collect();
    let more: Vec<usize> = (1..n.max(1))
        .filter(|&k| {
            good.contains(&k)
                || (is_f
                    && (body[k] == '{' || body[k - 1] == '}')
                    && cut_ok(&body, k, raw, is_f))
        })
        .collect();
    let a = pieces_doc(lit, &body, &good);
    if more == good {
        return a;
    }
    // Breaking at a replacement field reads worse than at a space.
    Doc::Prefer(Box::new(a), Box::new(pieces_doc(lit, &body, &more)))
}

/// Makes the document of a literal cut into pieces.
///
/// # Arguments
///
/// * `lit`  - The literal, taken apart.
/// * `body` - Its body's characters.
/// * `cuts` - The indices in the body where it may be cut.
///
/// # Returns
///
/// The literal as text if there are no cuts, otherwise a fill of the
/// pieces, each a literal of its own, with breaks between them.
fn pieces_doc(lit: &Literal, body: &[char], cuts: &[usize]) -> Doc {
    let q = lit.quote.to_string();
    let mut bounds = vec![0];
    bounds.extend_from_slice(cuts);
    bounds.push(body.len());
    let last = bounds.len() - 2;
    let mut parts = Vec::new();
    for (i, w) in bounds.windows(2).enumerate() {
        if i > 0 {
            parts.push(line("", &q, &format!("{}{q}", lit.pre)));
        }
        let mut c = text(&body[w[0]..w[1]]);
        if i == 0 {
            c = format!("{}{q}{c}", lit.pre);
        }
        if i == last {
            c.push_str(&q);
        }
        parts.push(Doc::Text(c));
    }
    if parts.len() == 1 {
        parts.pop().expect("there is a part")
    } else {
        Doc::Fill(parts)
    }
}
