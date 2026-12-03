//! Documentation headers for the functions the emitters write.
//!
//! Every generated Rust function gets a rustdoc header built from a
//! summary, the parameters with what each means, what the function
//! returns and how it fails. Descriptions are filled to
//! [`WIDTH`] columns, and each list's descriptions start in one column.
//!
//! The phrases that say what a writer of a schema type accepts and how it
//! fails are built here too.
//!
//! The C binding's comments, which describe structs rather than
//! functions, are filled by [`c_comment`].

use std::collections::HashMap;

use tcs_xtce_format::wrap::WIDTH;

use crate::binding::{Binding, Card, ChoiceType, ContentField};
use crate::model::UNBOUNDED;

/// Counts the characters of a string, as Python's `len` does.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// Its length in characters.
fn len(s: &str) -> usize {
    s.chars().count()
}

/// Fills text into lines at word boundaries.
///
/// # Arguments
///
/// * `text`  - The text; runs of whitespace become single spaces.
/// * `width` - The widest a line may be. A word longer than this gets a
///             line of its own.
///
/// # Returns
///
/// The lines, at least one.
pub fn fill(text: &str, width: usize) -> Vec<String> {
    let mut words = text.split_whitespace();
    let Some(first) = words.next() else {
        return vec![String::new()];
    };
    let mut lines = vec![first.to_string()];
    for word in words {
        let last = lines.last_mut().expect("a line");
        if len(last) + 1 + len(word) <= width {
            last.push(' ');
            last.push_str(word);
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

/// Fills text after a label, continuing in the column it starts in.
///
/// # Arguments
///
/// * `head`  - The label, padded to the column the text starts in.
/// * `text`  - The text that follows the label.
/// * `width` - The widest a line may be, label included.
///
/// # Returns
///
/// The lines: the label and the text's first line, then the rest indented
/// to the label's width.
fn hang(head: &str, text: &str, width: usize) -> Vec<String> {
    let body = fill(text, width.saturating_sub(len(head)).max(20));
    let pad = " ".repeat(len(head));
    let mut out = vec![format!("{head}{}", body[0])];
    out.extend(body[1..].iter().map(|b| format!("{pad}{b}")));
    out
}

/// Lays out a list of labelled descriptions in one column.
///
/// # Arguments
///
/// * `entries` - Each entry's label and description.
/// * `sep`     - What separates the longest label from its description.
/// * `width`   - The widest a line may be.
///
/// # Returns
///
/// The lines of every entry.
fn entries(entries: &[(String, &str)], sep: &str, width: usize) -> Vec<String> {
    let col = entries.iter().map(|(l, _)| len(l)).max().unwrap_or(0);
    let mut out = Vec::new();
    for (label, text) in entries {
        let pad = " ".repeat(col - len(label));
        out.extend(hang(&format!("{label}{pad}{sep}"), text, width));
    }
    out
}

/// Formats a rustdoc header.
///
/// # Arguments
///
/// * `summary` - What the function does.
/// * `params`  - Each parameter, other than a receiver, with what it
///               means.
/// * `returns` - What the function returns, or `None` if nothing.
/// * `errors`  - When the function returns an error, for one returning a
///               `Result`, or `None`.
/// * `indent`  - The indentation of the function.
///
/// # Returns
///
/// The header's lines, each starting with `indent` and `///`.
pub fn rust(
    summary: &str,
    params: &[(&str, &str)],
    returns: Option<&str>,
    errors: Option<&str>,
    indent: &str,
) -> Vec<String> {
    let lead = format!("{indent}/// ");
    let width = WIDTH - len(&lead);
    let mut out = fill(summary, width);
    if !params.is_empty() {
        out.extend(["", "# Arguments", ""].map(String::from));
        let list: Vec<(String, &str)> = params
            .iter()
            .map(|(n, d)| (format!("* `{n}`"), *d))
            .collect();
        out.extend(entries(&list, " - ", width));
    }
    for (title, text) in [("Returns", returns), ("Errors", errors)] {
        if let Some(text) = text.filter(|t| !t.is_empty()) {
            out.extend([String::new(), format!("# {title}"), String::new()]);
            out.extend(fill(text, width));
        }
    }
    out.into_iter()
        .map(|line| format!("{lead}{line}").trim_end().to_string())
        .collect()
}

/// Formats a C comment, filled to the line width.
///
/// # Arguments
///
/// * `text`   - What it says.
/// * `indent` - Its indentation, in spaces.
///
/// # Returns
///
/// The comment's lines: `/* ` and the text, its other lines starting
/// ` * `, the last ending ` */`.
pub fn c_comment(text: &str, indent: &str) -> Vec<String> {
    let width = WIDTH - len(indent) - 3;
    let body = fill(text, width - 3);
    let last = body.len() - 1;
    body.iter()
        .enumerate()
        .map(|(i, line)| {
            let lead = if i == 0 { "/* " } else { " * " };
            let end = if i == last { " */" } else { "" };
            format!("{indent}{lead}{line}{end}").trim_end().to_string()
        })
        .collect()
}

// -- phrases ---------------------------------------------------------------

/// Joins items as English does.
///
/// # Arguments
///
/// * `items` - The items, at least one.
/// * `conj`  - The word before the last item.
///
/// # Returns
///
/// `a`, `a and b` or `a, b and c`.
pub fn series(items: &[String], conj: &str) -> String {
    match items {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} {conj} {b}"),
        [rest @ .., last] => format!("{} {conj} {last}", rest.join(", ")),
    }
}

/// Says why a writer can fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fails {
    /// It can fail itself.
    Own,
    /// Writing what it holds can fail.
    Nested,
}

/// Says whether a writer checks how many items a field holds.
///
/// # Arguments
///
/// * `f` - A content field of a record.
///
/// # Returns
///
/// Whether it is repeated with bounds narrower than none to unbounded.
fn counted(f: &ContentField) -> bool {
    let (card, min, max) = f.occurs();
    card == Card::Many && !(min == 0 && max == UNBOUNDED)
}

/// Finds which types' writers can fail, and why.
///
/// # Arguments
///
/// * `b`            - The binding.
/// * `choices_fail` - Whether writing a choice fails when it holds an
///                    alternative it doesn't have, as in Python.
/// * `counts`       - Whether writing a repeated element with more or
///                    fewer items than the schema allows fails.
///
/// # Returns
///
/// For each record or choice whose writer can fail, why.
pub fn write_failures(
    b: &Binding,
    choices_fail: bool,
    counts: bool,
) -> HashMap<String, Fails> {
    let mut fails = HashMap::new();
    if choices_fail {
        fails.extend(b.choices.keys().map(|n| (n.clone(), Fails::Own)));
    }
    for (name, r) in &b.records {
        if counts && r.content.iter().any(counted) {
            fails.insert(name.clone(), Fails::Own);
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for (name, r) in &b.records {
            if fails.contains_key(name) {
                continue;
            }
            let nested = r.content.iter().any(|f| {
                let inner = match f {
                    ContentField::Elem(e) => e.ty.complex(),
                    ContentField::Choice(c) => Some(c.choice.as_str()),
                };
                inner.is_some_and(|i| fails.contains_key(i))
            });
            if nested {
                fails.insert(name.clone(), Fails::Nested);
                changed = true;
            }
        }
        for (name, c) in &b.choices {
            if fails.contains_key(name) {
                continue;
            }
            let nested = c
                .variants
                .iter()
                .any(|v| v.ty.complex().is_some_and(|t| fails.contains_key(t)));
            if nested {
                fails.insert(name.clone(), Fails::Nested);
                changed = true;
            }
        }
    }
    fails
}

/// Says when writing a value fails because of a repeated element.
///
/// # Arguments
///
/// * `how`  - Why it can fail, from [`write_failures`].
/// * `what` - What the text calls the value being written.
///
/// # Returns
///
/// The condition, as a clause starting "if".
pub fn write_error(how: Fails, what: &str) -> String {
    let who = match how {
        Fails::Own => format!("{what}, or a value nested in it,"),
        Fails::Nested => format!("a value nested in {what}"),
    };
    format!(
        "if {who} has a repeated element that occurs fewer or more times \
         than the schema allows"
    )
}

/// Lists the element names of a choice's alternatives.
///
/// # Arguments
///
/// * `c`    - The choice.
/// * `q`    - Quotes a name as code.
/// * `conj` - The word before the last name.
///
/// # Returns
///
/// The names, joined as English does.
pub fn choice_names(
    c: &ChoiceType,
    q: impl Fn(&str) -> String,
    conj: &str,
) -> String {
    let names: Vec<String> = c.variants.iter().map(|v| q(&v.xml)).collect();
    series(&names, conj)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_breaks_at_words() {
        assert_eq!(fill("a bb  ccc", 4), vec!["a bb", "ccc"]);
        assert_eq!(fill("", 4), vec![""]);
        assert_eq!(fill("toolongword x", 4), vec!["toolongword", "x"]);
    }

    #[test]
    fn rust_aligns_parameters() {
        let h = rust(
            "Does it.",
            &[("a", "One."), ("bbb", "Two.")],
            Some("It."),
            None,
            "",
        );
        assert_eq!(
            h,
            vec![
                "/// Does it.",
                "///",
                "/// # Arguments",
                "///",
                "/// * `a`   - One.",
                "/// * `bbb` - Two.",
                "///",
                "/// # Returns",
                "///",
                "/// It."
            ]
        );
    }

    #[test]
    fn series_joins_as_english() {
        let s = |v: &[&str]| -> Vec<String> {
            v.iter().map(|s| s.to_string()).collect()
        };
        assert_eq!(series(&s(&["a"]), "or"), "a");
        assert_eq!(series(&s(&["a", "b"]), "or"), "a or b");
        assert_eq!(series(&s(&["a", "b", "c"]), "and"), "a, b and c");
    }
}
